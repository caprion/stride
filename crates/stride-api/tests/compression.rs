//! The compression route: what a short race predicts at a long distance,
//! against what the long race did.
//!
//! **The athlete's own declared races.** The route reads the races the
//! athlete typed — nothing is detected from the training — and answers
//! with the two races, the prediction, the difference and the drop, in the
//! core's own words.
//!
//! The races here are synthetic: a distance, a time and a day that the rig
//! invented.

// The tests are allowed to panic and to expect: they are a separate crate,
// not a `#[cfg(test)]` module, so the lint configuration does not reach them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use stride_store::NewRaceObservation;

/// The athlete's own half marathon: the race the paces come from, and the
/// goal distance the reading is about.
fn half_marathon() -> NewRaceObservation {
    NewRaceObservation {
        distance_m: 21_097.5,
        time_s: 6_450.0,
        race_date: "2026-04-19".to_string(),
        label: "half marathon".to_string(),
        name: None,
        source: "typed".to_string(),
        entered_on: "2026-04-19".to_string(),
        updated_on: "2026-04-19".to_string(),
    }
}

/// The athlete's own 10K: the shorter race the reading is read from.
fn ten_k() -> NewRaceObservation {
    NewRaceObservation {
        distance_m: 10_000.0,
        time_s: 2_880.0,
        race_date: "2026-03-14".to_string(),
        label: "10K".to_string(),
        name: None,
        source: "typed".to_string(),
        entered_on: "2026-03-14".to_string(),
        updated_on: "2026-03-14".to_string(),
    }
}

/// The athlete's own two races.
fn seed(harness: &common::Harness) {
    harness.write_race(half_marathon());
    harness.write_race(ten_k());
}

#[test]
fn the_route_answers_with_the_two_races_and_the_prediction() {
    let harness = common::Harness::empty("compression");
    seed(&harness);

    let body = harness.ok_get("/insights/compression");

    // The two races the reading was read from.
    assert_eq!(body["short"]["label"].as_str(), Some("10K"));
    assert_eq!(body["short"]["time"]["text"].as_str(), Some("48:00"));
    assert_eq!(body["short"]["date"].as_str(), Some("2026-03-14"));
    assert_eq!(body["long"]["label"].as_str(), Some("half marathon"));
    assert_eq!(body["long"]["time"]["text"].as_str(), Some("1:47:30"));
    assert_eq!(body["long"]["date"].as_str(), Some("2026-04-19"));

    // What the short race predicts at the long distance.
    assert_eq!(body["predicted"]["time"]["text"].as_str(), Some("1:46:25"));
    assert_eq!(body["predicted"]["pace"]["text"].as_str(), Some("5:03 /km"));

    // The difference, in seconds and per kilometre.
    assert_eq!(body["gap"]["seconds"]["text"].as_str(), Some("−65 s"));
    assert_eq!(body["gap"]["s_per_km"]["text"].as_str(), Some("−3 s/km"));

    // The drop: the two races' fitness numbers, one against the other.
    assert_eq!(body["drop"]["text"].as_str(), Some("+0.5 VDOT points"));

    // And the reading's own sentences, in the core's words.
    let lines: Vec<String> = body["lines"]
        .as_array()
        .expect("the lines")
        .iter()
        .map(|line| line.as_str().unwrap_or_default().to_string())
        .collect();
    assert_eq!(
        lines,
        vec![
            "your 10K predicts 1:46:25 for the half marathon".to_string(),
            "you ran 65 s slower than that".to_string(),
            "your 10K held 90.3 % of your maximum; your half marathon held 84.8 %".to_string(),
            "your 10K carries 0.5 VDOT points more than your half marathon".to_string(),
        ]
    );

    // The reason there is no reading is absent: there is one.
    assert!(body["unavailable"].is_null());
}

#[test]
fn the_route_reads_the_athletes_own_races_and_nothing_else() {
    let harness = common::Harness::empty("compression-own");
    seed(&harness);
    // A run at the half-marathon distance, at a pace the athlete could
    // never hold: a run is not a race, and it is not read as one.
    harness.write_run(common::run(
        "a-run-at-the-goal-distance",
        "2026-05-03",
        21_097.5,
        7_200.0,
    ));

    let body = harness.ok_get("/insights/compression");

    // The long race is the one the athlete typed, and its own time.
    assert_eq!(body["long"]["time"]["text"].as_str(), Some("1:47:30"));
    // And the run is nowhere in the answer.
    assert_eq!(body["long"]["date"].as_str(), Some("2026-04-19"));
}

#[test]
fn a_store_with_one_race_has_no_reading_and_says_why() {
    let harness = common::Harness::empty("compression-one");
    harness.write_race(half_marathon());

    let body = harness.ok_get("/insights/compression");

    // The long race is there, and the numbers are not.
    assert_eq!(body["long"]["time"]["text"].as_str(), Some("1:47:30"));
    assert!(body["short"].is_null());
    assert!(body["predicted"].is_null());
    assert!(body["gap"].is_null());
    assert!(body["drop"].is_null());
    assert!(body["lines"].as_array().expect("the lines").is_empty());
    // And the reason is the core's own words.
    let reason = body["unavailable"].as_str().unwrap_or_default();
    assert!(
        reason.contains("no race below the goal distance"),
        "the reason was {reason}"
    );
}

#[test]
fn a_store_with_no_race_at_all_has_no_reading_and_says_why() {
    let harness = common::Harness::empty("compression-none");

    let body = harness.ok_get("/insights/compression");

    assert!(body["short"].is_null());
    assert!(body["long"].is_null());
    assert!(body["predicted"].is_null());
    let reason = body["unavailable"].as_str().unwrap_or_default();
    assert!(
        reason.contains("no goal distance"),
        "the reason was {reason}"
    );
}

#[test]
fn the_route_never_names_a_zone_a_band_or_another_athlete() {
    let harness = common::Harness::empty("compression-words");
    seed(&harness);

    let body = harness.ok_get("/insights/compression");

    let words = body.to_string().to_lowercase();
    for banned in [
        "zone",
        "lt1",
        "lt2",
        "vvo2",
        "compression",
        "threshold",
        "lactate",
        "speed demon",
        "rising",
        "flat",
        "typical",
        "elite",
    ] {
        assert!(!words.contains(banned), "the answer says {banned}: {words}");
    }
}
