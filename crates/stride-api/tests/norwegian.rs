// The tests are allowed to panic and to expect: they are a separate crate,
// not a `#[cfg(test)]` module, so the lint configuration does not reach them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! The Norwegian Singles lens, on the paces route.
//!
//! **Two blocks that never touch.** The guide's rule is quoted with its
//! section; the athlete's own runs are counted under the guide's bands.
//! The lens never compares them, never issues a session, and never says
//! whether the result is high or low.

mod common;

use common::{run, Harness};
use serde_json::Value;
use stride_store::{NewHeartRateZoneModel, NewRaceObservation};

/// The zone model the athlete's watch was set to.
fn zone_model() -> NewHeartRateZoneModel {
    NewHeartRateZoneModel {
        sport: "DEFAULT".to_string(),
        training_method: "HR_MAX".to_string(),
        max_heart_rate: Some(183.0),
        zone1_floor: 115.0,
        zone2_floor: 128.0,
        zone3_floor: 143.0,
        zone4_floor: 159.0,
        zone5_floor: 165.0,
        read_at: common::instant(),
    }
}

/// The athlete's own race: a 10K in 41:36 on 12 October 2026.
fn race() -> NewRaceObservation {
    NewRaceObservation {
        distance_m: 10_000.0,
        time_s: 2_496.0,
        race_date: "2026-10-12".to_string(),
        label: "10K".to_string(),
        name: None,
        source: "typed".to_string(),
        entered_on: "2026-10-12".to_string(),
        updated_on: "2026-10-12".to_string(),
    }
}

/// The lens, as the answer carries it.
fn lens(body: &Value) -> &Value {
    &body["norwegian"]
}

/// The repetitions, as the answer carries them.
fn reps(body: &Value) -> &Vec<Value> {
    lens(body)["reps"].as_array().expect("the repetitions")
}

#[test]
fn the_lens_carries_the_guides_rule_with_its_sections() {
    let harness = Harness::empty("norwegian-rules");
    harness.write_zone_model(zone_model());
    harness.write_race(race());
    let body = harness.ok_get("/insights/paces");

    let rules = lens(&body)["rules"].as_array().expect("the rules");
    assert!(rules.len() >= 5);
    for rule in rules {
        assert!(rule["line"].is_string(), "a rule without its wording");
        let citation = rule["citation"].as_str().unwrap_or_default();
        assert!(
            citation.contains("Norwegian Singles"),
            "the citation was {citation:?}"
        );
    }
    // The rule about the pace is the guide's own sentence.
    let pace_rule = rules
        .iter()
        .find(|rule| rule["id"] == "norwegian.pace_guide")
        .expect("the pace rule");
    let line = pace_rule["line"].as_str().unwrap_or_default();
    assert!(
        line.contains("current fitness"),
        "the line was {line:?}, and it does not name the current fitness"
    );
}

#[test]
fn the_three_repetitions_carry_their_band_and_their_recovery() {
    let harness = Harness::empty("norwegian-reps");
    harness.write_zone_model(zone_model());
    harness.write_race(race());
    let body = harness.ok_get("/insights/paces");

    let reps = reps(&body);
    assert_eq!(reps.len(), 3);

    let durations: Vec<i64> = reps
        .iter()
        .map(|rep| rep["duration_minutes"].as_i64().unwrap_or_default())
        .collect();
    assert_eq!(durations, vec![3, 6, 10]);

    for rep in reps {
        // The band is the guide's anchor resolved for this athlete.
        assert!(rep["pace"]["value"].is_string());
        assert!(rep["pace"]["fast_s_per_km"].is_number());
        assert!(rep["pace"]["slow_s_per_km"].is_number());
        // The second model is beside it, never merged with it.
        assert!(rep["inversion"]["value"].is_string());
        // The recovery is the guide's own.
        assert!(rep["recovery"].is_string());
        // The anchor is the guide's wording.
        assert!(rep["anchor"].is_string());
    }

    // The band is the guide's two anchor paces, and the slow edge is never
    // the faster one.
    for rep in reps {
        let fast = rep["pace"]["fast_s_per_km"].as_f64().unwrap_or_default();
        let slow = rep["pace"]["slow_s_per_km"].as_f64().unwrap_or_default();
        assert!(fast <= slow, "the band's edges are the wrong way round");
    }
}

#[test]
fn the_lens_counts_the_window_s_own_runs_under_the_bands() {
    let harness = Harness::empty("norwegian-history");
    harness.write_zone_model(zone_model());
    harness.write_race(race());
    // A run inside the three-minute band, and a slow one.
    harness.write_run(run("inside", "2026-05-05", 10_000.0, 3_100.0));
    harness.write_run(run("slow", "2026-05-08", 10_000.0, 4_200.0));
    let body = harness.ok_get("/insights/paces");

    let reps = reps(&body);
    for rep in reps {
        let inside = rep["inside"].as_str().unwrap_or_default();
        assert!(
            inside.contains("of 2 runs"),
            "the sentence was {inside:?}, and it does not carry the sample"
        );
    }
    // The fastest run of the window is named.
    let fastest = lens(&body)["fastest"].as_str().unwrap_or_default();
    assert!(fastest.contains("fastest run of the window"));
}

#[test]
fn the_lens_without_a_race_says_why_it_has_no_value() {
    let harness = Harness::empty("norwegian-empty");
    let body = harness.ok_get("/insights/paces");

    // The guide's rule is still there: the method does not depend on the
    // athlete's race.
    assert!(!lens(&body)["rules"].as_array().unwrap().is_empty());
    // The repetitions are still there, each with no value and a reason.
    for rep in reps(&body) {
        assert!(rep["pace"]["value"].is_null());
        assert!(rep["pace"]["missing"].is_string());
    }
    let unavailable = lens(&body)["unavailable"].as_str().unwrap_or_default();
    assert!(
        unavailable.contains("race"),
        "the reason was {unavailable:?}, and it does not name the race"
    );
}

#[test]
fn the_lens_names_what_it_cannot_check() {
    let harness = Harness::empty("norwegian-caveats");
    harness.write_zone_model(zone_model());
    harness.write_race(race());
    let body = harness.ok_get("/insights/paces");

    let caveats = lens(&body)["caveats"].as_array().expect("the caveats");
    assert_eq!(caveats.len(), 3);
    let joined = caveats
        .iter()
        .map(|line| line.as_str().unwrap_or_default().to_string())
        .collect::<Vec<String>>()
        .join(" · ");
    assert!(joined.contains("lactate"));
    assert!(joined.contains("workout steps"));
}
