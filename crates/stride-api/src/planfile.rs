//! The plan files the athlete may import.
//!
//! Four formats are read: **markdown**, **CSV**, **JSON** and the **Garmin
//! workout schedule** CSV. A file that cannot be read is **refused**: the
//! import says which line it could not read, and it changes nothing.
//!
//! A plan file is **the athlete's own**: it was written down somewhere else,
//! and the reader brings it in without judging it. Every rule below says
//! what the file carried and what was done with it, and none of them adds
//! anything the file does not say.
//!
//! ## The rule about columns
//!
//! A plan file is written by another product, so its columns are named the
//! way that product names them. A column is found by its **shape** — what
//! the column is — and not by its spelling: the name is put in lower case,
//! its underscores and hyphens become spaces, and a unit in brackets is
//! taken out of the name and kept beside it. So `Distance (km)` is a
//! distance column measured in kilometres, and `Workout Type` is a kind
//! column.
//!
//! | the file carries | the column is |
//! |---|---|
//! | `Date`, `Day`, `Session Date` | the day |
//! | `Type`, `Session Type`, `Workout Type`, `Activity Type`, `Kind` | the kind |
//! | `Distance`, `Distance (km)`, `Planned Distance`, `Target Distance`, `Target`, `km`, `Miles` | the distance |
//! | `Title`, `Name`, `Session Name` | the session's own words |
//! | `Description`, `Notes`, `Details` | the session's detail |
//!
//! **A column the file does not have is still absent.** The shape matching
//! never invents one: a file with no day column is refused, and a file with
//! no distance column carries no distances.
//!
//! ## The rule about kinds
//!
//! A session's kind comes from the words the file carries: the kind column
//! when the file has one and it names a kind, and otherwise the session's
//! own words — its title and its description. The words are read by a
//! **stated rule**, and the first rule that matches decides:
//!
//! | # | the words | the session is |
//! |---|---|---|
//! | 1 | name a race ("race day", "10K race") | race |
//! | 2 | name a long run ("long run") | long |
//! | 3 | name a tempo ("tempo") | tempo |
//! | 4 | name intervals ("interval", "intervals") | interval |
//! | 5 | carry repetitions with a pace or a recovery, or name a hard effort ("subthreshold", "threshold", "VO2", "fast", "effort") | quality |
//! | 6 | name strength ("strength training", "weights") | strength |
//! | 7 | name rest ("rest") | rest |
//! | 8 | name an easy run ("easy", "very easy", "steady", "recovery run") | easy |
//!
//! **A workout the vocabulary does not know is unclassified.** It keeps the
//! athlete's own words as its title, and it is never given a kind it did
//! not have. The old implementation guessed "easy" for anything it did not
//! recognise, and a guess in a plan is a plan that says something false.
//!
//! ## The rule about distances
//!
//! A distance is a number and a unit: "10", "10 km", "10.5km", "10000 m".
//! A bare number is **kilometres**, because that is how a plan is written;
//! a number with "m" is metres. A distance that cannot be read is not a
//! distance, and the session keeps whatever else the file said about it.
//!
//! **The distance comes from the file's own column** and never from the
//! number in the prose: the prose rounds, and the rounding is three hundred
//! metres on an 8.3 km session. A cell that carries its own unit is read by
//! it; a cell with only a number is read in the column's unit, and a
//! column with no unit is read in kilometres.
//!
//! ## The rule about the long run
//!
//! A third-party plan writes its long run as an easy run, so the file's own
//! words cannot say which day it was. The **week** can: the day the week
//! runs furthest is the week's long run.
//!
//! The reader finds it among the days the file calls **easy**. A day the
//! file called a quality session or a tempo keeps what the file said — the
//! file knows more about that day than the week's distance does — and a
//! race is never a long run.
//!
//! **Fourteen kilometres** is the rig's own floor for a long run: a week
//! whose longest run reaches it has that day read as `long`. A block that
//! holds no run of fourteen kilometres is a **short block**, and every
//! week's longest run is that week's long run — a plan's long day is the
//! week's longest day, and the plan's distances are the plan's own.
//!
//! ## The rule about the shift
//!
//! A plan file carries **the dates it was written for**, and the athlete
//! imports it weeks or months later. The rig already shifts a plan so its
//! race week lands on the day the athlete races (`plan_bases`), and the
//! same rule reads here:
//!
//! * with a **declared race** — the earliest race the athlete has declared
//!   that falls on or after the day the plan is imported, and whose
//!   distance is the plan's own race, within three per cent, the rig's own
//!   rule for "that race" — the block's race falls on that day;
//! * with no such race, or with a block that holds no race of its own,
//!   the block's **first day** is the day the plan was imported.
//!
//! The block keeps its own shape either way: every day moves by the same
//! number of days, so the plan's weeks, its days of rest and its race stay
//! where the file put them. They are on the athlete's calendar now.
//!
//! ## The rule about the shape
//!
//! A session's **shape** is what the session asks for, as data: the
//! repetitions, the length of each, the recovery between them, the anchor
//! they were run at — and, for a strength session, the slots and their
//! exercise counts.
//!
//! The shape is read out of the session's own words — its title and its
//! detail — by these rules, in order:
//!
//! 1. **the repetitions**: a count, an "x" and a length — "2x10 min" is two
//!    repetitions of ten minutes, "4 x 30 sec" four of thirty seconds. The
//!    length is the number beside the "x", in the unit the file wrote:
//!    minutes, seconds, or a bare number — which is minutes, because that
//!    is how a plan is written. A length in **metres** is a distance and
//!    not a length of time: "4x400 m" is not a repetition the rig can
//!    read, and it carries no shape.
//! 2. **the recovery**: the length written beside the word "recovery" —
//!    "with 2 min easy jog recovery" is a recovery of two minutes. A
//!    session with no recovery beside it has **no recovery**: it is not a
//!    recovery of zero.
//! 3. **the anchor**: the race pace the words name — "half-marathon
//!    effort" is the half marathon's pace, and "10K effort" the 10K's. The
//!    anchor is read as a **distance** and resolved through the rig's own
//!    ladder. An anchor the rig's vocabulary does not name is **no
//!    anchor**, and the session keeps its words.
//! 4. **the slots**: a name and a count in brackets — "Main Hip Hinge (3
//!    exercises)" is a slot of three exercises. The slots are the strength
//!    block's structure, and the names are the plan's own words.
//!
//! **A shape the reader cannot read is no shape.** The session keeps its
//! own words, exactly as the file wrote them, and the rig invents nothing
//! for it.

use std::collections::BTreeMap;

use stride_core::date::Date;
use stride_core::plan::{week_start, RepShape, SessionAnchor, SessionShape, StrengthSlot};

use crate::error::{ApiError, ApiResult};

/// The formats an import reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// A plan written as markdown: a table, or a list of days.
    Markdown,
    /// A plan written as CSV, with a header row.
    Csv,
    /// A plan written as JSON: the app's own form, or a list of sessions.
    Json,
    /// The Garmin workout schedule: a CSV whose rows are workouts.
    GarminCsv,
}

