//! Export, import, and the plaintext → SQLCipher conversion.
//!
//! ## The export
//!
//! A **directory** with two files in it:
//!
//! ```text
//! export/
//!   manifest.json    what the export is
//!   stride.db        the database, encrypted
//! ```
//!
//! The database is a real SQLite file with the frozen schema, so it opens on
//! the phone: the plan says the desktop export opens on the phone, and the
//! only way that is true is if the export is the same schema the phone
//! reads. The manifest says which schema it is, so an import can **refuse**
//! to read an export whose schema is not the one this build reads — silently
//! changing the schema version is how a year of history is lost quietly.
//!
//! The export is encrypted with the key the caller passes. The key is not in
//! the manifest, not in the file name, and not in the directory: it is an
//! argument, like everywhere else in this crate.
//!
//! ## What the export carries
//!
//! Every table of the frozen schema, with the number of rows in each in
//! the manifest: the runs and their FIT files, the wellness, the plan, the
//! notes, the source's own observations — and the athlete's own facts, the
//! races they typed and the threshold they chose.
//!
//! **These are the athlete's own facts, and they are held locally.** The
//! database is encrypted with the key the caller passes, the export is a
//! copy of that database, and nothing in it leaves the machine unless the
//! athlete moves the directory there themselves. The export is the
//! athlete's own backup: the manifest says what it is, and the key is never
//! in it.
//!
//! ## The import
//!
//! The import is a **merge**, not a replace. A run is matched by its source
//! and its external id, a day of wellness by its date, a plan block by its
//! source, name and first day, and a planned session by its block, its date
//! and its kind. The rows that are already there are updated; the rows that
//! are not are added. Nothing is duplicated by importing twice.
//!
//! ## The conversion
//!
//! The old desktop converted a plain SQLite file into an encrypted one, once,
//! on the first run — the Python app wrote plain files and SQLCipher refused
//! them. This is the same operation: the plain file is read, an encrypted
//! file with the **frozen** schema and the plain file's rows is written, the
//! plain copy is kept beside it as `<name>.plaintext-backup`, and the
//! encrypted file is put in the plain file's place.
//!
//! The plain copy is **not** a leak: the file was plaintext before the
//! conversion, and the copy is the recovery path if the conversion is wrong.
//! It is the user's file to delete once the encrypted database opens, and
//! `SECURITY.md` says so.
//!
//! The conversion is careful, because it replaces a file:
//!
//! * it refuses to run while another process has the file open — the copy
//!   would be of a database that is being written under it, and the rename
//!   would take the file away from the writer;
//! * it reads the source in **one transaction**, so the rows it copies are a
//!   consistent snapshot and not a mixture of two states;
//! * it counts the rows it read and the rows it wrote, and refuses to
//!   replace the original if the two do not agree;
//! * it reads the result back, and puts the plain file back if it does not
//!   answer.
//!
//! ## The file is not trusted
//!
//! The file being converted is somebody else's file, so nothing in it is
//! taken on trust:
//!
//! * its table names are checked against the frozen list, and a table that
//!   is not in the frozen schema is **refused**;
//! * its DDL is never executed — the destination gets the frozen schema, and
//!   the rows are copied with the frozen statements;
//! * its columns are checked against the frozen columns;
//! * the values are always bound.
//!
//! The same is true of an export: the manifest names the database, and the
//! name must be a plain file name that resolves **inside** the export
//! directory, and the file must match the digest in the manifest before it
//! is opened.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use rusqlite::types::Value;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::error::{Result, StoreError};
use crate::hash;
use crate::key::DatabaseKey;
use crate::logging;
use crate::schema;
use crate::store::Store;

/// The name of the manifest in an export directory.
pub const MANIFEST_NAME: &str = "manifest.json";

/// The name of the database in an export directory.
pub const DATABASE_NAME: &str = "stride.db";

/// The name of the plain copy the conversion leaves behind.
pub const PLAIN_BACKUP_SUFFIX: &str = ".plaintext-backup";

/// The format the manifest declares.
pub const EXPORT_FORMAT: &str = "stride-export";

/// The versions of the export format this build reads.
pub const SUPPORTED_FORMAT_VERSIONS: [i64; 1] = [1];

/// What an export says about itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportManifest {
    /// Always `stride-export`.
    pub format: String,
    /// The version of the export format.
    pub format_version: i64,
    /// The version of the database schema in the export.
    pub schema_version: i64,
    /// When the export was made.
    pub created_at: DateTime<Utc>,
    /// The name of the database file in the export directory.
    pub database: String,
    /// The size of the database file, in bytes.
    pub database_bytes: u64,
    /// The SHA-256 of the database file.
    pub database_sha256: String,
    /// How many rows each table holds.
    pub tables: BTreeMap<String, i64>,
    /// How many rows there are in all.
    pub rows: i64,
}

/// What an import did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// How many runs were written.
    pub activities: usize,
    /// How many days of wellness were written.
    pub wellness: usize,
    /// How many plan blocks were written.
    pub plan_blocks: usize,
    /// How many planned sessions were written.
    pub plan_sessions: usize,
    /// How many notes were written.
    pub notes: usize,
    /// How many of the source's own wellness observations were written.
    pub observations: usize,
    /// How many run updates were written.
    pub updates: usize,
    /// How many of the athlete's own races were written.
    pub races: usize,
    /// How many of the athlete's own threshold choices were written.
    pub thresholds: usize,
    /// How many of the source's own facts about a run were written.
    pub activity_observations: usize,
    /// How many adopted plans were written.
    pub adopted_plans: usize,
    /// How many of the athlete's own declared heart rates were written.
    pub heart_rate_declarations: usize,
    /// How many of the adopted plans' own sessions were written.
    pub adopted_sessions: usize,
    /// How many rows there are in all.
    pub rows: usize,
}

/// What the conversion found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConversionReport {
    /// The tables that were copied, with the number of rows in each.
    pub tables: Vec<(String, i64)>,
    /// The rows that were copied, in total.
    pub rows: i64,
    /// Anything the two databases disagreed about.
    pub drift: Vec<String>,
    /// Whether the plain file held the frozen schema.
    pub schema_matches: bool,
}

/// How a database file is encrypted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// There is no file yet.
    Missing,
    /// A plain SQLite file.
    Plaintext,
    /// A SQLCipher file.
    Encrypted,
}

impl Format {
    /// A human-readable name, for the log.
    pub fn name(&self) -> &'static str {
        match self {
            Format::Missing => "missing",
            Format::Plaintext => "plaintext",
            Format::Encrypted => "encrypted",
        }
    }
}

// ------------------------------------------------------------------- export

/// Write an export of the store into a directory.
///
/// The directory is created if it is not there. The database is written with
/// the key the caller passes, and the manifest says which schema it holds.
pub fn export(store: &Store, directory: &Path, key: &DatabaseKey) -> Result<ExportManifest> {
    std::fs::create_dir_all(directory)
        .map_err(|source| StoreError::io(directory.to_path_buf(), source))?;

    let staged = directory.join(format!("{DATABASE_NAME}.staged"));
    let _ = std::fs::remove_file(&staged);

    let target = Store::open_and_migrate(&staged, key)?;

    let counts = target.with_connection(|destination| {
        store.with_connection(|source| copy_schema(source, destination))
    })?;

    // Fold the write-ahead log back into the file, so that the file that is
    // moved into place is complete on its own.
    target.with_connection(|connection| {
        connection
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .map_err(|source| StoreError::query("wal_checkpoint", source))
    })?;
    drop(target);
    let _ = std::fs::remove_file(directory.join(format!("{DATABASE_NAME}-wal")));
    let _ = std::fs::remove_file(directory.join(format!("{DATABASE_NAME}-shm")));

    let database = directory.join(DATABASE_NAME);
    move_file(&staged, &database)?;

    let bytes = std::fs::read(&database).map_err(|source| StoreError::io(&database, source))?;
    let digest = hash::sha256_hex(&bytes);

    let manifest = ExportManifest {
        format: EXPORT_FORMAT.to_string(),
        format_version: 1,
        schema_version: schema::SCHEMA_VERSION,
        created_at: Utc::now(),
        database: DATABASE_NAME.to_string(),
        database_bytes: bytes.len() as u64,
        database_sha256: digest,
        rows: counts.values().sum(),
        tables: counts,
    };

    let manifest_path = directory.join(MANIFEST_NAME);
    let text = serde_json::to_string_pretty(&manifest)
        .map_err(|source| StoreError::export(&manifest_path, source.to_string()))?;
    std::fs::write(&manifest_path, text)
        .map_err(|source| StoreError::io(&manifest_path, source))?;

    logging::log(&format!(
        "exported {} rows into {}",
        manifest.rows,
        directory.display()
    ));
    Ok(manifest)
}

