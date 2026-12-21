//! The plan routes: the plan the athlete has, and what it says.
//!
//! The plan is **plain fact**: a session is *done*, *not done* or
//! *planned*. Nothing here grades the athlete, and nothing here says that
//! a session should have happened — the word "missed" does not exist in
//! this crate.
//!
//! ## The engine is the core's
//!
//! Every answer here is the core's: the baseline, the session of the day,
//! the sessions of the week, the count, the status of a session and the
//! results. This crate reads the store, hands the core the domain types it
//! works on, and carries the core's answers back. The status of a session
//! is **computed on read** and never stored — a stored verdict would be a
//! judgement the plan forbids, and a baseline never yields "not done": an
//! inferred baseline is not a prescription.
//!
//! ## The sources
//!
//! Three: a plan the athlete **imported** (`prescribed`), a plan the
//! athlete **typed** in (`typed`), and the **baseline** the app inferred
//! from the athlete's own history (`baseline`). The source is always named
//! in every answer, so the app never shows a plan without saying where it
//! came from.

use std::collections::BTreeMap;

use serde_json::Value;
use stride_core::date::Date;
use stride_core::plan::PlanBlock as CoreBlock;
use stride_core::plan_week;
use stride_store::model::{plan_source, plan_status};
use stride_store::{NewPlanBlock, NewPlanSession};

use crate::dto::{
    AdherenceWeek, AdoptionInsight, AdoptionWritten, Counts, CurrentPlan, PlanAdherence, PlanBlock,
    PlanBlockFacts, PlanBlockRace, PlanBlockRow, PlanBlockWeek, PlanBlocks, PlanImport, PlanResult,
    PlanResults, PlanSession, PlanSource, PlanSources, PlanToday, PlanWeek,
};
use crate::error::{ApiError, ApiResult};
use crate::plan;
use crate::planfile::{self, FileSession};
use crate::render;
use crate::router::Request;
use crate::state::Api;

use super::{core_date, ok, week_start};

/// The block in force.
///
/// Its source, its name, its date range, and **whether it is a baseline** —
/// which changes what the app may say about it: a baseline is a source,
/// not a prescription.
pub fn current(api: &Api, request: &Request) -> ApiResult<Value> {
    let _ = request;
    let active = plan::active(api)?;
    let response = CurrentPlan {
        block: active.as_ref().map(block_of),
        source: active
            .as_ref()
            .map(|active| active.source_name())
            .unwrap_or_else(|| plan_source::BASELINE)
            .to_string(),
        is_baseline: active
            .as_ref()
            .map(|active| active.is_baseline())
            .unwrap_or(false),
        baseline_weeks: active.as_ref().and_then(|active| active.baseline_weeks),
        generated_at: api.generated_at(),
    };
    ok(&response)
}

/// The plan's day.
///
/// Today's session, with the core's label ("10 km · easy") and the core's
/// wording ("Today — 10 km · easy").
pub fn today(api: &Api, _request: &Request) -> ApiResult<Value> {
    let current = super::today(api)?;
    let active = plan::active_or_empty(api)?;
    let facts = plan::run_facts(api, "0000-01-01", &current.to_iso())?;
    // The athlete's own race: what resolves the paces of a session's
    // shape for this athlete.
    let race = race_of(api)?;
    let results = stride_core::plan::results_of_at(&active.block, &facts, current);
    let planned = results
        .iter()
        .find(|result| result.session.date == current)
        .map(|result| plan::session_of(&active, result, current, race.as_ref()));
    let response = PlanToday {
        date: current.to_iso(),
        session: planned,
        generated_at: api.generated_at(),
    };
    ok(&response)
}

