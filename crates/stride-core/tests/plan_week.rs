//! The plan's week against the week that happened.
//!
//! The card answers one question — how is this week against the plan? —
//! and it answers it as fact: a session is done or not done, a distance
//! is compared with the distance that was planned, a pace is compared
//! with the plan's pace **only when both of them exist**, and the kind
//! of run that happened is read against the kind the plan prescribed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use stride_core::classify::{Lap, RunFacts};
use stride_core::date::Date;
use stride_core::plan::SessionStatus;
use stride_core::plan_bases::{adopt, AdoptionInput, DateWords};
use stride_core::plan_week::{compare_week, WeekContext, WeekFact, WeekState};
use stride_core::strings;
use stride_core::training_paces::{ladder, LadderInput, LongRunKind, Race, RungKind};

fn date(text: &str) -> Date {
    Date::parse(text).expect("a test date")
}

/// The canonical athlete's adoption: the half-marathon tier 2, the race on
/// Sunday 24 January 2027, and the watch's own threshold of 165 bpm read on
/// 3 November 2026.
fn canonical_plan() -> stride_core::plan_bases::AdoptedPlan {
    let input = AdoptionInput {
        programme_id: "pfitzinger-half-marathon-tier-2".to_string(),
        goal_distance_m: 21_097.5,
        race_date: date("2027-01-24"),
        adopted_on: date("2026-11-04"),
        start_date: Some(date("2026-11-02")),
        threshold: Some(stride_core::threshold::ThresholdChoice {
            source: stride_core::threshold::ThresholdSource::WatchZoneModel,
            heart_rate_bpm: Some(165.0),
            pace: None,
            rule_id: None,
            base: stride_core::threshold::ThresholdBase::Pfitzinger,
            origin_date: Some(date("2026-11-03")),
            origin_ref: None,
            label: None,
            entered_on: date("2026-11-03"),
            updated_on: date("2026-11-03"),
            in_force: true,
        }),
        race: Some(stride_core::training_paces::Race::new(
            10_000.0,
            2_496.0,
            date("2026-10-12"),
        )),
        weekly_mileage_m: vec![60_800.0, 61_100.0, 50_800.0, 6_000.0],
    };
    adopt(&input).expect("the canonical adoption")
}

/// The caller's own words for the days the plan's lines carry.
fn words() -> DateWords {
    DateWords {
        threshold: Some("3 Nov 2026".to_string()),
        race: Some("12 Oct 2026".to_string()),
        start: Some("2 Nov 2026".to_string()),
        end: Some("7 Feb 2027".to_string()),
    }
}

/// The week that happened: a run on the Tuesday and a run on the Wednesday
/// of the plan's third week, and nothing on the other days.
fn the_week_that_happened() -> Vec<WeekFact> {
    vec![
        WeekFact::new(date("2026-12-29"), Some(14_500.0), Some(330.0)),
        WeekFact::new(date("2026-12-30"), Some(15_000.0), Some(335.0)),
    ]
}

/// The context the week's runs are read against: the athlete's own ladder
/// and maximum heart rate.
///
/// The ladder is the athlete's own race — the same 10K the paces come from
/// — and the bands the classifier reads are the rungs it builds.
fn context() -> WeekContext {
    let input = LadderInput {
        race: Some(Race::new(10_000.0, 2_496.0, date("2026-10-12"))),
        goal_distance_m: Some(21_097.5),
        max_heart_rate: Some(190.0),
        resting_heart_rate: Some(50.0),
        long_run: LongRunKind::Standard,
    };
    WeekContext {
        ladder: Some(ladder(&input)),
        max_heart_rate: Some(190.0),
        declared_race: None,
        median_steady_pace_s: None,
        week_complete: true,
    }
}