/// The supported format versions, as text.
fn versions_text() -> String {
    SUPPORTED_FORMAT_VERSIONS
        .iter()
        .map(|version| version.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Read the manifest of an export directory.
pub fn read_manifest(directory: &Path) -> Result<ExportManifest> {
    let path = directory.join(MANIFEST_NAME);
    let text = std::fs::read_to_string(&path)
        .map_err(|source| StoreError::export(&path, source.to_string()))?;
    let manifest: ExportManifest = serde_json::from_str(&text)
        .map_err(|source| StoreError::export(&path, source.to_string()))?;
    Ok(manifest)
}

/// Import an export directory into the store.
///
/// The import **refuses** an export whose schema version is not the one this
/// build reads, and an export whose format version it does not know. It says
/// so and changes nothing.
pub fn import(store: &Store, directory: &Path, key: &DatabaseKey) -> Result<ImportReport> {
    let manifest = read_manifest(directory)?;
    if manifest.format != EXPORT_FORMAT {
        return Err(StoreError::export(
            directory,
            format!(
                "the manifest is a {:?}, not a {EXPORT_FORMAT}",
                manifest.format
            ),
        ));
    }
    if !SUPPORTED_FORMAT_VERSIONS.contains(&manifest.format_version) {
        return Err(StoreError::export(
            directory,
            format!(
                "the export format version {} is not one this build reads ({})",
                manifest.format_version,
                versions_text()
            ),
        ));
    }
    if manifest.schema_version != schema::SCHEMA_VERSION {
        return Err(StoreError::SchemaVersion {
            found: manifest.schema_version,
            expected: schema::SCHEMA_VERSION,
        });
    }

    // The database's name comes from the manifest, and the manifest comes
    // from a file that is not ours. It must be a plain file name, and the
    // file it names must be inside the export directory — a manifest that
    // says "../../.ssh/id_rsa" must not make the store open it with the
    // user's key.
    let database = confined_database(directory, &manifest.database)?;
    verify_database(&database, &manifest)?;

    let source = Store::open(&database, key)?;

    let report = store.with_connection(|destination| {
        source.with_connection(|origin| merge(origin, destination))
    })?;

    logging::log(&format!(
        "imported {} rows from {}",
        report.rows,
        directory.display()
    ));
    Ok(report)
}

/// The path of the database an export names, checked twice.
///
/// The name must be a plain file name — no directory part, no `..`, no
/// separator — and the file it names must resolve **inside** the export
/// directory. A symlink out of the directory is caught by the second check,
/// because the path is canonicalised before it is compared.
///
/// The file is not opened here. It is only located.
fn confined_database(directory: &Path, name: &str) -> Result<PathBuf> {
    let named = Path::new(name);
    let plain = named
        .file_name()
        .map(|file_name| file_name == named.as_os_str())
        .unwrap_or(false);
    if !plain {
        return Err(StoreError::export(
            directory,
            format!("the manifest names {name:?}, which is not a plain file name"),
        ));
    }

    let root = std::fs::canonicalize(directory)
        .map_err(|source| StoreError::export(directory, source.to_string()))?;
    let database = std::fs::canonicalize(root.join(name))
        .map_err(|source| StoreError::export(directory, source.to_string()))?;
    if database.parent() != Some(root.as_path()) {
        return Err(StoreError::export(
            directory,
            format!("the manifest names {name:?}, which is not inside the export"),
        ));
    }
    Ok(database)
}

/// Check the exported file against the manifest, before anything opens it.
///
/// The size and the SHA-256 are in the manifest, and they are checked
/// against the file on the disk: an export that has been changed since it
/// was written is refused, not imported.
fn verify_database(database: &Path, manifest: &ExportManifest) -> Result<()> {
    let bytes = std::fs::read(database)
        .map_err(|source| StoreError::export(database.to_path_buf(), source.to_string()))?;
    if bytes.len() as u64 != manifest.database_bytes {
        return Err(StoreError::export(
            database.to_path_buf(),
            format!(
                "the file is {} bytes and the manifest says {}",
                bytes.len(),
                manifest.database_bytes
            ),
        ));
    }
    let digest = hash::sha256_hex(&bytes);
    if digest != manifest.database_sha256 {
        return Err(StoreError::export(
            database.to_path_buf(),
            "the file does not match the digest in the manifest".to_string(),
        ));
    }
    Ok(())
}

// -------------------------------------------------------------------- merge

/// One table of the frozen schema, and the statements that read and write it.
///
/// The statements are **literals**. A table name, a column name and a
/// placeholder are all written out, and nothing is ever interpolated into
/// them: a name that came from a variable could be anything, and a
/// statement that is built at runtime is a statement nobody read.
///
/// The values are the only thing that varies, and they are always bound.
struct FrozenTable {
    /// The table's name.
    name: &'static str,
    /// The statement that reads a row.
    select: &'static str,
    /// The statement that writes a row.
    insert: &'static str,
    /// The statement that reads the table's columns.
    columns: &'static str,
}

/// `activities`.
const ACTIVITIES: FrozenTable = FrozenTable {
    name: "activities",
    select: "SELECT id, source, external_id, name, sport_type, start_time, local_date, \
             distance_m, moving_time_s, elapsed_time_s, elevation_gain_m, avg_hr, max_hr, \
             fit_blob, fit_sha256, created_at, updated_at FROM activities",
    insert: "INSERT INTO activities (id, source, external_id, name, sport_type, start_time, \
              local_date, distance_m, moving_time_s, elapsed_time_s, elevation_gain_m, avg_hr, \
              max_hr, fit_blob, fit_sha256, created_at, updated_at) \
              VALUES (:id, :source, :external_id, :name, :sport_type, :start_time, :local_date, \
              :distance_m, :moving_time_s, :elapsed_time_s, :elevation_gain_m, :avg_hr, :max_hr, \
              :fit_blob, :fit_sha256, :created_at, :updated_at)",
    columns: "PRAGMA main.table_info(\"activities\")",
};

/// `activity_samples`.
const ACTIVITY_SAMPLES: FrozenTable = FrozenTable {
    name: "activity_samples",
    select: "SELECT activity_id, series, sha256, first_s, last_s FROM activity_samples",
    insert: "INSERT INTO activity_samples (activity_id, series, sha256, first_s, last_s) \
              VALUES (:activity_id, :series, :sha256, :first_s, :last_s)",
    columns: "PRAGMA main.table_info(\"activity_samples\")",
};

/// `wellness_daily`.
const WELLNESS_DAILY: FrozenTable = FrozenTable {
    name: "wellness_daily",
    select: "SELECT date, sleep_s, deep_sleep_s, rem_s, light_sleep_s, awake_s, hrv_ms, \
             resting_hr, stress_avg, source, updated_at FROM wellness_daily",
    insert: "INSERT INTO wellness_daily (date, sleep_s, deep_sleep_s, rem_s, light_sleep_s, \
              awake_s, hrv_ms, resting_hr, stress_avg, source, updated_at) \
              VALUES (:date, :sleep_s, :deep_sleep_s, :rem_s, :light_sleep_s, :awake_s, \
              :hrv_ms, :resting_hr, :stress_avg, :source, :updated_at)",
    columns: "PRAGMA main.table_info(\"wellness_daily\")",
};

/// `plan_blocks`.
const PLAN_BLOCKS: FrozenTable = FrozenTable {
    name: "plan_blocks",
    select: "SELECT id, name, source, start_date, end_date, goal, status, notes, created_at \
             FROM plan_blocks",
    insert: "INSERT INTO plan_blocks (id, name, source, start_date, end_date, goal, status, \
              notes, created_at) \
              VALUES (:id, :name, :source, :start_date, :end_date, :goal, :status, :notes, \
              :created_at)",
    columns: "PRAGMA main.table_info(\"plan_blocks\")",
};

/// `plan_sessions`.
const PLAN_SESSIONS: FrozenTable = FrozenTable {
    name: "plan_sessions",
    select: "SELECT id, block_id, date, session_type, title, details, target_distance_m, \
             pace_low_s_km, pace_high_s_km, reps, duration_s, recovery_s, anchor_m, slots, \
             week_phase, training_block \
             FROM plan_sessions",
    insert: "INSERT INTO plan_sessions (id, block_id, date, session_type, title, details, \
              target_distance_m, pace_low_s_km, pace_high_s_km, reps, duration_s, \
              recovery_s, anchor_m, slots, week_phase, training_block) \
              VALUES (:id, :block_id, :date, :session_type, :title, :details, \
              :target_distance_m, :pace_low_s_km, :pace_high_s_km, :reps, :duration_s, \
              :recovery_s, :anchor_m, :slots, :week_phase, :training_block)",
    columns: "PRAGMA main.table_info(\"plan_sessions\")",
};

/// `notes`.
const NOTES: FrozenTable = FrozenTable {
    name: "notes",
    select: "SELECT id, kind, activity_id, text, value, start_date, end_date, created_at \
             FROM notes",
    insert: "INSERT INTO notes (id, kind, activity_id, text, value, start_date, end_date, \
              created_at) \
              VALUES (:id, :kind, :activity_id, :text, :value, :start_date, :end_date, \
              :created_at)",
    columns: "PRAGMA main.table_info(\"notes\")",
};

/// `sync_state`.
const SYNC_STATE: FrozenTable = FrozenTable {
    name: "sync_state",
    select: "SELECT kind, cursor, last_success_at, token_expires_at, updated_at FROM sync_state",
    insert: "INSERT INTO sync_state (kind, cursor, last_success_at, token_expires_at, \
              updated_at) \
              VALUES (:kind, :cursor, :last_success_at, :token_expires_at, :updated_at)",
    columns: "PRAGMA main.table_info(\"sync_state\")",
};

/// `deleted_garmin_activities`.
const DELETED_GARMIN_ACTIVITIES: FrozenTable = FrozenTable {
    name: "deleted_garmin_activities",
    select: "SELECT external_id, local_date, marked_at FROM deleted_garmin_activities",
    insert: "INSERT INTO deleted_garmin_activities (external_id, local_date, marked_at) \
              VALUES (:external_id, :local_date, :marked_at)",
    columns: "PRAGMA main.table_info(\"deleted_garmin_activities\")",
};

/// `hr_zone_models`.
const HR_ZONE_MODELS: FrozenTable = FrozenTable {
    name: "hr_zone_models",
    select: "SELECT id, sport, training_method, max_heart_rate, zone1_floor, zone2_floor, \
             zone3_floor, zone4_floor, zone5_floor, read_at FROM hr_zone_models",
    insert: "INSERT INTO hr_zone_models (id, sport, training_method, max_heart_rate, \
              zone1_floor, zone2_floor, zone3_floor, zone4_floor, zone5_floor, read_at) \
              VALUES (:id, :sport, :training_method, :max_heart_rate, :zone1_floor, \
              :zone2_floor, :zone3_floor, :zone4_floor, :zone5_floor, :read_at)",
    columns: "PRAGMA main.table_info(\"hr_zone_models\")",
};

/// `wellness_observations`.
const WELLNESS_OBSERVATIONS: FrozenTable = FrozenTable {
    name: "wellness_observations",
    select: "SELECT id, date, source, endpoint, field, ordinal, value, text_value, unit, \
             observed_at, retrieved_at FROM wellness_observations",
    insert: "INSERT INTO wellness_observations (id, date, source, endpoint, field, ordinal, \
              value, text_value, unit, observed_at, retrieved_at) \
              VALUES (:id, :date, :source, :endpoint, :field, :ordinal, :value, :text_value, \
              :unit, :observed_at, :retrieved_at)",
    columns: "PRAGMA main.table_info(\"wellness_observations\")",
};

/// `run_updates`.
const RUN_UPDATES: FrozenTable = FrozenTable {
    name: "run_updates",
    select: "SELECT id, activity_id, writer, reviewer, payload_hash, draft, checks, verdict, \
             created_at FROM run_updates",
    insert: "INSERT INTO run_updates (id, activity_id, writer, reviewer, payload_hash, draft, \
              checks, verdict, created_at) \
              VALUES (:id, :activity_id, :writer, :reviewer, :payload_hash, :draft, :checks, \
              :verdict, :created_at)",
    columns: "PRAGMA main.table_info(\"run_updates\")",
};

/// `update_settings`.
const UPDATE_SETTINGS: FrozenTable = FrozenTable {
    name: "update_settings",
    select: "SELECT id, enabled, allow_remote, writer_model, writer_family, writer_base_url, \
             reviewer_model, reviewer_family, reviewer_base_url, key_env, updated_at \
             FROM update_settings",
    insert: "INSERT INTO update_settings (id, enabled, allow_remote, writer_model, \
              writer_family, writer_base_url, reviewer_model, reviewer_family, \
              reviewer_base_url, key_env, updated_at) \
              VALUES (:id, :enabled, :allow_remote, :writer_model, :writer_family, \
              :writer_base_url, :reviewer_model, :reviewer_family, :reviewer_base_url, \
              :key_env, :updated_at)",
    columns: "PRAGMA main.table_info(\"update_settings\")",
};

/// `race_observations`.
const RACE_OBSERVATIONS: FrozenTable = FrozenTable {
    name: "race_observations",
    select: "SELECT id, distance_m, time_s, race_date, label, name, source, entered_on, \
             updated_on, anchor FROM race_observations",
    insert: "INSERT INTO race_observations (id, distance_m, time_s, race_date, label, name, \
              source, entered_on, updated_on, anchor) \
              VALUES (:id, :distance_m, :time_s, :race_date, :label, :name, :source, \
              :entered_on, :updated_on, :anchor)",
    columns: "PRAGMA main.table_info(\"race_observations\")",
};

/// `threshold_observations`.
const THRESHOLD_OBSERVATIONS: FrozenTable = FrozenTable {
    name: "threshold_observations",
    select: "SELECT id, hr_bpm, pace_low_s_per_km, pace_high_s_per_km, source, rule_id, base, \
             origin_date, origin_ref, label, entered_on, updated_on, in_force \
             FROM threshold_observations",
    insert: "INSERT INTO threshold_observations (id, hr_bpm, pace_low_s_per_km, \
              pace_high_s_per_km, source, rule_id, base, origin_date, origin_ref, label, \
              entered_on, updated_on, in_force) \
              VALUES (:id, :hr_bpm, :pace_low_s_per_km, :pace_high_s_per_km, :source, :rule_id, \
              :base, :origin_date, :origin_ref, :label, :entered_on, :updated_on, :in_force)",
    columns: "PRAGMA main.table_info(\"threshold_observations\")",
};

/// `activity_observations`.
const ACTIVITY_OBSERVATIONS: FrozenTable = FrozenTable {
    name: "activity_observations",
    select: "SELECT id, activity_id, source, endpoint, field, ordinal, value, text_value, \
             unit, observed_at, retrieved_at FROM activity_observations",
    insert: "INSERT INTO activity_observations (id, activity_id, source, endpoint, field, \
              ordinal, value, text_value, unit, observed_at, retrieved_at) \
              VALUES (:id, :activity_id, :source, :endpoint, :field, :ordinal, :value, \
              :text_value, :unit, :observed_at, :retrieved_at)",
    columns: "PRAGMA main.table_info(\"activity_observations\")",
};

/// `adopted_plans`.
const ADOPTED_PLANS: FrozenTable = FrozenTable {
    name: "adopted_plans",
    select: "SELECT id, template_id, template_version, label, method, tier, goal_distance_m, \
             goal_label, race_date, start_date, end_date, adopted_on, threshold_value, \
             threshold_date, threshold_source, threshold_base, rule_value, rule_date, paced, \
             pacing_missing, source, status, created_at FROM adopted_plans",
    insert: "INSERT INTO adopted_plans (id, template_id, template_version, label, method, tier, \
              goal_distance_m, goal_label, race_date, start_date, end_date, adopted_on, \
              threshold_value, threshold_date, threshold_source, threshold_base, rule_value, \
              rule_date, paced, pacing_missing, source, status, created_at) \
              VALUES (:id, :template_id, :template_version, :label, :method, :tier, \
              :goal_distance_m, :goal_label, :race_date, :start_date, :end_date, :adopted_on, \
              :threshold_value, :threshold_date, :threshold_source, :threshold_base, \
              :rule_value, :rule_date, :paced, :pacing_missing, :source, :status, :created_at)",
    columns: "PRAGMA main.table_info(\"adopted_plans\")",
};

/// `adopted_sessions`.
const ADOPTED_SESSIONS: FrozenTable = FrozenTable {
    name: "adopted_sessions",
    select: "SELECT id, plan_id, date, week, kind, distance_m, pace_low_s_per_km, \
             pace_high_s_per_km, finish_low_s_per_km, finish_high_s_per_km, pace_rule, \
             threshold_value, detail, lt_last_m FROM adopted_sessions",
    insert: "INSERT INTO adopted_sessions (id, plan_id, date, week, kind, distance_m, \
              pace_low_s_per_km, pace_high_s_per_km, finish_low_s_per_km, finish_high_s_per_km, \
              pace_rule, threshold_value, detail, lt_last_m) \
              VALUES (:id, :plan_id, :date, :week, :kind, :distance_m, :pace_low_s_per_km, \
              :pace_high_s_per_km, :finish_low_s_per_km, :finish_high_s_per_km, :pace_rule, \
              :threshold_value, :detail, :lt_last_m)",
    columns: "PRAGMA main.table_info(\"adopted_sessions\")",
};

/// `heart_rate_declarations`.
const HEART_RATE_DECLARATIONS: FrozenTable = FrozenTable {
    name: "heart_rate_declarations",
    select: "SELECT id, declaration_id, kind, value_bpm, source, measured_on, entered_on, \
             updated_on FROM heart_rate_declarations",
    insert: "INSERT INTO heart_rate_declarations (id, declaration_id, kind, value_bpm, source, \
              measured_on, entered_on, updated_on) VALUES (:id, :declaration_id, :kind, \
              :value_bpm, :source, :measured_on, :entered_on, :updated_on)",
    columns: "PRAGMA main.table_info(\"heart_rate_declarations\")",
};

/// The tables of the frozen schema, in the schema's order.
///
/// The order is the schema's: parents before children, so a child never
/// arrives before its parent.
const FROZEN_TABLES: [FrozenTable; 18] = [
    ACTIVITIES,
    ACTIVITY_SAMPLES,
    WELLNESS_DAILY,
    PLAN_BLOCKS,
    PLAN_SESSIONS,
    NOTES,
    SYNC_STATE,
    DELETED_GARMIN_ACTIVITIES,
    HR_ZONE_MODELS,
    WELLNESS_OBSERVATIONS,
    RUN_UPDATES,
    UPDATE_SETTINGS,
    RACE_OBSERVATIONS,
    THRESHOLD_OBSERVATIONS,
    ACTIVITY_OBSERVATIONS,
    ADOPTED_PLANS,
    ADOPTED_SESSIONS,
    HEART_RATE_DECLARATIONS,
];

/// Copy every row of the schema from one database to another.
///
/// The tables are copied in the schema's order, so a child never arrives
/// before its parent. The statements are the frozen ones, and the values are
/// always bound as parameters.
fn copy_schema(source: &Connection, destination: &Connection) -> Result<BTreeMap<String, i64>> {
    let mut counts = BTreeMap::new();

    let transaction = destination
        .unchecked_transaction()
        .map_err(|error| StoreError::query("BEGIN", error))?;

    for table in &FROZEN_TABLES {
        counts.insert(
            table.name.to_string(),
            copy_table(source, &transaction, table)?,
        );
    }

    transaction
        .commit()
        .map_err(|error| StoreError::query("COMMIT", error))?;
    Ok(counts)
}

/// Copy the rows of one table from one database to another.
///
/// The statement is the frozen one: the table's name and its columns are
/// written out, and only the values are bound.
fn copy_table(source: &Connection, destination: &Connection, table: &FrozenTable) -> Result<i64> {
    let mut statement = source
        .prepare(table.select)
        .map_err(|source| StoreError::query(table.select, source))?;
    let mut rows = statement
        .query([])
        .map_err(|source| StoreError::query(table.select, source))?;

    let mut prepared = destination
        .prepare(table.insert)
        .map_err(|source| StoreError::query(table.insert, source))?;

    let mut copied = 0i64;
    while let Some(row) = rows
        .next()
        .map_err(|source| StoreError::query(table.select, source))?
    {
        // The columns are the ones the statement asked for, by name: the
        // values are bound by the same names the insert expects. SQLite
        // wants the name with its colon.
        let names: Vec<String> = row
            .as_ref()
            .column_names()
            .iter()
            .map(|name| format!(":{}", name))
            .collect();
        let mut owned: Vec<Value> = Vec::with_capacity(names.len());
        for index in 0..names.len() {
            let value = row
                .get::<_, Value>(index)
                .map_err(|source| StoreError::query(table.select, source))?;
            owned.push(value);
        }
        let values: Vec<(&str, &dyn rusqlite::ToSql)> = names
            .iter()
            .zip(owned.iter())
            .map(|(name, value)| (name.as_str(), value as &dyn rusqlite::ToSql))
            .collect();
        prepared
            .execute(&values[..])
            .map_err(|source| StoreError::query(table.insert, source))?;
        copied += 1;
    }
    Ok(copied)
}

/// Merge the rows of an export into a database.
///
/// The rows are matched by their natural keys, so importing twice does not
/// duplicate anything, and the ids of the export are remapped onto the ids
/// of the destination — a note that points at a run keeps pointing at it.
fn merge(source: &Connection, destination: &Connection) -> Result<ImportReport> {
    let mut report = ImportReport::default();

    let transaction = destination
        .unchecked_transaction()
        .map_err(|error| StoreError::query("BEGIN", error))?;

    // The runs, and the map from the export's ids to this database's ids.
    let mut activity_ids: BTreeMap<i64, i64> = BTreeMap::new();
    for row in read_rows(source, &ACTIVITIES)? {
        let external_id = text_of(&row, "external_id");
        let source_name = text_of(&row, "source");
        let existing = find_activity(destination, &source_name, &external_id)?;
        let id = match existing {
            Some(id) => {
                update_activity(&transaction, id, &row)?;
                id
            }
            None => insert_activity(&transaction, &row)?,
        };
        if let Some(old) = row.get("id").and_then(|value| value.as_i64()) {
            activity_ids.insert(old, id);
        }
        report.activities += 1;
        report.rows += 1;
    }

    // The derived series, against the runs' new ids.
    for row in read_rows(source, &ACTIVITY_SAMPLES)? {
        let old = row
            .get("activity_id")
            .and_then(|value| value.as_i64())
            .unwrap_or_default();
        let activity_id = match activity_ids.get(&old) {
            Some(id) => *id,
            None => continue,
        };
        let series = row
            .get("series")
            .and_then(|value| value.as_blob())
            .unwrap_or_default()
            .to_vec();
        let digest = text_of(&row, "sha256");
        let first = row.get("first_s").and_then(|value| value.as_i64());
        let last = row.get("last_s").and_then(|value| value.as_i64());
        transaction
            .execute(
                "INSERT INTO activity_samples (activity_id, series, sha256, first_s, last_s)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(activity_id) DO UPDATE SET
                    series = excluded.series,
                    sha256 = excluded.sha256,
                    first_s = excluded.first_s,
                    last_s = excluded.last_s",
                rusqlite::params![activity_id, series, digest, first, last],
            )
            .map_err(|error| StoreError::query("the activity samples", error))?;
        report.rows += 1;
    }

    // The days of wellness, by date.
    for row in read_rows(source, &WELLNESS_DAILY)? {
        let date = text_of(&row, "date");
        let values = values_of(
            &row,
            &[
                "sleep_s",
                "deep_sleep_s",
                "rem_s",
                "light_sleep_s",
                "awake_s",
                "hrv_ms",
                "resting_hr",
                "stress_avg",
            ],
        );
        transaction
            .execute(
                "INSERT INTO wellness_daily (
                    date, sleep_s, deep_sleep_s, rem_s, light_sleep_s, awake_s,
                    hrv_ms, resting_hr, stress_avg, source, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                 ON CONFLICT(date) DO UPDATE SET
                    sleep_s = excluded.sleep_s,
                    deep_sleep_s = excluded.deep_sleep_s,
                    rem_s = excluded.rem_s,
                    light_sleep_s = excluded.light_sleep_s,
                    awake_s = excluded.awake_s,
                    hrv_ms = excluded.hrv_ms,
                    resting_hr = excluded.resting_hr,
                    stress_avg = excluded.stress_avg,
                    source = excluded.source,
                    updated_at = excluded.updated_at",
                rusqlite::params![
                    date,
                    values[0],
                    values[1],
                    values[2],
                    values[3],
                    values[4],
                    values[5],
                    values[6],
                    values[7],
                    text_of(&row, "source"),
                    text_of(&row, "updated_at"),
                ],
            )
            .map_err(|error| StoreError::query("the wellness", error))?;
        report.wellness += 1;
        report.rows += 1;
    }

    // The plan blocks, by source, name and first day.
    let mut block_ids: BTreeMap<i64, i64> = BTreeMap::new();
    for row in read_rows(source, &PLAN_BLOCKS)? {
        let name = text_of(&row, "name");
        let source_name = text_of(&row, "source");
        let start_date = text_of(&row, "start_date");
        let existing = find_block(destination, &source_name, &name, &start_date)?;
        let id = match existing {
            Some(id) => {
                update_block(&transaction, id, &row)?;
                id
            }
            None => insert_block(&transaction, &row)?,
        };
        if let Some(old) = row.get("id").and_then(|value| value.as_i64()) {
            block_ids.insert(old, id);
        }
        report.plan_blocks += 1;
        report.rows += 1;
    }

    // The planned sessions, by block, date and kind.
    for row in read_rows(source, &PLAN_SESSIONS)? {
        let old = row
            .get("block_id")
            .and_then(|value| value.as_i64())
            .unwrap_or_default();
        let block_id = match block_ids.get(&old) {
            Some(id) => *id,
            None => continue,
        };
        let date = text_of(&row, "date");
        let session_type = text_of(&row, "session_type");
        let existing = find_session(&transaction, block_id, &date, &session_type)?;
        match existing {
            Some(id) => {
                update_session(&transaction, id, &row)?;
            }
            None => {
                insert_session(&transaction, block_id, &row)?;
            }
        }
        report.plan_sessions += 1;
        report.rows += 1;
    }

    // The notes, by kind, run, text and dates.
    for row in read_rows(source, &NOTES)? {
        let old = row.get("activity_id").and_then(|value| value.as_i64());
        let activity_id = match old {
            Some(old) => match activity_ids.get(&old) {
                Some(id) => Some(*id),
                None => continue,
            },
            None => None,
        };
        let kind = text_of(&row, "kind");
        let text = optional_text(&row, "text");
        let start_date = optional_text(&row, "start_date");
        let end_date = optional_text(&row, "end_date");
        let existing = find_note(
            &transaction,
            &kind,
            activity_id,
            &text,
            &start_date,
            &end_date,
        )?;
        match existing {
            Some(id) => {
                let value = row.get("value").and_then(|value| value.as_f64());
                transaction
                    .execute(
                        "UPDATE notes SET value = ?2 WHERE id = ?1",
                        rusqlite::params![id, value],
                    )
                    .map_err(|error| StoreError::query("the note", error))?;
            }
            None => {
                transaction
                    .execute(
                        "INSERT INTO notes (
                            kind, activity_id, text, value, start_date, end_date, created_at
                         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                        rusqlite::params![
                            kind,
                            activity_id,
                            text,
                            row.get("value").and_then(|value| value.as_f64()),
                            start_date,
                            end_date,
                            text_of(&row, "created_at"),
                        ],
                    )
                    .map_err(|error| StoreError::query("the note", error))?;
            }
        }
        report.notes += 1;
        report.rows += 1;
    }

    // The sync cursors. They come with the runs: a phone that has the runs
    // does not have to fetch them again, and the cursor says where the sync
    // got to.
    for row in read_rows(source, &SYNC_STATE)? {
        let kind = text_of(&row, "kind");
        transaction
            .execute(
                "INSERT INTO sync_state (kind, cursor, last_success_at, token_expires_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(kind) DO UPDATE SET
                    cursor = excluded.cursor,
                    last_success_at = excluded.last_success_at,
                    token_expires_at = excluded.token_expires_at,
                    updated_at = excluded.updated_at",
                rusqlite::params![
                    kind,
                    optional_text(&row, "cursor"),
                    optional_text(&row, "last_success_at"),
                    optional_text(&row, "token_expires_at"),
                    text_of(&row, "updated_at"),
                ],
            )
            .map_err(|error| StoreError::query("the sync cursor", error))?;
        report.rows += 1;
    }

    // The tombstones. A tombstone is immutable, so it is inserted once and
    // never overwritten: a deleted run stays deleted across an import.
    for row in read_rows(source, &DELETED_GARMIN_ACTIVITIES)? {
        transaction
            .execute(
                "INSERT INTO deleted_garmin_activities (external_id, local_date, marked_at)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(external_id) DO NOTHING",
                rusqlite::params![
                    text_of(&row, "external_id"),
                    text_of(&row, "local_date"),
                    text_of(&row, "marked_at"),
                ],
            )
            .map_err(|error| StoreError::query("the tombstone", error))?;
        report.rows += 1;
    }

    // The source's own wellness observations, by day, source, field and
    // item. A row is replaced, never duplicated: the import is a merge.
    for row in read_rows(source, &WELLNESS_OBSERVATIONS)? {
        transaction
            .execute(
                "INSERT INTO wellness_observations (
                    date, source, endpoint, field, ordinal, value, text_value,
                    unit, observed_at, retrieved_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(date, source, field, ordinal) DO UPDATE SET
                    endpoint = excluded.endpoint,
                    value = excluded.value,
                    text_value = excluded.text_value,
                    unit = excluded.unit,
                    observed_at = excluded.observed_at,
                    retrieved_at = excluded.retrieved_at",
                rusqlite::params![
                    text_of(&row, "date"),
                    text_of(&row, "source"),
                    text_of(&row, "endpoint"),
                    text_of(&row, "field"),
                    row.get("ordinal")
                        .and_then(|value| value.as_i64())
                        .unwrap_or_default(),
                    row.get("value").and_then(|value| value.as_f64()),
                    optional_text(&row, "text_value"),
                    optional_text(&row, "unit"),
                    optional_text(&row, "observed_at"),
                    text_of(&row, "retrieved_at"),
                ],
            )
            .map_err(|error| StoreError::query("the wellness observations", error))?;
        report.observations += 1;
        report.rows += 1;
    }

    // The run updates, by the run they are about. A run's id may change
    // in the import, so the update follows its run and is written against
    // the id the run has here.
    for row in read_rows(source, &RUN_UPDATES)? {
        let old = row
            .get("activity_id")
            .and_then(|value| value.as_i64())
            .unwrap_or_default();
        let activity_id = match activity_ids.get(&old) {
            Some(id) => *id,
            None => continue,
        };
        transaction
            .execute(
                "INSERT INTO run_updates (
                    activity_id, writer, reviewer, payload_hash, draft, checks, verdict, created_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(activity_id) DO UPDATE SET
                    writer = excluded.writer,
                    reviewer = excluded.reviewer,
                    payload_hash = excluded.payload_hash,
                    draft = excluded.draft,
                    checks = excluded.checks,
                    verdict = excluded.verdict,
                    created_at = excluded.created_at",
                rusqlite::params![
                    activity_id,
                    text_of(&row, "writer"),
                    text_of(&row, "reviewer"),
                    text_of(&row, "payload_hash"),
                    text_of(&row, "draft"),
                    text_of(&row, "checks"),
                    text_of(&row, "verdict"),
                    text_of(&row, "created_at"),
                ],
            )
            .map_err(|error| StoreError::query("the run update", error))?;
        report.updates += 1;
        report.rows += 1;
    }

    // The update's own settings: the one row, and it replaces the one that
    // is here. The key is not in it — the settings only name the
    // environment variable it is read from.
    for row in read_rows(source, &UPDATE_SETTINGS)? {
        transaction
            .execute(
                "INSERT INTO update_settings (
                    id, enabled, allow_remote, writer_model, writer_family, writer_base_url,
                    reviewer_model, reviewer_family, reviewer_base_url, key_env, updated_at
                 ) VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(id) DO UPDATE SET
                    enabled = excluded.enabled,
                    allow_remote = excluded.allow_remote,
                    writer_model = excluded.writer_model,
                    writer_family = excluded.writer_family,
                    writer_base_url = excluded.writer_base_url,
                    reviewer_model = excluded.reviewer_model,
                    reviewer_family = excluded.reviewer_family,
                    reviewer_base_url = excluded.reviewer_base_url,
                    key_env = excluded.key_env,
                    updated_at = excluded.updated_at",
                rusqlite::params![
                    row.get("enabled")
                        .and_then(|value| value.as_i64())
                        .unwrap_or_default(),
                    row.get("allow_remote")
                        .and_then(|value| value.as_i64())
                        .unwrap_or_default(),
                    text_of(&row, "writer_model"),
                    text_of(&row, "writer_family"),
                    text_of(&row, "writer_base_url"),
                    text_of(&row, "reviewer_model"),
                    text_of(&row, "reviewer_family"),
                    text_of(&row, "reviewer_base_url"),
                    text_of(&row, "key_env"),
                    text_of(&row, "updated_at"),
                ],
            )
            .map_err(|error| StoreError::query("the update's settings", error))?;
        report.rows += 1;
    }

    // The athlete's own races, by the day they were run and their label:
    // a race the athlete entered twice is one race.
    //
    // The **anchor** is settled after the rows are in: the merge never
    // moves the athlete's anchor by itself, and a destination that already
    // has one keeps it.
    let mut anchored_race: Option<i64> = None;
    for row in read_rows(source, &RACE_OBSERVATIONS)? {
        let race_date = text_of(&row, "race_date");
        let label = text_of(&row, "label");
        let was_anchored = row
            .get("anchor")
            .and_then(|value| value.as_i64())
            .unwrap_or_default()
            != 0;
        let existing = find_race(&transaction, &race_date, &label)?;
        let id = match existing {
            Some(id) => {
                update_race(&transaction, id, &row)?;
                id
            }
            None => insert_race(&transaction, &row)?,
        };
        if was_anchored {
            anchored_race = Some(id);
        }
        report.races += 1;
        report.rows += 1;
    }
    if let Some(id) = anchored_race {
        let anchored: i64 = transaction
            .query_row(
                "SELECT count(*) FROM race_observations WHERE anchor = 1",
                [],
                |row| row.get(0),
            )
            .map_err(|error| StoreError::query("the anchored race", error))?;
        if anchored == 0 {
            transaction
                .execute(
                    "UPDATE race_observations SET anchor = 1 WHERE id = ?1",
                    rusqlite::params![id],
                )
                .map_err(|error| StoreError::query("the anchored race", error))?;
        }
    }

    // The athlete's own threshold choices, by the day the choice was made,
    // its source and the values it carries: the same choice is the same
    // choice.
    //
    // The choice **in force** is settled after the rows are in, for the
    // same reason the anchor is: one threshold at a time, and the merge
    // never moves the athlete's choice by itself.
    let mut chosen_threshold: Option<i64> = None;
    for row in read_rows(source, &THRESHOLD_OBSERVATIONS)? {
        let entered_on = text_of(&row, "entered_on");
        let source_name = text_of(&row, "source");
        let heart_rate = row.get("hr_bpm").and_then(|value| value.as_f64());
        let pace_low = row
            .get("pace_low_s_per_km")
            .and_then(|value| value.as_f64());
        let pace_high = row
            .get("pace_high_s_per_km")
            .and_then(|value| value.as_f64());
        let was_in_force = row
            .get("in_force")
            .and_then(|value| value.as_i64())
            .unwrap_or_default()
            != 0;
        let existing = find_threshold(
            &transaction,
            &entered_on,
            &source_name,
            heart_rate,
            pace_low,
            pace_high,
        )?;
        let id = match existing {
            Some(id) => {
                update_threshold(&transaction, id, &row)?;
                id
            }
            None => insert_threshold(&transaction, &row)?,
        };
        if was_in_force {
            chosen_threshold = Some(id);
        }
        report.thresholds += 1;
        report.rows += 1;
    }
    if let Some(id) = chosen_threshold {
        let in_force: i64 = transaction
            .query_row(
                "SELECT count(*) FROM threshold_observations WHERE in_force = 1",
                [],
                |row| row.get(0),
            )
            .map_err(|error| StoreError::query("the threshold in force", error))?;
        if in_force == 0 {
            transaction
                .execute(
                    "UPDATE threshold_observations SET in_force = 1 WHERE id = ?1",
                    rusqlite::params![id],
                )
                .map_err(|error| StoreError::query("the threshold in force", error))?;
        }
    }

    // The source's own facts about the runs, against the runs' new ids. A
    // run's id may change in the import, so the observation follows its
    // run and is written against the id the run has here.
    for row in read_rows(source, &ACTIVITY_OBSERVATIONS)? {
        let old = row
            .get("activity_id")
            .and_then(|value| value.as_i64())
            .unwrap_or_default();
        let activity_id = match activity_ids.get(&old) {
            Some(id) => *id,
            None => continue,
        };
        transaction
            .execute(
                "INSERT INTO activity_observations (
                    activity_id, source, endpoint, field, ordinal, value, text_value,
                    unit, observed_at, retrieved_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(activity_id, source, field, ordinal) DO UPDATE SET
                    endpoint = excluded.endpoint,
                    value = excluded.value,
                    text_value = excluded.text_value,
                    unit = excluded.unit,
                    observed_at = excluded.observed_at,
                    retrieved_at = excluded.retrieved_at",
                rusqlite::params![
                    activity_id,
                    text_of(&row, "source"),
                    text_of(&row, "endpoint"),
                    text_of(&row, "field"),
                    row.get("ordinal")
                        .and_then(|value| value.as_i64())
                        .unwrap_or_default(),
                    row.get("value").and_then(|value| value.as_f64()),
                    optional_text(&row, "text_value"),
                    optional_text(&row, "unit"),
                    optional_text(&row, "observed_at"),
                    text_of(&row, "retrieved_at"),
                ],
            )
            .map_err(|error| StoreError::query("the activity observations", error))?;
        report.activity_observations += 1;
        report.rows += 1;
    }

    // The adopted plans, by the programme they were adopted from and the
    // day they start: the same plan, adopted twice, is one plan.
    //
    // The sessions follow their plan, and a plan's id may change in the
    // import, so the session is written against the id the plan has here.
    let mut plan_ids: BTreeMap<i64, i64> = BTreeMap::new();
    for row in read_rows(source, &ADOPTED_PLANS)? {
        let template_id = text_of(&row, "template_id");
        let template_version = text_of(&row, "template_version");
        let start_date = text_of(&row, "start_date");
        let existing =
            find_adopted_plan(&transaction, &template_id, &template_version, &start_date)?;
        let id = match existing {
            Some(id) => {
                update_adopted_plan(&transaction, id, &row)?;
                id
            }
            None => insert_adopted_plan(&transaction, &row)?,
        };
        if let Some(old) = row.get("id").and_then(|value| value.as_i64()) {
            plan_ids.insert(old, id);
        }
        report.adopted_plans += 1;
        report.rows += 1;
    }

    // The adopted plans' own sessions, by the plan and the day.
    for row in read_rows(source, &ADOPTED_SESSIONS)? {
        let old = row
            .get("plan_id")
            .and_then(|value| value.as_i64())
            .unwrap_or_default();
        let plan_id = match plan_ids.get(&old) {
            Some(id) => *id,
            None => continue,
        };
        let date = text_of(&row, "date");
        let kind = text_of(&row, "kind");
        transaction
            .execute(
                "INSERT INTO adopted_sessions (
                    plan_id, date, week, kind, distance_m, pace_low_s_per_km,
                    pace_high_s_per_km, finish_low_s_per_km, finish_high_s_per_km,
                    pace_rule, threshold_value, detail, lt_last_m
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
                 ON CONFLICT(plan_id, date, kind) DO UPDATE SET
                    week = excluded.week,
                    distance_m = excluded.distance_m,
                    pace_low_s_per_km = excluded.pace_low_s_per_km,
                    pace_high_s_per_km = excluded.pace_high_s_per_km,
                    finish_low_s_per_km = excluded.finish_low_s_per_km,
                    finish_high_s_per_km = excluded.finish_high_s_per_km,
                    pace_rule = excluded.pace_rule,
                    threshold_value = excluded.threshold_value,
                    detail = excluded.detail,
                    lt_last_m = excluded.lt_last_m",
                rusqlite::params![
                    plan_id,
                    date,
                    row.get("week")
                        .and_then(|value| value.as_i64())
                        .unwrap_or_default(),
                    kind,
                    row.get("distance_m").and_then(|value| value.as_f64()),
                    row.get("pace_low_s_per_km")
                        .and_then(|value| value.as_f64()),
                    row.get("pace_high_s_per_km")
                        .and_then(|value| value.as_f64()),
                    row.get("finish_low_s_per_km")
                        .and_then(|value| value.as_f64()),
                    row.get("finish_high_s_per_km")
                        .and_then(|value| value.as_f64()),
                    optional_text(&row, "pace_rule"),
                    optional_text(&row, "threshold_value"),
                    optional_text(&row, "detail"),
                    row.get("lt_last_m").and_then(|value| value.as_f64()),
                ],
            )
            .map_err(|error| StoreError::query("the adopted sessions", error))?;
        report.adopted_sessions += 1;
        report.rows += 1;
    }

    // The athlete's own declared heart rates. A declaration is one or two
    // rows, and the rows of one declaration stay together: the
    // declaration's id is remapped onto the destination's, so an imported
    // pair is still one declaration.
    //
    // A row is matched by the day the declaration was made, its kind, its
    // value and its source: the same declaration is the same declaration.
    let mut heart_rate_ids: BTreeMap<i64, i64> = BTreeMap::new();
    for row in read_rows(source, &HEART_RATE_DECLARATIONS)? {
        let entered_on = text_of(&row, "entered_on");
        let kind = text_of(&row, "kind");
        let source_name = text_of(&row, "source");
        let value = row
            .get("value_bpm")
            .and_then(|value| value.as_f64())
            .unwrap_or_default();
        let old = row
            .get("declaration_id")
            .and_then(|value| value.as_i64())
            .unwrap_or_default();
        let existing = find_heart_rate(&transaction, &entered_on, &kind, value, &source_name)?;
        let id = match existing {
            Some(id) => {
                update_heart_rate(&transaction, id, &row)?;
                id
            }
            None => insert_heart_rate(&transaction, &row)?,
        };
        heart_rate_ids.insert(old, id);
        report.heart_rate_declarations += 1;
        report.rows += 1;
    }
    // The rows of one declaration point at one declaration here.
    for row in read_rows(source, &HEART_RATE_DECLARATIONS)? {
        let old = row
            .get("declaration_id")
            .and_then(|value| value.as_i64())
            .unwrap_or_default();
        let id = match row.get("id").and_then(|value| value.as_i64()) {
            Some(id) => id,
            None => continue,
        };
        let declaration_id = match heart_rate_ids.get(&old) {
            Some(declaration_id) => *declaration_id,
            None => continue,
        };
        transaction
            .execute(
                "UPDATE heart_rate_declarations SET declaration_id = ?2 WHERE id = ?1",
                rusqlite::params![id, declaration_id],
            )
            .map_err(|error| StoreError::query("the heart rate declaration", error))?;
    }

    transaction
        .commit()
        .map_err(|error| StoreError::query("COMMIT", error))?;
    Ok(report)
}

/// Find the declared heart rate of this declaration, kind and value.
///
/// The natural key of a row: the day the declaration was made, the kind of
/// heart rate, the value and where it came from. The same declaration is
/// the same declaration.
fn find_heart_rate(
    connection: &Connection,
    entered_on: &str,
    kind: &str,
    value_bpm: f64,
    source: &str,
) -> Result<Option<i64>> {
    connection
        .query_row(
            "SELECT id FROM heart_rate_declarations
             WHERE entered_on = ?1
               AND kind = ?2
               AND value_bpm = ?3
               AND source = ?4
             ORDER BY id ASC LIMIT 1",
            rusqlite::params![entered_on, kind, value_bpm, source],
            |row| row.get::<_, i64>(0),
        )
        .optional()
        .map_err(|error| StoreError::query("find the heart rate declaration", error))
}

/// Insert a declared heart rate.
fn insert_heart_rate(
    transaction: &rusqlite::Transaction<'_>,
    row: &BTreeMap<String, Value>,
) -> Result<i64> {
    transaction
        .query_row(
            "INSERT INTO heart_rate_declarations (
                declaration_id, kind, value_bpm, source, measured_on, entered_on, updated_on
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             RETURNING id",
            rusqlite::params![
                row.get("declaration_id")
                    .and_then(|value| value.as_i64())
                    .unwrap_or_default(),
                text_of(row, "kind"),
                row.get("value_bpm")
                    .and_then(|value| value.as_f64())
                    .unwrap_or_default(),
                text_of(row, "source"),
                optional_text(row, "measured_on"),
                text_of(row, "entered_on"),
                text_of(row, "updated_on"),
            ],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|error| StoreError::query("insert the heart rate declaration", error))
}

/// Update a declared heart rate that is already in the destination.
///
/// The measurement day and the day the row was last changed are the two
/// that can differ: the value itself is the fact.
fn update_heart_rate(
    transaction: &rusqlite::Transaction<'_>,
    id: i64,
    row: &BTreeMap<String, Value>,
) -> Result<()> {
    transaction
        .execute(
            "UPDATE heart_rate_declarations
             SET measured_on = ?2, updated_on = ?3
             WHERE id = ?1",
            rusqlite::params![
                id,
                optional_text(row, "measured_on"),
                text_of(row, "updated_on"),
            ],
        )
        .map_err(|error| StoreError::query("the heart rate declaration", error))?;
    Ok(())
}

/// Read the rows of one table, as maps of column name to value.
/// Read the rows of one table, as maps of column name to value.
///
/// The statement is the frozen one, and the columns are the ones it asked
/// for, by name.
fn read_rows(source: &Connection, table: &FrozenTable) -> Result<Vec<BTreeMap<String, Value>>> {
    let mut statement = source
        .prepare(table.select)
        .map_err(|source| StoreError::query(table.select, source))?;
    let mut rows = statement
        .query([])
        .map_err(|source| StoreError::query(table.select, source))?;

    let mut out = Vec::new();
    while let Some(row) = rows
        .next()
        .map_err(|source| StoreError::query(table.select, source))?
    {
        let names: Vec<String> = row
            .as_ref()
            .column_names()
            .iter()
            .map(|name| (*name).to_string())
            .collect();
        let mut values = BTreeMap::new();
        for (index, column) in names.iter().enumerate() {
            let value = row
                .get::<_, Value>(index)
                .map_err(|source| StoreError::query(table.select, source))?;
            values.insert(column.clone(), value);
        }
        out.push(values);
    }
    Ok(out)
}

/// Reading a value out of a row.
///
/// `rusqlite` puts the accessors on `ValueRef` and not on `Value`, and the
/// rows are read as owned values, so the accessors are here. A value of the
/// wrong type is **absent**, not a zero: there is no sentinel in this crate.
trait ValueExt {
    /// The value as an integer.
    fn as_i64(&self) -> Option<i64>;
    /// The value as a real number.
    fn as_f64(&self) -> Option<f64>;
    /// The value as a blob.
    fn as_blob(&self) -> Option<&[u8]>;
}

impl ValueExt for Value {
    fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Integer(number) => Some(*number),
            Value::Real(number) => Some(*number as i64),
            _ => None,
        }
    }

    fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Real(number) => Some(*number),
            Value::Integer(number) => Some(*number as f64),
            _ => None,
        }
    }

    fn as_blob(&self) -> Option<&[u8]> {
        match self {
            Value::Blob(bytes) => Some(bytes),
            _ => None,
        }
    }
}

