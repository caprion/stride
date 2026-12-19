//! The run against the plan's own target for the day.
//!
//! **The rig owns the reading; this route owns the seam.** The facts —
//! the run, the plan's session for the day, the athlete's own race and
//! maximum heart rate, the week the run sits in — are read here and
//! handed to the core, and the core's answer comes back as it is.
//!
//! ## What it reads
//!
//! * the **run** — the row's own facts and the file's samples and laps
//!   through the decode cache, the same reading the classification route
//!   reads;
//! * the **plan** — the plan in force and its session for the run's day,
//!   with the shape the plan gave that session;
//! * the **athlete's own facts** — the race the guide's bands resolve
//!   from, and the maximum heart rate the easy-day cap is a share of;
//! * the **week** — a query over the stored activities, never a stored
//!   fact.
//!
//! ## What it says
//!
//! The **marker** — the one check the answer leads with — the **checks**
//! every lens produced, the **commentary** (one line per lens, each
//! naming where that lens is printed) and the **missing** values, each
//! with its reason.
//!
//! **No verdict and no advice.** The answer says where a number sits
//! against a band, and it stops there.

use serde_json::Value;
use stride_core::date::Date;
use stride_core::judgement::{self, Input};
use stride_core::plan::SessionShape;
use stride_core::training_paces::{PaceBand, PaceValue};

use crate::dto::{ClassificationCheck, JudgementLine, JudgementSession, RunJudgement};
use crate::error::{ApiError, ApiResult};
use crate::router::Request;
use crate::state::Api;

use super::ok;

/// The run against the plan's own target for the day.
pub fn judgement(api: &Api, request: &Request) -> ApiResult<Value> {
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

    // The plan in force, and the session it holds for the run's day.
    //
    // **The plan of record is the athlete's own**: the plan that was
    // written down, imported or typed, and the baseline only when there
    // is nothing else.
    let active = crate::plan::active_or_empty(api)?;
    let day = Date::parse(&summary.local_date);
    let planned = day.and_then(|day| {
        active
            .block
            .sessions
            .iter()
            .find(|session| session.date == day)
    });

    // The athlete's own facts: the race the guide's bands resolve from,
    // and the maximum heart rate the easy-day cap is a share of.
    let today = super::today(api)?;
    let facts = crate::athlete::Facts::read(api, today)?;
    let race = facts.race.clone();
    let max_heart_rate = facts.max_heart_rate();

    // The run's own facts, and the repetitions the watch recorded.
    let run_facts = crate::classify::run_facts(api, &summary);
    let repetitions = judgement::repetitions_of(&run_facts.laps);

    // The kind the run was, against the kind the plan prescribed.
    //
    // **The core's reading, from the same file and the same week** the
    // run's own page reads: two readers, one answer.
    let kind_comparison = match planned {
        Some(session) => {
            let reading = crate::classify::classify_run(api, &summary)?;
            stride_core::plan_week::kind_reading(
                &session.kind,
                reading.decision.role,
                active.source,
            )
            .and_then(|reading| reading.comparison)
        }
        None => None,
    };

    // The week the run sits in: the plan's distance and the distance that
    // was run, over the days that have gone — and the week's own running
    // time in the athlete's own bands.
    let (planned_m, actual_m, week_bands) = match day {
        Some(day) => {
            let start = super::week_start(day);
            let runs = runs_of_week(api, start, day)?;
            let sessions = active.block.sessions.clone();
            let totals = judgement::week_totals(&sessions, &runs, start, day)
                .map(|(planned, actual)| (Some(planned), Some(actual)))
                .unwrap_or((None, None));
            let bands = bands_of_week(api, start, day)?;
            (totals.0, totals.1, bands)
        }
        None => (None, None, None),
    };

    // Where the plan's own numbers are printed.
    let cite = day.map(|day| format!("{} · {}", active.name, super::day_label(day)));

    // The session's own pace, when the plan gave the session one, and the
    // shape it gave the session — the shape is what the guide's own row
    // is read by.
    //
    // **A session's own pace, and never a repetition's.** The band of a
    // session with repetitions is the band of the repetitions, and it is
    // read against the repetitions.
    let (shape, session_pace) = match planned {
        Some(session) => {
            let shape = match session.shape.as_ref() {
                Some(SessionShape::Reps(reps)) => Some(reps),
                _ => None,
            };
            let pace = match shape {
                None => active.row_of(session).and_then(|row| {
                    match (row.pace_low_s_km, row.pace_high_s_km) {
                        (Some(low), Some(high)) => Some(PaceValue::Known(PaceBand::between(
                            low.min(high),
                            low.max(high),
                        ))),
                        _ => None,
                    }
                }),
                Some(_) => None,
            };
            (shape, pace)
        }
        None => (None, None),
    };

    let input = Input {
        session: planned,
        session_pace: session_pace.as_ref(),
        shape,
        distance_m: Some(summary.distance_m),
        pace_s_per_km: crate::routes::pace_of(summary.distance_m, summary.moving_time_s),
        avg_heart_rate_bpm: summary.avg_hr,
        repetitions: &repetitions,
        race: race.as_ref(),
        max_heart_rate,
        week_planned_m: planned_m,
        week_actual_m: actual_m,
        week_bands,
        plan_cite: cite.clone(),
        kind_comparison,
    };
    // A plan in force with no session for the run's day is a day the plan
    // says nothing about; a plan with no sessions at all is no plan.
    let answer = if active.block.sessions.is_empty() {
        judgement::without_a_plan()
    } else {
        judgement::judge(&input)
    };

    let response = RunJudgement {
        activity_id: id,
        local_date: summary.local_date.clone(),
        state: answer.state.as_str().to_string(),
        session: planned.map(|session| JudgementSession {
            date: session.date.to_iso(),
            kind: session.kind.word().to_string(),
            target: crate::render::distance(session.target_distance_m),
            shape: session
                .shape
                .as_ref()
                .map(|shape| stride_core::plan::shape_reading(shape, race.as_ref())),
        }),
        marker: answer.marker.as_ref().map(check_row),
        checks: answer.checks.iter().map(check_row).collect(),
        commentary: answer
            .commentary
            .iter()
            .map(|line| JudgementLine {
                lens: line.lens.clone(),
                sentence: line.sentence.clone(),
                cite: line.cite.clone(),
            })
            .collect(),
        missing: answer.missing,
        generated_at: api.generated_at(),
    };
    ok(&response)
}

