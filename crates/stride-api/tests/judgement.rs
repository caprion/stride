//! The run against the plan's own target for the day.
//!
//! The route that answers with the judgement: the marker, the checks, the
//! commentary and the missing values.
//!
//! **A judgement is a set of facts, not a mark.** Every test here reads
//! the answer twice: once for the shape it carries, and once for the words
//! it does not carry.

// The tests are allowed to panic and to expect: they are a separate crate,
// not a `#[cfg(test)]` module, so the lint configuration does not reach them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use serde_json::Value;
use stride_core::plan::{RepShape, SessionShape};
use stride_store::NewPlanSession;

use common::{instant, TODAY};

/// The keys of an answer, sorted, against the keys the contract names.
fn assert_keys(value: &Value, expected: &[&str], where_: &str) {
    let mut expected: Vec<String> = expected.iter().map(|key| key.to_string()).collect();
    expected.sort();
    assert_eq!(
        common::keys(value),
        expected,
        "the shape of {where_} is not the shape the contract names"
    );
}

/// A session of a plan: the day, the kind, the target and the shape.
fn session(
    block_id: i64,
    date: &str,
    kind: &str,
    target_m: Option<f64>,
    shape: Option<SessionShape>,
) -> NewPlanSession {
    NewPlanSession {
        block_id,
        date: date.to_string(),
        session_type: kind.to_string(),
        title: None,
        details: None,
        target_distance_m: target_m,
        pace_low_s_km: None,
        pace_high_s_km: None,
        shape,
        week_phase: None,
        training: None,
    }
}

#[test]
fn the_judgement_carries_the_marker_the_checks_and_the_commentary() {
    let harness = common::Harness::empty("judgement-shape");
    harness.write_race(common::race());
    harness.write_zone_model(common::zone_model());
    let block = harness.write_plan_block("the 10K block", "prescribed", "2026-05-11");
    harness.write_plan_session(session(
        block,
        "2026-05-12",
        "quality",
        Some(12_000.0),
        None,
    ));
    let id = harness.write_run(common::run(
        "a-quality-run",
        "2026-05-12",
        12_800.0,
        5_700.0,
    ));

    let body = harness.ok_get(&format!("/activities/{id}/judgement"));
    assert_keys(
        &body,
        &[
            "activity_id",
            "checks",
            "commentary",
            "generated_at",
            "local_date",
            "marker",
            "missing",
            "session",
            "state",
        ],
        "/activities/{id}/judgement",
    );

    assert_eq!(body["state"].as_str(), Some("judged"));
    assert_eq!(body["local_date"].as_str(), Some("2026-05-12"));

    // The plan's session for the run's day.
    let planned = &body["session"];
    assert_eq!(planned["date"].as_str(), Some("2026-05-12"));
    assert_eq!(planned["kind"].as_str(), Some("quality"));
    assert_eq!(planned["target"]["text"].as_str(), Some("12 km"));

    // The marker: the check the answer leads with.
    let marker = &body["marker"];
    assert_eq!(marker["what"].as_str(), Some("the session's distance"));
    assert_eq!(marker["range"].as_str(), Some("the plan's 12 km target"));
    assert_eq!(marker["actual"].as_str(), Some("12.8 km"));
    assert_eq!(marker["position"].as_str(), Some("above"));
    assert!(!marker["cite"].as_str().unwrap_or_default().is_empty());

    // The checks carry the same shape.
    let checks = body["checks"].as_array().expect("the checks");
    assert!(!checks.is_empty());
    for check in checks {
        assert!(check["what"].is_string());
        assert!(check["range"].is_string());
        assert!(check["actual"].is_string());
        assert!(check["position"].is_string());
        assert!(check["cite"].is_string());
    }

    // The commentary: one line per lens, each naming where it is printed.
    let commentary = body["commentary"].as_array().expect("the commentary");
    assert!(!commentary.is_empty());
    for line in commentary {
        assert!(line["lens"].is_string());
        assert!(!line["sentence"].as_str().unwrap_or_default().is_empty());
        assert!(!line["cite"].as_str().unwrap_or_default().is_empty());
    }
}