/// The plan's week.
///
/// The seven days: each with its date, its kind, its target — the core's
/// rendered text, not a number the app has to format — and the plain
/// status of the session. The week's counts are the api's count of the
/// core's statuses.
///
/// The week also carries the **adopted** plan's own week, when a plan is
/// in force: the sessions it holds, their kinds, their distances, their
/// paces where they have one, and the plan's own source.
pub fn week(api: &Api, request: &Request) -> ApiResult<Value> {
    let day = match request.query.get("date") {
        Some(text) if !text.trim().is_empty() => core_date(text.trim())?,
        _ => super::today(api)?,
    };
    let start = week_start(day);
    let end = start.add_days(6);
    let active = plan::active_or_empty(api)?;
    let facts = plan::run_facts(api, "0000-01-01", &end.to_iso())?;

    let results = stride_core::plan::results_of_at(&active.block, &facts, day);
    // The athlete's own race: what resolves the paces of a session's
    // shape for this athlete.
    let race = race_of(api)?;
    let rendered: Vec<PlanSession> = results
        .iter()
        .filter(|result| result.session.date >= start && result.session.date <= end)
        .map(|result| {
            let mut row = plan::session_of(&active, result, day, race.as_ref());
            // What kind of run the day actually held, and how that stands
            // against the kind the plan prescribed.
            //
            // **The core's reading**, from the same file and the same
            // week the run's own page reads: two readers, one answer.
            row.run_kind = None;
            row.kind_comparison = None;
            if let Some(reading) = kind_of_day(api, &row.date, &result.session.kind, &active) {
                row.run_kind = reading.kind.clone();
                row.kind_comparison = reading.comparison.clone();
            }
            row
        })
        .collect();

    // The week's counts: the api counts the core's statuses, so the app
    // never counts the plan's sessions itself.
    let counts = Counts {
        done: rendered
            .iter()
            .filter(|session| session.status == "done")
            .count(),
        planned: rendered
            .iter()
            .filter(|session| session.status == "planned")
            .count(),
        not_done: rendered
            .iter()
            .filter(|session| session.status == "not_done")
            .count(),
    };

    // The week's target: the sum of the sessions' targets, as the core
    // renders it.
    let metres: f64 = render::total_of(
        rendered
            .iter()
            .filter_map(|session| session.target.as_ref().and_then(|value| value.raw)),
    );
    let target = render::distance(if metres > 0.0 { Some(metres) } else { None });

    // The adopted plan's own week, when a plan is in force and the week
    // asked for is in it — **and the week against what happened**. The
    // comparison is the core's: every session says whether it was done,
    // and the totals say how the week stands against the plan's.
    let comparison = crate::adoption::comparison(api, day)?;
    let adopted = crate::adoption::week_at(api, day)?
        .map(|week| crate::adoption::week_row(&week, &comparison, day));

    let response = PlanWeek {
        block_name: active.name.clone(),
        source: active.source_name().to_string(),
        week_start: start.to_iso(),
        week_end: end.to_iso(),
        today: super::today(api)?.to_iso(),
        target,
        adherence: Some(crate::dto::Adherence {
            done: counts.done,
            planned: counts.done + counts.planned + counts.not_done,
        }),
        counts,
        sessions: rendered,
        adopted,
        against: crate::adoption::against_row(&comparison),
    };
    ok(&response)
}

/// The whole block in force.
///
/// **One answer for the whole plan.** The block's own span, the race it
/// ends on, and every week of the block in the block's own order — each
/// week with its dates, its target, its counts and its days.
///
/// The weeks are the **core's**: the calendar weeks of the plan's own
/// days, the counts the engine made, and the state each week stands in
/// against the athlete's day. The app draws them and never counts them.
///
/// A week that has gone carries what happened — the actual against the
/// target, the status and the kind comparison — and a week that is to
/// come carries the plan's intent. The two are the same shape, and the
/// shape says which is which.
pub fn block(api: &Api, _request: &Request) -> ApiResult<Value> {
    let today = super::today(api)?;
    let active = plan::active_or_empty(api)?;
    let facts = plan::run_facts(api, "0000-01-01", &today.to_iso())?;

    // The engine's own results for every day of the block: the intent,
    // the status and the distance that was run.
    let results = stride_core::plan::results_of_at(&active.block, &facts, today);
    let read = stride_core::plan_block::block_of(&results, today);

    // The athlete's own race — the one the paces of a session's shape are
    // resolved against.
    let anchor = race_of(api)?;
    // The races the athlete declared: the block's race is the last of them
    // that falls inside the block.
    let races = athlete_races(api)?;
    let race = stride_core::plan_block::race_of(&races, &read).cloned();

    let weeks: Vec<PlanBlockWeek> = read
        .weeks
        .iter()
        .map(|week| {
            // The days the plan named, each with what happened on it.
            //
            // **One reading, two readers**: the kind of run a day held is
            // read through the same seam the plan's week reads it through,
            // so the block and the week cannot disagree about a day.
            let sessions: Vec<PlanSession> = week
                .results
                .iter()
                .map(|result| {
                    let mut row = plan::session_of(&active, result, today, anchor.as_ref());
                    row.run_kind = None;
                    row.kind_comparison = None;
                    if let Some(reading) =
                        kind_of_day(api, &row.date, &result.session.kind, &active)
                    {
                        row.run_kind = reading.kind.clone();
                        row.kind_comparison = reading.comparison.clone();
                    }
                    row
                })
                .collect();
            PlanBlockWeek {
                week: week.number,
                week_start: week.start.to_iso(),
                week_end: week.end.to_iso(),
                state: week.state.as_str().to_string(),
                // The phase the plan names for the week. **The rig names
                // none itself**: a phase is the plan's own word, and a
                // plan that names none carries none.
                phase: None,
                target: render::distance(if week.target_m > 0.0 {
                    Some(week.target_m)
                } else {
                    None
                }),
                counts: Counts {
                    done: week.done,
                    planned: week.planned,
                    not_done: week.not_done,
                },
                race: race
                    .as_ref()
                    .map(|race| stride_core::plan_block::week_holds_race(week, race))
                    .unwrap_or(false),
                sessions,
            }
        })
        .collect();

    let response = PlanBlock {
        block: PlanBlockFacts {
            name: active.name.clone(),
            source: active.source_name().to_string(),
            start_date: read.start.map(|date| date.to_iso()),
            end_date: read.end.map(|date| date.to_iso()),
            goal: active.goal.clone(),
            session_count: active.block.sessions.len(),
            is_baseline: active.is_baseline(),
        },
        today: today.to_iso(),
        race: race.as_ref().map(|race| PlanBlockRace {
            date: race.date.to_iso(),
            label: race.label.clone(),
            distance: render::distance(Some(race.distance_m)),
        }),
        race_unavailable: match race.as_ref() {
            Some(_) => None,
            None => crate::routes::core_line("statement.plan.block.no_race"),
        },
        weeks,
        generated_at: api.generated_at(),
    };
    ok(&response)
}