/// The threshold pace the athlete's own ladder states, in seconds per
/// kilometre.
fn threshold_pace() -> f64 {
    ladder(&LadderInput {
        race: Some(Race::new(10_000.0, 2_496.0, date("2026-10-12"))),
        goal_distance_m: Some(21_097.5),
        max_heart_rate: Some(190.0),
        resting_heart_rate: Some(50.0),
        long_run: LongRunKind::Standard,
    })
    .rung(RungKind::LactateThreshold)
    .and_then(|rung| rung.pace.band())
    .map(|band| band.slow_s_per_km)
    .expect("the ladder states a threshold pace")
}

/// One run, as the classifier reads it.
fn run(distance_m: f64, moving_s: f64, laps: Vec<Lap>) -> RunFacts {
    RunFacts {
        distance_m,
        moving_s,
        avg_heart_rate_bpm: Some(150.0),
        name: "a run".to_string(),
        date: Some(date("2026-10-13")),
        samples: Vec::new(),
        laps,
        override_role: None,
    }
}

/// A run held at the threshold pace: four five-minute laps, twenty minutes
/// of threshold running inside an ordinary run.
fn tempo_run() -> RunFacts {
    let pace = threshold_pace();
    let mut laps = Vec::new();
    let mut start_s = 0.0;
    let mut start_distance_m = 0.0;
    for index in 0..4 {
        let distance_m = 300.0 / pace * 1000.0;
        laps.push(Lap {
            index: index + 1,
            start_s,
            start_distance_m,
            duration_s: 300.0,
            distance_m,
            avg_heart_rate_bpm: Some(168.0),
            step: None,
        });
        start_s += 300.0;
        start_distance_m += distance_m;
    }
    run(start_distance_m, 1200.0, laps)
}

/// The week that happened, with the runs it held.
///
/// The Tuesday was prescribed as an easy run and was run long; the
/// Wednesday was prescribed as a long run and was run easy; the
/// Thursday's intervals were run at the threshold pace; and the Friday's
/// recovery run was run easy.
fn the_week_with_its_runs() -> Vec<WeekFact> {
    vec![
        WeekFact::new(date("2026-12-29"), Some(14_500.0), Some(322.0)).with_runs(vec![run(
            14_500.0,
            78.0 * 60.0,
            Vec::new(),
        )]),
        WeekFact::new(date("2026-12-30"), Some(8_000.0), Some(412.0)).with_runs(vec![run(
            8_000.0,
            55.0 * 60.0,
            Vec::new(),
        )]),
        WeekFact::new(date("2026-12-31"), Some(4_615.0), Some(260.0)).with_runs(vec![tempo_run()]),
        WeekFact::new(date("2027-01-01"), Some(9_000.0), Some(333.0)).with_runs(vec![run(
            9_000.0,
            50.0 * 60.0,
            Vec::new(),
        )]),
    ]
}

/// The Friday of the plan's third week: two sessions done, one not done,
/// and the rest of the week still to come.
fn friday() -> Date {
    date("2027-01-01")
}

#[test]
fn no_plan_adopted_says_so() {
    let comparison = compare_week(None, friday(), &[], &words(), &context());
    assert_eq!(comparison.state, WeekState::None);
    assert_eq!(
        comparison.state_line.as_deref(),
        Some("no plan has been adopted")
    );
    assert!(comparison.sessions.is_empty());
    assert!(comparison.totals.is_none());
    // And there is no plan to name.
    assert!(comparison.source.is_none());
    assert!(comparison.pacing.is_none());
    assert!(comparison.entry.is_none());
}

#[test]
fn a_plan_that_has_not_started_says_when_it_starts() {
    let plan = canonical_plan();
    // The day before the plan's first day.
    let comparison = compare_week(Some(&plan), date("2026-11-01"), &[], &words(), &context());
    assert_eq!(comparison.state, WeekState::Before);
    assert_eq!(
        comparison.state_line.as_deref(),
        Some("your plan starts on 2 Nov 2026 — this week comes before it")
    );
    // The plan is still named: it exists, and it has not begun.
    assert_eq!(
        comparison.source.map(|source| source.line),
        Some("the Pfitzinger half marathon tier 2 plan".to_string())
    );
    assert!(comparison.week.is_none());
    assert!(comparison.totals.is_none());
}