impl Format {
    /// The format with this name.
    pub fn from_name(name: &str) -> Option<Format> {
        match name
            .trim()
            .to_ascii_lowercase()
            .replace(['-', ' '], "_")
            .as_str()
        {
            "markdown" | "md" => Some(Format::Markdown),
            "csv" => Some(Format::Csv),
            "json" => Some(Format::Json),
            "garmin" | "garmin_csv" | "garmin_workout_schedule" | "workout_schedule" => {
                Some(Format::GarminCsv)
            }
            _ => None,
        }
    }

    /// The format a file name names.
    pub fn from_file_name(name: &str) -> Option<Format> {
        let extension = name.rsplit_once('.').map(|(_, extension)| extension)?;
        Format::from_name(extension)
    }

    /// The format's name, as it travels.
    pub fn name(self) -> &'static str {
        match self {
            Format::Markdown => "markdown",
            Format::Csv => "csv",
            Format::Json => "json",
            Format::GarminCsv => "garmin_csv",
        }
    }
}

/// One session, as a plan file carries it.
#[derive(Clone, Debug, PartialEq)]
pub struct FileSession {
    /// The day of the session.
    pub date: Date,
    /// The kind, as the vocabulary names it.
    pub session_type: String,
    /// The session's title, in the athlete's own words.
    pub title: Option<String>,
    /// The target distance, in metres. `None` when the file carried none.
    pub target_distance_m: Option<f64>,
    /// The session's details, as the file carried them.
    pub details: Option<String>,
    /// The shape of the session: its repetitions, or its strength slots.
    ///
    /// `None` when the words carry no shape the reader can read.
    pub shape: Option<SessionShape>,
    /// The plan's own role for the week the session sits in.
    ///
    /// The plan file says which of its weeks is a recovery week, and the
    /// rig reads the plan's own word.
    pub week_phase: Option<String>,
    /// The training block the day carries: the gym work or the
    /// plyometric work, by the block's own id.
    ///
    /// The plan file's own word. The rig resolves it against the athlete's
    /// own blocks, and a block the rig does not hold is a block the rig
    /// does not invent.
    pub training: Option<String>,
}

/// A plan, as a file carries it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FilePlan {
    /// The plan's name, when the file carried one.
    pub name: Option<String>,
    /// The plan's first day, when the file carried one.
    pub start_date: Option<String>,
    /// The plan's last day, when the file carried one.
    pub end_date: Option<String>,
    /// The plan's goal, when the file carried one.
    pub goal: Option<String>,
    /// The plan's own words, when the file carried them.
    ///
    /// The plan's notes are the athlete's own words with the plan: its own
    /// rule and its own checklist live here, and the rig quotes them.
    pub notes: Option<String>,
    /// The sessions the file carried.
    pub sessions: Vec<FileSession>,
}

/// The kinds the vocabulary knows.
///
/// The list is closed. A word that is not in it names nothing, and the
/// session it is on is unclassified.
pub const KINDS: [&str; 8] = [
    "easy", "long", "rest", "tempo", "interval", "race", "strength", "quality",
];

/// The floor for a long run, in metres.
///
/// The rig's own floor: a week whose longest run does not reach it holds
/// no long run, unless the block itself is a short block.
const LONG_RUN_MIN_M: f64 = 14_000.0;

/// The names a day column may carry.
///
/// The list is in preference order: a file that names both a `Date` column
/// and a `Day` column is read by its `Date` column, and a `Day` column
/// that holds weekday names is never mistaken for the day.
const DATE_NAMES: [&str; 8] = [
    "date",
    "session date",
    "activity date",
    "workout date",
    "day",
    "planned date",
    "training date",
    "start date",
];

/// The names a kind column may carry.
const KIND_NAMES: [&str; 10] = [
    "type",
    "session type",
    "workout type",
    "activity type",
    "training type",
    "kind",
    "session",
    "workout",
    "activity",
    "workout name",
];

/// The names the Garmin schedule names its kind by.
const GARMIN_KIND_NAMES: [&str; 8] = [
    "workout name",
    "workout",
    "name",
    "session",
    "session name",
    "type",
    "workout type",
    "activity",
];

/// The names a title column may carry.
const TITLE_NAMES: [&str; 6] = [
    "title",
    "session title",
    "session name",
    "activity name",
    "workout name",
    "name",
];

/// The names a detail column may carry.
const DETAIL_NAMES: [&str; 7] = [
    "description",
    "details",
    "detail",
    "notes",
    "note",
    "comments",
    "comment",
];

/// The names a week-phase column may carry.
///
/// The plan's own role for the week a session sits in: `recover`, `taper`,
/// `race` — or whatever the plan file said. The rig reads the plan's word.
const PHASE_NAMES: [&str; 2] = ["week phase", "phase"];

/// The names a training-block column may carry.
///
/// The block the day carries: the gym work or the plyometric work, by the
/// block's own id — "legs", "upper", "plyo-a". The rig reads the plan's own
/// word, and resolves it against the athlete's own blocks.
const BLOCK_NAMES: [&str; 3] = ["block", "training block", "training"];

/// The names a distance column may carry.
///
/// The name may carry a unit beside it — "Distance (km)", "Distance mi" —
/// and a column named by its unit alone — "km", "Miles" — is a distance
/// column too.
const DISTANCE_NAMES: [&str; 10] = [
    "distance",
    "target distance",
    "planned distance",
    "run distance",
    "session distance",
    "workout distance",
    "total distance",
    "target",
    "planned",
    "goal distance",
];

/// The words that name a race.
const RACE_WORDS: [&str; 1] = ["race"];

/// The words that name a long run.
const LONG_WORDS: [&str; 1] = ["long"];

/// The words that name a tempo.
const TEMPO_WORDS: [&str; 1] = ["tempo"];

/// The words that name intervals.
const INTERVAL_WORDS: [&str; 2] = ["interval", "intervals"];

/// The words that name strength.
const STRENGTH_WORDS: [&str; 4] = ["strength", "weights", "weightlifting", "resistance"];

/// The words that name rest.
const REST_WORDS: [&str; 1] = ["rest"];

/// The words that name an easy run.
const EASY_WORDS: [&str; 5] = ["easy", "steady", "recovery", "relaxed", "conversational"];

/// The words that name a hard effort.
const HARD_WORDS: [&str; 9] = [
    "subthreshold",
    "threshold",
    "vo2",
    "vo2max",
    "anaerobic",
    "fast",
    "hard",
    "quick",
    "effort",
];

/// The words that name a pace.
const PACE_WORDS: [&str; 1] = ["pace"];

/// The words that name a recovery.
const RECOVERY_WORDS: [&str; 1] = ["recovery"];

