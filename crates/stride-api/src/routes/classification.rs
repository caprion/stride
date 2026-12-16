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
//!
//! ## The window's median steady pace
//!
//! The faster-run reading is read against the **window's median steady
//! pace**, and that is a **window statistic**: the measure engine's own.
//! So the caller computes it and hands it over, the way it hands over the
//! week's facts — and the classifier reads it and derives none of it.
//!
//! The window is the lab's own: the **last four weeks**. It is the same
//! window wherever the reading is read, so this route and the measure
//! route cannot disagree about it.

use serde::Serialize;
use serde_json::Value;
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

    // The reading: the run's own facts, the week it sits in, the
    // athlete's ladder, and the core's decision about all three.
    //
    // **One reading, two readers** — the plan's week asks the same
    // question of the same day, and it comes through here.
    let reading = crate::classify::classify_run(api, &summary)?;
    let decision = reading.decision;

    // The athlete's own facts, for the lines behind a click: the race the
    // training paces come from and the zone model the bands come from.
    let today = super::today(api)?;
    let facts = crate::athlete::Facts::read(api, today)?;
    let ladder = facts.ladder();

    // Where the numbers the decision was read against came from.
    let (source, sources) = super::source_lines(&facts, &ladder);

    let answer = RunClassification {
        activity_id: id,
        local_date: summary.local_date.clone(),
        role: key_of(decision.role),
        role_label: role_label(decision.role),
        sublabel: decision.sublabel.clone(),
        // The reading beside the role: a faster run is still an easy run
        // or a long run, and the reading says what it was in the window it
        // was judged in.
        reading: decision.reading.map(|reading| reading.label()),
        confidence: key_of(decision.confidence),
        rule: key_of(decision.rule),
        evidence: decision.evidence.clone(),
        checks: decision.checks.iter().map(check_row).collect(),
        week: week_row(&reading.week),
        source,
        sources,
        missing: missing_of(&ladder, facts.max_heart_rate()),
        generated_at: api.generated_at(),
    };
    ok(&answer)
}

/// The week a run sits in, as the answer carries it.
fn week_row(week: &crate::classify::Week) -> ClassificationWeek {
    let distance = crate::render::distance_of(week.distance_m);
    let longest = crate::render::distance_of(week.longest_m);
    let line = stride_core::strings::render(
        "statement.classifier.week",
        &[
            ("day", &super::day_label(week.start)),
            ("distance", &distance.text),
            ("longest", &longest.text),
        ],
    )
    .unwrap_or_default();
    ClassificationWeek {
        from: week.start.to_iso(),
        to: week.start.add_days(6).to_iso(),
        distance,
        longest,
        runs: week.runs as i64,
        line,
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
