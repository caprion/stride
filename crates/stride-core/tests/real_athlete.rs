//! The **real athlete** — the anchor every surface is now built on.
//!
//! The canonical athlete of `exploration/athlete.js` used to be a fiction: a
//! 10K in 41:36 and a maximum heart rate of 183. The athlete who owns these
//! runs is slower and has a higher maximum, and every number the surfaces
//! show has to be computed from **their own** facts:
//!
//! | the fact | where it comes from |
//! |---|---|
//! | the anchor race — a 10K in 55:30 on 29 Nov 2026 | the athlete's own typed race |
//! | the goal — a 10K | the athlete's own goal setting |
//! | the maximum heart rate — 197 bpm | the watch's own zone model, read 25 Nov 2026 |
//! | the resting heart rate — 59 bpm | the athlete's own daily readings |
//!
//! Every derived number below is computed by the core's own functions: the
//! fitness number and the equivalents by [`vo2`], the ladder and its rungs by
//! [`training_paces`], the threshold candidates by [`threshold`], and the
//! declared bands by [`heart_rates`]. Nothing here is a number written down
//! by hand, and nothing here describes a second athlete.
//!
//! The test prints what it computes, so the record and the prototypes can be
//! written from the engine's own output rather than from arithmetic:
//!
//! ```text
//! cargo test -p stride-core --test real_athlete -- --nocapture
//! ```
//!
//! The one number this file cannot recompute is the field test's estimate:
//! the rule reads the athlete's own samples, and those samples are their
//! data and stay out of this tree. The estimate is pinned below, with the
//! run it came from, and `exploration/real-athlete.md` carries the
//! derivation.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use stride_core::date::Date;
use stride_core::heart_rates::{self, Declaration, DeclaredRate, HeartRateSource};
use stride_core::threshold::{self, ThresholdInputs, WatchZoneModel};
use stride_core::training_paces::{self, LadderInput, LongRunKind, RungKind};
use stride_core::units;
use stride_core::vo2;
use stride_core::zones::ZoneFloors;

/// The anchor race: a 10K in 55:30, on 29 November 2026.
const ANCHOR_TIME_S: f64 = 3_330.0;
/// The goal: a 10K — the athlete's own goal setting.
const GOAL_DISTANCE_M: f64 = 10_000.0;
/// The maximum heart rate: the watch's own zone model, read 25 Nov 2026.
const MAX_HR: f64 = 197.0;
/// The resting heart rate: the athlete's own daily readings.
const RESTING_HR: f64 = 59.0;
/// The watch's own floors, read with the model on 25 November 2026.
const WATCH_FLOORS: ZoneFloors = ZoneFloors {
    zone1: 99.0,
    zone2: 118.0,
    zone3: 138.0,
    zone4: 158.0,
    zone5: 177.0,
};
/// The field test's estimate: the rule read over the last thirty minutes of
/// the athlete's own five-kilometre time trial of 19 August 2025.
const FIELD_TEST_HR: f64 = 169.466;
const FIELD_TEST_PACE_S_PER_KM: f64 = 379.236;

fn day(year: i32, month: u32, day: u32) -> Date {
    Date::from_ymd(year, month, day).expect("a date")
}

fn anchor_date() -> Date {
    day(2026, 11, 29)
}

fn anchor_race() -> training_paces::Race {
    training_paces::Race::new(vo2::TEN_K, ANCHOR_TIME_S, anchor_date())
}

fn ladder_input() -> LadderInput {
    LadderInput {
        race: Some(anchor_race()),
        goal_distance_m: Some(GOAL_DISTANCE_M),
        max_heart_rate: Some(MAX_HR),
        resting_heart_rate: Some(RESTING_HR),
        long_run: LongRunKind::Standard,
    }
}

/// The athlete's own declaration: the maximum from the watch, the resting
/// rate from their own readings.
fn declaration() -> Declaration {
    Declaration {
        id: 1,
        max: Some(DeclaredRate {
            value_bpm: MAX_HR,
            source: HeartRateSource::Watch,
            measured_on: Some(day(2026, 11, 25)),
        }),
        resting: Some(DeclaredRate {
            value_bpm: RESTING_HR,
            source: HeartRateSource::Watch,
            measured_on: Some(day(2026, 11, 25)),
        }),
        entered_on: day(2026, 11, 25),
        updated_on: day(2026, 11, 25),
    }
}

