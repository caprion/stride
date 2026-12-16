//! The plan session's shape: what a session carries beside its words.
//!
//! Four rules the whole file is about:
//!
//! * **the anchor is a distance.** "half-marathon effort" is the half
//!   marathon's pace, and the rig resolves it through its own chain;
//! * **an anchor the vocabulary does not name is no anchor** — and a
//!   session with no anchor has no pace;
//! * **the table's row and what the session asked for sit side by side**,
//!   and neither is a verdict;
//! * **the shape never replaces the words.** The session's own label is
//!   the same with a shape as without one.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use stride_core::date::Date;
use stride_core::norwegian;
use stride_core::plan::{
    shape_reading, PlanSession, RepShape, SessionAnchor, SessionKind, SessionShape, StrengthSlot,
};
use stride_core::training_paces::Race;

/// The athlete's own race: the 10K in 41:36.
fn race() -> Race {
    Race::new(
        10_000.0,
        2_496.0,
        Date::parse("2026-10-12").expect("a date"),
    )
}

/// The shape of the session in the plan file: two ten-minute repetitions at
/// the half-marathon effort, with a two-minute recovery.
fn the_plan_sessions_shape() -> RepShape {
    RepShape {
        reps: 2,
        duration_s: 600,
        recovery_s: Some(120),
        anchor: Some(SessionAnchor::HalfMarathon),
    }
}

#[test]
fn an_anchor_is_a_distance_the_rig_resolves() {
    // "half-marathon effort" is the half marathon's pace.
    assert_eq!(
        SessionAnchor::of_words("2x10 min at subthreshold pace (half-marathon effort)"),
        Some(SessionAnchor::HalfMarathon)
    );
    // And "10K effort" is the 10K's.
    assert_eq!(
        SessionAnchor::of_words("2x10 min at 10K effort"),
        Some(SessionAnchor::TenK)
    );
    // The names are the rig's own.
    assert_eq!(SessionAnchor::TenK.label(), "10K");
    assert_eq!(SessionAnchor::HalfMarathon.label(), "half marathon");
    assert_eq!(SessionAnchor::TenK.distance_m(), 10_000.0);
    assert_eq!(SessionAnchor::HalfMarathon.distance_m(), 21_097.5);
}

#[test]
fn an_anchor_the_vocabulary_does_not_name_is_no_anchor() {
    // A race is not an anchor: the words name a distance and nothing else.
    assert_eq!(SessionAnchor::of_words("Race Day: 10K"), None);
    assert_eq!(SessionAnchor::of_words("Run 8 km easy"), None);
    // And a distance the rig does not name is no anchor either.
    assert_eq!(SessionAnchor::of_words("2x10 min at 20k effort"), None);
}

#[test]
fn the_reading_resolves_the_anchor_for_the_athlete() {
    let reading = norwegian::rep_reading(&the_plan_sessions_shape(), Some(&race()));
    // The session's own anchor, resolved for this athlete: the half
    // marathon's pace, and one pace — the anchor is a race, not a band.
    let asked = reading.asked.expect("a pace");
    assert!(asked.is_single());
    assert!((asked.fast_s_per_km - 261.03).abs() < 0.2);
}

#[test]
fn the_table_s_row_and_the_session_s_ask_sit_side_by_side() {
    let reading = norwegian::rep_reading(&the_plan_sessions_shape(), Some(&race()));

    // The guide's own row for a ten-minute repetition: the 25-30k race
    // pace.
    let row = reading.row.expect("the table's row");
    assert_eq!(row.duration_minutes, 10);
    assert_eq!(row.anchor_label, "25-30k race pace");

    // The table's row and the session's own anchor do not agree, and the
    // rig says so as a fact — not as a verdict.
    assert_eq!(reading.agrees, Some(false));

    // Both facts are stated, each one naming its own source.
    let table = norwegian::table_line(&reading).expect("the table's line");
    assert!(table.contains("25-30k race pace"), "the line was {table}");
    let asked = norwegian::asked_line(&reading).expect("the asked line");
    assert!(asked.contains("half marathon pace"), "the line was {asked}");
}

