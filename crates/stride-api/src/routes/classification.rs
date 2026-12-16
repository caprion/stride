//! What kind of run a run was.
//!
//! **The classification is computed on read, never stored.** A role is a
//! function of the run *and* the week the run sits in — the long-run rule
//! reads the week — so a stored role would be a value *as of a week*, and
//! the reader would not know which week. This route therefore reads the
//! facts, hands them to the core's classifier, and carries the decision
//! back.
//!
//! ## What it reads
//!
//! * the **run** — the row's own facts, and the file's samples and laps
//!   through the decode cache ([`series::decoded`]). The file is the
//!   source of truth, and a run with no file is still a run;
//! * the **week** — a query over the stored activities: its distance, its
//!   longest run and how many runs it holds. It is a query, never a
//!   stored fact;
//! * the **ladder** — the rig's own, built by the core from the athlete's
//!   typed race and their stored zone model. A run with no ladder is still
//!   classified: the rules that read the ladder say so, and nothing is
//!   guessed.
//!
//! ## What it says
//!
//! The five things a decision carries — the **role**, the **sublabel**, the
//! **confidence**, the **evidence** and the **checks** — and the rule that
//! decided it. **No score, no grade and no verdict**: a role says what the
//! run was, and the evidence says why.
//!
//! The role travels as the core's own name for it, so a role the
//! vocabulary grows later travels under its own name and this route never
//! has to learn about it.

use serde::Serialize;
use serde_json::Value;
use stride_core::classify::ClassifyContext;
use stride_core::date::Date;
use stride_core::training_paces::{Ladder, MissingInput};

use crate::dto::{ClassificationCheck, ClassificationWeek, RunClassification};
use crate::error::{ApiError, ApiResult};
use crate::router::Request;
use crate::state::Api;

use super::ok;

/// What kind of run a run was.
///
/// The run's own facts, the week it sits in and the athlete's ladder, and
/// the core's decision about all three.
pub fn classification(api: &Api, request: &Request) -> ApiResult<Value> {
    let id = request.param_id("id")?;
    let run = api
        .store()
        .activity(id)
        .map_err(|error| api.store_error("the run could not be read", &error))?;
    let run = match run {
        Some(run) => run,
        None => {
            return Err(ApiError::not_found(format!(
                "there is no run with the id {id}"
            )))
        }
    };
    let summary = run.summary();

    // The athlete's own facts: the race the training paces come from and
    // the zone model the heart-rate bands come from.
    let today = super::today(api)?;
    let facts = crate::athlete::Facts::read(api, today)?;
    let ladder = facts.ladder();

    // The run's own facts: the row's, and the file's. The file is decoded
    // through the cache — the one place a FIT file is decoded — and the
    // reading is the one every reader of the classifier shares.
    let run_facts = crate::classify::run_facts(api, &summary);

    // The week the run sits in: the long-run rule reads it.
    let week = week_of(api, &summary.local_date)?;

    // The athlete's **declared** race: a run is a race when it is that
    // distance on that day, so a run that only looks like one is not one.
    let declared_race = facts
        .race
        .as_ref()
        .map(|race| stride_core::classify::DeclaredRace {
            distance_m: race.distance_m,
            date: race.date,
        });
    let context = ClassifyContext {
        ladder: Some(ladder.clone()),
        max_heart_rate: facts.max_heart_rate(),
        week_distance_m: week.distance_m,
        week_longest_m: week.longest_m,
        week_runs: week.runs,
        // The week the run sits in is over when the calendar has passed
        // its Sunday.
        week_complete: week.complete,
        declared_race,
        // The window's median steady pace is the measure engine's own
        // statistic (STR-2); until it exists, a run is not read against it.
        median_steady_pace_s: None,
    };
    let decision = stride_core::classify::classify(&run_facts, &context);

    // Where the numbers the decision was read against came from.
    let (source, sources) = super::source_lines(&facts, &ladder);

    let answer = RunClassification {
        activity_id: id,
        local_date: summary.local_date.clone(),
        role: key_of(decision.role),
        role_label: role_label(decision.role),
        sublabel: decision.sublabel.clone(),
        confidence: key_of(decision.confidence),
        rule: key_of(decision.rule),
        evidence: decision.evidence.clone(),
        checks: decision.checks.iter().map(check_row).collect(),
        week: week.row(),
        source,
        sources,
        missing: missing_of(&ladder, facts.max_heart_rate()),
        generated_at: api.generated_at(),
    };
    ok(&answer)
}