#[test]
fn the_real_athlete_s_own_numbers_are_the_ones_the_surfaces_print() {
    // ---- the chain: the race, the fitness number, the equivalents ----
    let effort = vo2::effort_from_race(vo2::TEN_K, ANCHOR_TIME_S).expect("a value");
    println!("== the anchor race");
    println!("  10K in {}", units::format_race_time(ANCHOR_TIME_S));
    println!(
        "  pace {}",
        units::render_pace(Some(ANCHOR_TIME_S / (vo2::TEN_K / 1_000.0))).unwrap_or_default()
    );
    println!("  VO2 {:.4} ml/kg/min", effort.vo2_ml_kg_min);
    println!("  %max {:.5}", effort.percent_max);
    println!("  VDOT {} ({:.4})", effort.vdot_text(), effort.vdot);

    let distances = [
        vo2::FIVE_K,
        vo2::TEN_K,
        vo2::FIFTEEN_K,
        vo2::TEN_MILE,
        vo2::HALF_MARATHON,
        vo2::MARATHON,
    ];
    let equivalents = vo2::equivalents(effort.vdot, ANCHOR_TIME_S, vo2::TEN_K, &distances);
    println!("== the equivalents");
    for equivalent in &equivalents {
        println!(
            "  {:>14}  Riegel {}  VDOT {}  gap {}  paces {}/{}",
            training_paces::race_label(equivalent.distance_m),
            units::format_race_time(equivalent.riegel_time_s.unwrap_or_default()),
            units::format_race_time(equivalent.vdot_time_s.unwrap_or_default()),
            equivalent.difference_s.unwrap_or_default(),
            units::render_pace(equivalent.riegel_pace_s_per_km()).unwrap_or_default(),
            units::render_pace(equivalent.vdot_pace_s_per_km()).unwrap_or_default(),
        );
    }

    // ---- the ladder ----
    let ladder = training_paces::ladder(&ladder_input());
    println!("== the ladder");
    println!("  vdot {:?}", ladder.vdot);
    for rung in &ladder.rungs {
        println!(
            "  {:<16} pace {:<20} finish {:<20} hr {:<14} reserve {}",
            rung.label(),
            rung.pace.render().unwrap_or_else(|| "-".to_string()),
            rung.finish_pace.render().unwrap_or_else(|| "-".to_string()),
            rung.heart_rate.render().unwrap_or_else(|| "-".to_string()),
            rung.heart_rate_reserve
                .render()
                .unwrap_or_else(|| "-".to_string()),
        );
    }

    // ---- the method's own sessions ----
    println!("== the method's sessions");
    for session in training_paces::method_sessions(&ladder) {
        println!(
            "  {:<18} minutes {:?}  pace {}",
            session.label,
            session.minutes,
            session
                .pace
                .and_then(|band| band.render())
                .unwrap_or_else(|| "-".to_string())
        );
    }

    // ---- the cost curve ----
    let minutes = [
        10.0, 20.0, 27.0, 30.0, 40.0, 45.0, 60.0, 90.0, 98.0, 120.0, 140.0,
    ];
    println!("== the cost curve");
    for point in vo2::cost_curve(effort.vdot, &minutes) {
        println!(
            "  {:>6.1} min  {}  pace {}",
            point.minutes,
            point.percent_max_text(),
            units::render_pace(point.pace_s_per_km).unwrap_or_else(|| "-".to_string())
        );
    }

    // ---- the threshold candidates ----
    let inputs = ThresholdInputs {
        watch: Some(WatchZoneModel {
            floors: WATCH_FLOORS,
            read_on: day(2026, 11, 25),
        }),
        race: Some(anchor_race()),
        field_test: None,
        typed: None,
    };
    println!("== the threshold candidates");
    for candidate in threshold::candidates(&inputs) {
        println!(
            "  {:<16} {}  date {:?}  rule {:?}",
            candidate.source.key(),
            candidate.render().unwrap_or_else(|| "-".to_string()),
            candidate.date,
            candidate.rule.map(|rule| rule.id),
        );
    }

    // ---- the declared bands ----
    let derived = heart_rates::derive(&declaration());
    let bands = derived.bands.expect("bands");
    println!("== the declared bands");
    println!(
        "  range {}  max {:?}",
        bands.range.key(),
        bands.max_heart_rate
    );
    println!(
        "  floors {} {} {} {} {}",
        bands.floors.zone1,
        bands.floors.zone2,
        bands.floors.zone3,
        bands.floors.zone4,
        bands.floors.zone5
    );
    let maximum_only = heart_rates::derive(&Declaration {
        id: 2,
        max: Some(DeclaredRate {
            value_bpm: MAX_HR,
            source: HeartRateSource::Watch,
            measured_on: Some(day(2026, 11, 25)),
        }),
        resting: None,
        entered_on: day(2026, 11, 25),
        updated_on: day(2026, 11, 25),
    });
    let max_only = maximum_only.bands.expect("bands");
    println!(
        "  max-only floors {} {} {} {} {}",
        max_only.floors.zone1,
        max_only.floors.zone2,
        max_only.floors.zone3,
        max_only.floors.zone4,
        max_only.floors.zone5
    );

    // ---- the assertions: the numbers the surfaces print ----

    // The fitness number the chain produces.
    assert!(
        (effort.vo2_ml_kg_min - 31.6156).abs() < 0.001,
        "VO2 was {}",
        effort.vo2_ml_kg_min
    );
    assert!((effort.percent_max - 0.89322).abs() < 0.0001);
    assert!(
        (effort.vdot - 35.3951).abs() < 0.001,
        "VDOT was {}",
        effort.vdot
    );

    // The equivalents, by Riegel's form and by the inversion.
    let by_label = |label: &str| {
        equivalents
            .iter()
            .find(|equivalent| training_paces::race_label(equivalent.distance_m) == label)
            .expect("an equivalent")
    };
    let riegel = |label: &str| by_label(label).riegel_time_s.expect("a time");
    assert!(
        (riegel("5K") - 1_597.2).abs() < 0.1,
        "5K was {}",
        riegel("5K")
    );
    assert!(
        (riegel("15K") - 5_118.0).abs() < 0.1,
        "15K was {}",
        riegel("15K")
    );
    assert!((riegel("10-mile") - 5_514.3).abs() < 0.1);
    assert!((riegel("half marathon") - 7_347.3).abs() < 0.1);
    assert!((riegel("marathon") - 15_318.7).abs() < 0.1);
    assert_eq!(units::format_race_time(riegel("half marathon")), "2:02:27");
    assert_eq!(units::format_race_time(riegel("marathon")), "4:15:19");

    // The ladder's rungs.
    let rung = |kind| ladder.rung(kind).expect("a rung");
    // The threshold band: the 10K pace plus the book's 10-15 s/mi, which is
    // +6.2 to +9.3 s/km — 5:39 to 5:42 on the athlete's own 10K.
    assert_eq!(
        rung(RungKind::LactateThreshold).pace.render(),
        Some("5:39–5:42 /km".to_string())
    );
    assert_eq!(
        rung(RungKind::GoalRace).pace.render(),
        Some("5:33 /km".to_string())
    );
    assert_eq!(
        rung(RungKind::LongRun).pace.render(),
        Some("6:40–7:23 /km".to_string())
    );
    assert_eq!(
        rung(RungKind::LongRun).finish_pace.render(),
        Some("6:39–7:29 /km".to_string())
    );
    assert_eq!(
        rung(RungKind::Recovery).pace.render(),
        Some("6:56 /km".to_string())
    );
    assert_eq!(rung(RungKind::GeneralAerobic).pace.render(), None);

    // The ladder's heart-rate bands, on the maximum and on the reserve.
    assert_eq!(
        rung(RungKind::LactateThreshold).heart_rate.render(),
        Some("158–179 bpm".to_string())
    );
    assert_eq!(
        rung(RungKind::GeneralAerobic).heart_rate.render(),
        Some("138–160 bpm".to_string())
    );
    assert_eq!(
        rung(RungKind::LongRun).heart_rate.render(),
        Some("146–165 bpm".to_string())
    );
    assert_eq!(
        rung(RungKind::Recovery).heart_rate.render(),
        Some("below 150 bpm".to_string())
    );
    assert_eq!(
        rung(RungKind::LactateThreshold).heart_rate_reserve.render(),
        Some("162–180 bpm".to_string())
    );

    // The method's own sessions.
    let sessions = training_paces::method_sessions(&ladder);
    assert_eq!(sessions.len(), 3);
    assert_eq!(sessions[0].minutes, Some((20.0, 40.0)));
    assert_eq!(
        sessions[0].pace.and_then(|band| band.render()),
        Some("5:39–5:42 /km".to_string())
    );
    assert_eq!(
        sessions[1].pace.and_then(|band| band.render()),
        Some("6:56 /km".to_string())
    );

    // The threshold candidates: the watch's own floor, the race's band, and
    // the two that carry no value.
    let candidates = threshold::candidates(&inputs);
    assert_eq!(candidates.len(), 4);
    assert_eq!(candidates[0].render(), Some("177 bpm".to_string()));
    assert_eq!(candidates[1].render(), Some("5:41–5:43 /km".to_string()));
    assert_eq!(candidates[2].render(), None);
    assert_eq!(candidates[3].render(), None);

    // The declared bands, on the reserve.
    assert!((bands.floors.zone1 - 128.0).abs() < 0.001);
    assert!((bands.floors.zone2 - 142.0).abs() < 0.001);
    assert!((bands.floors.zone3 - 156.0).abs() < 0.001);
    assert!((bands.floors.zone4 - 169.0).abs() < 0.001);
    assert!((bands.floors.zone5 - 183.0).abs() < 0.001);

    // And the watch's own floors are Garmin's ladder on the same maximum.
    assert_eq!(
        (
            max_only.floors.zone1,
            max_only.floors.zone2,
            max_only.floors.zone3,
            max_only.floors.zone4,
            max_only.floors.zone5
        ),
        (
            WATCH_FLOORS.zone1,
            WATCH_FLOORS.zone2,
            WATCH_FLOORS.zone3,
            WATCH_FLOORS.zone4,
            WATCH_FLOORS.zone5,
        )
    );

    // The field test's estimate, pinned: the rule read over the last thirty
    // minutes of the athlete's own five-kilometre time trial of 19 August
    // 2025 (the rig's own samples for that run).
    assert!((FIELD_TEST_HR - 169.466).abs() < 0.001);
    assert!((FIELD_TEST_PACE_S_PER_KM - 379.236).abs() < 0.001);
}