/// The kind a text names.
///
/// The rules are read in order, and the first that matches decides. `None`
/// when the text names no kind the vocabulary knows: the session is then
/// unclassified, and it keeps the athlete's own words.
pub fn kind_of_text(text: &str) -> Option<&'static str> {
    let words = words_of(text);
    // A race is a race — unless the words name a pace, which is a session
    // run at race pace and not a race.
    if has_word(&words, &RACE_WORDS) && !has_word(&words, &PACE_WORDS) {
        return Some("race");
    }
    // A long run is a long run.
    if has_word(&words, &LONG_WORDS) {
        return Some("long");
    }
    // A tempo is a tempo.
    if has_word(&words, &TEMPO_WORDS) {
        return Some("tempo");
    }
    // Intervals are intervals.
    if has_word(&words, &INTERVAL_WORDS) {
        return Some("interval");
    }
    // A quality session: repetitions with a pace or a recovery, or a hard
    // effort named in its own words.
    if has_word(&words, &HARD_WORDS)
        || (has_word(&words, &RACE_WORDS) && has_word(&words, &PACE_WORDS))
        || (has_repetitions(text)
            && (has_word(&words, &PACE_WORDS) || has_word(&words, &RECOVERY_WORDS)))
    {
        return Some("quality");
    }
    // Strength is strength.
    if has_word(&words, &STRENGTH_WORDS) {
        return Some("strength");
    }
    // Rest is rest.
    if has_word(&words, &REST_WORDS) {
        return Some("rest");
    }
    // An easy run is an easy run.
    if has_word(&words, &EASY_WORDS) {
        return Some("easy");
    }
    None
}

/// The words of a text, in lower case, without their punctuation.
fn words_of(text: &str) -> Vec<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| word.to_ascii_lowercase())
        .collect()
}

/// Whether the words carry one of these words.
fn has_word(words: &[String], wanted: &[&str]) -> bool {
    wanted
        .iter()
        .any(|candidate| words.iter().any(|word| word == candidate))
}

/// Whether the text carries repetitions: "2x10 min", "4 x 5 min", "8×400m".
///
/// The text is scanned for a count, an "x" and a second count. The counts
/// alone are not a set of repetitions on their own — a plan writes "4
/// strides" and "2 km" as often as it writes "4x30 sec" — but a count, an
/// "x" and a second count is a set of repetitions in every plan.
fn has_repetitions(text: &str) -> bool {
    let characters: Vec<char> = text.chars().collect();
    let mut index = 0;
    while index < characters.len() {
        if !characters[index].is_ascii_digit() {
            index += 1;
            continue;
        }
        while index < characters.len() && characters[index].is_ascii_digit() {
            index += 1;
        }
        let mut after = index;
        while after < characters.len() && characters[after].is_ascii_whitespace() {
            after += 1;
        }
        let is_x = after < characters.len()
            && (characters[after] == 'x'
                || characters[after] == 'X'
                || characters[after] == '\u{00d7}');
        if !is_x {
            continue;
        }
        after += 1;
        while after < characters.len() && characters[after].is_ascii_whitespace() {
            after += 1;
        }
        let count_start = after;
        while after < characters.len() && characters[after].is_ascii_digit() {
            after += 1;
        }
        if after > count_start {
            return true;
        }
    }
    false
}

/// A column's name, put in the shape the reader matches.
///
/// The name is in lower case, its underscores and hyphens are spaces, and
/// a unit in brackets is taken out of the name and kept beside it: the
/// name `Distance (km)` is the shape `distance`, measured in kilometres.
#[derive(Clone, Debug, PartialEq)]
struct Shape {
    /// The name, in the shape the reader matches.
    name: String,
    /// The unit the name carries, when it carries one.
    unit: Option<String>,
}