/// The athlete's own races, as the core's block reads them.
///
/// The rows the athlete typed: the day, the distance and their own label
/// for the race. A row whose day cannot be read is not a race.
fn athlete_races(api: &Api) -> ApiResult<Vec<stride_core::plan_block::BlockRace>> {
    let stored = api
        .store()
        .races()
        .map_err(|error| api.store_error("the races could not be read", &error))?;
    let mut read: Vec<stride_core::plan_block::BlockRace> = Vec::with_capacity(stored.len());
    for race in stored.iter() {
        let date = match Date::parse(&race.race_date) {
            Some(date) => date,
            None => continue,
        };
        read.push(stride_core::plan_block::BlockRace {
            date,
            distance_m: race.distance_m,
            label: race.label.clone(),
        });
    }
    Ok(read)
}

/// The plan's blocks.
///
/// The blocks that were written down. The baseline is not one of them: it
/// is inferred, and it is never stored.
pub fn blocks(api: &Api, request: &Request) -> ApiResult<Value> {
    let _ = request;
    let blocks = api
        .store()
        .plan_blocks()
        .map_err(|error| api.store_error("the plan could not be read", &error))?;
    let mut rendered: Vec<PlanBlockRow> = Vec::with_capacity(blocks.len());
    for block in blocks.iter() {
        let sessions = api
            .store()
            .plan_sessions_for_block(block.id)
            .map_err(|error| api.store_error("the plan could not be read", &error))?;
        rendered.push(PlanBlockRow {
            id: Some(block.id),
            name: block.name.clone(),
            source: block.source.clone(),
            start_date: block.start_date.clone(),
            end_date: block.end_date.clone(),
            goal: block.goal.clone(),
            status: block.status.clone(),
            session_count: sessions.len(),
            is_baseline: block.source == plan_source::BASELINE,
        });
    }
    let response = PlanBlocks {
        blocks: rendered,
        generated_at: api.generated_at(),
    };
    ok(&response)
}

/// The plan's sources.
///
/// The three sources and which one is in force. **The source is always
/// named** — there is no answer that leaves the app without saying where
/// the plan came from.
pub fn sources(api: &Api, request: &Request) -> ApiResult<Value> {
    let _ = request;
    let blocks = api
        .store()
        .plan_blocks()
        .map_err(|error| api.store_error("the plan could not be read", &error))?;
    let active = plan::active(api)?;
    let mut rendered: Vec<PlanSource> = Vec::with_capacity(plan::SOURCES.len());
    for source in plan::SOURCES.iter() {
        let name = source.as_str();
        let of_source: Vec<&stride_store::PlanBlock> =
            blocks.iter().filter(|block| block.source == name).collect();
        let stored_active = of_source
            .iter()
            .any(|block| block.status == plan_status::ACTIVE);
        // The baseline is in force when the app inferred it — there is no
        // block of it in the store, and it is in force all the same.
        let inferred = active
            .as_ref()
            .map(|active| active.is_baseline())
            .unwrap_or(false);
        rendered.push(PlanSource {
            name: name.to_string(),
            blocks: of_source.len(),
            active: stored_active || (inferred && name == plan_source::BASELINE),
        });
    }
    let response = PlanSources {
        sources: rendered,
        active_source: active
            .as_ref()
            .map(|active| active.source_name())
            .unwrap_or_else(|| plan_source::BASELINE)
            .to_string(),
        generated_at: api.generated_at(),
    };
    ok(&response)
}

