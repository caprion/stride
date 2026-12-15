//! The decoder reads the workout the watch recorded.
//!
//! **No file of the frozen corpus carries a workout.** The corpus is the
//! rig's own history and it holds no structured workout, so the decoder's
//! reading of one has no file of the corpus to be proven against. The file
//! this test reads is written here, at run time, by the testkit — and it
//! is read with the rig's own decoder, not a reader of its own.

// The tests are allowed to panic and to expect: they are a separate crate,
// not a `#[cfg(test)]` module, so the lint configuration does not reach them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use stride_ingest::{decode_fit, FitStepIntensity};
use stride_testkit::fit_workout::{write, WorkoutLap, WorkoutStep};

/// The step the written workout carries.
fn step() -> WorkoutStep {
    WorkoutStep {
        text: "Race goal pace.".to_owned(),
        // Active.
        intensity: 0,
        // A speed target.
        target_type: 0,
        // 2.700 and 2.900 metres per second, as the file writes them.
        target_low: 2_700,
        target_high: 2_900,
    }
}

#[test]
fn a_lap_carries_the_step_the_watch_recorded_for_it() {
    let bytes = write(
        &[step()],
        &[WorkoutLap {
            step: Some(0),
            distance_m: 400,
            duration_s: 100,
        }],
    );
    let activity = decode_fit(&bytes, "a-workout.fit").expect("the file is read");
    assert_eq!(activity.laps.len(), 1);

    let step = activity.laps[0]
        .step
        .as_ref()
        .expect("the lap carries the step it was given");
    assert_eq!(step.text.as_deref(), Some("Race goal pace."));
    assert_eq!(step.intensity, Some(FitStepIntensity::Active));
    // The quick end of the band the step asked for: a thousand metres in
    // 2.9 metres per second.
    let pace = step
        .target_pace_s_per_km
        .expect("the step asked for a pace");
    assert!(
        (pace - 1_000.0 / 2.9).abs() < 0.001,
        "the pace is the quick end of the band: {pace}"
    );
}

#[test]
fn a_lap_that_belongs_to_no_step_carries_none() {
    let bytes = write(
        &[step()],
        &[
            WorkoutLap {
                step: None,
                distance_m: 400,
                duration_s: 100,
            },
            WorkoutLap {
                step: Some(0),
                distance_m: 400,
                duration_s: 100,
            },
        ],
    );
    let activity = decode_fit(&bytes, "a-workout.fit").expect("the file is read");
    assert_eq!(activity.laps.len(), 2);
    assert!(
        activity.laps[0].step.is_none(),
        "a lap that points at no step carries none"
    );
    assert!(
        activity.laps[1].step.is_some(),
        "the lap that points at the step carries it"
    );
}

#[test]
fn a_step_that_is_not_a_speed_target_is_not_a_pace() {
    let mut step = step();
    // A heart-rate target: the same fields, a different meaning.
    step.target_type = 1;
    let bytes = write(
        &[step],
        &[WorkoutLap {
            step: Some(0),
            distance_m: 400,
            duration_s: 100,
        }],
    );
    let activity = decode_fit(&bytes, "a-workout.fit").expect("the file is read");
    let step = activity.laps[0]
        .step
        .as_ref()
        .expect("the lap carries its step");
    assert!(
        step.target_pace_s_per_km.is_none(),
        "a heart-rate target is not a pace"
    );
}
