//! The steady rule: the measure's own definition of a steady stretch.
//!
//! **A port of the lab's rule** (`stride-mvp/src/core/efficiency.ts`), and
//! its executable half is the lab's own test. The cases here are the
//! lab's rules, written as synthetic runs: a stretch inside the athlete's
//! own band, and the four things the rule leaves out.
//!
//! Nothing here is a real run.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use stride_core::classify::{classify, ClassifyContext, RunFacts, RunRole, Sample};
use stride_core::date::Date;
use stride_core::steady;
use stride_core::training_paces::{
    self, HeartRateBand, Ladder, LadderInput, LongRunKind, Race, RungKind,
};

const MAX_HR: f64 = 197.0;
const RESTING_HR: f64 = 60.0;

/// The athlete's ladder: a ten kilometres in 55:15.
fn ladder() -> Ladder {
    training_paces::ladder(&LadderInput {
        race: Some(Race::new(
            10_000.0,
            55.0 * 60.0 + 15.0,
            Date::parse("2026-03-01").expect("a date"),
        )),
        goal_distance_m: Some(10_000.0),
        max_heart_rate: Some(MAX_HR),
        resting_heart_rate: Some(RESTING_HR),
        long_run: LongRunKind::Standard,
    })
}

/// The athlete's own easy band: the general-aerobic rung of their ladder.
fn band() -> HeartRateBand {
    ladder()
        .rungs
        .iter()
        .find(|rung| rung.kind == RungKind::GeneralAerobic)
        .and_then(|rung| rung.heart_rate.band())
        .expect("an easy band")
}

/// The context: the ladder, the maximum heart rate, and a week.
fn context() -> ClassifyContext {
    ClassifyContext {
        ladder: Some(ladder()),
        max_heart_rate: Some(MAX_HR),
        week_distance_m: 16_000.0,
        week_longest_m: 8_000.0,
        week_runs: 2,
        week_complete: true,
        median_steady_pace_s: None,
        declared_race: None,
    }
}

/// A run of one pace and one heart rate, sampled every ten seconds.
fn make_run(pace_s: f64, hr: Option<f64>, km: f64) -> RunFacts {
    let duration_s = (km * pace_s).round();
    let mut samples = Vec::new();
    let mut elapsed = 0.0;
    while elapsed <= duration_s {
        samples.push(Sample {
            elapsed_s: elapsed,
            distance_m: Some(elapsed * 1000.0 / pace_s),
            speed_ms: Some(1000.0 / pace_s),
            heart_rate_bpm: hr,
        });
        elapsed += 10.0;
    }
    RunFacts {
        distance_m: km * 1000.0,
        moving_s: duration_s,
        avg_heart_rate_bpm: hr,
        name: "Morning Run".to_string(),
        date: None,
        samples,
        laps: Vec::new(),
        override_role: None,
    }
}

#[test]
fn a_run_that_holds_a_stretch_of_twenty_minutes_inside_the_band_holds_it() {
    // Eight kilometres at 6:40 /km: fifty-three minutes, of which the
    // stretch after the warm-up is forty-seven.
    let facts = make_run(400.0, Some(140.0), 8.0);
    let classification = classify(&facts, &context());
    assert_eq!(classification.role, RunRole::Easy);

    let stretch = steady::stretch(&facts, &classification, &band()).expect("a steady stretch");
    assert_eq!(stretch.pace_s_per_km, 400.0);
    assert_eq!(stretch.heart_rate_bpm, 140.0);
    assert!(
        stretch.duration_s >= steady::MIN_STRETCH_S,
        "the stretch is at least twelve minutes: {}",
        stretch.duration_s
    );
}

#[test]
fn a_run_that_holds_no_long_stretch_is_not_measured() {
    // Twenty minutes: the stretch after the warm-up is fourteen minutes,
    // and the samples inside it weigh less than ten.
    let facts = make_run(400.0, Some(140.0), 3.0);
    let classification = classify(&facts, &context());
    assert!(
        steady::stretch(&facts, &classification, &band()).is_none(),
        "a run whose stretch weighs too little is not measured"
    );
}

#[test]
fn a_run_under_twenty_minutes_is_left_out() {
    let facts = make_run(400.0, Some(140.0), 2.0);
    let classification = classify(&facts, &context());
    assert!(
        steady::stretch(&facts, &classification, &band()).is_none(),
        "a run under twenty minutes is not measured"
    );
}

