//! The classifier's golden cases.
//!
//! These are the lab's cases (`stride-mvp/test/semantics.test.ts`), ported:
//! one synthetic run per rule, asserting the rule that decided it, the
//! role it gave, and the evidence it said. The rules are the lab's; the
//! numbers are the rig's own — the bands and the paces come from the
//! ladder, so a case that reads "the threshold pace" reads the rig's
//! threshold pace.
//!
//! Nothing here is a real run. The corpus is synthetic on purpose.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use stride_core::classify::{
    classify, ClassifyContext, DeclaredRace, Lap, Position, Reading, RuleId, RunFacts, RunKind,
    RunRole, Sample, Step, StepIntensity,
};
use stride_core::date::Date;
use stride_core::training_paces::{self, Ladder, LadderInput, LongRunKind, Race, RungKind};

const MAX_HR: f64 = 197.0;
const RESTING_HR: f64 = 60.0;

/// The athlete's ladder: a ten kilometre in 55:15, and the goal is ten
/// kilometres.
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

/// The race the athlete declared: a ten kilometres on the first of March.
fn declared_race() -> DeclaredRace {
    DeclaredRace {
        distance_m: 10_000.0,
        date: Date::parse("2026-03-01").expect("a date"),
    }
}

/// A run of one steady pace, sampled every ten seconds.
fn make_run(pace_s: f64, hr: f64, km: f64) -> RunFacts {
    let duration_s = (km * pace_s).round();
    let mut samples = Vec::new();
    let mut elapsed = 0.0;
    while elapsed <= duration_s {
        samples.push(Sample {
            elapsed_s: elapsed,
            distance_m: Some(elapsed * 1000.0 / pace_s),
            speed_ms: Some(1000.0 / pace_s),
            heart_rate_bpm: Some(hr),
        });
        elapsed += 10.0;
    }
    RunFacts {
        distance_m: km * 1000.0,
        moving_s: duration_s,
        avg_heart_rate_bpm: Some(hr),
        name: "Morning Run".to_string(),
        date: None,
        samples,
        laps: Vec::new(),
        override_role: None,
    }
}

/// A run of one steady pace on a given day.
fn make_run_on(pace_s: f64, hr: f64, km: f64, date: &str) -> RunFacts {
    let mut facts = make_run(pace_s, hr, km);
    facts.date = Date::parse(date);
    facts
}

/// Laps of one pace, one trigger each.
fn laps_of(count: usize, pace_s: f64, hr: f64, km_each: f64) -> Vec<Lap> {
    (0..count)
        .map(|index| Lap {
            index: index + 1,
            start_s: index as f64 * km_each * pace_s,
            start_distance_m: index as f64 * km_each * 1000.0,
            duration_s: km_each * pace_s,
            distance_m: km_each * 1000.0,
            avg_heart_rate_bpm: Some(hr),
            step: None,
        })
        .collect()
}

/// The slow edge of the threshold band: the pace at or faster than which a
/// stretch counts as threshold.
fn threshold_slow_pace() -> f64 {
    ladder()
        .rungs
        .iter()
        .find(|rung| rung.kind == RungKind::LactateThreshold)
        .and_then(|rung| rung.pace.band())
        .expect("a threshold band")
        .slow_s_per_km
}

/// The five kilometres' equivalent pace: the slow edge of the VO2max band.
fn five_k_pace() -> f64 {
    ladder()
        .equivalents
        .iter()
        .find(|equivalent| (equivalent.distance_m - 5_000.0).abs() < 1.0)
        .and_then(|equivalent| equivalent.riegel_pace_s_per_km())
        .expect("a five kilometre equivalent")
}

#[test]
fn the_marked_rule_comes_first_and_nothing_else_is_consulted() {
    let mut facts = make_run(456.0, 151.0, 7.4);
    facts.override_role = Some(RunRole::Quality);
    let cls = classify(&facts, &context());
    assert_eq!(cls.rule, RuleId::Marked);
    assert_eq!(cls.role, RunRole::Quality);
    assert_eq!(cls.sublabel.as_deref(), Some("Marked by you"));
    assert!(cls.evidence[0].contains("You set this workout type"));
}

