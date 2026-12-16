//! What kind of run a run was.
//!
//! The route that answers with the classification: the role, the sublabel,
//! the confidence, the evidence and the checks — the five things a decision
//! carries — and the week the decision was read in.
//!
//! The role is **computed on read**: it is a function of the run *and* the
//! week the run sits in, so the same run is a long run in one week and an
//! easy run in another. Nothing about it is stored.

// The tests are allowed to panic and to expect: they are a separate crate,
// not a `#[cfg(test)]` module, so the lint configuration does not reach them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use serde_json::Value;

/// The keys of an answer, sorted, against the keys the shape names.
fn assert_keys(value: &Value, expected: &[&str], where_: &str) {
    let mut expected: Vec<String> = expected.iter().map(|key| key.to_string()).collect();
    expected.sort();
    assert_eq!(
        common::keys(value),
        expected,
        "the shape of {where_} is not the shape the contract names"
    );
}

/// A run of the athlete's own, in the week the tests read.
fn run_of(id: &str, distance_m: f64, moving_time_s: f64) -> stride_store::NewActivity {
    common::run(id, "2026-05-11", distance_m, moving_time_s)
}

#[test]
fn the_classification_carries_the_five_things_a_decision_carries() {
    let harness = common::Harness::empty("classification-shape");
    harness.write_race(common::race());
    harness.write_zone_model(common::zone_model());
    let id = harness.write_run(run_of("a-run", 12_000.0, 4_200.0));
    // The week holds another run, so the long-run rule can read the week.
    harness.write_run(run_of("another-run", 5_000.0, 1_800.0));

    let body = harness.ok_get(&format!("/activities/{id}/classification"));
    assert_keys(
        &body,
        &[
            "activity_id",
            "checks",
            "confidence",
            "evidence",
            "generated_at",
            "local_date",
            "missing",
            "reading",
            "role",
            "role_label",
            "rule",
            "source",
            "sources",
            "sublabel",
            "week",
        ],
        "/activities/{id}/classification",
    );

    // The role, the sublabel, the confidence, the evidence and the checks.
    assert_eq!(body["role"].as_str(), Some("long"));
    // The core's own words for the role, beside the key.
    assert_eq!(body["role_label"].as_str(), Some("a long run"));
    assert_eq!(body["rule"].as_str(), Some("long"));
    assert_eq!(body["confidence"].as_str(), Some("high"));
    assert!(body["sublabel"].is_null());
    let evidence = body["evidence"].as_array().expect("the evidence");
    assert!(!evidence.is_empty(), "the decision says why");
    let checks = body["checks"].as_array().expect("the checks");
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0]["what"].as_str(), Some("Long run average HR"));
    assert!(
        checks[0]["cite"]
            .as_str()
            .is_some_and(|cite| !cite.is_empty()),
        "a check names where its band comes from"
    );

    // The week the decision was read in.
    let week = &body["week"];
    assert_eq!(week["from"].as_str(), Some("2026-05-11"));
    assert_eq!(week["to"].as_str(), Some("2026-05-17"));
    assert_eq!(week["runs"].as_u64(), Some(2));
    assert_eq!(week["distance"]["raw"].as_u64(), Some(17_000));
    assert_eq!(week["longest"]["raw"].as_u64(), Some(12_000));
    assert!(!week["line"].as_str().unwrap_or_default().is_empty());
}

#[test]
fn the_run_s_own_file_is_read_for_its_samples_and_laps() {
    let harness = common::Harness::empty("classification-file");
    harness.write_race(common::race());
    harness.write_zone_model(common::zone_model());
    let mut activity = common::run("a-run-with-a-file", "2026-05-11", 1_920.0, 600.0);
    activity.avg_hr = Some(143.0);
    activity.fit_blob = common::corpus_fit("real_garmin_run.fit");
    let id = harness.write_run(activity);

    let body = harness.ok_get(&format!("/activities/{id}/classification"));
    assert_eq!(body["role"].as_str(), Some("easy"));
    // The pace is the run's own: 1 920 m in 600 s is 5:12 /km.
    let evidence = body["evidence"].as_array().expect("the evidence");
    assert!(
        evidence
            .iter()
            .any(|line| line.as_str().unwrap_or_default().contains("5:12")),
        "the evidence reads the run's own pace: {evidence:?}"
    );
    // The check is measured against the athlete's own band.
    let checks = body["checks"].as_array().expect("the checks");
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0]["actual"].as_str(), Some("143 bpm"));
    assert_eq!(checks[0]["position"].as_str(), Some("inside"));
    assert!(
        checks[0]["range"]
            .as_str()
            .unwrap_or_default()
            .contains("% of max"),
        "the check names the band: {:?}",
        checks[0]["range"]
    );
}

