// The tests are allowed to panic and to expect: they are a separate crate,
// not a `#[cfg(test)]` module, so the lint configuration does not reach them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! The whole block in force, in one answer.
//!
//! The plan's week answers one week. The block answers **the whole plan**:
//! every week of the block in the block's own order, each with its dates,
//! its target, its counts and its days — and the race the block ends on.
//!
//! What the tests hold to:
//!
//!   - the weeks are the **calendar weeks** of the plan's own days, and
//!     the block's span is the first day and the last day the plan named;
//!   - a week that has gone carries what happened — the actual against
//!     the target, the status — and a week to come carries the intent;
//!   - the counts are the engine's own statuses, counted by the api, and
//!     never a percentage;
//!   - the race is the athlete's own: the last race they declared that
//!     falls inside the block, and a block with no race in it says so.

mod common;

use common::Harness;
use serde_json::Value;

/// The block the tests read: three weeks, one of them running.
fn write_block(harness: &Harness) {
    harness.write_plan(
        "the block",
        "prescribed",
        &[
            // The week that is over.
            ("2026-05-04", "easy", Some(8_000.0)),
            ("2026-05-06", "long", Some(16_000.0)),
            ("2026-05-08", "rest", Some(0.0)),
            // The week that is running: the clock stands on the 12th.
            ("2026-05-11", "easy", Some(9_000.0)),
            ("2026-05-12", "quality", Some(10_000.0)),
            ("2026-05-13", "easy", Some(6_000.0)),
            // The week that is to come, and the race at its end.
            ("2026-05-18", "easy", Some(7_000.0)),
            ("2026-05-20", "long", Some(14_000.0)),
            ("2026-05-24", "race", Some(10_000.0)),
        ],
    );
}

/// The race the athlete declared inside the block.
fn write_race(harness: &Harness) {
    let mut race = common::race();
    race.race_date = "2026-05-24".to_string();
    harness.write_race(race);
}

#[test]
fn the_block_answers_every_week_in_its_own_order() {
    let harness = Harness::empty("plan-block-weeks");
    write_block(&harness);
    let body = harness.ok_get("/plan/block");

    let weeks = body["weeks"].as_array().expect("the weeks");
    assert_eq!(weeks.len(), 3, "the block holds three weeks");

    // The weeks are the calendar weeks of the plan's own days.
    assert_eq!(weeks[0]["week_start"], "2026-05-04");
    assert_eq!(weeks[0]["week_end"], "2026-05-10");
    assert_eq!(weeks[1]["week_start"], "2026-05-11");
    assert_eq!(weeks[1]["week_end"], "2026-05-17");
    assert_eq!(weeks[2]["week_start"], "2026-05-18");
    assert_eq!(weeks[2]["week_end"], "2026-05-24");

    // And they are numbered from one.
    assert_eq!(weeks[0]["week"], 1);
    assert_eq!(weeks[1]["week"], 2);
    assert_eq!(weeks[2]["week"], 3);
}

#[test]
fn the_block_states_its_own_span() {
    let harness = Harness::empty("plan-block-span");
    write_block(&harness);
    let body = harness.ok_get("/plan/block");

    // The span is the first day and the last day the plan named.
    assert_eq!(body["block"]["start_date"], "2026-05-04");
    assert_eq!(body["block"]["end_date"], "2026-05-24");
    assert_eq!(body["block"]["name"], "the block");
    assert_eq!(body["block"]["source"], "prescribed");
    assert_eq!(body["block"]["session_count"], 9);
}