/// The shape of a column's name.
fn shape_of(name: &str) -> Shape {
    let mut text = name.trim().to_ascii_lowercase();
    let mut unit = None;
    if let Some(open) = text.find('(') {
        if let Some(close) = text[open..].find(')') {
            let inner = text[open + 1..open + close].trim().to_string();
            text = format!("{}{}", &text[..open], &text[open + close + 1..]);
            if !inner.is_empty() {
                unit = Some(inner);
            }
        }
    }
    let name = text
        .replace(['_', '-'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    Shape { name, unit }
}

/// What a distance column is measured in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum DistanceUnit {
    /// Kilometres.
    Kilometres,
    /// Metres.
    Metres,
    /// Miles.
    Miles,
}

/// The unit a word names.
fn unit_of(word: &str) -> Option<DistanceUnit> {
    match word.trim().to_ascii_lowercase().as_str() {
        "km" | "k" | "kms" | "kilometre" | "kilometres" | "kilometer" | "kilometers" => {
            Some(DistanceUnit::Kilometres)
        }
        "m" | "metre" | "metres" | "meter" | "meters" => Some(DistanceUnit::Metres),
        "mi" | "mile" | "miles" => Some(DistanceUnit::Miles),
        _ => None,
    }
}

/// A distance column: where it is, and the unit it is measured in.
#[derive(Clone, Copy, Debug, PartialEq)]
struct DistanceColumn {
    /// The column's index.
    index: usize,
    /// The unit the column carries, when it carries one.
    unit: Option<DistanceUnit>,
}

/// The distance column, and the unit it is measured in.
///
/// The name is a distance name with an optional unit beside it — in
/// brackets ("Distance (km)") or in the name itself ("Distance mi") — and
/// a column named by its unit alone ("km", "Miles") is a distance column
/// too.
fn distance_column(shapes: &[Shape]) -> Option<DistanceColumn> {
    for (index, shape) in shapes.iter().enumerate() {
        let words: Vec<&str> = shape.name.split(' ').collect();
        let mut unit = shape.unit.as_deref().and_then(unit_of);
        let mut base: Vec<&str> = words.clone();
        if unit.is_none() {
            if let Some(last) = words.last() {
                if let Some(found) = unit_of(last) {
                    unit = Some(found);
                    base.pop();
                }
            }
        }
        // A column named by its unit alone: "km", "miles".
        if base.is_empty() {
            if let Some(unit) = unit {
                return Some(DistanceColumn {
                    index,
                    unit: Some(unit),
                });
            }
            continue;
        }
        let name = base.join(" ");
        if !DISTANCE_NAMES.contains(&name.as_str()) {
            continue;
        }
        return Some(DistanceColumn { index, unit });
    }
    None
}

/// Read a plan file.
///
/// The file is read whole: a file that cannot be read is refused, and the
/// refusal says where the reading stopped.
pub fn read(format: Format, content: &str) -> ApiResult<FilePlan> {
    match format {
        Format::Markdown => read_markdown(content),
        Format::Csv => read_csv(content, false),
        Format::GarminCsv => read_csv(content, true),
        Format::Json => read_json(content),
    }
}

/// Read a plan written as markdown.
///
/// Two shapes are read: a **table** — the same table a CSV holds, between
/// pipes — and a **list** of days, one per line, with the date, the kind
/// and the distance on the line.
fn read_markdown(content: &str) -> ApiResult<FilePlan> {
    let lines: Vec<&str> = content.lines().collect();
    let has_table = lines.iter().any(|line| line.trim_start().starts_with('|'));
    if has_table {
        let rows: Vec<Vec<String>> = lines
            .iter()
            .filter(|line| line.trim_start().starts_with('|'))
            .map(|line| {
                line.trim()
                    .trim_start_matches('|')
                    .trim_end_matches('|')
                    .split('|')
                    .map(|cell| cell.trim().to_string())
                    .collect()
            })
            .collect();
        return read_rows(&rows, false);
    }

    let mut sessions: Vec<FileSession> = Vec::new();
    for (number, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let is_item = trimmed.starts_with('-')
            || trimmed.starts_with('*')
            || trimmed.starts_with('#')
            || trimmed.starts_with('+');
        if !is_item {
            continue;
        }
        let text = trimmed
            .trim_start_matches(['-', '*', '#', '+', ' '])
            .trim_start_matches(|character: char| {
                character == '-'
                    || character == '*'
                    || character == '#'
                    || character == '+'
                    || character == ' '
            })
            .trim();
        if text.is_empty() {
            continue;
        }
        sessions.push(session_of_line(text, number + 1)?);
    }
    if sessions.is_empty() {
        return Err(ApiError::bad_request(
            "the markdown plan could not be read: it holds no day",
        ));
    }
    mark_long_runs(&mut sessions);
    Ok(FilePlan {
        sessions,
        ..FilePlan::default()
    })
}

/// One line of a markdown list: a date, a kind and a distance.
fn session_of_line(text: &str, line: usize) -> ApiResult<FileSession> {
    let date = date_in(text).ok_or_else(|| {
        ApiError::bad_request(format!(
            "the markdown plan could not be read: line {line} has no date"
        ))
    })?;
    let kind = kind_of_text(text);
    // The distance is looked for beside the date, not inside it: a date
    // carries numbers of its own.
    let without_date = text.replacen(&date.to_iso(), " ", 1);
    let target_distance_m = distance_in(&without_date);
    Ok(FileSession {
        date,
        session_type: kind.unwrap_or("unclassified").to_string(),
        title: if kind.is_none() {
            Some(text.to_string())
        } else {
            None
        },
        target_distance_m,
        details: None,
        shape: shape_of_session(Some(text), None),
        week_phase: None,
        // A markdown line carries no block: the reader has no column to
        // read it from.
        training: None,
    })
}

/// Read a plan written as CSV — or as the Garmin workout schedule.
///
/// The CSV has a header row, and the columns are found by their shape: the
/// day, the kind, the distance, the title and the detail. The Garmin
/// schedule is the same table with the workout's name where the kind is.
fn read_csv(content: &str, garmin: bool) -> ApiResult<FilePlan> {
    let rows: Vec<Vec<String>> = split_csv(content);
    if rows.is_empty() {
        return Err(ApiError::bad_request(
            "the plan could not be read: the file is empty",
        ));
    }
    read_rows(&rows, garmin)
}

/// Read a table of rows: the first row is the header.
fn read_rows(rows: &[Vec<String>], garmin: bool) -> ApiResult<FilePlan> {
    let header = match rows.first() {
        Some(header) => header,
        None => {
            return Err(ApiError::bad_request(
                "the plan could not be read: the file has no header",
            ))
        }
    };
    let shapes: Vec<Shape> = header.iter().map(|name| shape_of(name)).collect();
    let names: Vec<String> = shapes.iter().map(|shape| shape.name.clone()).collect();
    let date_column = column_of(&names, &DATE_NAMES);
    let distance = distance_column(&shapes);
    // The Garmin schedule names the workout where a plan names the kind.
    let kind_column = column_of(
        &names,
        if garmin {
            &GARMIN_KIND_NAMES
        } else {
            &KIND_NAMES
        },
    );
    let title_column = column_of(&names, &TITLE_NAMES);
    let detail_column = column_of(&names, &DETAIL_NAMES);
    let block_column = column_of(&names, &BLOCK_NAMES);
    let phase_column = column_of(&names, &PHASE_NAMES);

    let date_column = date_column.ok_or_else(|| {
        ApiError::bad_request("the plan could not be read: the file has no date column")
    })?;

    let mut sessions: Vec<FileSession> = Vec::new();
    for (index, row) in rows.iter().enumerate().skip(1) {
        if row.iter().all(|cell| cell.trim().is_empty()) {
            continue;
        }
        // The line under a markdown table's header is a rule, not a row.
        if row.iter().all(|cell| {
            cell.chars()
                .all(|character| character == '-' || character == ':')
        }) {
            continue;
        }
        let line = index + 1;
        let date_text = cell_of(row, date_column).ok_or_else(|| {
            ApiError::bad_request(format!(
                "the plan could not be read: line {line} has no date"
            ))
        })?;
        let date = Date::parse(date_text.trim()).ok_or_else(|| {
            ApiError::bad_request(format!(
                "the plan could not be read: line {line} has a date that could not be read"
            ))
        })?;
        // The session's own words: the kind column, the title and the
        // detail. The kind comes from the kind column when it names one,
        // and otherwise from the session's own words.
        let kind_words = kind_column
            .and_then(|column| cell_of(row, column))
            .unwrap_or_default();
        let title_words = title_column
            .and_then(|column| cell_of(row, column))
            .unwrap_or_default();
        let detail_words = detail_column
            .and_then(|column| cell_of(row, column))
            .unwrap_or_default();
        let kind = kind_of_text(&kind_words)
            .or_else(|| kind_of_text(&title_words))
            .or_else(|| kind_of_text(&detail_words));
        // The distance is the file's own column and never the number in
        // the prose: the prose rounds.
        let target_distance_m = distance
            .and_then(|column| cell_of(row, column.index))
            .and_then(|cell| distance_in_unit(&cell, distance.and_then(|c| c.unit)));
        // The title is the session's own words, in the athlete's own hand.
        let title = [kind_words, title_words, detail_words]
            .iter()
            .map(|words| words.trim())
            .find(|words| !words.is_empty())
            .map(|words| words.to_string());
        let details = detail_column
            .and_then(|column| cell_of(row, column))
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty());
        // The shape is read out of the session's own words, and it is
        // additional: the words stay exactly as the file wrote them.
        let shape = shape_of_session(title.as_deref(), details.as_deref());
        // The plan's own role for the week, when the file carried one.
        let week_phase = phase_column
            .and_then(|column| cell_of(row, column))
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty());
        // The training block the day carries, when the file carried one.
        let training = block_column
            .and_then(|column| cell_of(row, column))
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty());
        sessions.push(FileSession {
            date,
            session_type: kind.unwrap_or("unclassified").to_string(),
            title,
            target_distance_m,
            details,
            shape,
            week_phase,
            training,
        });
    }
    if sessions.is_empty() {
        return Err(ApiError::bad_request(
            "the plan could not be read: it holds no session",
        ));
    }
    mark_long_runs(&mut sessions);
    Ok(FilePlan {
        sessions,
        ..FilePlan::default()
    })
}

