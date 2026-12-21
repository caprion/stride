//! The Sunday checkpoint: the week that ended, against the plan, with the
//! plan's own rule — and the amendment that follows it.

// The tests are allowed to panic and to expect: they are a separate crate,
// not a `#[cfg(test)]` module, so the lint configuration does not reach them.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use common::{Harness, NOW};
use serde_json::json;
use stride_store::{NewPlanBlock, NewPlanSession};

/// The plan's own words: the rule and the checklist, in the athlete's own
/// hand.
const RULE: &str = "all green: progress as written\none amber: hold the volume, keep both quality sessions, drop one repetition\ntwo ambers or any red: swap the next hard session for an easy run, and cut the following week by 20-25 %\nfever, illness or sharp pain: stop";

/// A plan in force, with the plan's own words and a week of sessions.
fn plan_with_rule(harness: &Harness) -> i64 {
    let block = NewPlanBlock {
        name: "the 10K block".to_string(),
        source: "prescribed".to_string(),
        start_date: "2026-05-04".to_string(),
        end_date: None,
        goal: None,
        status: "active".to_string(),
        notes: Some(RULE.to_string()),
        created_at: common::instant(),
    };
    let block_id = harness.store.upsert_plan_block(&block).expect("the block");
    let sessions: [(&str, &str, Option<f64>); 7] = [
        ("2026-05-04", "easy", Some(5_000.0)),
        ("2026-05-05", "quality", Some(8_000.0)),
        ("2026-05-06", "easy", Some(6_000.0)),
        ("2026-05-07", "quality", Some(9_000.0)),
        ("2026-05-08", "rest", Some(0.0)),
        ("2026-05-09", "long", Some(13_000.0)),
        ("2026-05-10", "recovery", Some(5_000.0)),
    ];
    for (date, kind, target) in sessions.iter() {
        harness.write_plan_session(NewPlanSession {
            block_id,
            date: date.to_string(),
            session_type: kind.to_string(),
            title: None,
            details: None,
            target_distance_m: *target,
            pace_low_s_km: None,
            pace_high_s_km: None,
            shape: None,
            week_phase: None,
            training: None,
        });
    }
    block_id
}

#[test]
fn the_checkpoint_carries_the_week_the_facts_and_the_plans_own_rule() {
    let harness = Harness::empty("checkpoint-read");
    plan_with_rule(&harness);
    harness.write_run(common::run(
        "a-run-on-the-ninth",
        "2026-05-09",
        12_400.0,
        4_000.0,
    ));

    let answer = harness.ok_get("/checkpoint?date=2026-05-10");

    assert_eq!(answer["state"], "complete");
    assert_eq!(answer["week_start"], "2026-05-04");
    assert_eq!(answer["week_end"], "2026-05-10");
    assert_eq!(answer["plan"]["source"], "prescribed");

    // The week's sessions, each with what happened on it.
    let sessions = answer["sessions"].as_array().expect("the sessions");
    assert_eq!(sessions.len(), 7);
    let saturday = sessions
        .iter()
        .find(|session| session["date"] == "2026-05-09")
        .expect("the Saturday");
    assert_eq!(saturday["status"], "done");
    assert_eq!(saturday["actual"]["raw"], 12_400.0);

    // The rule: the plan's own words, quoted, line by line.
    let rule = answer["rule"].as_object().expect("the rule");
    assert_eq!(rule["lines"].as_array().expect("the lines").len(), 4);
    assert_eq!(rule["lines"][0], "all green: progress as written");
    assert_eq!(rule["cite"], "your plan's own notes");

    // The repetition decay is named, and it is not approximated.
    let missing = answer["missing"].as_array().expect("the missing");
    assert!(
        missing
            .iter()
            .any(|entry| entry["what"] == "the first repetition against the last"),
        "{missing:?}"
    );
}

#[test]
fn the_checkpoint_says_when_the_plan_carries_no_words_of_its_own() {
    let harness = Harness::empty("checkpoint-no-rule");
    harness.write_plan(
        "the 10K block",
        "prescribed",
        &[("2026-05-04", "easy", Some(5_000.0))],
    );

    let answer = harness.ok_get("/checkpoint?date=2026-05-10");

    assert!(answer["rule"].is_null());
    let missing = answer["missing"].as_array().expect("the missing");
    assert!(
        missing
            .iter()
            .any(|entry| entry["what"] == "the rule your plan carries"),
        "{missing:?}"
    );
}

#[test]
fn the_checkpoint_of_a_week_with_no_plan_says_so() {
    let harness = Harness::empty("checkpoint-no-plan");
    let answer = harness.ok_get("/checkpoint?date=2026-05-10");
    assert_eq!(answer["state"], "no_plan");
}