/// The adherence: how many of the planned sessions were run.
///
/// A **count**, never a percentage: the contract drops the old adherence
/// percentage, and "7 of 8 sessions run" is a fact. While the plan is
/// paused the count is suspended, and the answer says so.
pub fn adherence(api: &Api, request: &Request) -> ApiResult<Value> {
    let _ = request;
    let current = super::today(api)?;
    let active = plan::active_or_empty(api)?;
    let facts = plan::run_facts(api, "0000-01-01", &current.to_iso())?;
    let count = stride_core::plan::adherence_of_at(&active.block, &facts, current);

    // The weeks of the block, each counted by the engine.
    let mut by_week: BTreeMap<String, Vec<stride_core::plan::PlanSession>> = BTreeMap::new();
    for session in active.block.sessions.iter() {
        by_week
            .entry(week_start(session.date).to_iso())
            .or_default()
            .push(session.clone());
    }
    let mut weeks: Vec<AdherenceWeek> = Vec::with_capacity(by_week.len());
    for (week, sessions) in by_week.iter() {
        let week_block = CoreBlock::new(active.source, active.name.clone(), sessions.clone());
        let week_count = stride_core::plan::adherence_of_at(&week_block, &facts, current);
        let counts = plan::counts_of(week_count);
        weeks.push(AdherenceWeek {
            week_start: week.clone(),
            done: counts.done,
            planned: counts.done + counts.planned + counts.not_done,
            not_done: counts.not_done,
        });
    }

    let reason = crate::routes::settings::suspension_reason(api, current)?;
    let response = PlanAdherence {
        adherence: plan::adherence_of(count),
        counts: plan::counts_of(count),
        weeks,
        suspended: reason.is_some(),
        suspension_reason: reason,
        generated_at: api.generated_at(),
    };
    ok(&response)
}

/// The plan's results: every session, and what happened.
///
/// The intent, the actual, and the difference between the two — stated
/// neutrally, and only when there is a difference to state.
pub fn results(api: &Api, request: &Request) -> ApiResult<Value> {
    let _ = request;
    let current = super::today(api)?;
    let active = plan::active_or_empty(api)?;
    let facts = plan::run_facts(api, "0000-01-01", &current.to_iso())?;
    let rendered: Vec<PlanResult> = plan::results_of(&active, &facts, current);
    let response = PlanResults {
        results: rendered,
        generated_at: api.generated_at(),
    };
    ok(&response)
}

/// Import a plan.
///
/// Two ways in:
///
/// * **a file** — markdown, CSV, JSON, or the Garmin workout schedule. The
///   plan is recorded as **prescribed**: it was written down somewhere
///   else.
/// * **a plan the athlete typed in** — the app's own form. It is recorded
///   as **typed**.
///
/// A file that cannot be read is **refused**: the import says which line it
/// could not read, and **nothing is written**. A session whose workout the
/// vocabulary does not know is **unclassified** — it is never given a kind
/// it did not have.
pub fn import(api: &Api, request: &Request) -> ApiResult<Value> {
    let body = match &request.body {
        Some(body) => body.clone(),
        None => return Err(ApiError::bad_request("the import has no plan in it")),
    };

    let (sessions, source, name, start_date, end_date, goal, notes) = read_plan(api, &body)?;

    let block = NewPlanBlock {
        name: name.clone(),
        source: source.to_string(),
        start_date: start_date.clone(),
        end_date: end_date.clone(),
        goal: goal.clone(),
        status: plan_status::ACTIVE.to_string(),
        // The plan's own words: the rule and the checklist the athlete
        // wrote with the plan. The checkpoint quotes them as they stand.
        notes,
        created_at: api.now(),
    };
    let block_id = api
        .store()
        .upsert_plan_block(&block)
        .map_err(|error| api.store_error("the plan could not be written", &error))?;

    let mut written = 0usize;
    for session in sessions.iter() {
        let planned = NewPlanSession {
            block_id,
            date: session.date.to_iso(),
            session_type: session.session_type.clone(),
            title: session.title.clone(),
            details: session.details.clone(),
            target_distance_m: session.target_distance_m,
            pace_low_s_km: None,
            pace_high_s_km: None,
            // The shape the reader took from the session's own words: it
            // is stored beside them, never in place of them.
            shape: session.shape.clone(),
            // The plan's own role for the week the session sits in.
            week_phase: session.week_phase.clone(),
            // The training block the day carries, by the plan's own word.
            training: session.training.clone(),
        };
        api.store()
            .upsert_plan_session(&planned)
            .map_err(|error| api.store_error("the plan could not be written", &error))?;
        written += 1;
    }

    let response = PlanImport {
        imported: true,
        block_id: Some(block_id),
        sessions: written,
        generated_at: api.generated_at(),
    };
    ok(&response)
}

// ------------------------------------------------------------------ helpers

/// One block, as it travels.
/// The kind of run a day held, against the kind the plan prescribed.
///
/// The day's runs are read through the one seam, and the comparison is the
/// core's own. A day with no run, or with runs that do not agree on a
/// kind, has no reading.
pub(crate) fn kind_of_day(
    api: &Api,
    date: &str,
    planned: &stride_core::plan::SessionKind,
    active: &plan::ActivePlan,
) -> Option<plan_week::KindReading> {
    let runs = api
        .store()
        .activities_for_date(date)
        .ok()?
        .into_iter()
        .collect::<Vec<_>>();
    if runs.is_empty() {
        return None;
    }
    // A day with more than one run has one kind only when they agree on
    // it: the week does not pick one of them.
    let mut roles = Vec::new();
    for summary in &runs {
        let reading = crate::classify::classify_run(api, summary).ok()?;
        roles.push(reading.decision.role);
    }
    let first = roles.first().copied()?;
    if !roles.iter().all(|role| *role == first) {
        return None;
    }
    plan_week::kind_reading(planned, first, active.source)
}

