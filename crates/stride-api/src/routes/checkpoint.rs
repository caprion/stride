//! The Sunday checkpoint: the week that ended, against the plan, with the
//! plan's own rule — and the amendment that follows it.
//!
//! ## What the checkpoint says
//!
//! **A week against the plan.** The week's sessions and what happened on
//! them, the readings the week carries (each one a number with its sample
//! size), **the plan's own rule**, and **the athlete's own decision**.
//!
//! It is **not** a report card. There is no score, no grade and no verdict
//! in it, and the app never says which branch of the plan's rule the week
//! falls in: the rig states the facts, the plan states its rule, and the
//! athlete decides.
//!
//! ## The rule is the plan's own
//!
//! The rule is **quoted**: the plan's notes are the athlete's own words
//! with the plan, and the checkpoint carries them line by line. A plan that
//! carries no words of its own has no rule to quote, and the answer says
//! so rather than printing one of the app's.
//!
//! ## The amendment
//!
//! The second route writes the plan: **the future sessions of the active
//! block**, changed, with the method's own rules read against the change.
//!
//! * **Only the future is changed.** A day that has passed is a fact, and
//!   the plan does not rewrite facts.
//! * **The decision is the athlete's own words**, and it is recorded: the
//!   note says what was decided, which days it touched, and when.
//! * **A rule the amendment breaks is reported, not shipped.** The findings
//!   the block already carried are the block's own; the ones the amendment
//!   creates are its own, and they refuse it.
//! * **A rule that cannot be read is named.** The book's recovery week is
//!   the plan's own week, and a block that does not say which of its weeks
//!   is a recovery week cannot be read against that rule.

use std::collections::BTreeMap;

use serde_json::Value;
use stride_core::amendment::{self, Change, Planned};
use stride_core::checkpoint::{self, CheckpointState, Evidence, Missing};
use stride_core::date::Date;
use stride_core::method_rules::Finding;
use stride_core::plan::{RepShape, SessionKind, SessionShape};

use crate::dto::{
    CheckpointAmendment, CheckpointAnswer, CheckpointDecision, CheckpointEvidence,
    CheckpointFinding, CheckpointMissing, CheckpointPlan, CheckpointRule, CheckpointTotals,
    CheckpointUnread, Counts, PlanSession, RenderedValue,
};
use crate::error::{ApiError, ApiResult};
use crate::router::Request;
use crate::state::Api;

use super::ok;

/// The days the steady reading covers.
///
/// The fortnight up to the day the checkpoint is for, against the
/// fortnight before it: the plan's own amber signal.
const STEADY_DAYS: u32 = 14;

/// The checkpoint: the week that ended, against the plan.
pub fn checkpoint(api: &Api, request: &Request) -> ApiResult<Value> {
    let day = match request.query.get("date") {
        Some(text) if !text.trim().is_empty() => super::core_date(text.trim())?,
        _ => super::today(api)?,
    };
    let answer = read(api, day)?;
    ok(&answer)
}