/// Read a plan written as JSON.
///
/// Two shapes are read: the app's own form — an object with a `sessions`
/// array — and a plain array of sessions.
fn read_json(content: &str) -> ApiResult<FilePlan> {
    let value: serde_json::Value = serde_json::from_str(content)
        .map_err(|_| ApiError::bad_request("the plan could not be read: it is not JSON"))?;
    let (object, sessions) = match &value {
        serde_json::Value::Array(items) => (None, items.clone()),
        serde_json::Value::Object(map) => {
            let items = map
                .get("sessions")
                .and_then(|value| value.as_array())
                .cloned()
                .unwrap_or_default();
            (Some(map.clone()), items)
        }
        _ => {
            return Err(ApiError::bad_request(
                "the plan could not be read: it is not a list of sessions",
            ))
        }
    };
    if sessions.is_empty() {
        return Err(ApiError::bad_request(
            "the plan could not be read: it holds no session",
        ));
    }
    let mut read: Vec<FileSession> = Vec::with_capacity(sessions.len());
    for (index, session) in sessions.iter().enumerate() {
        let line = index + 1;
        let date_text = ["date", "day", "start_date", "startDate"]
            .iter()
            .find_map(|name| session.get(*name).and_then(|value| value.as_str()))
            .ok_or_else(|| {
                ApiError::bad_request(format!(
                    "the plan could not be read: session {line} has no date"
                ))
            })?;
        let date = Date::parse(date_text.trim()).ok_or_else(|| {
            ApiError::bad_request(format!(
                "the plan could not be read: session {line} has a date that could not be read"
            ))
        })?;
        let words = [
            "session_type",
            "sessionType",
            "type",
            "kind",
            "workout",
            "name",
            "title",
        ]
        .iter()
        .find_map(|key| session.get(*key).and_then(|value| value.as_str()))
        .unwrap_or_default();
        let kind = kind_of_text(words);
        // The distance is the file's own number, in the unit the file's own
        // key names: "target_distance_m" is metres and "distance_km" is
        // kilometres.
        let target_distance_m = [
            ("target_distance_m", DistanceUnit::Metres),
            ("targetDistanceM", DistanceUnit::Metres),
            ("distance_m", DistanceUnit::Metres),
            ("distanceM", DistanceUnit::Metres),
            ("distance_km", DistanceUnit::Kilometres),
            ("distanceKm", DistanceUnit::Kilometres),
            ("distance_mi", DistanceUnit::Miles),
            ("distance", DistanceUnit::Kilometres),
            ("target", DistanceUnit::Kilometres),
        ]
        .iter()
        .find_map(|(key, unit)| session.get(*key).map(|value| (*unit, value)))
        .and_then(|(unit, value)| match value {
            serde_json::Value::Number(number) => number
                .as_f64()
                .filter(|number| number.is_finite() && *number >= 0.0)
                .map(|number| in_metres(number, unit)),
            serde_json::Value::String(text) => distance_in_unit(text, Some(unit)),
            _ => None,
        });
        let title = ["title", "name", "notes", "details"]
            .iter()
            .find_map(|key| session.get(*key).and_then(|value| value.as_str()))
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty());
        let shape = shape_of_session(title.as_deref(), None);
        // The plan's own role for the week, when the file carried one.
        let week_phase = ["week_phase", "weekPhase", "phase"]
            .iter()
            .find_map(|name| session.get(*name).and_then(|value| value.as_str()))
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty());
        // The training block the day carries, when the plan carried one.
        let training = ["training", "training_block", "trainingBlock", "block"]
            .iter()
            .find_map(|name| session.get(*name).and_then(|value| value.as_str()))
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty());
        read.push(FileSession {
            date,
            session_type: kind.unwrap_or("unclassified").to_string(),
            title,
            target_distance_m,
            details: None,
            shape,
            week_phase,
            training,
        });
    }
    mark_long_runs(&mut read);
    let name = object
        .as_ref()
        .and_then(|map| map.get("name"))
        .and_then(|value| value.as_str())
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty());
    let start_date = object
        .as_ref()
        .and_then(|map| map.get("start_date"))
        .and_then(|value| value.as_str())
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty());
    let end_date = object
        .as_ref()
        .and_then(|map| map.get("end_date"))
        .and_then(|value| value.as_str())
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty());
    let goal = object
        .as_ref()
        .and_then(|map| map.get("goal"))
        .and_then(|value| value.as_str())
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty());
    // The plan's own words: a string, or a list of lines.
    let notes = object
        .as_ref()
        .and_then(|map| map.get("notes"))
        .and_then(|value| match value {
            serde_json::Value::String(text) => Some(text.clone()),
            serde_json::Value::Array(items) => {
                let lines: Vec<String> = items
                    .iter()
                    .filter_map(|item| item.as_str())
                    .map(|text| text.trim().to_string())
                    .filter(|text| !text.is_empty())
                    .collect();
                if lines.is_empty() {
                    None
                } else {
                    Some(lines.join("\n"))
                }
            }
            _ => None,
        });
    Ok(FilePlan {
        name,
        start_date,
        end_date,
        goal,
        notes,
        sessions: read,
    })
}

/// The long run: the week's longest run.
///
/// A third-party plan writes its long run as an easy run, so the file's own
/// words cannot say which day it was — unless the file says "long" itself,
/// and then the file has said it. The **week** can: the longest of the
/// week's easy runs is the week's long run.
///
/// A day the file called something else keeps what the file said — the
/// file knows more about that day than the week's distance does — and a
/// race is never a long run.
///
/// **Fourteen kilometres** is the rig's own floor for a long run: a week
/// whose longest run reaches it has that day read as `long`. A block that
/// holds no run of fourteen kilometres is a **short block**, and every
/// week's longest run is that week's long run.
fn mark_long_runs(sessions: &mut [FileSession]) {
    // The floor applies when the block reaches it: a block that does is
    // measured by it, and a block that does not is a short block.
    let reaches_floor = sessions.iter().any(|session| {
        session
            .target_distance_m
            .map(|distance| distance >= LONG_RUN_MIN_M)
            .unwrap_or(false)
    });
    let mut weeks: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (index, session) in sessions.iter().enumerate() {
        weeks
            .entry(week_start(session.date).epoch_day())
            .or_default()
            .push(index);
    }
    for indices in weeks.values() {
        // The file said long: the file has said it.
        if indices
            .iter()
            .any(|index| sessions[*index].session_type == "long")
        {
            continue;
        }
        let mut longest: Option<(usize, f64)> = None;
        for index in indices.iter() {
            let entry = &sessions[*index];
            if entry.session_type != "easy" {
                continue;
            }
            let distance = match entry.target_distance_m {
                Some(distance) => distance,
                None => continue,
            };
            if longest.map(|(_, best)| distance > best).unwrap_or(true) {
                longest = Some((*index, distance));
            }
        }
        let (index, distance) = match longest {
            Some(longest) => longest,
            None => continue,
        };
        if reaches_floor && distance < LONG_RUN_MIN_M {
            continue;
        }
        sessions[index].session_type = "long".to_string();
    }
}

// ------------------------------------------------------ the session's shape

/// The shape of a session, as its words carry it.
///
/// The rules are the reader's own, and they are written beside it: a
/// count, an "x" and a length is the repetitions; the length beside the
/// word "recovery" is the recovery; a race pace the rig's vocabulary
/// names is the anchor; a name and a count in brackets is a strength
/// slot.
///
/// **A shape the reader cannot read is no shape.** The session keeps its
/// own words, exactly as the file wrote them.
pub fn shape_of_session(title: Option<&str>, details: Option<&str>) -> Option<SessionShape> {
    let words = join_words(title, details);
    if let Some((reps, duration_s)) = repetitions_in(&words) {
        let recovery_s = recovery_in(&words);
        let anchor = SessionAnchor::of_words(&words);
        return Some(SessionShape::Reps(RepShape {
            reps,
            duration_s,
            recovery_s,
            anchor,
        }));
    }
    // The slots are read out of one field at a time: the field that
    // carries them is the plan's own list, and the name of the first slot
    // is the plan's own name for it.
    let slots = slots_in(details.unwrap_or_default());
    let slots = if slots.is_empty() {
        slots_in(title.unwrap_or_default())
    } else {
        slots
    };
    if slots.is_empty() {
        return None;
    }
    Some(SessionShape::Strength { slots })
}