/// The value of a column, as text.
fn text_of(row: &BTreeMap<String, Value>, column: &str) -> String {
    match row.get(column) {
        Some(Value::Text(text)) => text.clone(),
        Some(Value::Integer(number)) => number.to_string(),
        Some(Value::Real(number)) => number.to_string(),
        _ => String::new(),
    }
}

/// The value of a column, as text or nothing.
fn optional_text(row: &BTreeMap<String, Value>, column: &str) -> Option<String> {
    match row.get(column) {
        Some(Value::Text(text)) => Some(text.clone()),
        _ => None,
    }
}

/// The values of several columns, in order.
fn values_of(row: &BTreeMap<String, Value>, columns: &[&str]) -> Vec<Option<f64>> {
    columns
        .iter()
        .map(|column| row.get(*column).and_then(|value| value.as_f64()))
        .collect()
}

/// Find the run with this source and external id.
fn find_activity(destination: &Connection, source: &str, external_id: &str) -> Result<Option<i64>> {
    destination
        .query_row(
            "SELECT id FROM activities WHERE source = ?1 AND external_id = ?2",
            rusqlite::params![source, external_id],
            |row| row.get::<_, i64>(0),
        )
        .optional()
        .map_err(|error| StoreError::query("find the activity", error))
}

/// Update a run that is already in the destination.
fn update_activity(
    transaction: &rusqlite::Transaction<'_>,
    id: i64,
    row: &BTreeMap<String, Value>,
) -> Result<()> {
    transaction
        .execute(
            "UPDATE activities
             SET name = ?2, sport_type = ?3, start_time = ?4, local_date = ?5,
                 distance_m = ?6, moving_time_s = ?7, elapsed_time_s = ?8,
                 elevation_gain_m = ?9, avg_hr = ?10, max_hr = ?11,
                 fit_blob = ?12, fit_sha256 = ?13, updated_at = ?14
             WHERE id = ?1",
            rusqlite::params![
                id,
                text_of(row, "name"),
                text_of(row, "sport_type"),
                text_of(row, "start_time"),
                text_of(row, "local_date"),
                row.get("distance_m").and_then(|value| value.as_f64()),
                row.get("moving_time_s").and_then(|value| value.as_f64()),
                row.get("elapsed_time_s").and_then(|value| value.as_f64()),
                row.get("elevation_gain_m").and_then(|value| value.as_f64()),
                row.get("avg_hr").and_then(|value| value.as_f64()),
                row.get("max_hr").and_then(|value| value.as_f64()),
                row.get("fit_blob").and_then(|value| value.as_blob()),
                text_of(row, "fit_sha256"),
                text_of(row, "updated_at"),
            ],
        )
        .map_err(|error| StoreError::query("update the activity", error))?;
    Ok(())
}

