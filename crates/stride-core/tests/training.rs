//! The athlete's own training: the gym blocks, the plyometric blocks, and
//! the rules that place them.
//!
//! Five rules the whole file is about:
//!
//! * **the block is the athlete's own.** The rig resolves the id the plan
//!   wrote against the athlete's own blocks, and it invents nothing;
//! * **a block the rig does not hold is a block the rig does not guess
//!   at** — the answer says so, and the session keeps its own words;
//! * **the gym work is on a hard day and the plyometric work is on an
//!   easy day** — the athlete's own rule, and the rig reads it;
//! * **a day off is neither a hard day nor an easy day**, so the rule is
//!   not broken by it;
//! * **the day's own kind decides**, not the plan's phase and not the
//!   distance.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use stride_core::plan::SessionKind;
use stride_core::training::{self, TrainingDay, TrainingKind};

/// The hard days, by the book's own kinds.
const HARD: [SessionKind; 4] = [
    SessionKind::Quality,
    SessionKind::Threshold,
    SessionKind::Vo2Max,
    SessionKind::Long,
];

/// The easy days, by the book's own kinds.
const EASY: [SessionKind; 3] = [
    SessionKind::Easy,
    SessionKind::Recovery,
    SessionKind::GeneralAerobic,
];

#[test]
fn the_catalogue_holds_the_athletes_blocks() {
    let ids: Vec<&str> = training::catalogue()
        .iter()
        .map(|block| block.id.as_str())
        .collect();
    assert_eq!(
        ids,
        vec![
            "legs",
            "upper",
            "plyo-a",
            "plyo-b",
            "plyo-c",
            "plyo-deload",
            "plyo-taper",
        ]
    );
}

#[test]
fn every_block_carries_its_kind_and_its_day() {
    for block in training::catalogue() {
        assert!(!block.name.is_empty(), "{} carries no name", block.id);
        assert!(block.minutes > 0, "{} carries no length", block.id);
        assert!(
            !block.exercises.is_empty(),
            "{} carries no movements",
            block.id
        );
        assert!(!block.guidance.is_empty(), "{} carries no note", block.id);
    }
}

#[test]
fn the_gym_blocks_are_hard_days_and_the_plyo_blocks_are_easy_days() {
    for block in training::catalogue() {
        match block.kind {
            TrainingKind::Gym => {
                assert_eq!(block.day, TrainingDay::Hard, "{} is a gym block", block.id)
            }
            TrainingKind::Plyo => {
                assert_eq!(block.day, TrainingDay::Easy, "{} is a plyo block", block.id)
            }
        }
    }
}

#[test]
fn the_legs_block_is_the_athletes_own_five_movements() {
    let legs = training::block("legs").expect("the rig holds the legs block");
    let names: Vec<&str> = legs
        .exercises
        .iter()
        .map(|exercise| exercise.name.as_str())
        .collect();
    assert_eq!(
        names,
        vec![
            "Deadlift",
            "Bulgarian split squat",
            "Hamstring curl",
            "Calf raise",
            "Dead bug",
        ]
    );
    assert!(legs.exercises.iter().all(|exercise| exercise.sets > 0));
}

#[test]
fn the_upper_block_is_the_athletes_own_five_movements() {
    let upper = training::block("upper").expect("the rig holds the upper block");
    let names: Vec<&str> = upper
        .exercises
        .iter()
        .map(|exercise| exercise.name.as_str())
        .collect();
    assert_eq!(
        names,
        vec!["Overhead press", "Row", "Push-ups", "Face pull", "Plank"]
    );
}

#[test]
fn a_block_the_rig_does_not_hold_is_not_invented() {
    assert!(training::block("the-athlete-never-wrote-this").is_none());
    assert!(training::reading("the-athlete-never-wrote-this").is_none());
    let line = training::missing_line("the-athlete-never-wrote-this");
    assert!(
        line.contains("the-athlete-never-wrote-this"),
        "the line was {line}"
    );
}

#[test]
fn the_gym_on_a_hard_day_is_placed_and_the_gym_on_an_easy_day_is_not() {
    let placed = training::check_placement("legs", Some(TrainingDay::Hard)).expect("a reading");
    assert!(placed.placed);
    assert!(placed.line.contains("Legs"), "the line was {}", placed.line);

    let misplaced = training::check_placement("legs", Some(TrainingDay::Easy)).expect("a reading");
    assert!(!misplaced.placed);
    assert!(
        misplaced.line.contains("an easy day"),
        "the line was {}",
        misplaced.line
    );
}

#[test]
fn the_plyo_on_a_hard_day_is_not_placed() {
    let misplaced =
        training::check_placement("plyo-a", Some(TrainingDay::Hard)).expect("a reading");
    assert!(!misplaced.placed);
    let placed = training::check_placement("plyo-a", Some(TrainingDay::Easy)).expect("a reading");
    assert!(placed.placed);
}

#[test]
fn a_day_off_is_neither_hard_nor_easy() {
    assert_eq!(SessionKind::Rest.day(), None);
    assert_eq!(SessionKind::RestCross.day(), None);
    // And the rule is not broken by it.
    let placed = training::check_placement("legs", None).expect("a reading");
    assert!(placed.placed);
}

#[test]
fn the_kinds_decide_the_days() {
    for kind in HARD {
        assert_eq!(kind.day(), Some(TrainingDay::Hard), "{kind:?}");
    }
    for kind in EASY {
        assert_eq!(kind.day(), Some(TrainingDay::Easy), "{kind:?}");
    }
}

#[test]
fn the_gym_days_keep_the_athletes_own_distance_apart() {
    let rule = training::spacing_of(TrainingKind::Gym).expect("the rule");
    assert_eq!(rule.min_days, Some(2));
    let line = training::spacing_line(TrainingKind::Gym, 1).expect("a line");
    assert!(line.contains('1'), "the line was {line}");
}

#[test]
fn the_reading_carries_the_blocks_own_words() {
    let reading = training::reading("plyo-a").expect("the rig holds the block");
    assert_eq!(reading.name, "Plyo A");
    assert_eq!(reading.kind_key, "plyo");
    assert_eq!(reading.day_key, "easy");
    assert_eq!(reading.minutes, 20);
    assert_eq!(reading.when, "before the run");
    assert_eq!(reading.exercises.len(), 5);
    let line = reading.exercises[0].line();
    assert!(line.contains("Pogo hops"), "the line was {line}");
}

#[test]
fn the_gym_blocks_sit_after_the_run_and_the_plyo_blocks_before_it() {
    for block in training::catalogue() {
        match block.kind {
            TrainingKind::Gym => {
                assert_eq!(block.when, "after the run", "{} is a gym block", block.id)
            }
            TrainingKind::Plyo => {
                assert_eq!(block.when, "before the run", "{} is a plyo block", block.id)
            }
        }
    }
}