/// The session's own words: its title and its detail.
fn join_words(title: Option<&str>, details: Option<&str>) -> String {
    [title, details]
        .into_iter()
        .flatten()
        .map(|text| text.trim())
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// One number in the words, and the word written beside it.
struct Number {
    /// The number itself.
    value: f64,
    /// The byte index right after the digits.
    after: usize,
    /// The word written beside the number, when a word is.
    word: Option<String>,
}

/// The numbers in the text, with the word written beside each.
///
/// The word is the letters that follow the number: "2x10 min" gives the
/// number 2 the word "x" and the number 10 the word "min".
fn numbers_in(text: &str) -> Vec<Number> {
    let bytes = text.as_bytes();
    let mut out: Vec<Number> = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if !bytes[index].is_ascii_digit() {
            index += 1;
            continue;
        }
        let mut digits = String::new();
        while index < bytes.len() && (bytes[index].is_ascii_digit() || bytes[index] == b'.') {
            digits.push(bytes[index] as char);
            index += 1;
        }
        let value = match digits.parse::<f64>() {
            Ok(value) => value,
            Err(_) => continue,
        };
        let after = index;
        let mut scan = index;
        while scan < bytes.len() && bytes[scan].is_ascii_whitespace() {
            scan += 1;
        }
        let mut word = String::new();
        while scan < bytes.len() && bytes[scan].is_ascii_alphabetic() {
            word.push(bytes[scan] as char);
            scan += 1;
        }
        out.push(Number {
            value,
            after,
            word: if word.is_empty() {
                None
            } else {
                Some(word.to_ascii_lowercase())
            },
        });
    }
    out
}

/// Whether the number is followed by the multiplier: "2x10 min".
fn is_multiplier(text: &str, number: &Number) -> bool {
    let bytes = text.as_bytes();
    let mut index = number.after;
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    if matches!(bytes.get(index), Some(b'x') | Some(b'X')) {
        return true;
    }
    // The multiplication sign, "×" — two bytes.
    bytes.get(index) == Some(&0xC3) && bytes.get(index + 1) == Some(&0x97)
}

/// A length of time in the words, in seconds.
///
/// The unit is the word beside the number: minutes, seconds, or nothing at
/// all — and a bare number is **minutes**, because that is how a plan is
/// written. A length in metres is a distance, and it is not a length of
/// time.
fn length_in_seconds(length: &Number) -> Option<u32> {
    if !length.value.is_finite() || length.value <= 0.0 {
        return None;
    }
    let seconds = match length.word.as_deref() {
        Some("min") | Some("mins") | Some("minute") | Some("minutes") => length.value * 60.0,
        Some("sec") | Some("secs") | Some("second") | Some("seconds") | Some("s") => length.value,
        // A distance is not a length of time.
        Some(_) => return None,
        None => length.value * 60.0,
    };
    let rounded = seconds.round();
    if rounded < 1.0 || rounded > f64::from(u32::MAX) {
        return None;
    }
    Some(rounded as u32)
}

/// The repetitions in the words: a count, an "x" and a length.
///
/// "2x10 min" is two repetitions of ten minutes. The length is the number
/// beside the "x", and it is a length of **time**: a length in metres is a
/// distance, and it is not a repetition the reader can read.
fn repetitions_in(text: &str) -> Option<(u32, u32)> {
    let numbers = numbers_in(text);
    for (index, number) in numbers.iter().enumerate() {
        if !is_multiplier(text, number) {
            continue;
        }
        let length = numbers.get(index + 1)?;
        let seconds = length_in_seconds(length)?;
        let count = number.value.round();
        if count < 1.0 || count > f64::from(u32::MAX) {
            continue;
        }
        return Some((count as u32, seconds));
    }
    None
}

/// The recovery in the words: the length written beside "recovery".
///
/// "with 2 min easy jog recovery" is a recovery of two minutes. A session
/// with no length beside the word has **no recovery** — it is not a
/// recovery of zero.
fn recovery_in(text: &str) -> Option<u32> {
    let at = text.to_ascii_lowercase().find("recovery")?;
    let numbers = numbers_in(text);
    let length = numbers.iter().rev().find(|number| number.after <= at)?;
    length_in_seconds(length)
}

/// The strength slots in the words: a name and a count in brackets.
///
/// "Primer (1 exercises), Main Hip Hinge (3 exercises)" is two slots, and
/// the names are the plan's own.
fn slots_in(text: &str) -> Vec<StrengthSlot> {
    let mut slots = Vec::new();
    for piece in text.split(',') {
        if let Some(slot) = slot_of(piece) {
            slots.push(slot);
        }
    }
    slots
}

/// One slot: the name before the bracket, and the exercises inside it.
fn slot_of(piece: &str) -> Option<StrengthSlot> {
    let trimmed = piece.trim();
    let open = trimmed.rfind('(')?;
    let close = trimmed.rfind(')')?;
    if close < open {
        return None;
    }
    let inside = trimmed[open + 1..close].trim();
    let count = inside
        .strip_suffix("exercises")
        .or_else(|| inside.strip_suffix("exercise"))?
        .trim()
        .parse::<u32>()
        .ok()?;
    let name = trimmed[..open].trim().to_string();
    if name.is_empty() {
        return None;
    }
    Some(StrengthSlot {
        name,
        exercises: count,
    })
}

/// Where an imported block is anchored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// The block's race falls on this day.
    Race(Date),
    /// The block's first day is this day.
    Start(Date),
}

/// The shift a block was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shift {
    /// The days the block moved. Negative is earlier.
    pub days: i64,
    /// The day the block's race now falls on, when the block has a race.
    pub race_date: Option<Date>,
}

/// The anchor for an imported block.
///
/// A plan file carries the dates it was written for, and the athlete
/// imports it weeks or months later. The rig already shifts a plan so its
/// race week lands on the day the athlete races (`plan_bases`), and the
/// same rule reads here:
///
/// * with a **declared race** — the earliest race the athlete has declared
///   that falls on or after the day the plan is imported, and whose
///   distance is the plan's own race, within three per cent, the rig's own
///   rule for "that race" — the block's race falls on that day;
/// * with no such race, or with a block that holds no race of its own,
///   the block's **first day** is the day the plan was imported.
pub fn anchor_for(sessions: &[FileSession], races: &[(Date, f64)], today: Date) -> Anchor {
    let block_race = sessions
        .iter()
        .find(|session| session.session_type == "race")
        .and_then(|session| session.target_distance_m);
    let mut candidates: Vec<&(Date, f64)> =
        races.iter().filter(|(date, _)| *date >= today).collect();
    candidates.sort_by_key(|(date, _)| *date);
    match block_race {
        // The block has a race: the race anchor needs one.
        Some(distance) => {
            let same = candidates
                .iter()
                .find(|(_, race_distance)| (race_distance - distance).abs() <= distance * 0.03);
            match same {
                Some((date, _)) => Anchor::Race(*date),
                // A declared race of another distance is not this plan's
                // race: the block starts today.
                None => Anchor::Start(today),
            }
        }
        // The block has no race: there is no race week to land, and the
        // block starts today.
        None => Anchor::Start(today),
    }
}