/// Add a run that is not in the destination yet.
fn insert_activity(
    transaction: &rusqlite::Transaction<'_>,
    row: &BTreeMap<String, Value>,
) -> Result<i64> {
    transaction
        .query_row(
            "INSERT INTO activities (
                source, external_id, name, sport_type, start_time, local_date,
                distance_m, moving_time_s, elapsed_time_s, elevation_gain_m,
                avg_hr, max_hr, fit_blob, fit_sha256, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
             RETURNING id",
            rusqlite::params![
                text_of(row, "source"),
                text_of(row, "external_id"),
                text_of(row, "name"),
                text_of(row, "sport_type"),
                text_of(row, "start_time"),
                text_of(row, "local_date"),
                row.get("distance_m").and_then(|value| value.as_f64()),
                row.get("moving_time_s").and_then(|value| value.as_f64()),
                row.get("elapsed_time_s").and_then(|value| value.as_f64()),
                row.get("elevation_gain_m").and_then(|value| value.as_f64()),
                row.get("avg_hr").and_then(|value| value.as_f64()),
                row.get("max_hr").and_then(|value| value.as_f64()),
                row.get("fit_blob").and_then(|value| value.as_blob()),
                text_of(row, "fit_sha256"),
                text_of(row, "created_at"),
                text_of(row, "updated_at"),
            ],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|error| StoreError::query("insert the activity", error))
}

