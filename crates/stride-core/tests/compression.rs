//! The compression reading: the arithmetic the reading reports.
//!
//! **Synthetic races, and nothing else.** Every race here is one the rig
//! invented: a distance, a time and a day. No real route, no real name and
//! no real result is in this file.
//!
//! The cases are the reading's own: the prediction and the difference, the
//! share of the maximum each race held, the drop, and every way the
//! reading can have no numbers.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use stride_core::compression::{self, Missing};
use stride_core::date::Date;
use stride_core::training_paces::Race;
use stride_core::vo2;

/// A race the rig invented: a distance, a time and a day.
fn race(distance_m: f64, time_s: f64, day: &str) -> Race {
    Race::new(distance_m, time_s, Date::parse(day).expect("a date"))
}

/// The athlete's own two races: a 10K in 48:00 and a half marathon in
/// 1:47:30, five weeks apart.
fn the_athlete() -> Vec<Race> {
    vec![
        race(vo2::HALF_MARATHON, 6_450.0, "2026-04-19"),
        race(vo2::TEN_K, 2_880.0, "2026-03-14"),
    ]
}

#[test]
fn the_prediction_is_the_chains_own_inversion_of_the_short_race() {
    let reading = compression::reading(&the_athlete(), Some(vo2::HALF_MARATHON));
    let short = reading.short.expect("a short race");
    let long = reading.long.expect("a long race");

    // The short race is the 10K and the long race is the half marathon.
    assert_eq!(short.distance_m, vo2::TEN_K);
    assert_eq!(long.distance_m, vo2::HALF_MARATHON);
    assert_eq!(short.date.to_iso(), "2026-03-14");
    assert_eq!(long.date.to_iso(), "2026-04-19");

    // The prediction is the chain's own inversion at the short race's
    // fitness number, read at the long race's distance.
    let own = vo2::time_for_vdot(short.vdot, vo2::HALF_MARATHON).expect("a time");
    let predicted = reading.predicted_time_s.expect("a prediction");
    assert!(
        (predicted - own).abs() < 1e-9,
        "the prediction was {predicted}"
    );

    // And the prediction is the short race read back: the chain reads the
    // entered race exactly.
    assert!((vo2::time_for_vdot(short.vdot, vo2::TEN_K).expect("a time") - 2_880.0).abs() < 0.01);

    // The predicted pace is the prediction over the long race's distance.
    let pace = reading.predicted_pace_s_per_km.expect("a pace");
    assert!((pace - predicted / (vo2::HALF_MARATHON / 1_000.0)).abs() < 1e-9);
}

#[test]
fn the_gap_is_the_prediction_against_what_happened() {
    let reading = compression::reading(&the_athlete(), Some(vo2::HALF_MARATHON));
    let predicted = reading.predicted_time_s.expect("a prediction");
    let gap = reading.gap_s.expect("a gap");

    // The athlete ran 1:47:30 and the 10K predicted 1:46:25: the gap is
    // negative, and it is the prediction less what happened.
    assert!((gap - (predicted - 6_450.0)).abs() < 1e-9);
    assert!(gap < 0.0, "the gap was {gap}");
    assert!(
        (gap + 64.613_088_026_064_36).abs() < 1e-6,
        "the gap was {gap}"
    );

    // And the same gap per kilometre of the long race.
    let per_km = reading.gap_s_per_km.expect("a gap per kilometre");
    assert!((per_km - gap / (vo2::HALF_MARATHON / 1_000.0)).abs() < 1e-9);
    assert!(
        (per_km + 3.062_594_526_653_127_6).abs() < 1e-6,
        "the gap was {per_km}"
    );
}