#[test]
fn a_run_with_no_ladder_is_still_classified_and_says_so() {
    let harness = common::Harness::empty("classification-no-ladder");
    let id = harness.write_run(run_of("a-run-without-a-ladder", 10_000.0, 3_000.0));

    let body = harness.ok_get(&format!("/activities/{id}/classification"));
    // The run is classified: the rules that read the ladder say so, and
    // nothing is guessed.
    assert_eq!(body["role"].as_str(), Some("easy"));
    assert_eq!(body["confidence"].as_str(), Some("low"));
    assert!(
        body["source"].is_null(),
        "there is no source line when there is nothing to read against"
    );
    let missing = body["missing"].as_array().expect("the missing reasons");
    assert_eq!(missing.len(), 2, "the reasons are named: {missing:?}");
    assert!(
        missing
            .iter()
            .any(|reason| reason.as_str().unwrap_or_default().contains("race")),
        "the race is named: {missing:?}"
    );
    assert!(
        missing
            .iter()
            .any(|reason| reason.as_str().unwrap_or_default().contains("maximum")),
        "the maximum heart rate is named: {missing:?}"
    );
}

#[test]
fn the_role_is_read_from_the_week_the_run_sits_in_and_never_stored() {
    let harness = common::Harness::empty("classification-week");
    harness.write_race(common::race());
    harness.write_zone_model(common::zone_model());

    // A long run and a short one, in the same week.
    let long = harness.write_run(run_of("a-long-run", 12_000.0, 4_200.0));
    let short = harness.write_run(run_of("a-short-run", 5_000.0, 1_800.0));

    // The long one is the longest of its week: it is the week's long run.
    let body = harness.ok_get(&format!("/activities/{long}/classification"));
    assert_eq!(body["role"].as_str(), Some("long"));
    // The core's own words for the role, beside the key.
    assert_eq!(body["role_label"].as_str(), Some("a long run"));
    assert_eq!(body["week"]["runs"].as_u64(), Some(2));

    // The short one is not: it is the rest of the week.
    let body = harness.ok_get(&format!("/activities/{short}/classification"));
    assert_eq!(body["role"].as_str(), Some("easy"));

    // A longer run in the same week changes the first run's role: the role
    // is a function of the run *and* the week, so it is computed on read.
    harness.write_run(run_of("a-longer-run", 20_000.0, 5_400.0));
    let body = harness.ok_get(&format!("/activities/{long}/classification"));
    assert_eq!(body["role"].as_str(), Some("easy"));
    assert_eq!(body["week"]["runs"].as_u64(), Some(3));
}

#[test]
fn the_laps_are_read_with_the_file_s_own_bounds() {
    // The run is read once, for every reader of the classifier: the route
    // and the plan's week. A lap begins where the lap before it ended, and
    // the file's lap bounds are where the laps end.
    let harness = common::Harness::empty("classification-laps");
    let mut activity = common::run("a-run-with-a-file", "2026-05-11", 1_920.0, 600.0);
    activity.fit_blob = common::corpus_fit("real_garmin_run.fit");
    let id = harness.write_run(activity);
    let run = harness
        .store
        .activity(id)
        .ok()
        .flatten()
        .expect("the run is stored")
        .summary();

    let facts = stride_api::classify::run_facts(&harness.api, &run);
    assert_eq!(facts.laps.len(), 3);
    assert_eq!(facts.laps[0].start_s, 0.0);
    assert_eq!(facts.laps[1].start_s, 195.0);
    assert_eq!(facts.laps[2].start_s, 391.0);
    assert_eq!(facts.laps[0].distance_m, 620.8);
    assert_eq!(facts.samples.len(), 160);
    assert_eq!(facts.distance_m, 1_920.0);
}

#[test]
fn a_workout_the_watch_recorded_is_a_structured_workout() {
    // The file carries a workout: a lap, and the step the watch recorded
    // for it. **No file of the frozen corpus carries one**, so the file is
    // written here, at run time, and read with the rig's own decoder.
    let harness = common::Harness::empty("classification-workout");
    harness.write_race(common::race());
    harness.write_zone_model(common::zone_model());
    let mut activity = common::run("a-run-with-a-workout", "2026-05-11", 400.0, 100.0);
    activity.fit_blob = stride_testkit::fit_workout::write(
        &[stride_testkit::fit_workout::WorkoutStep {
            text: "Race goal pace.".to_owned(),
            // Active.
            intensity: 0,
            // A speed target.
            target_type: 0,
            target_low: 2_700,
            target_high: 2_900,
        }],
        &[stride_testkit::fit_workout::WorkoutLap {
            step: Some(0),
            distance_m: 400,
            duration_s: 100,
        }],
    );
    let id = harness.write_run(activity);

    let body = harness.ok_get(&format!("/activities/{id}/classification"));
    assert_eq!(body["rule"].as_str(), Some("workout_steps"));
    assert_eq!(body["role"].as_str(), Some("quality"));
}

#[test]
fn a_run_that_is_not_there_is_not_answered() {
    let harness = common::Harness::empty("classification-missing-run");
    let answer = harness
        .router
        .call("GET", "/activities/9999/classification", None);
    assert_eq!(answer.status, 404);
    assert_eq!(answer.body["code"], "not_found");
}