/// The amendment: the athlete's decision, and the sessions it changed.
pub fn amend(api: &Api, request: &Request) -> ApiResult<Value> {
    let body = match &request.body {
        Some(body) => body.clone(),
        None => return Err(ApiError::bad_request("the amendment has no body in it")),
    };
    let today = super::today(api)?;

    // The decision: the athlete's own words. **The rig decides nothing**,
    // and an amendment without a decision is not an amendment.
    let decision = body
        .get("decision")
        .and_then(|value| value.as_str())
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty());
    let decision = match decision {
        Some(decision) => decision,
        None => return Err(refusal(amendment::Refusal::NoDecision)),
    };

    // The plan in force. **A baseline is not a prescription**: it is
    // inferred, and the rig does not amend an inference.
    let active = crate::plan::active(api)?;
    let active = match active {
        Some(active) if !active.is_baseline() => active,
        Some(_) => return Err(refusal(amendment::Refusal::NotAPlan)),
        None => return Err(refusal(amendment::Refusal::NoPlan)),
    };
    let block = match active.stored.as_ref() {
        Some(block) => block,
        None => return Err(refusal(amendment::Refusal::NoPlan)),
    };

    // The block's own sessions, with the plan's own word for the week each
    // one sits in.
    let rows = api
        .store()
        .plan_sessions_for_block(block.id)
        .map_err(|error| api.store_error("the plan could not be read", &error))?;
    let planned: Vec<Planned> = rows
        .iter()
        .filter_map(|row| {
            let date = Date::parse(&row.date)?;
            Some(Planned::with_role(
                stride_core::plan::PlanSession::with_training(
                    date,
                    crate::plan::kind_of(&row.session_type),
                    row.target_distance_m,
                    row.shape.clone(),
                    row.training.clone(),
                ),
                row.week_phase.clone(),
            ))
        })
        .collect();

    // The changes the decision names.
    let changes = changes_of(&body)?;
    let after = amendment::apply(&planned, &changes, today).map_err(refusal)?;

    // The rules, read against the change: a rule the amendment breaks is
    // the amendment's, and it stops it; a rule the block already broke is
    // the block's own.
    let days = amendment::days_of(&changes);
    let check = amendment::check(&planned, &after);
    if check.breaks_a_rule() {
        return Err(refusal(amendment::Refusal::BreaksRule {
            findings: check.findings.clone(),
        }));
    }

    // The write: the sessions the decision changed, in place.
    for change in changes.iter() {
        let row = match rows.iter().find(|row| row.date == change.date.to_iso()) {
            Some(row) => row,
            None => continue,
        };
        // The kind: the change's own, or the session's own word. A kind
        // the core does not name keeps the word the plan gave it.
        let session_type = match change.kind.as_ref() {
            Some(kind) => kind.key().to_string(),
            None => row.session_type.clone(),
        };
        let shape = change.shape.clone().or_else(|| row.shape.clone());
        let written = stride_store::NewPlanSession {
            block_id: block.id,
            date: row.date.clone(),
            session_type,
            title: change.title.clone().or_else(|| row.title.clone()),
            details: change.details.clone().or_else(|| row.details.clone()),
            target_distance_m: change.target_distance_m.or(row.target_distance_m),
            pace_low_s_km: row.pace_low_s_km,
            pace_high_s_km: row.pace_high_s_km,
            shape,
            week_phase: row.week_phase.clone(),
            // The training block rides with the session: a change that
            // does not name one leaves the block as it was.
            training: change.training.clone().or_else(|| row.training.clone()),
        };
        api.store()
            .amend_plan_session(row.id, &written)
            .map_err(|error| api.store_error("the plan could not be written", &error))?;
    }

    // The record of the decision: the athlete's own words, the days it
    // touched, and when it was made.
    let note = stride_store::NewNote {
        kind: stride_store::model::note_kind::AMENDMENT.to_string(),
        activity_id: None,
        text: Some(decision),
        value: Some(days.len() as f64),
        start_date: days.first().map(|day| day.to_iso()),
        end_date: days.last().map(|day| day.to_iso()),
        created_at: api.now(),
    };
    // **A decision is an event, not a setting**: two decisions with the
    // same words are two decisions, and the second keeps its own moment.
    api.store()
        .insert_note(&note)
        .map_err(|error| api.store_error("the decision could not be written", &error))?;

    // The answer: the checkpoint, read again with the amendment in place.
    let day = match body.get("date").and_then(|value| value.as_str()) {
        Some(text) if !text.trim().is_empty() => super::core_date(text.trim())?,
        _ => today,
    };
    let mut answer = read(api, day)?;
    answer.amendment = Some(CheckpointAmendment {
        state: "applied".to_string(),
        days: days.iter().map(|day| day.to_iso()).collect(),
        findings: check.findings.iter().map(finding_of).collect(),
        existing: check.existing.iter().map(finding_of).collect(),
        unread: check
            .unread
            .iter()
            .map(|unread| CheckpointUnread {
                rule_id: unread.rule_id.clone(),
                why: unread.why.clone(),
            })
            .collect(),
        refusal: None,
    });
    ok(&answer)
}