#[test]
fn the_easy_day_cap_is_read_on_an_easy_day() {
    let harness = common::Harness::empty("judgement-cap");
    harness.write_race(common::race());
    harness.write_zone_model(common::zone_model());
    let block = harness.write_plan_block("the 10K block", "prescribed", "2026-05-11");
    harness.write_plan_session(session(block, "2026-05-12", "easy", Some(8_000.0), None));
    let id = harness.write_run(common::run("an-easy-run", "2026-05-12", 8_000.0, 2_880.0));

    let body = harness.ok_get(&format!("/activities/{id}/judgement"));
    let checks = body["checks"].as_array().expect("the checks");
    let cap = checks
        .iter()
        .find(|check| check["what"] == "the easy-day cap")
        .expect("the cap check");
    // 70 % of the watch's own maximum of 183.
    assert_eq!(cap["range"].as_str(), Some("below 128 bpm"));
    assert_eq!(cap["actual"].as_str(), Some("148 bpm"));
    assert_eq!(cap["position"].as_str(), Some("above"));
    assert_eq!(cap["cite"].as_str(), Some("Norwegian Singles §1.3"));
}

#[test]
fn a_run_without_the_watch_s_steps_says_why() {
    let harness = common::Harness::empty("judgement-steps");
    harness.write_race(common::race());
    harness.write_zone_model(common::zone_model());
    let block = harness.write_plan_block("the 10K block", "prescribed", "2026-05-11");
    harness.write_plan_session(session(
        block,
        "2026-05-12",
        "quality",
        Some(12_000.0),
        Some(SessionShape::Reps(RepShape {
            reps: 5,
            duration_s: 180,
            recovery_s: Some(60),
            anchor: None,
        })),
    ));
    let id = harness.write_run(common::run(
        "a-quality-run",
        "2026-05-12",
        12_800.0,
        5_700.0,
    ));

    let body = harness.ok_get(&format!("/activities/{id}/judgement"));
    let missing = body["missing"].as_array().expect("the missing");
    assert!(
        missing.iter().any(|reason| reason
            .as_str()
            .unwrap_or_default()
            .contains("workout steps")),
        "the answer says why the repetitions are not there: {missing:?}"
    );
    // The guide's own row for the plan's repetition length is printed
    // either way: the row is the guide's, not the run's.
    let commentary = body["commentary"].as_array().expect("the commentary");
    assert!(commentary.iter().any(|line| {
        line["lens"] == "guide"
            && line["sentence"]
                .as_str()
                .unwrap_or_default()
                .contains("3 min")
    }));
}

#[test]
fn a_day_the_plan_says_nothing_about_is_not_a_judgement() {
    let harness = common::Harness::empty("judgement-no-session");
    harness.write_race(common::race());
    harness.write_zone_model(common::zone_model());
    let block = harness.write_plan_block("the 10K block", "prescribed", "2026-05-11");
    harness.write_plan_session(session(block, "2026-05-11", "easy", Some(8_000.0), None));
    let id = harness.write_run(common::run("a-run", "2026-05-12", 8_000.0, 2_880.0));

    let body = harness.ok_get(&format!("/activities/{id}/judgement"));
    assert_eq!(body["state"].as_str(), Some("no_session"));
    assert!(body["marker"].is_null());
    assert!(body["checks"].as_array().expect("the checks").is_empty());
    let missing = body["missing"].as_array().expect("the missing");
    assert!(!missing.is_empty());
}