/// Find the plan block with this source, name and first day.
fn find_block(
    destination: &Connection,
    source: &str,
    name: &str,
    start_date: &str,
) -> Result<Option<i64>> {
    destination
        .query_row(
            "SELECT id FROM plan_blocks
             WHERE source = ?1 AND name = ?2 AND start_date = ?3
             ORDER BY id ASC LIMIT 1",
            rusqlite::params![source, name, start_date],
            |row| row.get::<_, i64>(0),
        )
        .optional()
        .map_err(|error| StoreError::query("find the plan block", error))
}

/// Update a plan block that is already in the destination.
fn update_block(
    transaction: &rusqlite::Transaction<'_>,
    id: i64,
    row: &BTreeMap<String, Value>,
) -> Result<()> {
    transaction
        .execute(
            "UPDATE plan_blocks
             SET end_date = ?2, goal = ?3, status = ?4, notes = ?5
             WHERE id = ?1",
            rusqlite::params![
                id,
                optional_text(row, "end_date"),
                optional_text(row, "goal"),
                text_of(row, "status"),
                optional_text(row, "notes"),
            ],
        )
        .map_err(|error| StoreError::query("update the plan block", error))?;
    Ok(())
}

/// Add a plan block that is not in the destination yet.
fn insert_block(
    transaction: &rusqlite::Transaction<'_>,
    row: &BTreeMap<String, Value>,
) -> Result<i64> {
    transaction
        .query_row(
            "INSERT INTO plan_blocks (
                name, source, start_date, end_date, goal, status, notes, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             RETURNING id",
            rusqlite::params![
                text_of(row, "name"),
                text_of(row, "source"),
                text_of(row, "start_date"),
                optional_text(row, "end_date"),
                optional_text(row, "goal"),
                text_of(row, "status"),
                optional_text(row, "notes"),
                text_of(row, "created_at"),
            ],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|error| StoreError::query("insert the plan block", error))
}