#[test]
fn a_week_that_is_over_carries_what_happened() {
    let harness = Harness::empty("plan-block-past");
    write_block(&harness);
    // A run on the Monday of the first week.
    harness.write_run(common::run("a-past-run", "2026-05-04", 7_500.0, 2_400.0));
    let body = harness.ok_get("/plan/block");

    let week = &body["weeks"][0];
    assert_eq!(week["state"], "past");

    // The day that was run carries the actual against the target.
    let session = &week["sessions"][0];
    assert_eq!(session["date"], "2026-05-04");
    assert_eq!(session["status"], "done");
    assert_eq!(session["target"]["text"], "8 km");
    assert_eq!(session["actual"]["text"], "7.5 km");

    // A day that has gone and holds no run is "not done" — a plain fact,
    // and never a grade.
    let long = &week["sessions"][1];
    assert_eq!(long["date"], "2026-05-06");
    assert_eq!(long["status"], "not_done");
    assert!(long["actual"].is_null(), "the day holds no distance");
}

#[test]
fn a_week_to_come_carries_the_intent() {
    let harness = Harness::empty("plan-block-future");
    write_block(&harness);
    let body = harness.ok_get("/plan/block");

    let week = &body["weeks"][2];
    assert_eq!(week["state"], "future");
    for session in week["sessions"].as_array().expect("the days") {
        assert_eq!(session["status"], "planned");
        assert!(session["actual"].is_null(), "the day holds no distance");
    }
}

#[test]
fn the_week_the_athlete_is_in_says_so() {
    let harness = Harness::empty("plan-block-current");
    write_block(&harness);
    let body = harness.ok_get("/plan/block");

    assert_eq!(body["today"], "2026-05-12");
    assert_eq!(body["weeks"][1]["state"], "current");
}

#[test]
fn a_week_carries_its_target_and_its_counts() {
    let harness = Harness::empty("plan-block-counts");
    write_block(&harness);
    harness.write_run(common::run("a-past-run", "2026-05-04", 7_500.0, 2_400.0));
    let body = harness.ok_get("/plan/block");

    let week = &body["weeks"][0];
    // The target is the sum of the days the plan named: 8 + 16 + 0.
    assert_eq!(week["target"]["text"], "24 km");
    // The counts are the engine's own statuses: one run, two days that
    // have gone without one, and none of the week left to come.
    assert_eq!(week["counts"]["done"], 1);
    assert_eq!(week["counts"]["not_done"], 2);
    assert_eq!(week["counts"]["planned"], 0);
}

#[test]
fn the_block_names_the_race_it_ends_on() {
    let harness = Harness::empty("plan-block-race");
    write_block(&harness);
    write_race(&harness);
    let body = harness.ok_get("/plan/block");

    let race = &body["race"];
    assert!(!race.is_null(), "the block holds a race");
    assert_eq!(race["date"], "2026-05-24");
    assert_eq!(race["label"], "10K");
    assert_eq!(race["distance"]["text"], "10 km");
    assert!(body["race_unavailable"].is_null());

    // And the week that holds it says so.
    assert_eq!(body["weeks"][2]["race"], true);
    assert_eq!(body["weeks"][1]["race"], false);
}

#[test]
fn a_block_with_no_race_says_why() {
    let harness = Harness::empty("plan-block-no-race");
    write_block(&harness);
    let body = harness.ok_get("/plan/block");

    assert!(body["race"].is_null(), "the block holds no race");
    // The missing value is named with its reason.
    let reason = body["race_unavailable"].as_str().expect("a reason");
    assert!(
        reason.contains("no race"),
        "the reason says what is missing"
    );
}

#[test]
fn a_block_with_no_plan_is_an_empty_block() {
    let harness = Harness::empty("plan-block-empty");
    let body = harness.ok_get("/plan/block");

    assert_eq!(body["weeks"].as_array().expect("the weeks").len(), 0);
    assert!(body["block"]["start_date"].is_null());
    assert!(body["block"]["end_date"].is_null());
}

#[test]
fn the_answer_is_the_body() {
    let harness = Harness::empty("plan-block-body");
    write_block(&harness);
    let body: Value = harness.ok_get("/plan/block");

    // The answer is the body: no envelope, no wrapper.
    assert!(body["weeks"].is_array());
    assert!(body.get("data").is_none());
}