#[test]
fn a_run_with_no_heart_rate_is_left_out() {
    let facts = make_run(400.0, None, 8.0);
    let classification = classify(&facts, &context());
    assert!(
        steady::stretch(&facts, &classification, &band()).is_none(),
        "a run with no heart rate is not measured"
    );
}

#[test]
fn a_race_is_left_out() {
    let facts = make_run(400.0, Some(140.0), 8.0);
    let mut context = context();
    context.declared_race = Some(stride_core::classify::DeclaredRace {
        distance_m: 8_000.0,
        date: Date::parse("2026-03-01").expect("a date"),
    });
    let mut facts = facts;
    facts.date = Date::parse("2026-03-01");
    let classification = classify(&facts, &context);
    assert_eq!(classification.role, RunRole::Race);
    assert!(
        steady::stretch(&facts, &classification, &band()).is_none(),
        "a race is not a steady run"
    );
}

#[test]
fn a_quality_session_is_left_out() {
    // Five kilometres at the threshold pace: the hard work, not the usual.
    let facts = make_run(300.0, Some(160.0), 5.0);
    let classification = classify(&facts, &context());
    assert_eq!(classification.role, RunRole::Quality);
    assert!(
        steady::stretch(&facts, &classification, &band()).is_none(),
        "a quality session is not a steady run"
    );
}

#[test]
fn a_plain_long_run_holds_a_steady_stretch() {
    // Ninety minutes at 6:40 /km: the week's long run.
    let facts = make_run(400.0, Some(140.0), 13.5);
    let mut context = context();
    context.week_distance_m = 16_000.0;
    context.week_longest_m = 13_500.0;
    context.week_runs = 2;
    let classification = classify(&facts, &context);
    assert_eq!(classification.role, RunRole::Long);
    assert!(
        classification.sublabel.is_none(),
        "a plain long run carries no block"
    );
    assert!(
        steady::stretch(&facts, &classification, &band()).is_some(),
        "a plain long run holds a steady stretch"
    );
}

#[test]
fn a_long_run_that_carries_a_block_is_left_out() {
    // Ninety minutes: an hour at 6:40 /km and half an hour at 5:00 /km.
    // The finish is a progression block, and the hard work is not the
    // usual.
    let facts = make_mixed_run(&[(400.0, 3_600.0), (300.0, 1_800.0)]);
    let mut context = context();
    context.week_distance_m = 16_000.0;
    context.week_longest_m = 13_500.0;
    context.week_runs = 2;
    let classification = classify(&facts, &context);
    assert_eq!(classification.role, RunRole::Long);
    assert!(
        classification.sublabel.is_some(),
        "a long run that finishes with a block says so"
    );
    assert!(
        steady::stretch(&facts, &classification, &band()).is_none(),
        "a long run that carries a tempo or progression block is not a steady run"
    );
}

/// A run of two stretches: a pace and a time for each.
fn make_mixed_run(parts: &[(f64, f64)]) -> RunFacts {
    let mut samples = Vec::new();
    let mut elapsed = 0.0;
    let mut distance_m = 0.0;
    for (pace_s, seconds) in parts.iter().copied() {
        let mut within = 0.0;
        while within <= seconds {
            samples.push(Sample {
                elapsed_s: elapsed + within,
                distance_m: Some(distance_m + within * 1000.0 / pace_s),
                speed_ms: Some(1000.0 / pace_s),
                heart_rate_bpm: Some(140.0),
            });
            within += 10.0;
        }
        elapsed += seconds;
        distance_m += seconds * 1000.0 / pace_s;
    }
    RunFacts {
        distance_m,
        moving_s: elapsed,
        avg_heart_rate_bpm: Some(140.0),
        name: "Long Run".to_string(),
        date: None,
        samples,
        laps: Vec::new(),
        override_role: None,
    }
}

#[test]
fn the_warm_up_is_not_measured() {
    // The stretch starts after the warm-up, so a run that only holds its
    // band while it gets going is not measured.
    let mut facts = make_run(400.0, Some(140.0), 8.0);
    // The heart rate is above the band for the first ten minutes.
    for sample in facts.samples.iter_mut() {
        if sample.elapsed_s < 600.0 {
            sample.heart_rate_bpm = Some(170.0);
        }
    }
    let classification = classify(&facts, &context());
    let stretch = steady::stretch(&facts, &classification, &band()).expect("a steady stretch");
    assert!(
        stretch.duration_s <= 3200.0 - 600.0,
        "the stretch starts after the warm-up: {}",
        stretch.duration_s
    );
}