/// Find the planned session of this block, date and kind.
fn find_session(
    connection: &Connection,
    block_id: i64,
    date: &str,
    session_type: &str,
) -> Result<Option<i64>> {
    connection
        .query_row(
            "SELECT id FROM plan_sessions
             WHERE block_id = ?1 AND date = ?2 AND session_type = ?3
             ORDER BY id ASC LIMIT 1",
            rusqlite::params![block_id, date, session_type],
            |row| row.get::<_, i64>(0),
        )
        .optional()
        .map_err(|error| StoreError::query("find the plan session", error))
}

/// Update a planned session that is already in the destination.
fn update_session(
    transaction: &rusqlite::Transaction<'_>,
    id: i64,
    row: &BTreeMap<String, Value>,
) -> Result<()> {
    let shape = shape_of_row(row);
    transaction
        .execute(
            "UPDATE plan_sessions
             SET title = ?2, details = ?3, target_distance_m = ?4,
                 pace_low_s_km = ?5, pace_high_s_km = ?6,
                 reps = ?7, duration_s = ?8, recovery_s = ?9,
                 anchor_m = ?10, slots = ?11, week_phase = ?12,
                 training_block = ?13
             WHERE id = ?1",
            rusqlite::params![
                id,
                optional_text(row, "title"),
                optional_text(row, "details"),
                row.get("target_distance_m")
                    .and_then(|value| value.as_f64()),
                row.get("pace_low_s_km").and_then(|value| value.as_f64()),
                row.get("pace_high_s_km").and_then(|value| value.as_f64()),
                shape.0,
                shape.1,
                shape.2,
                shape.3,
                shape.4,
                optional_text(row, "week_phase"),
                optional_text(row, "training_block"),
            ],
        )
        .map_err(|error| StoreError::query("update the plan session", error))?;
    Ok(())
}

/// Add a planned session that is not in the destination yet.
fn insert_session(
    transaction: &rusqlite::Transaction<'_>,
    block_id: i64,
    row: &BTreeMap<String, Value>,
) -> Result<i64> {
    let shape = shape_of_row(row);
    transaction
        .query_row(
            "INSERT INTO plan_sessions (
                block_id, date, session_type, title, details,
                target_distance_m, pace_low_s_km, pace_high_s_km,
                reps, duration_s, recovery_s, anchor_m, slots, week_phase,
                training_block
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
             RETURNING id",
            rusqlite::params![
                block_id,
                text_of(row, "date"),
                text_of(row, "session_type"),
                optional_text(row, "title"),
                optional_text(row, "details"),
                row.get("target_distance_m")
                    .and_then(|value| value.as_f64()),
                row.get("pace_low_s_km").and_then(|value| value.as_f64()),
                row.get("pace_high_s_km").and_then(|value| value.as_f64()),
                shape.0,
                shape.1,
                shape.2,
                shape.3,
                shape.4,
                optional_text(row, "week_phase"),
                optional_text(row, "training_block"),
            ],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|error| StoreError::query("insert the plan session", error))
}

/// The shape's columns, as they are read and written.
///
/// The repetitions, the length of one repetition, the recovery, the anchor
/// as a distance, and the slots as JSON.
type ShapeColumns = (
    Option<i64>,
    Option<i64>,
    Option<i64>,
    Option<f64>,
    Option<String>,
);

/// The shape's columns of a row.
///
/// A missing column is **absent**, never a zero: a session with no shape
/// keeps no shape.
fn shape_of_row(row: &BTreeMap<String, Value>) -> ShapeColumns {
    (
        row.get("reps").and_then(|value| value.as_i64()),
        row.get("duration_s").and_then(|value| value.as_i64()),
        row.get("recovery_s").and_then(|value| value.as_i64()),
        row.get("anchor_m").and_then(|value| value.as_f64()),
        optional_text(row, "slots"),
    )
}

/// Find the note of this kind, run, text and dates.
fn find_note(
    connection: &Connection,
    kind: &str,
    activity_id: Option<i64>,
    text: &Option<String>,
    start_date: &Option<String>,
    end_date: &Option<String>,
) -> Result<Option<i64>> {
    connection
        .query_row(
            "SELECT id FROM notes
             WHERE kind = ?1
               AND activity_id IS ?2
               AND text IS ?3
               AND start_date IS ?4
               AND end_date IS ?5
             ORDER BY id ASC LIMIT 1",
            rusqlite::params![kind, activity_id, text, start_date, end_date],
            |row| row.get::<_, i64>(0),
        )
        .optional()
        .map_err(|error| StoreError::query("find the note", error))
}

/// Find the race of this day and label.
fn find_race(connection: &Connection, race_date: &str, label: &str) -> Result<Option<i64>> {
    connection
        .query_row(
            "SELECT id FROM race_observations
             WHERE race_date = ?1 AND label = ?2
             ORDER BY id ASC LIMIT 1",
            rusqlite::params![race_date, label],
            |row| row.get::<_, i64>(0),
        )
        .optional()
        .map_err(|error| StoreError::query("find the race", error))
}