/// The checkpoint, read.
///
/// The week that holds the day, against the plan in force.
fn read(api: &Api, day: Date) -> ApiResult<CheckpointAnswer> {
    let today = super::today(api)?;
    let active = crate::plan::active_or_empty(api)?;
    let start = super::week_start(day);
    let end = start.add_days(6);

    // Where the checkpoint stands.
    let state = if active.block.sessions.is_empty() {
        CheckpointState::NoPlan
    } else if active
        .block
        .sessions
        .iter()
        .all(|session| session.date > end)
    {
        CheckpointState::NotStarted
    } else if day > today {
        CheckpointState::Running
    } else {
        CheckpointState::Complete
    };

    // The week's sessions, each with what happened on it: the same rows
    // the plan's own week carries.
    let facts = crate::plan::run_facts(api, "0000-01-01", &end.to_iso())?;
    let results = stride_core::plan::results_of_at(&active.block, &facts, day);
    let race = crate::routes::plan::race_of(api)?;
    let mut sessions: Vec<PlanSession> = Vec::new();
    for result in results
        .iter()
        .filter(|result| result.session.date >= start && result.session.date <= end)
    {
        let mut row = crate::plan::session_of(&active, result, day, race.as_ref());
        // The kind of the run that happened on the day, read against the
        // kind the plan prescribed. **The core's reading**, from the same
        // file and the same week the run's own page reads.
        row.run_kind = None;
        row.kind_comparison = None;
        if let Some(reading) =
            crate::routes::plan::kind_of_day(api, &row.date, &result.session.kind, &active)
        {
            row.run_kind = reading.kind.clone();
            row.kind_comparison = reading.comparison.clone();
        }
        sessions.push(row);
    }

    // The week's counts: the api counts the core's statuses.
    let counts = Counts {
        done: sessions
            .iter()
            .filter(|session| session.status == "done")
            .count(),
        planned: sessions
            .iter()
            .filter(|session| session.status == "planned")
            .count(),
        not_done: sessions
            .iter()
            .filter(|session| session.status == "not_done")
            .count(),
    };

    // The week's totals, against the plan's: **like for like**, the days
    // that have passed on both sides.
    let week_facts: Vec<stride_core::plan_week::WeekFact> = facts
        .iter()
        .filter(|fact| fact.date >= start && fact.date <= end)
        .map(|fact| stride_core::plan_week::WeekFact::new(fact.date, fact.distance_m, None))
        .collect();
    let totals =
        stride_core::plan_week::totals_of_block(&active.block, start, end, day, &week_facts).map(
            |totals| CheckpointTotals {
                planned: distance_value(totals.planned_m),
                actual: distance_value(totals.actual_m),
                difference: Some(distance_value(totals.difference_m)),
                line: totals.line,
            },
        );

    // The readings the week carries.
    let mut evidence: Vec<Evidence> = Vec::new();
    evidence.push(Evidence {
        lens: "week".to_string(),
        what: "the week's distance, against the plan's".to_string(),
        value: totals.as_ref().and_then(|totals| totals.line.clone()),
        previous: None,
        sample: Some(sessions.len() as i64),
        note: None,
        cite: core_line("statement.checkpoint.cite.week"),
    });
    if let Some(reading) = steady(api, day)? {
        evidence.push(reading);
    }
    if let Some(reading) = load(api, start, end)? {
        evidence.push(reading);
    }
    if let Some(reading) = vitals(api, start, end)? {
        evidence.push(reading);
    }
    if let Some(reading) = stimulus(api, start, end)? {
        evidence.push(reading);
    }

    // The plan's own rule, quoted.
    let stored = active.stored.as_ref();
    let plan_words = stored.and_then(|block| block.notes.clone());
    let rule = checkpoint::rule_of(plan_words.as_deref());

    // The athlete's own decision, as the athlete wrote it.
    let decision = latest_decision(api)?;

    // What the checkpoint does not have.
    let mut missing: Vec<Missing> = vec![checkpoint::rep_decay_missing()];
    if rule.is_none() {
        missing.push(checkpoint::rule_missing());
    }

    let plan = stored.map(|block| CheckpointPlan {
        name: active.name.clone(),
        source: active.source_name().to_string(),
        notes: block.notes.clone(),
    });

    let core = checkpoint::checkpoint(
        state,
        Some(checkpoint::Week { start, end, day }),
        plan_words.as_deref(),
        evidence,
        decision,
        missing,
    );

    Ok(CheckpointAnswer {
        date: day.to_iso(),
        week_start: start.to_iso(),
        week_end: end.to_iso(),
        state: core.state.as_str().to_string(),
        state_line: core.state_line,
        plan,
        sessions,
        counts,
        totals,
        evidence: core
            .evidence
            .iter()
            .map(|evidence| CheckpointEvidence {
                lens: evidence.lens.clone(),
                what: evidence.what.clone(),
                value: evidence.value.clone(),
                previous: evidence.previous.clone(),
                sample: evidence.sample,
                note: evidence.note.clone(),
                cite: evidence.cite.clone(),
            })
            .collect(),
        rule: rule.map(|rule| CheckpointRule {
            cite: rule.cite,
            lines: rule.lines,
        }),
        decision: core.decision.as_ref().map(|decision| CheckpointDecision {
            text: decision.text.clone(),
            at: decision.at.clone(),
            from: decision.from.clone(),
            to: decision.to.clone(),
            sessions: decision.sessions,
            cite: decision.cite().unwrap_or_default(),
        }),
        amendment: None,
        missing: core
            .missing
            .iter()
            .map(|missing| CheckpointMissing {
                what: missing.what.clone(),
                why: missing.why.clone(),
            })
            .collect(),
        generated_at: api.generated_at(),
    })
}