/// Move a block onto its anchor.
///
/// The block keeps its own shape: every day moves by the same number of
/// days, so the plan's weeks, its days of rest and its race stay where the
/// file put them. They are on the athlete's calendar now.
pub fn shift(sessions: &mut [FileSession], anchor: Anchor) -> Option<Shift> {
    let from = match anchor {
        Anchor::Race(race) => {
            let block_race = sessions
                .iter()
                .find(|session| session.session_type == "race")?
                .date;
            if block_race == race {
                return None;
            }
            block_race
        }
        Anchor::Start(_) => sessions.iter().map(|session| session.date).min()?,
    };
    let to = match anchor {
        Anchor::Race(race) => race,
        Anchor::Start(day) => day,
    };
    let days = to.days_since(from);
    for session in sessions.iter_mut() {
        session.date = session.date.add_days(days);
    }
    let race_date = sessions
        .iter()
        .find(|session| session.session_type == "race")
        .map(|session| session.date);
    Some(Shift { days, race_date })
}

/// The index of the first column with one of these names.
///
/// The names are read in the order they are given: the first name a
/// column carries wins, so a file that names both a `Date` column and a
/// `Day` column is read by its `Date` column.
fn column_of(names: &[String], wanted: &[&str]) -> Option<usize> {
    for candidate in wanted {
        if let Some(index) = names.iter().position(|name| name == candidate) {
            return Some(index);
        }
    }
    None
}

/// One cell of a row.
fn cell_of(row: &[String], index: usize) -> Option<String> {
    row.get(index).map(|cell| cell.to_string())
}

/// The date in a text, if it holds one.
fn date_in(text: &str) -> Option<Date> {
    for word in text.split(|character: char| !(character.is_alphanumeric() || character == '-')) {
        if let Some(date) = Date::parse(word) {
            return Some(date);
        }
    }
    None
}

/// The distance in a text, in metres.
///
/// A bare number is kilometres — that is how a plan is written. A number
/// with "m" is metres, and a number with "km" is kilometres.
fn distance_in(text: &str) -> Option<f64> {
    let (value, unit) = number_with_unit(text)?;
    Some(in_metres(value, unit.unwrap_or(DistanceUnit::Kilometres)))
}

/// The distance in a cell, in metres.
///
/// A cell that carries its own unit is read by it ("10 km", "10000 m"). A
/// cell with only a number is read in the column's unit, and a column with
/// no unit is read in kilometres — that is how a plan is written.
fn distance_in_unit(text: &str, unit: Option<DistanceUnit>) -> Option<f64> {
    let (value, cell_unit) = number_with_unit(text)?;
    Some(in_metres(
        value,
        cell_unit.or(unit).unwrap_or(DistanceUnit::Kilometres),
    ))
}

/// A number, and the unit that was written beside it.
fn number_with_unit(text: &str) -> Option<(f64, Option<DistanceUnit>)> {
    let characters: Vec<char> = text.trim().chars().collect();
    let mut index = 0;
    while index < characters.len() && !characters[index].is_ascii_digit() {
        index += 1;
    }
    let mut number = String::new();
    while index < characters.len()
        && (characters[index].is_ascii_digit() || characters[index] == '.')
    {
        number.push(characters[index]);
        index += 1;
    }
    if number.is_empty() {
        return None;
    }
    let value: f64 = number.parse().ok()?;
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    let unit: String = characters[index..]
        .iter()
        .skip_while(|character| character.is_whitespace())
        .take_while(|character| character.is_ascii_alphabetic())
        .collect::<String>()
        .to_ascii_lowercase();
    let unit = match unit.as_str() {
        "" => None,
        "km" | "k" | "kms" | "kilometres" | "kilometers" | "kilometre" | "kilometer" => {
            Some(DistanceUnit::Kilometres)
        }
        "m" | "metres" | "meters" | "metre" | "meter" => Some(DistanceUnit::Metres),
        "mi" | "mile" | "miles" => Some(DistanceUnit::Miles),
        // A unit the reader does not know is no distance.
        _ => return None,
    };
    Some((value, unit))
}

/// A number in metres.
fn in_metres(value: f64, unit: DistanceUnit) -> f64 {
    match unit {
        DistanceUnit::Kilometres => value * 1000.0,
        DistanceUnit::Metres => value,
        DistanceUnit::Miles => value * 1609.344,
    }
}