/// Update a race that is already in the destination.
///
/// The anchor is not touched: it is settled once the rows are in, and the
/// merge never moves it by itself.
fn update_race(
    transaction: &rusqlite::Transaction<'_>,
    id: i64,
    row: &BTreeMap<String, Value>,
) -> Result<()> {
    transaction
        .execute(
            "UPDATE race_observations
             SET distance_m = ?2, time_s = ?3, race_date = ?4, label = ?5, name = ?6,
                 source = ?7, entered_on = ?8, updated_on = ?9
             WHERE id = ?1",
            rusqlite::params![
                id,
                row.get("distance_m").and_then(|value| value.as_f64()),
                row.get("time_s").and_then(|value| value.as_f64()),
                text_of(row, "race_date"),
                text_of(row, "label"),
                optional_text(row, "name"),
                text_of(row, "source"),
                text_of(row, "entered_on"),
                text_of(row, "updated_on"),
            ],
        )
        .map_err(|error| StoreError::query("update the race", error))?;
    Ok(())
}

/// Add a race that is not in the destination yet.
///
/// The race arrives without the anchor: the anchor is settled once the
/// rows are in.
fn insert_race(
    transaction: &rusqlite::Transaction<'_>,
    row: &BTreeMap<String, Value>,
) -> Result<i64> {
    transaction
        .query_row(
            "INSERT INTO race_observations (
                distance_m, time_s, race_date, label, name, source,
                entered_on, updated_on, anchor
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0)
             RETURNING id",
            rusqlite::params![
                row.get("distance_m").and_then(|value| value.as_f64()),
                row.get("time_s").and_then(|value| value.as_f64()),
                text_of(row, "race_date"),
                text_of(row, "label"),
                optional_text(row, "name"),
                text_of(row, "source"),
                text_of(row, "entered_on"),
                text_of(row, "updated_on"),
            ],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|error| StoreError::query("insert the race", error))
}

/// Find the adopted plan of this programme, version and first day.
///
/// The natural key of a plan is the programme it was adopted from and the
/// day it starts: the same programme, adopted for the same dates, is one
/// plan.
fn find_adopted_plan(
    connection: &Connection,
    template_id: &str,
    template_version: &str,
    start_date: &str,
) -> Result<Option<i64>> {
    connection
        .query_row(
            "SELECT id FROM adopted_plans
             WHERE template_id = ?1 AND template_version = ?2 AND start_date = ?3
             ORDER BY id ASC LIMIT 1",
            rusqlite::params![template_id, template_version, start_date],
            |row| row.get::<_, i64>(0),
        )
        .optional()
        .map_err(|error| StoreError::query("find the adopted plan", error))
}

/// Update an adopted plan that is already in the destination.
///
/// The status is not touched: the plan in force is settled once the rows
/// are in, and the merge never moves it by itself.
fn update_adopted_plan(
    transaction: &rusqlite::Transaction<'_>,
    id: i64,
    row: &BTreeMap<String, Value>,
) -> Result<()> {
    transaction
        .execute(
            "UPDATE adopted_plans
             SET label = ?2, method = ?3, tier = ?4, goal_distance_m = ?5, goal_label = ?6,
                 race_date = ?7, end_date = ?8, adopted_on = ?9, threshold_value = ?10,
                 threshold_date = ?11, threshold_source = ?12, threshold_base = ?13,
                 rule_value = ?14, rule_date = ?15, paced = ?16, pacing_missing = ?17,
                 created_at = ?18
             WHERE id = ?1",
            rusqlite::params![
                id,
                text_of(row, "label"),
                text_of(row, "method"),
                text_of(row, "tier"),
                row.get("goal_distance_m").and_then(|value| value.as_f64()),
                text_of(row, "goal_label"),
                text_of(row, "race_date"),
                text_of(row, "end_date"),
                text_of(row, "adopted_on"),
                optional_text(row, "threshold_value"),
                optional_text(row, "threshold_date"),
                optional_text(row, "threshold_source"),
                optional_text(row, "threshold_base"),
                optional_text(row, "rule_value"),
                optional_text(row, "rule_date"),
                row.get("paced")
                    .and_then(|value| value.as_i64())
                    .unwrap_or_default(),
                optional_text(row, "pacing_missing"),
                text_of(row, "created_at"),
            ],
        )
        .map_err(|error| StoreError::query("update the adopted plan", error))?;
    Ok(())
}

/// Write an adopted plan that is not in the destination yet.
fn insert_adopted_plan(
    transaction: &rusqlite::Transaction<'_>,
    row: &BTreeMap<String, Value>,
) -> Result<i64> {
    transaction
        .query_row(
            "INSERT INTO adopted_plans (
                template_id, template_version, label, method, tier, goal_distance_m,
                goal_label, race_date, start_date, end_date, adopted_on, threshold_value,
                threshold_date, threshold_source, threshold_base, rule_value, rule_date,
                paced, pacing_missing, source, status, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15,
                ?16, ?17, ?18, ?19, ?20, ?21, ?22)
             RETURNING id",
            rusqlite::params![
                text_of(row, "template_id"),
                text_of(row, "template_version"),
                text_of(row, "label"),
                text_of(row, "method"),
                text_of(row, "tier"),
                row.get("goal_distance_m").and_then(|value| value.as_f64()),
                text_of(row, "goal_label"),
                text_of(row, "race_date"),
                text_of(row, "start_date"),
                text_of(row, "end_date"),
                text_of(row, "adopted_on"),
                optional_text(row, "threshold_value"),
                optional_text(row, "threshold_date"),
                optional_text(row, "threshold_source"),
                optional_text(row, "threshold_base"),
                optional_text(row, "rule_value"),
                optional_text(row, "rule_date"),
                row.get("paced")
                    .and_then(|value| value.as_i64())
                    .unwrap_or_default(),
                optional_text(row, "pacing_missing"),
                text_of(row, "source"),
                text_of(row, "status"),
                text_of(row, "created_at"),
            ],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|error| StoreError::query("insert the adopted plan", error))
}

/// Find the threshold choice of this day, source and values.
///
/// The values are compared with `IS`, so a choice that carries no pace
/// band is matched by a choice that carries no pace band.
fn find_threshold(
    connection: &Connection,
    entered_on: &str,
    source: &str,
    hr_bpm: Option<f64>,
    pace_low: Option<f64>,
    pace_high: Option<f64>,
) -> Result<Option<i64>> {
    connection
        .query_row(
            "SELECT id FROM threshold_observations
             WHERE entered_on = ?1
               AND source = ?2
               AND hr_bpm IS ?3
               AND pace_low_s_per_km IS ?4
               AND pace_high_s_per_km IS ?5
             ORDER BY id ASC LIMIT 1",
            rusqlite::params![entered_on, source, hr_bpm, pace_low, pace_high],
            |row| row.get::<_, i64>(0),
        )
        .optional()
        .map_err(|error| StoreError::query("find the threshold choice", error))
}

/// Update a threshold choice that is already in the destination.
///
/// The choice in force is not touched: it is settled once the rows are in,
/// and the merge never moves the athlete's choice by itself.
fn update_threshold(
    transaction: &rusqlite::Transaction<'_>,
    id: i64,
    row: &BTreeMap<String, Value>,
) -> Result<()> {
    transaction
        .execute(
            "UPDATE threshold_observations
             SET hr_bpm = ?2, pace_low_s_per_km = ?3, pace_high_s_per_km = ?4,
                 source = ?5, rule_id = ?6, base = ?7, origin_date = ?8, origin_ref = ?9,
                 label = ?10, entered_on = ?11, updated_on = ?12
             WHERE id = ?1",
            rusqlite::params![
                id,
                row.get("hr_bpm").and_then(|value| value.as_f64()),
                row.get("pace_low_s_per_km")
                    .and_then(|value| value.as_f64()),
                row.get("pace_high_s_per_km")
                    .and_then(|value| value.as_f64()),
                text_of(row, "source"),
                optional_text(row, "rule_id"),
                optional_text(row, "base"),
                optional_text(row, "origin_date"),
                optional_text(row, "origin_ref"),
                optional_text(row, "label"),
                text_of(row, "entered_on"),
                text_of(row, "updated_on"),
            ],
        )
        .map_err(|error| StoreError::query("update the threshold choice", error))?;
    Ok(())
}

/// Add a threshold choice that is not in the destination yet.
///
/// The choice arrives without the flag: the choice in force is settled
/// once the rows are in.
fn insert_threshold(
    transaction: &rusqlite::Transaction<'_>,
    row: &BTreeMap<String, Value>,
) -> Result<i64> {
    transaction
        .query_row(
            "INSERT INTO threshold_observations (
                hr_bpm, pace_low_s_per_km, pace_high_s_per_km, source, rule_id, base,
                origin_date, origin_ref, label, entered_on, updated_on, in_force
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 0)
             RETURNING id",
            rusqlite::params![
                row.get("hr_bpm").and_then(|value| value.as_f64()),
                row.get("pace_low_s_per_km")
                    .and_then(|value| value.as_f64()),
                row.get("pace_high_s_per_km")
                    .and_then(|value| value.as_f64()),
                text_of(row, "source"),
                optional_text(row, "rule_id"),
                optional_text(row, "base"),
                optional_text(row, "origin_date"),
                optional_text(row, "origin_ref"),
                optional_text(row, "label"),
                text_of(row, "entered_on"),
                text_of(row, "updated_on"),
            ],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|error| StoreError::query("insert the threshold choice", error))
}

// --------------------------------------------------------------- conversion

/// What is the file at this path?
///
/// A SQLCipher file has a random header, so the only way to tell the two
/// apart is to look for SQLite's own magic at the front of the file.
pub fn detect_format(path: &Path) -> Result<Format> {
    let mut head = [0u8; 16];
    let mut file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Format::Missing),
        Err(source) => return Err(StoreError::io(path.to_path_buf(), source)),
    };
    use std::io::Read;
    let read = file
        .read(&mut head)
        .map_err(|source| StoreError::io(path.to_path_buf(), source))?;
    if read < 16 {
        // A file that is too short to be a database: an empty file, or a
        // half-written one. It is not encrypted either, and opening it will
        // fail with a clear error.
        return Ok(Format::Plaintext);
    }
    if &head == b"SQLite format 3\0" {
        Ok(Format::Plaintext)
    } else {
        Ok(Format::Encrypted)
    }
}