#[test]
fn a_plan_that_has_passed_says_when_it_ended() {
    let plan = canonical_plan();
    let comparison = compare_week(Some(&plan), date("2027-02-08"), &[], &words(), &context());
    assert_eq!(comparison.state, WeekState::After);
    assert_eq!(
        comparison.state_line.as_deref(),
        Some("your plan's last week ended on 7 Feb 2027 — this week comes after it")
    );
    assert!(comparison.week.is_none());
}

#[test]
fn every_planned_session_is_done_or_not_done_and_never_a_grade() {
    let plan = canonical_plan();
    let comparison = compare_week(
        Some(&plan),
        friday(),
        &the_week_that_happened(),
        &words(),
        &context(),
    );
    assert_eq!(comparison.state, WeekState::Running);
    assert_eq!(
        comparison.week.map(|week| week.label),
        Some("3 weeks to go".to_string())
    );
    assert_eq!(comparison.sessions.len(), 7);

    // The rest day: neither done nor not done.
    let monday = &comparison.sessions[0];
    assert_eq!(monday.date, date("2026-12-28"));
    assert_eq!(monday.status, None);

    // The easy run: done.
    let tuesday = &comparison.sessions[1];
    assert_eq!(tuesday.status, Some(SessionStatus::Done));
    assert_eq!(tuesday.actual_distance_m, Some(14_500.0));
    // Within ten per cent of the planned distance: there is no difference
    // to state.
    assert_eq!(tuesday.difference, None);

    // The long run: done, short of the plan, and slower than the plan's
    // pace.
    let wednesday = &comparison.sessions[2];
    assert_eq!(wednesday.status, Some(SessionStatus::Done));
    assert_eq!(
        wednesday.difference.as_deref(),
        Some("2.7 km less than the 17.7 km target")
    );
    assert_eq!(
        wednesday.pace.as_deref(),
        Some("5:35 /km · 3 s/km slower than the plan's 5:00–5:32 /km")
    );

    // The intervals: the day went by and the session was not run.
    let thursday = &comparison.sessions[3];
    assert_eq!(thursday.status, Some(SessionStatus::NotDone));
    assert_eq!(thursday.actual_distance_m, None);
    assert_eq!(thursday.difference, None);
    assert_eq!(thursday.pace, None);

    // The days still to come are planned, not not done.
    let friday = &comparison.sessions[4];
    assert_eq!(friday.status, Some(SessionStatus::Planned));
    let sunday = &comparison.sessions[6];
    assert_eq!(sunday.status, Some(SessionStatus::Planned));
}

#[test]
fn a_pace_is_compared_only_when_both_of_them_exist() {
    let plan = canonical_plan();
    let comparison = compare_week(
        Some(&plan),
        friday(),
        &the_week_that_happened(),
        &words(),
        &context(),
    );
    // The general aerobic day: the method fixes a band and states no
    // pace, so there is no pace to compare the run's pace against.
    let tuesday = &comparison.sessions[1];
    assert_eq!(tuesday.pace, None);
    // The run had a pace; the plan did not. Nothing is compared.
    let saturday = &comparison.sessions[5];
    assert_eq!(saturday.pace, None);
    assert_eq!(saturday.status, Some(SessionStatus::Planned));
}

#[test]
fn a_pace_inside_the_plans_band_says_so() {
    let plan = canonical_plan();
    // The long run at 5:10 /km, inside the plan's 5:00–5:32.
    let facts = vec![WeekFact::new(
        date("2026-12-30"),
        Some(17_700.0),
        Some(310.0),
    )];
    let comparison = compare_week(Some(&plan), friday(), &facts, &words(), &context());
    let wednesday = &comparison.sessions[2];
    assert_eq!(
        wednesday.pace.as_deref(),
        Some("5:10 /km · within the plan's 5:00–5:32 /km")
    );
    // And a pace faster than the plan's band.
    let facts = vec![WeekFact::new(
        date("2026-12-30"),
        Some(17_700.0),
        Some(290.0),
    )];
    let comparison = compare_week(Some(&plan), friday(), &facts, &words(), &context());
    let wednesday = &comparison.sessions[2];
    assert_eq!(
        wednesday.pace.as_deref(),
        Some("4:50 /km · 10 s/km faster than the plan's 5:00–5:32 /km")
    );
}