/// The steady reading: the easy pace and heart rate against the fortnight
/// before, **with the sample size**.
///
/// The plan's own amber signal, and the measure's own answer: the median
/// pace and the median heart rate of the steady stretches, over the
/// fortnight up to the day, against the fortnight before it.
fn steady(api: &Api, day: Date) -> ApiResult<Option<Evidence>> {
    let named = match stride_core::measure::named("steady") {
        Some(named) => named,
        None => return Ok(None),
    };
    let facts = crate::athlete::Facts::read(api, day)?;
    let ladder = facts.ladder();
    let band = crate::measure::easy_band(&ladder);
    let window = stride_core::measure::Window::LastDays(STEADY_DAYS);
    let comparison = stride_core::measure::Comparison::PreviousSpan;
    let spec = stride_core::measure::Measure {
        metric: named.metric,
        filter: named.filter,
        aggregate: named.aggregate,
        window,
        comparison,
        grouping: named.grouping,
    };
    let span = window.span(day);
    let comparison_span = comparison.span(&span);
    let read_span = match comparison_span {
        Some(other) => span.union(&other),
        None => span,
    };
    let median = crate::measure::median_steady_pace(api, day)?;
    let observations = match band {
        Some(_) => crate::measure::observations(api, read_span, median)?,
        None => Vec::new(),
    };
    let answer = stride_core::measure::measure(&spec, &observations, day);
    let bucket = match answer.buckets.first() {
        Some(bucket) => bucket,
        None => return Ok(None),
    };
    let previous = answer.comparison_buckets.first();
    Ok(Some(Evidence {
        lens: "steady".to_string(),
        what: "the median easy pace and heart rate".to_string(),
        value: steady_text(bucket.value.as_ref()),
        previous: previous.and_then(|bucket| steady_text(bucket.value.as_ref())),
        sample: Some(bucket.sample_size as i64),
        // The measure's own reason, when it has one: a number read from
        // one run is that run, and the measure says so.
        note: answer.unavailable,
        cite: core_line("statement.checkpoint.cite.steady"),
    }))
}

/// The steady reading's own text: the pace and the heart rate.
fn steady_text(value: Option<&stride_core::measure::Value>) -> Option<String> {
    let value = value?;
    match value {
        stride_core::measure::Value::Steady {
            pace_s_per_km,
            heart_rate_bpm,
        } => {
            let pace = stride_core::units::render_pace(Some(*pace_s_per_km))?;
            let heart_rate = stride_core::units::render_heart_rate(Some(*heart_rate_bpm))?;
            Some(format!("{pace} · {heart_rate}"))
        }
        _ => None,
    }
}

/// The week's training load.
///
/// The load is the product's most misused number, so the checkpoint states
/// it as a value and nothing else: no band, no verdict, no advice.
fn load(api: &Api, start: Date, end: Date) -> ApiResult<Option<Evidence>> {
    let read_from = start.add_days(-crate::load::LOAD_WARMUP_DAYS);
    let answer = crate::load::load_report(api, read_from, end)?;
    let report = match answer {
        stride_core::load::LoadAnswer::Known(report) => report,
        stride_core::load::LoadAnswer::Unavailable(_) => return Ok(None),
    };
    let week = match report.week.as_ref() {
        Some(week) => week,
        None => return Ok(None),
    };
    Ok(Some(Evidence {
        lens: "load".to_string(),
        what: "the week's training load".to_string(),
        value: Some(week.impulse_text()),
        previous: None,
        sample: Some(report.days.len() as i64),
        note: None,
        cite: core_line("statement.checkpoint.cite.load"),
    }))
}