/// Convert the plain database at `path` into an encrypted one, in place.
///
/// The plain file is kept as `<name>.plaintext-backup`.
///
/// The encrypted file has the **frozen** schema and the plain file's rows. A
/// plain file that is not a Stride database is refused, with a message that
/// says what it holds: its table names are checked against the frozen list,
/// its DDL is never executed, and its columns are checked against the
/// frozen ones.
///
/// The plain copy is **not** a leak: the file was plaintext before, and the
/// copy is the recovery path if the conversion is wrong. It is the user's
/// file to delete once the encrypted database opens.
pub fn convert_plaintext_to_encrypted(path: &Path, key: &DatabaseKey) -> Result<ConversionReport> {
    match detect_format(path)? {
        Format::Plaintext => {}
        Format::Encrypted => {
            return Err(StoreError::Invariant(format!(
                "the database at {} is already encrypted",
                path.display()
            )))
        }
        Format::Missing => {
            return Err(StoreError::Invariant(format!(
                "there is no database at {}",
                path.display()
            )))
        }
    }

    // Another process writing to the file right now would make the rename
    // take the file away from it: its rows would go into the old inode and
    // nowhere else. So this is refused, and said so.
    let users = users_of(path);
    if !users.is_empty() {
        return Err(StoreError::Invariant(format!(
            "the database at {} is open in another process ({users:?}): \
             stop it before the file is converted",
            path.display()
        )));
    }

    let staged = staged_path(path);
    let backup = backup_path(path);
    for stale in [
        &staged,
        &backup,
        &sidecar(&staged, "-wal"),
        &sidecar(&staged, "-shm"),
    ] {
        let _ = std::fs::remove_file(stale);
    }

    // The plain file is read inside one transaction below, which is a
    // consistent snapshot of it.
    let source = Connection::open(path).map_err(|source| StoreError::Open {
        path: path.to_path_buf(),
        source,
    })?;
    quick_check(&source, path)?;

    // The plain file is kept, because the conversion is the one operation
    // here that cannot be undone.
    take_snapshot(path, &backup)?;

    // The encrypted copy: the frozen schema, and the rows of the plain file.
    let target = Store::open_and_migrate(&staged, key)?;
    let report = target.with_connection(|destination| {
        source
            .execute_batch("BEGIN;")
            .map_err(|error| StoreError::query("BEGIN", error))?;
        let outcome = mirror(&source, destination);
        let _ = source.execute_batch("ROLLBACK;");
        outcome
    })?;

    // Fold the write-ahead log back into the file, so that the file that is
    // renamed into place is complete on its own.
    target.with_connection(|connection| {
        connection
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .map_err(|source| StoreError::query("wal_checkpoint", source))
    })?;
    drop(target);
    let _ = std::fs::remove_file(sidecar(&staged, "-wal"));
    let _ = std::fs::remove_file(sidecar(&staged, "-shm"));

    // The plain file's write-ahead log belongs to the plain file. Leaving it
    // next to an encrypted database would make SQLite try to apply it.
    let _ = std::fs::remove_file(sidecar(path, "-wal"));
    let _ = std::fs::remove_file(sidecar(path, "-shm"));

    std::fs::rename(&staged, path).map_err(|source| StoreError::io(path.to_path_buf(), source))?;

    // Read it back. The file that is now in place is opened with the same key
    // and its rows are counted; if it does not answer, the plain file goes
    // back where it was.
    if let Err(error) = verify_converted(path, key, &report) {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::copy(&backup, path);
        return Err(StoreError::Invariant(format!(
            "the converted database did not answer, and the plain file was put back: {error}"
        )));
    }

    logging::log(&format!(
        "converted {} into an encrypted database; the plain copy is at {}",
        path.display(),
        backup.display()
    ));
    Ok(report)
}

/// Copy the rows of one database into another, into the **frozen** schema.
///
/// The file being converted is not ours, so nothing in it is trusted:
///
/// * its table names are checked against the frozen list, and a table that
///   is not in the frozen schema is **refused** — not copied, not renamed;
/// * its DDL is never executed. The destination gets the frozen schema, and
///   the rows are copied with the frozen statements;
/// * its column names are checked against the frozen columns, and a table
///   that does not have them is refused;
/// * the values are always bound.
///
/// A file that is not a Stride database is therefore refused, with a
/// message that says what it holds. The old desktop copied the columns the
/// two schemas had in common and dropped the rest, which for the old
/// schema — a different shape entirely — meant an empty database and a year
/// of history lost quietly.
fn mirror(source: &Connection, destination: &Connection) -> Result<ConversionReport> {
    let mut report = ConversionReport::default();

    // The tables the file holds, by name only. The names are checked
    // against the frozen list before any of them reaches a statement.
    let held = source_table_names(source)?;
    for name in &held {
        if !FROZEN_TABLES.iter().any(|table| table.name == *name) {
            return Err(StoreError::Invariant(format!(
                "the plain database holds the table {name:?}, which is not in the frozen schema"
            )));
        }
    }

    let transaction = destination
        .unchecked_transaction()
        .map_err(|error| StoreError::query("BEGIN", error))?;

    for table in &FROZEN_TABLES {
        if !held.iter().any(|name| name == table.name) {
            report.drift.push(format!(
                "the table {} is not in the plain database",
                table.name
            ));
            continue;
        }

        // The columns have to be the frozen ones. A table with another shape
        // is refused rather than copied into the wrong columns.
        let columns = source_columns(source, table)?;
        let expected = expected_columns(&transaction, table)?;
        if columns != expected {
            report.drift.push(format!(
                "the table {} holds the columns [{}] and the frozen schema holds [{}]",
                table.name,
                columns.join(", "),
                expected.join(", ")
            ));
            return Err(StoreError::Invariant(format!(
                "the table {} does not have the columns of the frozen schema",
                table.name
            )));
        }

        let copied = copy_table(source, &transaction, table)?;
        report.rows += copied;
        report.tables.push((table.name.to_string(), copied));
    }

    report.schema_matches = report.drift.is_empty();

    transaction
        .commit()
        .map_err(|error| StoreError::query("COMMIT", error))?;
    Ok(report)
}

/// The names of the tables a database holds.
///
/// The names only: the DDL behind them is never read and never executed.
/// A name is checked against the frozen list before it goes anywhere.
fn source_table_names(source: &Connection) -> Result<Vec<String>> {
    let mut statement = source
        .prepare(
            "SELECT name FROM sqlite_master
             WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
             ORDER BY rowid",
        )
        .map_err(|source| StoreError::query("sqlite_master", source))?;
    let rows = statement
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|source| StoreError::query("sqlite_master", source))?;
    let mut names = Vec::new();
    for row in rows {
        names.push(row.map_err(|source| StoreError::query("sqlite_master", source))?);
    }
    Ok(names)
}

/// The columns a table has in a database.
///
/// The statement is the frozen one — the table's name is written out — so
/// nothing a file says reaches a statement.
fn source_columns(source: &Connection, table: &FrozenTable) -> Result<Vec<String>> {
    let mut statement = source
        .prepare(table.columns)
        .map_err(|source| StoreError::query(table.columns, source))?;
    let rows = statement
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|source| StoreError::query(table.columns, source))?;
    let mut columns = Vec::new();
    for row in rows {
        columns.push(row.map_err(|source| StoreError::query(table.columns, source))?);
    }
    Ok(columns)
}

/// The columns the frozen schema has for a table.
///
/// They are the columns the frozen statement asks for, read off the
/// statement itself — so there is one list of names, not two.
fn expected_columns(destination: &Connection, table: &FrozenTable) -> Result<Vec<String>> {
    let statement = destination
        .prepare(table.select)
        .map_err(|source| StoreError::query(table.select, source))?;
    Ok(statement
        .column_names()
        .iter()
        .map(|name| (*name).to_string())
        .collect())
}

/// Check that a database can be read.
fn quick_check(source: &Connection, path: &Path) -> Result<()> {
    let mut statement =
        source
            .prepare("PRAGMA quick_check")
            .map_err(|source| StoreError::Open {
                path: path.to_path_buf(),
                source,
            })?;
    let verdict = statement
        .query_row([], |row| row.get::<_, String>(0))
        .map_err(|source| StoreError::Open {
            path: path.to_path_buf(),
            source,
        })?;
    if verdict != "ok" {
        return Err(StoreError::Invariant(format!(
            "the database at {} is not sound: {verdict}",
            path.display()
        )));
    }
    Ok(())
}

/// Take a snapshot of a database that may be being written to.
///
/// `VACUUM INTO` is SQLite's own answer to "copy this database while
/// somebody is writing to it": it reads the database in one transaction and
/// writes a **new** file, with no write-ahead log next to it.
fn take_snapshot(source: &Path, target: &Path) -> Result<()> {
    let origin = Connection::open(source).map_err(|error| StoreError::Open {
        path: source.to_path_buf(),
        source: error,
    })?;
    let quoted = target.to_string_lossy().replace('\'', "''");
    origin
        .execute_batch(&format!("VACUUM INTO '{quoted}'"))
        .map_err(|error| StoreError::Open {
            path: target.to_path_buf(),
            source: error,
        })?;
    if !target.is_file() {
        return Err(StoreError::Invariant(format!(
            "the snapshot at {} was not written",
            target.display()
        )));
    }
    Ok(())
}

/// Open the converted database and count its rows.
///
/// The counts are the ones the copy reported, so this proves that what is
/// on the disk is what was copied. The statement is the frozen one, and the
/// rows are counted as they are read.
fn verify_converted(path: &Path, key: &DatabaseKey, report: &ConversionReport) -> Result<()> {
    let store = Store::open(path, key)?;
    let counts = store.with_connection(|connection| {
        let mut counts = Vec::new();
        for (table, rows) in &report.tables {
            let frozen = match FROZEN_TABLES.iter().find(|frozen| frozen.name == *table) {
                Some(frozen) => frozen,
                None => continue,
            };
            let mut statement = connection
                .prepare(frozen.select)
                .map_err(|source| StoreError::query(frozen.select, source))?;
            let mut read = statement
                .query([])
                .map_err(|source| StoreError::query(frozen.select, source))?;
            let mut count = 0i64;
            while read
                .next()
                .map_err(|source| StoreError::query(frozen.select, source))?
                .is_some()
            {
                count += 1;
            }
            counts.push((table.clone(), count, *rows));
        }
        Ok(counts)
    })?;
    for (table, count, expected) in counts {
        if count != expected {
            return Err(StoreError::Invariant(format!(
                "the table {table} has {count} rows and {expected} were copied"
            )));
        }
    }
    Ok(())
}

/// The path the encrypted database is written to before it is put in place.
fn staged_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".encrypted");
    path.with_file_name(name)
}

/// The path the plain database is kept at.
fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(PLAIN_BACKUP_SUFFIX);
    path.with_file_name(name)
}

/// The write-ahead log of a database.
fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}

/// Move a file, falling back to a copy when the two are on different
/// filesystems.
fn move_file(from: &Path, to: &Path) -> Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    std::fs::copy(from, to).map_err(|source| StoreError::io(to.to_path_buf(), source))?;
    let _ = std::fs::remove_file(from);
    Ok(())
}

/// The processes that have the database open.
///
/// The conversion replaces the file, so it must not do that while somebody
/// else is writing to it: the writer would carry on into the old inode and
/// its rows would go nowhere. Linux says who has a file open in `/proc`.
#[cfg(target_os = "linux")]
pub fn users_of(path: &Path) -> Vec<u32> {
    let Ok(canonical) = path.canonicalize() else {
        return Vec::new();
    };
    let mut users = Vec::new();
    let Ok(processes) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    for process in processes.flatten() {
        let name = process.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.is_empty() || !name.chars().all(|character| character.is_ascii_digit()) {
            continue;
        }
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };
        if pid == std::process::id() {
            continue;
        }
        let descriptors = process.path().join("fd");
        let Ok(descriptors) = std::fs::read_dir(descriptors) else {
            continue;
        };
        for descriptor in descriptors.flatten() {
            if let Ok(target) = std::fs::read_link(descriptor.path()) {
                if target == canonical {
                    users.push(pid);
                    break;
                }
            }
        }
    }
    users.sort_unstable();
    users
}

/// The processes that have the database open.
#[cfg(not(target_os = "linux"))]
pub fn users_of(_path: &Path) -> Vec<u32> {
    Vec::new()
}