#[test]
fn the_race_rule_the_race_the_athlete_declared() {
    let facts = make_run_on(331.5, 164.0, 10.07, "2026-03-01");
    let mut ctx = context();
    ctx.declared_race = Some(declared_race());
    let cls = classify(&facts, &ctx);
    assert_eq!(cls.rule, RuleId::Race);
    assert_eq!(cls.role, RunRole::Race);
    assert_eq!(cls.sublabel.as_deref(), Some("10K"));
    assert!(cls.evidence[0].contains("you declared this race"));
    assert!(cls.undeclared_race.is_none());
}

#[test]
fn a_run_that_only_looks_like_a_race_is_not_a_race() {
    // The same ten kilometres, on a day the athlete declared no race.
    let facts = make_run_on(331.5, 164.0, 10.07, "2026-11-29");
    let cls = classify(&facts, &context());
    assert_ne!(cls.rule, RuleId::Race);
    assert_ne!(cls.role, RunRole::Race);
    let look = cls.undeclared_race.expect("the blind spot is carried");
    assert_eq!(look.distance_m, 10_000.0);
    assert!(
        cls.evidence
            .iter()
            .any(|line| line.contains("no race was declared for that day")),
        "the decision says the run looked like a race: {:?}",
        cls.evidence
    );
}

#[test]
fn with_no_declared_race_no_run_is_a_race() {
    let facts = make_run_on(331.5, 164.0, 10.07, "2026-11-29");
    let cls = classify(&facts, &context());
    assert_ne!(cls.role, RunRole::Race);
    assert!(cls.undeclared_race.is_some());
}

#[test]
fn the_structured_workout_rule_a_hard_step_in_the_watch_workout() {
    let mut facts = make_run(390.0, 162.0, 8.76);
    facts.name = "Morning Run — supersets".to_string();
    let mut laps = laps_of(3, 390.0, 162.0, 2.0);
    laps[1].step = Some(Step {
        text: "Race goal pace.".to_string(),
        intensity: StepIntensity::Active,
        target_pace_s_per_km: Some(330.0),
    });
    facts.laps = laps;
    let cls = classify(&facts, &context());
    assert_eq!(cls.rule, RuleId::WorkoutSteps);
    assert_eq!(cls.role, RunRole::Quality);
    assert!(cls.evidence[0].contains("structured work step"));
}

#[test]
fn the_intervals_rule_three_or_more_efforts_at_the_vo2max_pace() {
    let mut facts = make_run(five_k_pace(), 168.0, 8.4);
    facts.laps = laps_of(4, five_k_pace(), 168.0, 1.0);
    let cls = classify(&facts, &context());
    assert_eq!(cls.rule, RuleId::Vo2);
    assert_eq!(cls.role, RunRole::Quality);
    assert_eq!(cls.sublabel.as_deref(), Some("Intervals / VO2max"));
    assert!(cls.evidence[0].contains("fast efforts averaging"));
}

#[test]
fn the_threshold_rule_fifteen_minutes_or_more_at_the_threshold_pace() {
    let slow = threshold_slow_pace();
    let mut facts = make_run(slow, 158.0, 6.5);
    facts.laps = laps_of(4, slow, 158.0, 1.6);
    let cls = classify(&facts, &context());
    assert_eq!(cls.rule, RuleId::Lt);
    assert_eq!(cls.role, RunRole::Quality);
    assert_eq!(cls.sublabel.as_deref(), Some("Tempo / Threshold"));
    assert!(cls.evidence[0].contains("sustained block"));
}

#[test]
fn the_long_run_rule_seventy_five_minutes_of_moving_time() {
    let facts = make_run(440.0, 152.0, 13.6);
    let mut ctx = context();
    ctx.week_distance_m = 13_600.0;
    ctx.week_longest_m = 13_600.0;
    let cls = classify(&facts, &ctx);
    assert_eq!(cls.rule, RuleId::Long);
    assert_eq!(cls.role, RunRole::Long);
    assert!(cls.evidence[0].contains("moving (>= 75 min)"));
}