/// The week a run sits in.
pub struct Week {
    /// The Monday the week starts on.
    pub start: Date,
    /// The week's distance, in metres.
    pub distance_m: f64,
    /// The distance of the week's longest run, in metres.
    pub longest_m: f64,
    /// How many runs the week holds.
    pub runs: usize,
    /// Whether the week is over: the calendar has passed its Sunday.
    pub complete: bool,
}

/// The week a run sits in: a query over the stored activities.
///
/// The week is the calendar week the run's own day falls in, and its three
/// facts are the stored runs of that week — not a fact stored beside the
/// run.
///
/// **The three facts are the core's own arithmetic**: the week the plan's
/// week reads is the same week, so the two readers cannot disagree about
/// what the week holds.
pub fn week_of(api: &Api, local_date: &str) -> ApiResult<Week> {
    let day = super::core_date(local_date)?;
    let start = super::week_start(day);
    let end = start.add_days(6);
    let runs = api
        .store()
        .activities_between(&start.to_iso(), &end.to_iso())
        .map_err(|error| api.store_error("the runs could not be read", &error))?;
    let distances = runs
        .iter()
        .map(|run| run.distance_m)
        .filter(|distance| distance.is_finite() && *distance > 0.0);
    // The week runs Monday to Sunday, so it is over once today is past
    // its Sunday. A week still running makes "the week's longest run" a
    // provisional reading, and the classifier is told so.
    let today = super::today(api)?;
    let complete = today > end;
    Ok(Week {
        start,
        distance_m: crate::render::total_of(distances.clone()),
        longest_m: distances.fold(0.0, f64::max),
        runs: runs.len(),
        complete,
    })
}

impl Week {
    /// The week, as the answer carries it.
    fn row(&self) -> ClassificationWeek {
        let distance = crate::render::distance_of(self.distance_m);
        let longest = crate::render::distance_of(self.longest_m);
        let line = stride_core::strings::render(
            "statement.classifier.week",
            &[
                ("day", &super::day_label(self.start)),
                ("distance", &distance.text),
                ("longest", &longest.text),
            ],
        )
        .unwrap_or_default();
        ClassificationWeek {
            from: self.start.to_iso(),
            to: self.start.add_days(6).to_iso(),
            distance,
            longest,
            runs: self.runs as i64,
            line,
        }
    }
}

/// One measured value, as the answer carries it.
fn check_row(check: &stride_core::classify::Check) -> ClassificationCheck {
    ClassificationCheck {
        what: check.what.clone(),
        range: check.range.clone(),
        actual: check.actual.clone(),
        position: key_of(check.position),
        note: check.note.clone(),
        cite: check.cite.clone(),
    }
}

/// What the ladder could not read, in the core's own words.
///
/// The ladder is built from the athlete's typed race and their stored zone
/// model. Where one of them is not there, the answer says so — and the run
/// is still classified.
fn missing_of(ladder: &Ladder, max_heart_rate: Option<f64>) -> Vec<String> {
    let mut missing = Vec::new();
    if ladder.race.is_none() {
        if let Some(reason) = MissingInput::NoRaceTime.reason() {
            missing.push(reason);
        }
    }
    if max_heart_rate.is_none() {
        if let Some(reason) = MissingInput::NoMaxHeartRate.reason() {
            missing.push(reason);
        }
    }
    missing
}

/// A key of the core's vocabulary, as the app reads it.
///
/// The key is the core's own name for the value — the `serde` spelling of
/// the enum — so a role the vocabulary grows later travels under its own
/// name, and this route never has to learn about it.
/// The role in the core's own words, when the vocabulary has them.
fn role_label(role: stride_core::classify::RunRole) -> Option<String> {
    let id = match role {
        stride_core::classify::RunRole::Easy => "statement.run.easy",
        stride_core::classify::RunRole::Long => "statement.run.long",
        stride_core::classify::RunRole::Quality => "statement.run.quality",
        stride_core::classify::RunRole::Race => "statement.run.race",
    };
    stride_core::strings::render(id, &[])
}

fn key_of<T: Serialize>(value: T) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(key)) => key,
        _ => String::new(),
    }
}