#[test]
fn a_row_the_session_s_anchor_agrees_with_is_agreed() {
    // A six-minute repetition at the half-marathon effort: the guide's own
    // row for six minutes is the 20k / half-marathon pace, and the half
    // marathon is one of the two races that row is read against.
    let shape = RepShape {
        reps: 4,
        duration_s: 360,
        recovery_s: Some(90),
        anchor: Some(SessionAnchor::HalfMarathon),
    };
    let reading = norwegian::rep_reading(&shape, Some(&race()));
    assert_eq!(reading.agrees, Some(true));
    let row = reading.row.expect("the table's row");
    assert_eq!(row.anchor_label, "20k / half-marathon race pace");
}

#[test]
fn a_repetition_the_table_has_no_row_for_says_so() {
    // Four eight-minute repetitions: the table's rows are three, six and
    // ten minutes, and the rig does not read the nearest one.
    let shape = RepShape {
        reps: 4,
        duration_s: 480,
        recovery_s: None,
        anchor: Some(SessionAnchor::TenK),
    };
    let reading = norwegian::rep_reading(&shape, Some(&race()));
    assert!(reading.row.is_none());
    assert_eq!(reading.agrees, None);
    let line = norwegian::no_row_line(&reading).expect("the line");
    assert!(line.contains("8 min"), "the line was {line}");
    // And the session's own ask still stands on its own.
    assert!(norwegian::asked_line(&reading).is_some());
}

#[test]
fn without_a_race_there_is_no_pace_and_the_reason_is_the_core_s_own() {
    let reading = norwegian::rep_reading(&the_plan_sessions_shape(), None);
    assert!(reading.asked.is_none());
    assert_eq!(
        reading.band.missing(),
        Some(stride_core::training_paces::MissingInput::NoRaceTime)
    );
    // The row is still the row: the table does not need the athlete.
    assert!(reading.row.is_some());
}

#[test]
fn a_session_carries_its_shape_beside_its_words() {
    let shape = SessionShape::Reps(the_plan_sessions_shape());
    let session = PlanSession::with_shape(
        Date::parse("2026-05-12").expect("a date"),
        SessionKind::Quality,
        Some(8_000.0),
        Some(shape),
    );
    // The label is the core's own rendering, and the shape does not touch
    // it: the words stay as they were.
    assert_eq!(session.label, "8 km · quality");
    assert!(session.shape.is_some());
}

#[test]
fn the_strength_slots_are_the_session_s_own_words() {
    let slots = vec![
        StrengthSlot {
            name: "Primer".to_string(),
            exercises: 1,
        },
        StrengthSlot {
            name: "Main Hip Hinge".to_string(),
            exercises: 3,
        },
    ];
    let shape = SessionShape::Strength { slots };
    let reading = shape_reading(&shape, Some(&race()));
    // The guide's table has nothing to say about a strength session, and
    // the rig does not invent a pace for one.
    assert!(reading.table.is_none());
    assert!(reading.asked.is_none());
    let read = reading.slots.expect("the slots");
    assert_eq!(read[0].name, "Primer");
    assert_eq!(read[1].exercises, 3);
}

#[test]
fn the_shape_s_own_lines_are_the_rig_s_words() {
    let shape = the_plan_sessions_shape();
    let reps = stride_core::plan::shape_reps_line(&shape).expect("the line");
    assert_eq!(reps, "2 x 10 min");
    let recovery = stride_core::plan::shape_recovery_line(&shape).expect("the line");
    assert_eq!(recovery, "2 min recovery");
    let anchor = stride_core::plan::shape_anchor_line(&shape).expect("the line");
    assert_eq!(anchor, "half marathon pace");
}