#[test]
fn the_amendment_changes_a_future_session_and_records_the_decision() {
    let harness = Harness::empty("checkpoint-amend");
    let block_id = plan_with_rule(&harness);
    // A session after today: the future is what an amendment may change.
    harness.write_plan_session(NewPlanSession {
        block_id,
        date: "2026-05-13".to_string(),
        session_type: "quality".to_string(),
        title: Some("Quality session".to_string()),
        details: None,
        target_distance_m: Some(8_000.0),
        pace_low_s_km: None,
        pace_high_s_km: None,
        shape: None,
        week_phase: None,
        training: None,
    });

    let answer = harness.post(
        "/checkpoint/amendment",
        &json!({
            "date": "2026-05-10",
            "decision": "one amber: the easy days ran hot, so the Thursday session loses a repetition",
            "changes": [{
                "date": "2026-05-13",
                "session_type": "easy",
                "target_distance_m": 5000.0,
            }],
        })
        .to_string(),
    );

    assert_eq!(answer["amendment"]["state"], "applied");
    assert_eq!(answer["amendment"]["days"][0], "2026-05-13");

    // The session changed, in place.
    let sessions = harness
        .store
        .plan_sessions_for_block(block_id)
        .expect("the sessions");
    let changed = sessions
        .iter()
        .find(|session| session.date == "2026-05-13")
        .expect("the session");
    assert_eq!(changed.session_type, "easy");
    assert_eq!(changed.target_distance_m, Some(5_000.0));

    // The decision is recorded: the athlete's own words, the days it
    // touched, and when it was made.
    let notes = harness.store.amendments().expect("the decisions");
    assert_eq!(notes.len(), 1);
    assert_eq!(
        notes[0].text.as_deref(),
        Some("one amber: the easy days ran hot, so the Thursday session loses a repetition")
    );
    assert_eq!(notes[0].start_date.as_deref(), Some("2026-05-13"));
    assert_eq!(notes[0].end_date.as_deref(), Some("2026-05-13"));
    assert_eq!(notes[0].value, Some(1.0));

    // The checkpoint carries the decision.
    assert_eq!(answer["decision"]["sessions"], 1);
    assert_eq!(
        answer["decision"]["text"],
        "one amber: the easy days ran hot, so the Thursday session loses a repetition"
    );
}

#[test]
fn two_decisions_with_the_same_words_are_two_decisions() {
    let harness = Harness::empty("checkpoint-twice");
    plan_with_rule(&harness);
    let body = json!({
        "decision": "all green: progress as written",
        "changes": [],
    })
    .to_string();
    harness.post("/checkpoint/amendment", &body);
    harness.post("/checkpoint/amendment", &body);

    // A decision is an event, not a setting: the second one is its own
    // row, with its own moment.
    let notes = harness.store.amendments().expect("the decisions");
    assert_eq!(notes.len(), 2);
}

#[test]
fn the_amendment_refuses_a_day_that_has_passed() {
    let harness = Harness::empty("checkpoint-past");
    plan_with_rule(&harness);

    let answer = harness.post(
        "/checkpoint/amendment",
        &json!({
            "decision": "the week before was cut short",
            "changes": [{
                "date": "2026-05-09",
                "target_distance_m": 9000.0,
            }],
        })
        .to_string(),
    );

    let detail = answer["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("has passed"),
        "the refusal says why: {answer:?}"
    );
}

#[test]
fn the_amendment_refuses_a_change_that_breaks_a_rule() {
    let harness = Harness::empty("checkpoint-rule");
    let block_id = plan_with_rule(&harness);
    // A week that grows by more than the book's ten per cent.
    harness.write_plan_session(NewPlanSession {
        block_id,
        date: "2026-05-13".to_string(),
        session_type: "easy".to_string(),
        title: None,
        details: None,
        target_distance_m: Some(5_000.0),
        pace_low_s_km: None,
        pace_high_s_km: None,
        shape: None,
        week_phase: None,
        training: None,
    });

    let answer = harness.post(
        "/checkpoint/amendment",
        &json!({
            "decision": "the following week goes up",
            "changes": [{
                "date": "2026-05-13",
                "target_distance_m": 55000.0,
            }],
        })
        .to_string(),
    );

    let detail = answer["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("breaks a rule"),
        "the refusal says why: {answer:?}"
    );

    // The session was not changed: a rule that breaks is reported, not
    // shipped.
    let sessions = harness
        .store
        .plan_sessions_for_block(block_id)
        .expect("the sessions");
    let changed = sessions
        .iter()
        .find(|row| row.date == "2026-05-13")
        .expect("the session");
    assert_eq!(changed.target_distance_m, Some(5_000.0));
}

#[test]
fn the_amendment_needs_a_decision() {
    let harness = Harness::empty("checkpoint-no-decision");
    plan_with_rule(&harness);

    let answer = harness.post(
        "/checkpoint/amendment",
        &json!({ "changes": [] }).to_string(),
    );

    let detail = answer["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("decision"),
        "the refusal says why: {answer:?}"
    );
}

#[test]
fn the_amendment_is_refused_when_no_plan_is_in_force() {
    let harness = Harness::empty("checkpoint-amend-no-plan");
    let answer = harness.post(
        "/checkpoint/amendment",
        &json!({ "decision": "the week was cut short" }).to_string(),
    );
    let detail = answer["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("no plan is in force"),
        "the refusal says why: {answer:?}"
    );
}

#[test]
fn the_checkpoint_is_read_at_the_moment_it_is_asked_for() {
    let harness = Harness::empty("checkpoint-clock");
    plan_with_rule(&harness);
    // The clock stands still at 2026-05-12, so the week of the tenth has
    // ended and the week of the seventeenth has not.
    let ended = harness.ok_get("/checkpoint?date=2026-05-10");
    let running = harness.ok_get("/checkpoint?date=2026-05-17");
    assert_eq!(ended["state"], "complete");
    assert_eq!(running["state"], "running");
    assert_eq!(ended["generated_at"], NOW);
}