fn block_of(active: &plan::ActivePlan) -> PlanBlockRow {
    PlanBlockRow {
        id: active.stored.as_ref().map(|block| block.id),
        name: active.name.clone(),
        source: active.source_name().to_string(),
        start_date: active.start_date.clone(),
        end_date: active.end_date.clone(),
        goal: active.goal.clone(),
        status: match active.stored.as_ref() {
            Some(block) => block.status.clone(),
            None => plan_status::ACTIVE.to_string(),
        },
        session_count: active.block.sessions.len(),
        is_baseline: active.is_baseline(),
    }
}

/// The plan in the request: the sessions, and where the plan came from.
///
/// The sessions are read whole before anything is written: a plan that
/// cannot be read changes nothing.
#[allow(clippy::type_complexity)]
fn read_plan(
    api: &Api,
    body: &serde_json::Value,
) -> ApiResult<(
    Vec<FileSession>,
    &'static str,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
)> {
    let today = super::today(api)?;
    let content = body
        .get("content")
        .and_then(|value| value.as_str())
        .map(|text| text.to_string());

    match content {
        // A file the athlete imported.
        Some(content) => {
            let format = match body.get("format").and_then(|value| value.as_str()) {
                Some(name) => planfile::Format::from_name(name).ok_or_else(|| {
                    ApiError::bad_request("the format of the plan could not be read")
                })?,
                None => match body
                    .get("file_name")
                    .and_then(|value| value.as_str())
                    .and_then(planfile::Format::from_file_name)
                {
                    Some(format) => format,
                    None => {
                        return Err(ApiError::bad_request(
                            "the format of the plan could not be read",
                        ))
                    }
                },
            };
            let plan = planfile::read(format, &content)?;
            let mut sessions = plan.sessions;

            // The shift: a plan file carries the dates it was written for,
            // and the athlete imports it weeks or months later. The block
            // lands on the athlete's own calendar — its race on the day of
            // a declared race of the same distance, and its first day on
            // the day it was imported when there is no such race.
            let races = declared_races(api)?;
            let anchor = planfile::anchor_for(&sessions, &races, today);
            let shifted = planfile::shift(&mut sessions, anchor);

            let name = body
                .get("name")
                .and_then(|value| value.as_str())
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty())
                .or(plan.name)
                .or_else(|| {
                    body.get("file_name")
                        .and_then(|value| value.as_str())
                        .map(|text| text.trim().to_string())
                        .filter(|text| !text.is_empty())
                })
                .unwrap_or_else(|| "Imported plan".to_string());
            let first = sessions.iter().map(|session| session.date).min();
            let last = sessions.iter().map(|session| session.date).max();
            let start = match shifted {
                // The block moved: its dates are the moved ones.
                Some(_) => first
                    .map(|date| date.to_iso())
                    .unwrap_or_else(|| today.to_iso()),
                None => plan
                    .start_date
                    .or_else(|| {
                        body.get("start_date")
                            .and_then(|value| value.as_str())
                            .map(|text| text.trim().to_string())
                            .filter(|text| !text.is_empty())
                    })
                    .unwrap_or_else(|| {
                        first
                            .map(|date| date.to_iso())
                            .unwrap_or_else(|| today.to_iso())
                    }),
            };
            let end = match shifted {
                Some(_) => last.map(|date| date.to_iso()),
                None => plan.end_date.or_else(|| {
                    body.get("end_date")
                        .and_then(|value| value.as_str())
                        .map(|text| text.trim().to_string())
                        .filter(|text| !text.is_empty())
                }),
            };
            let goal = plan.goal.or_else(|| {
                body.get("goal")
                    .and_then(|value| value.as_str())
                    .map(|text| text.trim().to_string())
                    .filter(|text| !text.is_empty())
            });
            // The plan's own words: the file's notes, or the ones the
            // request carried beside it.
            let notes = plan.notes.or_else(|| notes_of(body));
            Ok((
                sessions,
                plan_source::PRESCRIBED,
                name,
                start,
                end,
                goal,
                notes,
            ))
        }
        // A plan the athlete typed in.
        None => {
            let sessions = body
                .get("sessions")
                .and_then(|value| value.as_array())
                .ok_or_else(|| ApiError::bad_request("the import has no plan in it"))?;
            let mut read: Vec<FileSession> = Vec::with_capacity(sessions.len());
            for (index, session) in sessions.iter().enumerate() {
                let date = session
                    .get("date")
                    .and_then(|value| value.as_str())
                    .map(|text| text.trim().to_string())
                    .filter(|text| !text.is_empty())
                    .ok_or_else(|| {
                        ApiError::bad_request(format!(
                            "the plan could not be read: session {} has no date",
                            index + 1
                        ))
                    })?;
                let date = core_date(&date)?;
                let session_type = session
                    .get("session_type")
                    .and_then(|value| value.as_str())
                    .map(|text| text.trim().to_ascii_lowercase())
                    .filter(|text| !text.is_empty())
                    .unwrap_or_else(|| "unclassified".to_string());
                read.push(FileSession {
                    date,
                    session_type,
                    title: session
                        .get("title")
                        .and_then(|value| value.as_str())
                        .map(|text| text.to_string()),
                    target_distance_m: session
                        .get("target_distance_m")
                        .and_then(|value| value.as_f64())
                        .filter(|value| value.is_finite() && *value >= 0.0),
                    details: session
                        .get("details")
                        .and_then(|value| value.as_str())
                        .map(|text| text.to_string()),
                    // A typed plan carries no shape: the athlete's own
                    // words are all it holds.
                    shape: None,
                    // A typed plan carries no week either: the athlete
                    // names the days, and not the role of the week.
                    week_phase: session
                        .get("week_phase")
                        .and_then(|value| value.as_str())
                        .map(|text| text.trim().to_string())
                        .filter(|text| !text.is_empty()),
                    // The training block the day carries, by the athlete's
                    // own word.
                    training: ["training", "training_block", "trainingBlock", "block"]
                        .iter()
                        .find_map(|name| session.get(*name).and_then(|value| value.as_str()))
                        .map(|text| text.trim().to_string())
                        .filter(|text| !text.is_empty()),
                });
            }
            if read.is_empty() {
                return Err(ApiError::bad_request("the import has no plan in it"));
            }
            let name = body
                .get("name")
                .and_then(|value| value.as_str())
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty())
                .unwrap_or_else(|| "Typed plan".to_string());
            let start = body
                .get("start_date")
                .and_then(|value| value.as_str())
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty())
                .unwrap_or_else(|| {
                    read.iter()
                        .map(|session| session.date)
                        .min()
                        .map(|date| date.to_iso())
                        .unwrap_or_else(|| today.to_iso())
                });
            let end = body
                .get("end_date")
                .and_then(|value| value.as_str())
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty());
            let goal = body
                .get("goal")
                .and_then(|value| value.as_str())
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty());
            let notes = notes_of(body);
            Ok((read, plan_source::TYPED, name, start, end, goal, notes))
        }
    }
}