#[test]
fn each_race_held_the_share_the_relation_gives_its_own_duration() {
    let reading = compression::reading(&the_athlete(), Some(vo2::HALF_MARATHON));
    let short = reading.short.expect("a short race");
    let long = reading.long.expect("a long race");

    // The 10K's 48 minutes and the half's 107 and a half minutes.
    assert!(
        (short.percent_max - vo2::percent_max_at(48.0)).abs() < 1e-12,
        "the short race held {}",
        short.percent_max
    );
    assert!(
        (long.percent_max - vo2::percent_max_at(107.5)).abs() < 1e-12,
        "the long race held {}",
        long.percent_max
    );
    // The shorter race holds more of the maximum.
    assert!(short.percent_max > long.percent_max);
}

#[test]
fn the_drop_is_the_two_fitness_numbers() {
    let reading = compression::reading(&the_athlete(), Some(vo2::HALF_MARATHON));
    let short = reading.short.expect("a short race");
    let long = reading.long.expect("a long race");
    let drop = reading.drop_vdot.expect("a drop");

    assert!((drop - (short.vdot - long.vdot)).abs() < 1e-12);
    // The chain's own numbers: the 10K reads 41.97 and the half 41.48.
    assert!(
        (short.vdot - 41.971_7).abs() < 0.001,
        "the short race read {}",
        short.vdot
    );
    assert!(
        (long.vdot - 41.481_6).abs() < 0.001,
        "the long race read {}",
        long.vdot
    );
    assert!(
        (drop - 0.490_031_934_300_496_63).abs() < 1e-9,
        "the drop was {drop}"
    );
}

#[test]
fn the_reading_says_what_it_is_in_the_core_s_own_words() {
    let reading = compression::reading(&the_athlete(), Some(vo2::HALF_MARATHON));
    let lines = reading.lines();
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[0], "your 10K predicts 1:46:25 for the half marathon");
    assert_eq!(lines[1], "you ran 65 s slower than that");
    assert_eq!(
        lines[2],
        "your 10K held 90.3 % of your maximum; your half marathon held 84.8 %"
    );
    assert_eq!(
        lines[3],
        "your 10K carries 0.5 VDOT points more than your half marathon"
    );
    for line in &lines {
        assert!(!line.contains('{'), "the line carries a hole: {line}");
    }
}

#[test]
fn the_reading_names_no_zone_no_band_and_no_verdict() {
    let reading = compression::reading(&the_athlete(), Some(vo2::HALF_MARATHON));
    let mut words = reading.lines().join(" ").to_lowercase();
    words.push(' ');
    words.push_str(&reading.reason().unwrap_or_default().to_lowercase());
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
        "you should",
        "excellent",
        "elite",
    ] {
        assert!(
            !words.contains(banned),
            "the reading says {banned}: {words}"
        );
    }
}

#[test]
fn a_race_with_no_time_is_not_a_race() {
    let races = vec![
        race(vo2::HALF_MARATHON, 6_450.0, "2026-04-19"),
        race(vo2::TEN_K, 0.0, "2026-03-14"),
    ];
    let reading = compression::reading(&races, Some(vo2::HALF_MARATHON));
    assert_eq!(reading.missing, Some(Missing::NoShortRaceTime));
    assert!(reading.short.is_none());
    assert!(reading.predicted_time_s.is_none());
    assert!(reading.gap_s.is_none());
    assert!(reading.drop_vdot.is_none());
    // And the reason is the core's own words.
    let reason = reading.reason().expect("a reason");
    assert!(reason.contains("no time"), "the reason was {reason}");
}

#[test]
fn a_race_at_the_goal_distance_with_no_time_says_so() {
    let races = vec![
        race(vo2::HALF_MARATHON, 0.0, "2026-04-19"),
        race(vo2::TEN_K, 2_880.0, "2026-03-14"),
    ];
    let reading = compression::reading(&races, Some(vo2::HALF_MARATHON));
    assert_eq!(reading.missing, Some(Missing::NoGoalRaceTime));
    assert!(reading.long.is_none());
}

#[test]
fn a_store_with_one_race_has_no_reading() {
    let races = vec![race(vo2::HALF_MARATHON, 6_450.0, "2026-04-19")];
    let reading = compression::reading(&races, Some(vo2::HALF_MARATHON));
    assert_eq!(reading.missing, Some(Missing::NoShortRace));
    assert!(reading.lines().is_empty());
    assert!(reading.reason().is_some());
}

