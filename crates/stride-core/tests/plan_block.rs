//! The block in force, week by week.
//!
//! The whole block is one domain thing: the calendar weeks of the plan's
//! own days, the target of each week, the counts of each week and the
//! state each week stands in against the athlete's day.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use stride_core::date::Date;
use stride_core::plan::{results_of_at, PlanBlock, PlanSession, PlanSource, RunFact, SessionKind};
use stride_core::plan_block::{block_of, race_of, week_holds_race, BlockRace, WeekState};

fn date(text: &str) -> Date {
    Date::parse(text).expect("a test date")
}

/// A block of three weeks: one over, one running, one to come.
fn block() -> PlanBlock {
    let sessions = vec![
        PlanSession::new(date("2026-05-04"), SessionKind::Easy, Some(8_000.0)),
        PlanSession::new(date("2026-05-06"), SessionKind::Long, Some(16_000.0)),
        PlanSession::new(date("2026-05-08"), SessionKind::Rest, Some(0.0)),
        PlanSession::new(date("2026-05-11"), SessionKind::Easy, Some(9_000.0)),
        PlanSession::new(date("2026-05-12"), SessionKind::Quality, Some(10_000.0)),
        PlanSession::new(date("2026-05-18"), SessionKind::Easy, Some(7_000.0)),
        PlanSession::new(
            date("2026-05-24"),
            SessionKind::Other("race".to_string()),
            Some(10_000.0),
        ),
    ];
    PlanBlock::new(PlanSource::Prescribed, "the block".to_string(), sessions)
}

#[test]
fn the_block_is_the_calendar_weeks_of_its_own_days() {
    let block = block();
    let facts = vec![RunFact::new(date("2026-05-04"), Some(7_500.0))];
    let results = results_of_at(&block, &facts, date("2026-05-12"));
    let read = block_of(&results, date("2026-05-12"));

    assert_eq!(read.weeks.len(), 3);
    assert_eq!(read.weeks[0].start, date("2026-05-04"));
    assert_eq!(read.weeks[0].end, date("2026-05-10"));
    assert_eq!(read.weeks[1].start, date("2026-05-11"));
    assert_eq!(read.weeks[1].end, date("2026-05-17"));
    assert_eq!(read.weeks[2].start, date("2026-05-18"));
    assert_eq!(read.weeks[2].end, date("2026-05-24"));

    // The weeks are numbered from one.
    assert_eq!(read.weeks[0].number, 1);
    assert_eq!(read.weeks[2].number, 3);
}

#[test]
fn the_span_is_the_first_and_the_last_day_the_plan_named() {
    let block = block();
    let results = results_of_at(&block, &[], date("2026-05-12"));
    let read = block_of(&results, date("2026-05-12"));

    assert_eq!(read.start, Some(date("2026-05-04")));
    assert_eq!(read.end, Some(date("2026-05-24")));
}

#[test]
fn a_week_says_where_it_stands() {
    let block = block();
    let facts = vec![RunFact::new(date("2026-05-04"), Some(7_500.0))];
    let results = results_of_at(&block, &facts, date("2026-05-12"));
    let read = block_of(&results, date("2026-05-12"));

    assert_eq!(read.weeks[0].state, WeekState::Past);
    assert_eq!(read.weeks[1].state, WeekState::Current);
    assert_eq!(read.weeks[2].state, WeekState::Future);
}

#[test]
fn a_week_counts_the_engines_own_statuses() {
    let block = block();
    let facts = vec![RunFact::new(date("2026-05-04"), Some(7_500.0))];
    let results = results_of_at(&block, &facts, date("2026-05-12"));
    let read = block_of(&results, date("2026-05-12"));

    let week = &read.weeks[0];
    assert_eq!(week.done, 1);
    assert_eq!(week.not_done, 2);
    assert_eq!(week.planned, 0);
    // The target is the sum of the days the plan named.
    assert_eq!(week.target_m, 24_000.0);
}

#[test]
fn the_race_is_the_last_one_inside_the_block() {
    let block = block();
    let results = results_of_at(&block, &[], date("2026-05-12"));
    let read = block_of(&results, date("2026-05-12"));

    let races = vec![
        BlockRace {
            date: date("2026-04-12"),
            distance_m: 10_000.0,
            label: "the spring 10K".to_string(),
        },
        BlockRace {
            date: date("2026-05-24"),
            distance_m: 10_000.0,
            label: "10K".to_string(),
        },
        BlockRace {
            date: date("2026-06-07"),
            distance_m: 10_000.0,
            label: "a later 10K".to_string(),
        },
    ];

    // The race before the block and the race after it are not this
    // block's race.
    let race = race_of(&races, &read).expect("a race");
    assert_eq!(race.date, date("2026-05-24"));

    // And it is the week that holds it.
    assert!(week_holds_race(&read.weeks[2], race));
    assert!(!week_holds_race(&read.weeks[1], race));
}

#[test]
fn a_block_with_no_race_has_none() {
    let block = block();
    let results = results_of_at(&block, &[], date("2026-05-12"));
    let read = block_of(&results, date("2026-05-12"));

    let races = vec![BlockRace {
        date: date("2026-04-12"),
        distance_m: 10_000.0,
        label: "the spring 10K".to_string(),
    }];
    assert!(race_of(&races, &read).is_none());
}

#[test]
fn a_day_the_plan_did_not_name_is_not_a_day_of_the_week() {
    let block = block();
    let results = results_of_at(&block, &[], date("2026-05-12"));
    let read = block_of(&results, date("2026-05-12"));

    // The running week names two days: the 11th and the 12th. The rest of
    // the week is not a week of rest days — it is a week the plan said
    // nothing about.
    assert_eq!(read.weeks[1].results.len(), 2);
}