/// The runs of the week, as the day's totals read them.
///
/// **One fact per day that held a run**: the distance of that day's
/// running. A day with no run is not in the list — absence is not a
/// zero.
fn runs_of_week(api: &Api, start: Date, day: Date) -> ApiResult<Vec<(Date, f64)>> {
    let runs = api
        .store()
        .activities_between(&start.to_iso(), &day.to_iso())
        .map_err(|error| api.store_error("the runs could not be read", &error))?;
    let mut days: Vec<(Date, f64)> = Vec::new();
    for run in runs.iter() {
        let date = match Date::parse(&run.local_date) {
            Some(date) => date,
            None => continue,
        };
        match days.iter_mut().find(|(held, _)| *held == date) {
            Some((_, distance)) => *distance += run.distance_m,
            None => days.push((date, run.distance_m)),
        }
    }
    days.sort_by_key(|(date, _)| *date);
    Ok(days)
}

/// The week's running time in the athlete's own bands.
///
/// The **polarised** bands — the low band (Z1–Z2), the moderate band (Z3)
/// and the high band (Z4–Z5) — measured against the zone model in force on
/// each run's own day, which is the rig's own model and not the Norwegian
/// model's lactate zones.
///
/// No value when the week holds no measurable time: no model, no heart-rate
/// samples, or no run.
fn bands_of_week(api: &Api, start: Date, day: Date) -> ApiResult<Option<[f64; 3]>> {
    let runs = api
        .store()
        .activities_between(&start.to_iso(), &day.to_iso())
        .map_err(|error| api.store_error("the runs could not be read", &error))?;
    if runs.is_empty() {
        return Ok(None);
    }
    let held: Vec<&stride_store::ActivitySummary> = runs.iter().collect();
    let window = stride_core::rolling::Window::span(start, day);
    let split = crate::rolling::zone_split(api, &held, window)?;
    Ok(split
        .weeks
        .iter()
        .find(|week| week.week_start == start)
        .map(|week| week.bands))
}

/// One measured value, as the answer carries it.
///
/// The check's own shape, the same one the classification carries: what
/// was measured, the band it was read against, the measurement, where it
/// sits and where the band is printed.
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

/// A key of the core's vocabulary, as the app reads it.
fn key_of<T: serde::Serialize>(value: T) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(key)) => key,
        _ => String::new(),
    }
}