#[test]
fn a_store_with_no_race_at_the_goal_distance_has_no_reading() {
    let races = vec![race(vo2::TEN_K, 2_880.0, "2026-03-14")];
    let reading = compression::reading(&races, Some(vo2::HALF_MARATHON));
    assert_eq!(reading.missing, Some(Missing::NoGoalRace));
}

#[test]
fn no_goal_distance_has_no_reading() {
    let reading = compression::reading(&the_athlete(), None);
    assert_eq!(reading.missing, Some(Missing::NoGoalDistance));
    assert!(reading.reason().is_some());
}

#[test]
fn two_races_more_than_two_years_apart_are_not_compared() {
    let races = vec![
        race(vo2::HALF_MARATHON, 6_450.0, "2026-04-19"),
        race(vo2::TEN_K, 2_880.0, "2023-03-14"),
    ];
    let reading = compression::reading(&races, Some(vo2::HALF_MARATHON));
    assert_eq!(reading.missing, Some(Missing::TooFarApart));
    // The two races are still named, and no number is invented.
    assert!(reading.short.is_some());
    assert!(reading.long.is_some());
    assert!(reading.gap_s.is_none());
    assert!(reading.drop_vdot.is_none());
}

#[test]
fn two_races_within_two_years_are_compared() {
    let races = vec![
        race(vo2::HALF_MARATHON, 6_450.0, "2026-04-19"),
        race(vo2::TEN_K, 2_880.0, "2024-06-14"),
    ];
    let reading = compression::reading(&races, Some(vo2::HALF_MARATHON));
    assert_eq!(reading.missing, None);
    assert!(reading.gap_s.is_some());
    assert!(reading.drop_vdot.is_some());
}

#[test]
fn a_race_the_athlete_ran_twice_is_read_at_the_one_the_chain_reads_highest() {
    // Two 10Ks: the slower one and the faster one. The faster one is the
    // short race, because the chain reads it the higher fitness number.
    let races = vec![
        race(vo2::HALF_MARATHON, 6_450.0, "2026-04-19"),
        race(vo2::TEN_K, 2_880.0, "2026-03-14"),
        race(vo2::TEN_K, 2_820.0, "2026-02-14"),
    ];
    let reading = compression::reading(&races, Some(vo2::HALF_MARATHON));
    let short = reading.short.expect("a short race");
    let faster = vo2::effort_from_race(vo2::TEN_K, 2_820.0).expect("an effort");
    assert!((short.vdot - faster.vdot).abs() < 1e-9);
    assert_eq!(short.date.to_iso(), "2026-02-14");
}

#[test]
fn two_races_that_read_the_same_are_the_same_time_to_the_second() {
    // The half marathon at the very time the 10K's fitness number
    // predicts: the chain reads the race back, so the gap is nothing and
    // the drop is nothing.
    let vdot = vo2::effort_from_race(vo2::TEN_K, 2_880.0)
        .expect("an effort")
        .vdot;
    let time = vo2::time_for_vdot(vdot, vo2::HALF_MARATHON).expect("a time");
    let races = vec![
        race(vo2::HALF_MARATHON, time, "2026-04-19"),
        race(vo2::TEN_K, 2_880.0, "2026-03-14"),
    ];
    let reading = compression::reading(&races, Some(vo2::HALF_MARATHON));

    let gap = reading.gap_s.expect("a gap");
    assert!(gap.abs() < 1e-6, "the gap was {gap}");
    let drop = reading.drop_vdot.expect("a drop");
    assert!(drop.abs() < 1e-6, "the drop was {drop}");

    let lines = reading.lines();
    assert_eq!(lines[1], "you ran the predicted time to the second");
    assert_eq!(
        lines[3],
        "your 10K and your half marathon carry the same fitness number"
    );
}