#[test]
fn the_athlete_s_own_split_is_printed_beside_the_model_s_own() {
    let harness = common::Harness::empty("judgement-split");
    harness.write_race(common::race());
    harness.write_zone_model(common::zone_model());
    let block = harness.write_plan_block("the 10K block", "prescribed", "2026-05-11");
    harness.write_plan_session(session(block, "2026-05-12", "easy", Some(8_000.0), None));
    // The run's own file: the heart-rate samples the zone time is
    // measured from.
    let id = harness.write_run(common::run_with_fit(
        "an-easy-run",
        "2026-05-12",
        "real_garmin_run.fit",
    ));

    let body = harness.ok_get(&format!("/activities/{id}/judgement"));
    let commentary = body["commentary"].as_array().expect("the commentary");
    // The athlete's own split, in their own bands.
    let own = commentary
        .iter()
        .find(|line| {
            line["sentence"]
                .as_str()
                .unwrap_or_default()
                .contains("the week's running time")
        })
        .expect("the athlete's own split");
    assert!(own["sentence"].as_str().unwrap_or_default().contains("Z1"));
    // The model's own split, with the book's own citation.
    let model = commentary
        .iter()
        .find(|line| line["cite"] == "Norwegian Method, ch. 6 (p. 61)")
        .expect("the model's own split");
    assert!(model["sentence"]
        .as_str()
        .unwrap_or_default()
        .contains("zone 3"));
}

#[test]
fn a_run_that_is_not_there_is_not_found() {
    let harness = common::Harness::empty("judgement-missing-run");
    let answer = harness
        .router
        .call("GET", "/activities/999/judgement", None);
    assert_eq!(answer.status, 404);
}

#[test]
fn the_answer_carries_no_verdict_and_no_advice() {
    let harness = common::Harness::empty("judgement-voice");
    harness.write_race(common::race());
    harness.write_zone_model(common::zone_model());
    let block = harness.write_plan_block("the 10K block", "prescribed", "2026-05-11");
    harness.write_plan_session(session(block, "2026-05-12", "easy", Some(8_000.0), None));
    let id = harness.write_run(common::run("an-easy-run", "2026-05-12", 9_000.0, 3_000.0));

    let body = harness.ok_get(&format!("/activities/{id}/judgement"));
    let banned = [
        "should",
        "must",
        "recommended",
        "missed",
        "good",
        "bad",
        "poor",
        "behind",
        "red",
        "readiness",
        "not recovered",
        "you are ready",
    ];
    let mut texts: Vec<String> = Vec::new();
    for check in body["checks"].as_array().expect("the checks") {
        texts.push(check["what"].as_str().unwrap_or_default().to_string());
        texts.push(check["range"].as_str().unwrap_or_default().to_string());
        texts.push(check["actual"].as_str().unwrap_or_default().to_string());
        texts.push(check["cite"].as_str().unwrap_or_default().to_string());
    }
    for line in body["commentary"].as_array().expect("the commentary") {
        texts.push(line["sentence"].as_str().unwrap_or_default().to_string());
    }
    for reason in body["missing"].as_array().expect("the missing") {
        texts.push(reason.as_str().unwrap_or_default().to_string());
    }
    for text in texts {
        let lower = text.to_lowercase();
        for word in banned {
            assert!(
                !lower.contains(word),
                "the answer carries the word {word}: {text}"
            );
        }
    }
}

#[test]
fn the_week_is_read_against_the_plan_s_week() {
    let harness = common::Harness::empty("judgement-week");
    harness.write_race(common::race());
    harness.write_zone_model(common::zone_model());
    let block = harness.write_plan_block("the 10K block", "prescribed", "2026-05-11");
    harness.write_plan_session(session(block, "2026-05-11", "easy", Some(8_000.0), None));
    harness.write_plan_session(session(
        block,
        "2026-05-12",
        "quality",
        Some(12_000.0),
        None,
    ));
    let id = harness.write_run(common::run(
        "a-quality-run",
        "2026-05-12",
        12_800.0,
        5_700.0,
    ));

    let body = harness.ok_get(&format!("/activities/{id}/judgement"));
    let checks = body["checks"].as_array().expect("the checks");
    let week = checks
        .iter()
        .find(|check| check["what"] == "the week's distance")
        .expect("the week's check");
    // The plan asked for 20 km over the two days that have gone; 12.8 km
    // were run.
    assert_eq!(week["range"].as_str(), Some("the plan's 20 km"));
    assert_eq!(week["actual"].as_str(), Some("12.8 km"));
    assert_eq!(week["position"].as_str(), Some("below"));
    // The week's check is never the marker.
    assert_ne!(body["marker"]["what"].as_str(), Some("the week's distance"));
    // The day that has not gone is not counted.
    let _ = instant();
    let _ = TODAY;
}
