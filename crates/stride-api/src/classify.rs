//! The seam to the core's classifier.
//!
//! **One reading of a run, for every reader of the classifier.** The
//! classifier reads a run from its own facts, its samples and its laps;
//! two readers that read it differently would answer differently about one
//! run, so the reading lives here and every reader comes to it.
//!
//! ## What the reading is
//!
//! * the **row's own facts** — the distance, the moving time, the average
//!   heart rate and the name;
//! * the **file's samples** — the points the run was made of;
//! * the **file's laps** — each one with the time it began and the
//!   distance it began at.
//!
//! **The file is the source of truth.** The samples and the laps come from
//! the run's own file when it can be decoded, and a run whose file cannot
//! be read keeps its own totals and carries no samples — the classifier
//! then reads the run on what it has, and never on what it does not.

use stride_core::classify::{Lap, RunFacts, Sample, Step, StepIntensity};
use stride_core::date::Date;
use stride_ingest::{FitActivity, FitLap, FitStep, FitStepIntensity};

use crate::state::Api;

/// One run, as the classifier reads it.
///
/// The file is decoded through the cache — the one place a FIT file is
/// decoded — and the run's own row carries the facts the file does not.
pub fn run_facts(api: &Api, run: &stride_store::ActivitySummary) -> RunFacts {
    let decoded = crate::routes::series::decoded(api, run.id);
    let (samples, laps) = match decoded.as_ref() {
        None => (Vec::new(), Vec::new()),
        Some(activity) => (samples_of(activity), laps_of(activity)),
    };
    RunFacts {
        distance_m: run.distance_m,
        moving_s: run.moving_time_s,
        avg_heart_rate_bpm: run.avg_hr,
        name: run.name.clone(),
        // The run's own day: the declared race is read against it.
        date: Date::parse(&run.local_date),
        samples,
        laps,
        // The rig stores no workout type the athlete set by hand, so the
        // rule that reads one is never reached.
        override_role: None,
    }
}

/// The samples of a run, as the classifier reads them.
fn samples_of(activity: &FitActivity) -> Vec<Sample> {
    activity
        .samples
        .iter()
        .map(|sample| Sample {
            elapsed_s: sample.elapsed_s,
            distance_m: sample.distance_m,
            speed_ms: sample.speed_ms,
            heart_rate_bpm: sample.heart_rate_bpm,
        })
        .collect()
}

/// The laps of a run, as the classifier reads them.
///
/// The lap's own bounds come from the file: the time it began is the
/// elapsed time at the end of the lap before it, and the distance it began
/// at is the distance of the laps before it.
///
/// **The file's lap bounds are the ends of the laps**, and the lap's own
/// `elapsed_s` is its *span* — the time the lap itself took. A lap that
/// begins where the last one ended is a lap the file's bounds say so.
fn laps_of(activity: &FitActivity) -> Vec<Lap> {
    let mut start_distance_m = 0.0;
    activity
        .laps
        .iter()
        .enumerate()
        .map(|(index, lap)| {
            let start_s = if index == 0 {
                0.0
            } else {
                activity.lap_bounds.get(index - 1).copied().unwrap_or(0.0)
            };
            let distance_m = lap_distance(lap);
            let lap = Lap {
                index: usize::try_from(lap.lap_index).unwrap_or(index + 1),
                start_s,
                start_distance_m,
                duration_s: lap.duration_s,
                distance_m,
                avg_heart_rate_bpm: lap.avg_hr.map(|rate| rate as f64),
                // The step the file recorded for this lap, when it
                // recorded one.
                step: lap.step.as_ref().map(step_of),
            };
            start_distance_m += distance_m;
            lap
        })
        .collect()
}

/// The step, as the classifier reads it.
///
/// **The classifier's vocabulary has five words and the file has seven.**
/// The file's *interval* and *other* steps, and a step the file did not
/// grade at all, are ordinary work to the classifier — which is how the
/// rules read them: nothing about a step's grade takes it out of the hard
/// work but a recovery, a warm-up or a cool-down.
fn step_of(step: &FitStep) -> Step {
    Step {
        text: step.text.clone().unwrap_or_default(),
        intensity: match step.intensity {
            Some(FitStepIntensity::Rest) => StepIntensity::Rest,
            Some(FitStepIntensity::Recovery) => StepIntensity::Recovery,
            Some(FitStepIntensity::Warmup) => StepIntensity::Warmup,
            Some(FitStepIntensity::Cooldown) => StepIntensity::Cooldown,
            Some(FitStepIntensity::Active)
            | Some(FitStepIntensity::Interval)
            | Some(FitStepIntensity::Other)
            | None => StepIntensity::Active,
        },
        target_pace_s_per_km: step.target_pace_s_per_km,
    }
}

/// The lap's own distance.
///
/// The **running** distance when the file carries one: the lap's time is
/// measured over the running samples alone, so the two have to agree, or
/// the lap's pace is the pace of something the athlete did not do. The
/// lap's own distance only when the file carries no running distance at
/// all.
fn lap_distance(lap: &FitLap) -> f64 {
    lap.running_distance_m.unwrap_or(lap.distance_m)
}

/**
 * The classification of one run, read the way the route reads it.
 *
 * **One reading, two readers.** The route that answers "what kind of run
 * was this" and the plan's week that answers "what kind of run did that
 * day hold" both come here, so they cannot disagree: the same file, the
 * same week, the same ladder, the same decision.
 */
pub fn classify_run(
    api: &crate::state::Api,
    summary: &stride_store::ActivitySummary,
) -> crate::error::ApiResult<Option<stride_core::classify::Classification>> {
    use stride_core::classify::{ClassifyContext, DeclaredRace};

    let today = crate::routes::today(api)?;
    let facts = crate::athlete::Facts::read(api, today)?;
    let ladder = facts.ladder();
    let run_facts = run_facts(api, summary);
    let week = crate::routes::classification::week_of(api, &summary.local_date)?;
    let declared_race = facts.race.as_ref().map(|race| DeclaredRace {
        distance_m: race.distance_m,
        date: race.date,
    });
    let context = ClassifyContext {
        ladder: Some(ladder),
        max_heart_rate: facts.max_heart_rate(),
        week_distance_m: week.distance_m,
        week_longest_m: week.longest_m,
        week_runs: week.runs,
        week_complete: week.complete,
        declared_race,
        median_steady_pace_s: None,
    };
    Ok(Some(stride_core::classify::classify(&run_facts, &context)))
}