#[test]
fn the_long_run_rule_the_longest_run_of_the_week() {
    // Seventy-three minutes: under the time rule, so the week decides it.
    let facts = make_run(420.0, 148.0, 10.5);
    let mut ctx = context();
    ctx.week_distance_m = 40_000.0;
    ctx.week_longest_m = 10_500.0;
    ctx.week_runs = 3;
    let cls = classify(&facts, &ctx);
    assert_eq!(cls.rule, RuleId::Long);
    assert_eq!(cls.role, RunRole::Long);
    assert!(cls.evidence[0].contains("longest run of the week"));
}

#[test]
fn the_long_run_says_when_the_week_is_still_running() {
    // The same run, in a week that has not ended and in one that has: the
    // role is the same, and the evidence says which week it was read in.
    let facts = make_run(420.0, 148.0, 10.5);
    let mut open = context();
    open.week_distance_m = 40_000.0;
    open.week_longest_m = 10_500.0;
    open.week_runs = 3;
    open.week_complete = false;
    let decided = classify(&facts, &open);
    assert_eq!(decided.role, RunRole::Long);
    assert!(decided.evidence[0].contains("longest run of the week so far"));

    open.week_complete = true;
    let closed = classify(&facts, &open);
    assert_eq!(closed.role, RunRole::Long);
    assert!(closed.evidence[0].contains("longest run of the week"));
    assert!(!closed.evidence[0].contains("so far"));
}

#[test]
fn the_strides_rule_short_fast_bursts_inside_an_easy_run() {
    // An easy run with four twenty-four second bursts, sampled every two
    // seconds.
    let duration_s = 3000.0;
    let mut samples = Vec::new();
    let mut distance_m = 0.0;
    let mut elapsed = 0.0;
    while elapsed <= duration_s {
        let burst = (600.0..624.0).contains(&elapsed)
            || (1200.0..1224.0).contains(&elapsed)
            || (1800.0..1824.0).contains(&elapsed)
            || (2400.0..2424.0).contains(&elapsed);
        let speed = if burst {
            1000.0 / 285.0
        } else {
            1000.0 / 460.0
        };
        distance_m += speed * 2.0;
        samples.push(Sample {
            elapsed_s: elapsed,
            distance_m: Some(distance_m),
            speed_ms: Some(speed),
            heart_rate_bpm: Some(if burst { 172.0 } else { 146.0 }),
        });
        elapsed += 2.0;
    }
    let facts = RunFacts {
        distance_m,
        moving_s: duration_s,
        avg_heart_rate_bpm: Some(148.0),
        name: "Morning Run".to_string(),
        date: None,
        samples,
        laps: Vec::new(),
        override_role: None,
    };
    let cls = classify(&facts, &context());
    assert_eq!(cls.rule, RuleId::Strides);
    assert_eq!(cls.role, RunRole::Easy);
    assert_eq!(cls.sublabel.as_deref(), Some("With strides"));
}

#[test]
fn the_easy_rule_everything_else() {
    let facts = make_run(456.0, 151.0, 7.4);
    let cls = classify(&facts, &context());
    assert_eq!(cls.rule, RuleId::Easy);
    assert_eq!(cls.role, RunRole::Easy);
    assert_eq!(cls.sublabel, None);
    assert!(cls.evidence[0].contains("pace"));
}

#[test]
fn the_recovery_reading_most_of_the_run_under_the_recovery_band() {
    // Forty-eight minutes: short enough for the recovery reading.
    let facts = make_run(520.0, 142.0, 5.5);
    let cls = classify(&facts, &context());
    assert_eq!(cls.rule, RuleId::Easy);
    assert_eq!(cls.role, RunRole::Easy);
    assert_eq!(cls.sublabel.as_deref(), Some("Recovery effort"));
}

#[test]
fn every_decision_carries_evidence_and_the_checks_name_their_band() {
    let facts = make_run(456.0, 151.0, 7.4);
    let cls = classify(&facts, &context());
    assert!(cls.evidence.len() >= 2, "the evidence says why");
    assert_eq!(cls.checks.len(), 1);
    assert_eq!(cls.checks[0].what, "Easy average HR");
    assert!(cls.checks[0].range.contains("bpm"));
    assert!(
        !cls.checks[0].cite.is_empty(),
        "a check names where its band comes from"
    );
    assert_eq!(cls.checks[0].position, Position::Inside);
}