#[test]
fn the_totals_are_the_days_that_have_gone_on_both_sides() {
    let plan = canonical_plan();
    let comparison = compare_week(
        Some(&plan),
        friday(),
        &the_week_that_happened(),
        &words(),
        &context(),
    );
    let totals = comparison.totals.expect("the week's totals");
    // The plan asked for 9 miles on the Tuesday, 11 on the Wednesday and
    // 11 on the Thursday: the days that have gone. The Friday is still
    // running, and it is not counted against the athlete.
    assert!(
        (totals.planned_m - 49_889.664).abs() < 0.001,
        "{}",
        totals.planned_m
    );
    // The athlete ran 14.5 km and 15 km.
    assert_eq!(totals.actual_m, 29_500.0);
    assert!(
        (totals.difference_m + 20_389.664).abs() < 0.001,
        "{}",
        totals.difference_m
    );
    assert_eq!(
        totals.line.as_deref(),
        Some("29.5 km against the plan's 49.9 km")
    );
}

#[test]
fn the_card_names_the_plan_the_threshold_and_the_entry_requirement() {
    let plan = canonical_plan();
    let comparison = compare_week(
        Some(&plan),
        friday(),
        &the_week_that_happened(),
        &words(),
        &context(),
    );
    assert_eq!(
        comparison.source.map(|source| source.line),
        Some("the Pfitzinger half marathon tier 2 plan".to_string())
    );
    let pacing = comparison.pacing.expect("the plan's pacing");
    assert_eq!(
        pacing.threshold_line.as_deref(),
        Some("paced with the threshold of 3 Nov 2026 · 165 bpm")
    );
    let entry = comparison.entry.expect("the entry requirement");
    assert_eq!(
        entry.requirement.as_deref(),
        Some("this level asks for 64.4-80.5 km a week")
    );
    assert_eq!(
        entry.athlete.as_deref(),
        Some("your last 4 weeks: 60.8, 61.1, 50.8, 6 km")
    );
}

#[test]
fn the_kind_of_the_run_is_read_against_the_kind_the_plan_prescribed() {
    let plan = canonical_plan();
    let comparison = compare_week(
        Some(&plan),
        friday(),
        &the_week_with_its_runs(),
        &words(),
        &context(),
    );

    // The Tuesday was prescribed as an easy run, and a long run was run.
    // **The distance comparison stays**: it is the neutral one.
    let tuesday = &comparison.sessions[1];
    assert_eq!(tuesday.status, Some(SessionStatus::Done));
    assert_eq!(tuesday.actual_distance_m, Some(14_500.0));
    let kind = tuesday.kind.as_ref().expect("the day's kind");
    assert_eq!(kind.kind.as_deref(), Some("a long run"));
    assert_eq!(
        kind.comparison.as_deref(),
        Some("a long run \u{00b7} a different kind from the planned session")
    );

    // The Wednesday was prescribed as a long run, and an easy run was run.
    let wednesday = &comparison.sessions[2];
    let kind = wednesday.kind.as_ref().expect("the day's kind");
    assert_eq!(kind.kind.as_deref(), Some("an easy run"));
    assert_eq!(
        kind.comparison.as_deref(),
        Some("an easy run \u{00b7} a different kind from the planned session")
    );

    // The Thursday's intervals were run at the threshold pace: the kind
    // that happened is the kind the plan prescribed.
    let thursday = &comparison.sessions[3];
    let kind = thursday.kind.as_ref().expect("the day's kind");
    assert_eq!(kind.kind.as_deref(), Some("a quality session"));
    assert_eq!(
        kind.comparison.as_deref(),
        Some("a quality session \u{00b7} the kind the plan prescribed")
    );

    // And the Friday's recovery run was run easy.
    let friday = &comparison.sessions[4];
    let kind = friday.kind.as_ref().expect("the day's kind");
    assert_eq!(kind.kind.as_deref(), Some("an easy run"));
    assert_eq!(
        kind.comparison.as_deref(),
        Some("an easy run \u{00b7} the kind the plan prescribed")
    );
}