/// The week's vitals: sleep, HRV and the resting heart rate.
///
/// The medians of the week's nights, **with the sample size**: the number
/// of nights the medians were read from.
fn vitals(api: &Api, start: Date, end: Date) -> ApiResult<Option<Evidence>> {
    let rows = api
        .store()
        .wellness_between(&start.to_iso(), &end.to_iso())
        .map_err(|error| api.store_error("the vitals could not be read", &error))?;
    if rows.is_empty() {
        return Ok(None);
    }
    let sleep = median_of(rows.iter().filter_map(|row| row.sleep_s));
    let hrv = median_of(rows.iter().filter_map(|row| row.hrv_ms));
    let resting = median_of(rows.iter().filter_map(|row| row.resting_hr));
    let mut parts: Vec<String> = Vec::new();
    if let Some(sleep) = sleep {
        parts.push(format!("sleep {}", duration_text(sleep)));
    }
    if let Some(hrv) = hrv {
        parts.push(format!(
            "HRV {}",
            stride_core::units::format_decimal(hrv, 0)
        ));
    }
    if let Some(resting) = resting {
        parts.push(format!(
            "resting heart rate {}",
            stride_core::units::format_decimal(resting, 0)
        ));
    }
    if parts.is_empty() {
        return Ok(None);
    }
    Ok(Some(Evidence {
        lens: "vitals".to_string(),
        what: "the week's sleep, HRV and resting heart rate".to_string(),
        value: Some(parts.join(" · ")),
        previous: None,
        sample: Some(rows.len() as i64),
        note: None,
        cite: core_line("statement.checkpoint.cite.vitals"),
    }))
}

/// The median of the values that are there.
fn median_of(values: impl Iterator<Item = f64>) -> Option<f64> {
    let mut values: Vec<f64> = values.filter(|value| value.is_finite()).collect();
    if values.is_empty() {
        return None;
    }
    values.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        Some(values[middle])
    } else {
        Some((values[middle - 1] + values[middle]) / 2.0)
    }
}

/// A duration, as the core renders it: "7 h 20 m".
fn duration_text(seconds: f64) -> String {
    let minutes = (seconds / 60.0).round() as i64;
    format!("{} h {} m", minutes / 60, minutes % 60)
}

/// The week's time in each zone — **the watch's own zone minutes**.
///
/// The watch records the minutes it spent in each of its own five zones,
/// and the checkpoint states them as they are: the watch's own numbers,
/// and not the rig's model of them.
fn stimulus(api: &Api, start: Date, end: Date) -> ApiResult<Option<Evidence>> {
    let runs = api
        .store()
        .activities_between(&start.to_iso(), &end.to_iso())
        .map_err(|error| api.store_error("the runs could not be read", &error))?;
    if runs.is_empty() {
        return Ok(None);
    }
    let ids: Vec<i64> = runs.iter().map(|run| run.id).collect();
    let mut observations = Vec::new();
    for id in ids.iter() {
        let read = api
            .store()
            .activity_observations(*id)
            .map_err(|error| api.store_error("the runs could not be read", &error))?;
        observations.extend(read);
    }
    let mut zones: BTreeMap<u8, f64> = BTreeMap::new();
    for observation in observations.iter() {
        let index = match observation.field.as_str() {
            "hrTimeInZone_1" => 1,
            "hrTimeInZone_2" => 2,
            "hrTimeInZone_3" => 3,
            "hrTimeInZone_4" => 4,
            "hrTimeInZone_5" => 5,
            _ => continue,
        };
        let seconds = match observation.value {
            Some(value) if value.is_finite() && value > 0.0 => value,
            _ => continue,
        };
        *zones.entry(index).or_insert(0.0) += seconds;
    }
    if zones.is_empty() {
        return Ok(None);
    }
    let parts: Vec<String> = zones
        .iter()
        .map(|(zone, seconds)| {
            let minutes = (seconds / 60.0).round() as i64;
            format!("zone {zone} {minutes} min")
        })
        .collect();
    Ok(Some(Evidence {
        lens: "stimulus".to_string(),
        what: "the watch's own minutes in each of its zones".to_string(),
        value: Some(parts.join(" · ")),
        previous: None,
        sample: Some(runs.len() as i64),
        note: None,
        cite: core_line("statement.checkpoint.cite.stimulus"),
    }))
}