#[test]
fn a_run_without_a_ladder_is_read_without_one() {
    // No race, no ladder: the rules that read one say so, and the run is
    // still classified.
    let facts = make_run(456.0, 151.0, 7.4);
    let ctx = ClassifyContext {
        ladder: None,
        max_heart_rate: Some(MAX_HR),
        week_distance_m: 16_000.0,
        week_longest_m: 8_000.0,
        week_runs: 2,
        week_complete: true,
        median_steady_pace_s: None,
        declared_race: None,
    };
    let cls = classify(&facts, &ctx);
    assert_eq!(cls.role, RunRole::Easy);
    assert!(cls.evidence[0].contains("pace"));
}

#[test]
fn the_faster_run_reading_quicker_than_the_windows_median_steady_pace() {
    // A pace slower than the threshold cap, so the run is an easy run, and
    // fifty seconds per kilometre quicker than the window's median steady
    // pace.
    let pace = threshold_slow_pace() * 1.05 + 20.0;
    let facts = make_run(pace, 155.0, 8.0);
    let mut ctx = context();
    ctx.median_steady_pace_s = Some(pace + 50.0);
    let cls = classify(&facts, &ctx);
    assert_eq!(cls.role, RunRole::Easy);
    match cls.reading {
        Some(Reading::Faster {
            delta_s,
            median_steady_pace_s,
            ..
        }) => {
            assert!(delta_s >= 45.0, "the reading is 45 s/km or more");
            assert_eq!(median_steady_pace_s, pace + 50.0);
        }
        None => panic!("the run was quicker than the usual steady pace"),
    }
    assert!(
        cls.evidence
            .iter()
            .any(|line| line.contains("quicker than the median steady pace")),
        "the reading is in the evidence, with the numbers: {:?}",
        cls.evidence
    );
}

#[test]
fn a_run_at_the_usual_steady_pace_carries_no_reading() {
    let pace = threshold_slow_pace() * 1.05 + 20.0;
    let facts = make_run(pace, 150.0, 8.0);
    let mut ctx = context();
    ctx.median_steady_pace_s = Some(pace + 10.0);
    let cls = classify(&facts, &ctx);
    assert!(cls.reading.is_none());
    assert_eq!(RunKind::of(&cls), RunKind::Easy);
}

#[test]
fn the_kinds_are_exclusive_in_the_order_they_are_decided() {
    // A race is a race.
    let race = make_run_on(331.5, 164.0, 10.07, "2026-03-01");
    let mut ctx = context();
    ctx.declared_race = Some(declared_race());
    assert_eq!(RunKind::of(&classify(&race, &ctx)), RunKind::Race);

    // An easy run that was quicker than the usual steady pace is a faster run.
    let pace = threshold_slow_pace() * 1.05 + 20.0;
    let easy = make_run(pace, 155.0, 8.0);
    let mut fast = context();
    fast.median_steady_pace_s = Some(pace + 50.0);
    assert_eq!(RunKind::of(&classify(&easy, &fast)), RunKind::FasterRun);

    // A long run that is also faster than the usual steady pace is a long run.
    let long = make_run(pace, 155.0, 13.6);
    let cls = classify(&long, &fast);
    assert_eq!(cls.role, RunRole::Long);
    assert!(cls.reading.is_some(), "the reading rides beside the role");
    assert_eq!(RunKind::of(&cls), RunKind::LongRun);

    // The rest are easy.
    let mut usual = context();
    usual.median_steady_pace_s = Some(pace + 10.0);
    assert_eq!(RunKind::of(&classify(&easy, &usual)), RunKind::Easy);
}

#[test]
fn the_role_is_never_stored_but_computed_from_the_week_it_sits_in() {
    // The same run, in two weeks: long in one, easy in the other.
    let facts = make_run(420.0, 148.0, 10.5);
    let mut busy = context();
    busy.week_distance_m = 40_000.0;
    busy.week_longest_m = 10_500.0;
    busy.week_runs = 3;
    assert_eq!(classify(&facts, &busy).role, RunRole::Long);

    let mut quiet = context();
    quiet.week_distance_m = 40_000.0;
    quiet.week_longest_m = 14_000.0;
    quiet.week_runs = 3;
    assert_eq!(classify(&facts, &quiet).role, RunRole::Easy);
}