/// The plan's own words, as a request carries them.
///
/// The notes are the athlete's own words with the plan: **the plan's own
/// rule and its own checklist live here**, and the checkpoint quotes them
/// as they stand. A string, or a list of lines.
fn notes_of(body: &serde_json::Value) -> Option<String> {
    match body.get("notes") {
        Some(serde_json::Value::String(text)) => {
            let text = text.trim().to_string();
            if text.is_empty() {
                None
            } else {
                Some(text)
            }
        }
        Some(serde_json::Value::Array(items)) => {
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
    }
}

/// The athlete's own races: the day of each, and its distance.
///
/// A race the athlete typed is an **observation**, and the importer reads
/// it as one: an imported block's race lands on the day of a declared race
/// of the same distance, and nowhere else.
fn declared_races(api: &Api) -> ApiResult<Vec<(Date, f64)>> {
    let races = api
        .store()
        .races()
        .map_err(|error| api.store_error("the races could not be read", &error))?;
    let mut read: Vec<(Date, f64)> = Vec::with_capacity(races.len());
    for race in races.iter() {
        let date = match Date::parse(&race.race_date) {
            Some(date) => date,
            None => continue,
        };
        read.push((date, race.distance_m));
    }
    Ok(read)
}

/// The programmes the app can adopt.
///
/// The seam to the core's catalogue is [`crate::planbases`], and the
/// catalogue is empty until the plan's own step lands the templates.
pub fn bases(api: &Api, _request: &Request) -> ApiResult<Value> {
    ok(&crate::planbases::bases(api))
}

// ---------------------------------------------------------------- adoption

/// What is adopted.
///
/// The plan in force: its programme, its tier, its dates, what it was
/// paced with and the threshold it was paced with, and the tier's entry
/// requirement **beside the athlete's own weekly mileage**.
///
/// The entry requirement and the athlete's own mileage are three facts side
/// by side, unranked (B2): the app states them and never compares them,
/// never marks one as the right one, and never says which level fits.
pub fn adopted(api: &Api, _request: &Request) -> ApiResult<Value> {
    let plan = crate::adoption::in_force(api)?;
    let answer = match plan.as_ref() {
        Some(plan) => {
            let words = crate::adoption::words_of(plan);
            AdoptionInsight {
                generated_at: api.generated_at(),
                plan: Some(crate::adoption::plan_row(plan, &words)),
                unavailable: None,
            }
        }
        None => AdoptionInsight {
            generated_at: api.generated_at(),
            plan: None,
            unavailable: crate::routes::core_line("statement.plan.adoption.none"),
        },
    };
    ok(&answer)
}

/// Adopt a programme.
///
/// The body names the **programme** and the **tier**, the plan's first
/// day, the goal race's distance and the day it is run, and the threshold
/// to pace with — a candidate, or a number the athlete brought.
///
/// The **paces are worked out once, here**, from the threshold in force on
/// the day of the adoption, and they are stored with the plan. A later
/// threshold does not re-pace a running plan.
///
/// The refusals, each with the core's own reason: a programme or a tier
/// that is not in the catalogue, a start date that leaves no room for the
/// twelve weeks and the race week, a goal race the programme does not
/// print, and a plan that is already in force.
///
/// **The athlete's own mileage being below the tier's entry requirement is
/// not a refusal.** The app states the requirement beside their mileage
/// and the athlete chooses.
pub fn adopt(api: &Api, request: &Request) -> ApiResult<Value> {
    let today = super::today(api)?;

    // The programme and the tier the athlete chose.
    let programme_id = body_text(request, "programme_id")
        .ok_or_else(|| ApiError::bad_request("the adoption needs the programme it is for"))?;
    let tier = body_text(request, "tier");
    let programme = stride_core::plan_bases::programme_of(&programme_id, tier.as_deref())
        .map_err(|refusal| refusal_error(&refusal))?;

    // The goal race: its distance and the day it is run.
    let race_date = body_date(request, "race_date")?
        .ok_or_else(|| ApiError::bad_request("the adoption needs the day of the goal race"))?;
    let start_date = body_date(request, "start_date")?;
    let goal_distance_m = match request.body_f64("goal_distance_m")? {
        Some(distance) if distance.is_finite() && distance > 0.0 => distance,
        Some(_) => {
            return Err(ApiError::bad_request(
                "the goal race's distance is not a number",
            ))
        }
        None => programme.goal_race.distance_m,
    };

    // The threshold to pace with, and the race the plan's own rule is read
    // from.
    let threshold = threshold_of(api, request, today)?;
    let race = race_of(api)?;

    // The athlete's own recent mileage: the app computes it, the core only
    // states it beside the tier's entry requirement.
    let mileage = crate::adoption::mileage(api)?;

    let input = stride_core::plan_bases::AdoptionInput {
        programme_id: programme.id.clone(),
        goal_distance_m,
        race_date,
        adopted_on: today,
        start_date,
        threshold,
        race,
        weekly_mileage_m: mileage,
    };
    let plan = stride_core::plan_bases::adopt(&input).map_err(|refusal| refusal_error(&refusal))?;

    // **One plan at a time.** A second plan cannot be adopted while
    // another one is in force.
    let in_force = api
        .store()
        .active_adopted_plans()
        .map_err(|error| api.store_error("the adopted plans could not be read", &error))?;
    for existing in in_force.iter() {
        let overlaps = !(existing.end_date < plan.start_date.to_iso()
            || existing.start_date > plan.end_date.to_iso());
        if overlaps {
            let until = core_date(&existing.end_date)?;
            return Err(refusal_error(
                &stride_core::plan_bases::AdoptionRefusal::PlanInForce { until },
            ));
        }
    }

    // The plan and its own sessions, written together.
    let (row, sessions) = crate::adoption::rows_of(&plan, api.now());
    api.store()
        .write_adopted_plan(&row, &sessions)
        .map_err(|error| api.store_error("the adopted plan could not be written", &error))?;

    let words = crate::adoption::words_of(&plan);
    let answer = AdoptionWritten {
        adopted: true,
        plan: crate::adoption::plan_row(&plan, &words),
        generated_at: api.generated_at(),
    };
    ok(&answer)
}

/// A refusal, as the api carries it: the core's own reason.
fn refusal_error(refusal: &stride_core::plan_bases::AdoptionRefusal) -> ApiError {
    let reason = refusal
        .reason()
        .unwrap_or_else(|| "the adoption could not be made".to_string());
    ApiError::bad_request(reason)
}

/// The threshold the athlete named, as the core reads it.
///
/// The body names which candidate the plan is paced with — the watch's own
/// zone model, a race, a field test, or a number the athlete brought — and
/// the value comes from that candidate, so the plan and the candidate
/// cannot disagree. A typed choice carries the value itself.
///
/// `None` when the body names no threshold: the plan is then paced by the
/// threshold **in force on the day of the adoption**, and by nothing else.
fn threshold_of(
    api: &Api,
    request: &Request,
    today: stride_core::date::Date,
) -> ApiResult<Option<stride_core::threshold::ThresholdChoice>> {
    use stride_core::threshold::{ThresholdBase, ThresholdChoice, ThresholdSource};

    let named = match request.body.as_ref().and_then(|body| body.get("threshold")) {
        Some(named) => named.clone(),
        // No threshold is named: the **threshold in force on the day of
        // the adoption** paces the plan, and nothing else does (B4).
        None => return in_force_threshold(api, today),
    };
    let source = named
        .get("source")
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .trim()
        .to_string();
    let base = match named
        .get("base")
        .and_then(|value| value.as_str())
        .unwrap_or("pfitzinger")
    {
        "eighty_twenty" => ThresholdBase::EightyTwenty,
        _ => ThresholdBase::Pfitzinger,
    };

    match source.as_str() {
        "watch_zone_model" | "race" | "field_test" => {
            let facts = crate::athlete::Facts::read(api, today)?;
            let run_id = named
                .get("origin_ref")
                .and_then(|value| value.as_str())
                .and_then(|text| text.trim().parse::<i64>().ok());
            let inputs = super::threshold::inputs_of(api, &facts, run_id)?;
            let computed = stride_core::threshold::candidates(&inputs);
            let candidate = computed
                .iter()
                .find(|candidate| candidate.source.key() == source)
                .ok_or_else(|| {
                    ApiError::bad_request("the choice names a candidate that is not there")
                })?;
            let heart_rate_bpm = candidate.value.heart_rate_bpm();
            let pace = candidate.value.pace();
            Ok(Some(ThresholdChoice {
                source: candidate.source,
                heart_rate_bpm,
                pace,
                rule_id: candidate.rule.map(|rule| rule.id.to_string()),
                base,
                origin_date: candidate.date,
                origin_ref: None,
                label: None,
                entered_on: today,
                updated_on: today,
                in_force: false,
            }))
        }
        "typed" => {
            let heart_rate_bpm = number_of(&named, "heart_rate_bpm");
            let fast = number_of(&named, "pace_fast_s_per_km");
            let slow = number_of(&named, "pace_slow_s_per_km");
            if heart_rate_bpm.is_none() && fast.is_none() {
                return Err(ApiError::bad_request("the choice carries no value"));
            }
            let label = named
                .get("label")
                .and_then(|value| value.as_str())
                .and_then(super::athlete::typed_source_of)
                .ok_or_else(|| ApiError::bad_request("the label is not one the app knows"))?;
            let (low, high) = match (fast, slow) {
                (Some(fast), Some(slow)) => (Some(fast.min(slow)), Some(fast.max(slow))),
                (Some(fast), None) => (Some(fast), Some(fast)),
                (None, Some(slow)) => (Some(slow), Some(slow)),
                (None, None) => (None, None),
            };
            let pace = low.map(|low| {
                stride_core::training_paces::PaceBand::between(low, high.unwrap_or(low))
            });
            Ok(Some(ThresholdChoice {
                source: ThresholdSource::Typed,
                heart_rate_bpm,
                pace,
                rule_id: None,
                base,
                origin_date: None,
                origin_ref: None,
                label: Some(label),
                entered_on: today,
                updated_on: today,
                in_force: false,
            }))
        }
        _ => Err(ApiError::bad_request(
            "the candidate is not one of the four",
        )),
    }
}

/// The threshold in force on the day of the adoption.
///
/// The athlete's own choice, dated: the last choice made on or before the
/// day the plan was adopted. A choice made later does not reach back into
/// a plan that is already running.
fn in_force_threshold(
    api: &Api,
    today: stride_core::date::Date,
) -> ApiResult<Option<stride_core::threshold::ThresholdChoice>> {
    let stored = api
        .store()
        .threshold_choices()
        .map_err(|error| api.store_error("the threshold choices could not be read", &error))?;
    let choices: Vec<stride_core::threshold::ThresholdChoice> = stored
        .iter()
        .filter_map(super::threshold::choice_of)
        .collect();
    Ok(stride_core::threshold::in_force_at(&choices, today).cloned())
}

/// The race the plan's own rule is read from: the athlete's own race.
pub(crate) fn race_of(api: &Api) -> ApiResult<Option<stride_core::training_paces::Race>> {
    let stored = api
        .store()
        .anchor_race()
        .map_err(|error| api.store_error("the race could not be read", &error))?;
    Ok(stored.as_ref().and_then(|race| {
        let date = stride_core::date::Date::parse(&race.race_date)?;
        Some(stride_core::training_paces::Race::new(
            race.distance_m,
            race.time_s,
            date,
        ))
    }))
}

/// A field of the body, as a trimmed string. A number counts as one too.
fn body_text(request: &Request, name: &str) -> Option<String> {
    let value = request.body.as_ref()?.get(name)?;
    let text = match value {
        serde_json::Value::String(text) => text.trim().to_string(),
        serde_json::Value::Number(number) => number.to_string(),
        _ => return None,
    };
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// A field of the body, as a day.
fn body_date(request: &Request, name: &str) -> ApiResult<Option<stride_core::date::Date>> {
    let text = match body_text(request, name) {
        Some(text) => text,
        None => return Ok(None),
    };
    match core_date(&text) {
        Ok(date) => Ok(Some(date)),
        Err(_) => Err(ApiError::bad_request("the day could not be read")),
    }
}

/// A number in a body object.
fn number_of(body: &serde_json::Value, name: &str) -> Option<f64> {
    body.get(name)
        .and_then(|value| value.as_f64())
        .filter(|value| value.is_finite() && *value > 0.0)
}