/// The athlete's own decision, as the athlete wrote it.
///
/// The last amendment note: the decision, the days it touched, and when it
/// was made.
fn latest_decision(api: &Api) -> ApiResult<Option<checkpoint::Decision>> {
    let notes = api
        .store()
        .amendments()
        .map_err(|error| api.store_error("the decision could not be read", &error))?;
    let note = match notes.last() {
        Some(note) => note,
        None => return Ok(None),
    };
    let text = match note.text.as_ref() {
        Some(text) if !text.trim().is_empty() => text.trim().to_string(),
        _ => return Ok(None),
    };
    Ok(Some(checkpoint::Decision {
        text,
        at: Some(note.created_at.to_rfc3339()),
        from: note.start_date.clone(),
        to: note.end_date.clone(),
        sessions: note.value.map(|value| value as i64),
    }))
}

/// The changes the decision names.
fn changes_of(body: &Value) -> ApiResult<Vec<Change>> {
    let list = match body.get("changes").and_then(|value| value.as_array()) {
        Some(list) => list,
        None => return Ok(Vec::new()),
    };
    let mut changes: Vec<Change> = Vec::with_capacity(list.len());
    for (index, item) in list.iter().enumerate() {
        let date = match item
            .get("date")
            .and_then(|value| value.as_str())
            .map(|text| text.trim())
            .filter(|text| !text.is_empty())
        {
            Some(text) => super::core_date(text)?,
            None => {
                return Err(ApiError::bad_request(format!(
                    "the change could not be read: change {} has no date",
                    index + 1
                )))
            }
        };
        let mut change = Change::new(date);
        change.kind = item
            .get("session_type")
            .and_then(|value| value.as_str())
            .map(|text| text.trim().to_ascii_lowercase())
            .filter(|text| !text.is_empty())
            .and_then(|text| SessionKind::from_key(&text));
        change.title = item
            .get("title")
            .and_then(|value| value.as_str())
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty());
        change.details = item
            .get("details")
            .and_then(|value| value.as_str())
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty());
        change.target_distance_m = item
            .get("target_distance_m")
            .and_then(|value| value.as_f64())
            .filter(|value| value.is_finite() && *value >= 0.0);
        change.shape = shape_of(item);
        changes.push(change);
    }
    Ok(changes)
}

/// The shape of a change, when the change names one.
///
/// The repetitions, the length of each and the recovery between them. A
/// change that names no repetition carries no shape: the session keeps the
/// one it had.
fn shape_of(item: &Value) -> Option<SessionShape> {
    let reps = item
        .get("reps")
        .and_then(|value| value.as_i64())
        .filter(|value| *value > 0)? as u32;
    let duration_s = item
        .get("duration_s")
        .and_then(|value| value.as_i64())
        .filter(|value| *value > 0)? as u32;
    Some(SessionShape::Reps(RepShape {
        reps,
        duration_s,
        recovery_s: item
            .get("recovery_s")
            .and_then(|value| value.as_i64())
            .filter(|value| *value > 0)
            .map(|value| value as u32),
        anchor: None,
    }))
}

/// A finding, as the answer carries it.
fn finding_of(finding: &Finding) -> CheckpointFinding {
    CheckpointFinding {
        rule_id: finding.rule_id.clone(),
        citation: finding.citation.clone(),
        line: finding.line.clone(),
    }
}

/// A distance, as the answer carries it.
fn distance_value(metres: f64) -> RenderedValue {
    RenderedValue {
        text: stride_core::units::render_distance(Some(metres)).unwrap_or_default(),
        raw: Some(metres),
    }
}

/// The core's own line.
fn core_line(id: &str) -> String {
    super::core_line(id).unwrap_or_default()
}

/// A refusal, as the api carries it: the core's own reason.
fn refusal(refusal: amendment::Refusal) -> ApiError {
    let reason = refusal
        .reason()
        .unwrap_or_else(|| "the amendment could not be made".to_string());
    ApiError::bad_request(reason)
}