#[test]
fn a_day_with_no_run_has_no_kind_and_a_rest_day_is_never_compared() {
    let plan = canonical_plan();
    let comparison = compare_week(
        Some(&plan),
        friday(),
        &the_week_with_its_runs(),
        &words(),
        &context(),
    );
    // The rest day: neither done nor not done, and no kind.
    let monday = &comparison.sessions[0];
    assert_eq!(monday.status, None);
    assert!(monday.kind.is_none());
    // The Saturday and the Sunday held no run.
    assert!(comparison.sessions[5].kind.is_none());
    assert!(comparison.sessions[6].kind.is_none());
}

#[test]
fn a_day_with_two_runs_of_different_kinds_has_no_kind() {
    let plan = canonical_plan();
    // An easy run and a long run on the same day: the day has no single
    // kind, and the week does not pick one.
    let facts = vec![
        WeekFact::new(date("2026-12-29"), Some(25_000.0), Some(300.0)).with_runs(vec![
            run(5_000.0, 30.0 * 60.0, Vec::new()),
            run(20_000.0, 100.0 * 60.0, Vec::new()),
        ]),
    ];
    let comparison = compare_week(Some(&plan), friday(), &facts, &words(), &context());
    let tuesday = &comparison.sessions[1];
    assert_eq!(tuesday.status, Some(SessionStatus::Done));
    assert!(tuesday.kind.is_none());
}

#[test]
fn the_kind_comparison_is_never_a_grade_and_the_status_stays_a_fact() {
    let plan = canonical_plan();
    let comparison = compare_week(
        Some(&plan),
        friday(),
        &the_week_with_its_runs(),
        &words(),
        &context(),
    );
    // The status is the plan engine's own: done, not done or planned. The
    // kind never changes it, and nothing here counts a score.
    let statuses: Vec<Option<SessionStatus>> = comparison
        .sessions
        .iter()
        .map(|session| session.status)
        .collect();
    assert_eq!(
        statuses,
        vec![
            None, // the rest day
            Some(SessionStatus::Done),
            Some(SessionStatus::Done),
            Some(SessionStatus::Done),
            Some(SessionStatus::Done),
            Some(SessionStatus::Planned),
            Some(SessionStatus::Planned),
        ]
    );
}

#[test]
fn every_line_the_card_prints_is_the_core_s_own_and_breaks_no_rule() {
    let plan = canonical_plan();
    for day in [
        date("2026-11-01"),
        date("2026-12-30"),
        friday(),
        date("2027-02-08"),
    ] {
        let comparison = compare_week(
            Some(&plan),
            day,
            &the_week_with_its_runs(),
            &words(),
            &context(),
        );
        let mut lines = vec![comparison.state_line.clone().unwrap_or_default()];
        lines.extend(
            comparison
                .totals
                .iter()
                .filter_map(|totals| totals.line.clone()),
        );
        lines.extend(
            comparison
                .sessions
                .iter()
                .filter_map(|session| session.difference.clone()),
        );
        lines.extend(
            comparison
                .sessions
                .iter()
                .filter_map(|session| session.pace.clone()),
        );
        lines.extend(
            comparison
                .sessions
                .iter()
                .filter_map(|session| session.kind.as_ref())
                .filter_map(|kind| kind.comparison.clone()),
        );
        lines.extend(
            comparison
                .sessions
                .iter()
                .filter_map(|session| session.kind.as_ref())
                .filter_map(|kind| kind.kind.clone()),
        );
        for line in lines {
            assert!(
                strings::lint::check_rendered_statement(&line).is_empty(),
                "{line}"
            );
            for banned in ["missed", "should", "score", "%", "good", "bad"] {
                assert!(!line.contains(banned), "{line}");
            }
        }
    }
}