/// The rows of a CSV document.
///
/// The reader is the plain one: a field may be quoted, a quoted field may
/// hold a comma, and a doubled quote inside a quoted field is one quote.
fn split_csv(content: &str) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut characters = content.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '"' if quoted => {
                if characters.peek() == Some(&'"') {
                    characters.next();
                    field.push('"');
                } else {
                    quoted = false;
                }
            }
            '"' => quoted = true,
            ',' if !quoted => {
                row.push(std::mem::take(&mut field));
            }
            '\r' => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            other => field.push(other),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    /// A run block in the shape a third-party export writes it.
    ///
    /// The header is the export's own: the week, the day, the description
    /// and the distance in kilometres. The distances are the file's own:
    /// the description rounds them.
    const RUN_BLOCK: &str = "Week,Date,Description,Distance (km)\n\
        1,2026-01-05,Rest,\n\
        1,2026-01-06,Run 5 km easy,5.2\n\
        1,2026-01-07,Run 4 km very easy,4.1\n\
        1,2026-01-08,Run 3 km very easy with 4x30 sec strides,3.2\n\
        1,2026-01-09,\"Run 8 km: 2 km warm-up, 2x10 min at subthreshold pace (half-marathon effort) with 2 min easy jog recovery, 2 km cool-down\",8.1\n\
        1,2026-01-10,Run 8 km easy,8.3\n\
        1,2026-01-11,Race Day: 10K,10.0\n";

    /// A strength block in the shape a third-party export writes it.
    const STRENGTH_BLOCK: &str = "Week,Date,Day,Workout Type,Description\n\
        1,2026-01-05,Monday,Strength Training,\"Primer (1 exercises), Main Hip Hinge (3 exercises), Upper Pull (1 exercises), Accessory (Quad) (1 exercises), Calf Isometrics (1 exercises)\"\n\
        1,2026-01-08,Thursday,Strength Training,\"Primer (1 exercises), Main Hip Hinge (3 exercises), Upper Pull (1 exercises), Accessory (Quad) (1 exercises), Calf Isometrics (1 exercises)\"\n";

    #[test]
    fn a_run_block_is_read_by_the_shape_of_its_columns() -> Result<(), Box<dyn std::error::Error>> {
        let plan = read(Format::Csv, RUN_BLOCK)?;
        assert_eq!(plan.sessions.len(), 7);
        // The description names the kind: the file has no kind column.
        assert_eq!(plan.sessions[0].session_type, "rest");
        assert_eq!(plan.sessions[1].session_type, "easy");
        assert_eq!(plan.sessions[3].session_type, "easy");
        assert_eq!(plan.sessions[4].session_type, "quality");
        // The week's longest day is the week's long run, and a race is
        // never a long run.
        assert_eq!(plan.sessions[5].session_type, "long");
        assert_eq!(plan.sessions[6].session_type, "race");
        // The distance is the file's own column, not the rounded prose.
        assert_eq!(plan.sessions[1].target_distance_m, Some(5_200.0));
        assert_eq!(plan.sessions[5].target_distance_m, Some(8_300.0));
        // The session's own words are kept.
        assert_eq!(plan.sessions[1].title.as_deref(), Some("Run 5 km easy"));
        Ok(())
    }

    #[test]
    fn a_strength_block_is_read_by_the_shape_of_its_columns(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let plan = read(Format::Csv, STRENGTH_BLOCK)?;
        assert_eq!(plan.sessions.len(), 2);
        assert_eq!(plan.sessions[0].session_type, "strength");
        assert_eq!(plan.sessions[1].session_type, "strength");
        // The slots stay words: the next slice reads them as data.
        let details = plan.sessions[0].details.as_deref().unwrap_or_default();
        assert!(
            details.contains("Main Hip Hinge"),
            "the detail was {details}"
        );
        Ok(())
    }

    #[test]
    fn the_week_longest_run_is_the_weeks_long_run() -> Result<(), Box<dyn std::error::Error>> {
        let block = "Week,Date,Description,Distance (km)\n\
            1,2026-01-05,Run 5 km easy,5.2\n\
            1,2026-01-06,Run 4 km very easy,4.1\n\
            1,2026-01-10,Run 16 km easy,16.2\n";
        let plan = read(Format::Csv, block)?;
        assert_eq!(plan.sessions[0].session_type, "easy");
        assert_eq!(plan.sessions[1].session_type, "easy");
        assert_eq!(plan.sessions[2].session_type, "long");
        Ok(())
    }

    #[test]
    fn a_short_block_s_weeks_longest_days_are_its_long_days(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let plan = read(Format::Csv, RUN_BLOCK)?;
        // The block's longest run is 8.3 km: no run of fourteen kilometres,
        // so the block is a short block and its week's longest day is its
        // long day.
        let long = plan
            .sessions
            .iter()
            .filter(|session| session.session_type == "long")
            .count();
        assert_eq!(long, 1);
        Ok(())
    }

    #[test]
    fn a_distance_column_is_read_in_the_unit_it_carries() -> Result<(), Box<dyn std::error::Error>>
    {
        let plan = read(
            Format::Csv,
            "Date,Description,Distance (m)\n2026-05-12,Run 5 km easy,5200\n",
        )?;
        assert_eq!(plan.sessions[0].target_distance_m, Some(5_200.0));
        let miles = read(
            Format::Csv,
            "Date,Description,Distance (mi)\n2026-05-12,Run 5 km easy,3.2\n",
        )?;
        let distance = miles.sessions[0].target_distance_m.unwrap_or_default();
        assert!(
            (distance - 5_149.9).abs() < 0.1,
            "the distance was {distance}"
        );
        Ok(())
    }

    #[test]
    fn a_workout_the_vocabulary_does_not_know_is_unclassified(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let plan = read(Format::Csv, "date,type\n2026-05-12,Hill repeats\n")?;
        assert_eq!(plan.sessions.len(), 1);
        assert_eq!(plan.sessions[0].session_type, "unclassified");
        assert_eq!(plan.sessions[0].title.as_deref(), Some("Hill repeats"));
        Ok(())
    }

    #[test]
    fn a_distance_is_read_in_kilometres_and_in_metres() {
        assert_eq!(distance_in("10"), Some(10_000.0));
        assert_eq!(distance_in("10 km"), Some(10_000.0));
        assert_eq!(distance_in("10.5km"), Some(10_500.0));
        assert_eq!(distance_in("10000 m"), Some(10_000.0));
        assert_eq!(distance_in("none"), None);
    }

    #[test]
    fn the_kinds_are_read_by_the_stated_rules() {
        // Every kind the rules name is a kind the vocabulary knows.
        for kind in [
            "Rest",
            "Run 5 km easy",
            "Run 4 km very easy",
            "Run 3 km very easy with 4x30 sec strides",
            "Strength Training",
            "Race Day: 10K",
            "Tempo run",
            "Intervals 8x400m",
            "Long run",
            "Run 8 km: 2 km warm-up, 4x5 min at subthreshold pace (half-marathon effort) with 90 sec easy jog recovery, 2 km cool-down",
        ] {
            let kind = kind_of_text(kind).unwrap_or_default();
            assert!(KINDS.contains(&kind), "{kind} is not in the vocabulary");
        }
        assert_eq!(kind_of_text("Rest"), Some("rest"));
        assert_eq!(kind_of_text("Run 5 km easy"), Some("easy"));
        assert_eq!(kind_of_text("Run 4 km very easy"), Some("easy"));
        assert_eq!(
            kind_of_text("Run 3 km very easy with 4x30 sec strides"),
            Some("easy")
        );
        assert_eq!(kind_of_text("Strength Training"), Some("strength"));
        assert_eq!(kind_of_text("Race Day: 10K"), Some("race"));
        assert_eq!(
            kind_of_text(
                "Run 8 km: 2 km warm-up, 4x5 min at subthreshold pace (half-marathon effort) with 90 sec easy jog recovery, 2 km cool-down"
            ),
            Some("quality")
        );
        assert_eq!(kind_of_text("Tempo run"), Some("tempo"));
        assert_eq!(kind_of_text("Intervals 8x400m"), Some("interval"));
        assert_eq!(kind_of_text("Long run"), Some("long"));
        assert_eq!(kind_of_text("Hill repeats"), None);
    }

    #[test]
    fn a_markdown_list_is_read() -> Result<(), Box<dyn std::error::Error>> {
        let plan = read(
            Format::Markdown,
            "- 2026-05-12 — easy 10 km\n- 2026-05-13: long 20 km\n",
        )?;
        assert_eq!(plan.sessions.len(), 2);
        assert_eq!(plan.sessions[0].session_type, "easy");
        assert_eq!(plan.sessions[0].target_distance_m, Some(10_000.0));
        assert_eq!(plan.sessions[1].session_type, "long");
        Ok(())
    }

    #[test]
    fn a_file_without_a_date_is_refused() {
        let answer = read(Format::Csv, "date,type\n,easy\n");
        assert!(answer.is_err());
    }

    #[test]
    fn a_block_moves_onto_its_anchor() -> Result<(), Box<dyn std::error::Error>> {
        let mut sessions = vec![FileSession {
            date: Date::parse("2026-01-05").unwrap(),
            session_type: "easy".to_string(),
            title: None,
            target_distance_m: Some(5_000.0),
            details: None,
            shape: None,
            week_phase: None,
            training: None,
        }];
        let anchor = Anchor::Start(Date::parse("2026-05-12").unwrap());
        let shift = shift(&mut sessions, anchor);
        assert_eq!(shift.map(|shift| shift.days), Some(127));
        assert_eq!(sessions[0].date, Date::parse("2026-05-12").unwrap());
        Ok(())
    }
}
