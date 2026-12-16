//! The steady rule: what a steady stretch inside a run is.
//!
//! **A port, not a rewrite.** The rule lives in the lab (`stride-mvp`,
//! `src/core/efficiency.ts`); the written contract is the lab's semantics
//! document (`docs/classifier-semantics.md`, "The steady rule"), and its
//! executable half is the lab's own test (`test/core.test.ts`).
//!
//! > A run qualifies when it holds **one continuous stretch of at least
//! > twelve minutes inside the athlete's own easy heart-rate band**, after
//! > the warm-up. The measure uses the **longest** such stretch, so every
//! > run is measured the same way.
//! >
//! > Excluded: races, quality sessions, long runs that carry a tempo or
//! > progression block, runs under twenty minutes, and runs with no heart
//! > rate.
//!
//! ## What it refuses
//!
//! * **No pace-to-heart-rate conversion.** The pace is read where the pace
//!   was measured — from the file's own samples — and the heart rate is read
//!   from the same samples. Neither is turned into the other.
//! * **No band of its own.** The band is the athlete's own: the general
//!   aerobic rung of their ladder, and nothing else. A run outside the band
//!   is not "nearly steady": it is not steady.
//! * **No zero.** A run with no heart rate, no samples or no stretch is
//!   **not measured**, and the measure says how many runs it used.

use crate::classify::{Classification, Point, RunFacts, RunRole};
use crate::training_paces::HeartRateBand;

/// The least a steady stretch may last.
pub const MIN_STRETCH_S: f64 = 12.0 * 60.0;

/// The warm-up: the first six minutes of a run are not measured.
///
/// The stretch is read **after** the warm-up, so a run that holds its easy
/// band only while it gets going does not count.
pub const WARMUP_S: f64 = 6.0 * 60.0;

/// The least a run may move for to be measured at all.
pub const MIN_RUN_S: f64 = 20.0 * 60.0;

/// The least the stretch's own samples may weigh.
///
/// The stretch is long enough by its own bounds; this is the second rule,
/// and it is about the **weight** of the samples inside it: a stretch whose
/// samples carry too little time is not a measurement.
pub const MIN_WEIGHT_S: f64 = 10.0 * 60.0;

/// The fastest a stretch may be, in seconds per kilometre.
pub const PACE_FAST_S: f64 = 220.0;

/// The slowest a stretch may be, in seconds per kilometre.
pub const PACE_SLOW_S: f64 = 600.0;

/// The window the pace is read over.
pub const ROLLING_S: f64 = 60.0;

/// The longest gap a stretch may hold open.
pub const MAX_GAP_S: f64 = 20.0;

/// The steady stretch of one run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SteadyStretch {
    /// The stretch's pace, in seconds per kilometre.
    ///
    /// The pace of the stretch, read from the file's own samples — the pace
    /// the athlete ran at while the heart rate sat inside the band.
    pub pace_s_per_km: f64,
    /// The stretch's average heart rate, in beats per minute.
    pub heart_rate_bpm: f64,
    /// How long the stretch was.
    pub duration_s: f64,
    /// How far the stretch went.
    pub distance_m: f64,
}

/// The steady stretch of a run, when it holds one.
///
/// `None` when the run does not qualify, when it holds no stretch of the
/// required length, or when the samples inside the stretch weigh too little
/// to measure. **A run that cannot be measured is not a run with a zero
/// pace**: it is a run the measure does not count, and the measure says how
/// many runs it used.
pub fn stretch(
    facts: &RunFacts,
    classification: &Classification,
    band: &HeartRateBand,
) -> Option<SteadyStretch> {
    if !qualifies(facts, classification) {
        return None;
    }
    // The band is a range: "inside the easy band" is a statement about a
    // band with two edges. A ceiling has no lower edge, so a run cannot be
    // inside it, and the measure says so rather than guessing an edge.
    let HeartRateBand::Range {
        from_bpm, to_bpm, ..
    } = band
    else {
        return None;
    };

    let points = crate::classify::rolling_pace(&facts.samples, ROLLING_S);
    let stretches = crate::classify::segments(
        &points,
        |point| inside(point, *from_bpm, *to_bpm),
        MIN_STRETCH_S,
        MAX_GAP_S,
        f64::INFINITY,
    );
    // The **longest** stretch, so every run is measured the same way: the
    // first of the longest ones, as the lab reads them.
    let mut best: Option<&crate::classify::Segment> = None;
    for stretch in &stretches {
        let longer = match best {
            None => true,
            Some(current) => stretch.duration_s > current.duration_s,
        };
        if longer {
            best = Some(stretch);
        }
    }
    let best = best?;

    // The samples inside the stretch: the ones that carry a heart rate and
    // a pace. The stretch's own numbers are the weighted means of them.
    let inside: Vec<&Point> = points
        .iter()
        .filter(|point| {
            point.elapsed_s >= best.start_s
                && point.elapsed_s <= best.end_s
                && point.heart_rate_bpm.is_some()
                && point.pace.is_finite()
        })
        .collect();
    let weight: f64 = inside.iter().map(|point| point.weight_s).sum();
    if weight < MIN_WEIGHT_S {
        return None;
    }
    let pace: f64 = inside.iter().map(|point| point.pace * point.weight_s).sum();
    let heart_rate: f64 = inside
        .iter()
        .map(|point| point.heart_rate_bpm.unwrap_or_default() * point.weight_s)
        .sum();
    Some(SteadyStretch {
        pace_s_per_km: pace / weight,
        heart_rate_bpm: heart_rate / weight,
        duration_s: best.duration_s,
        distance_m: best.distance_m,
    })
}

/// Whether a run is measured by the steady rule at all.
///
/// The exclusions are the lab's own: a race is not a steady run, a quality
/// session is the hard work rather than the usual, a long run that carries a
/// tempo or a progression block is the hard work too, a run under twenty
/// minutes is too short to hold a stretch, and a run with no heart rate
/// cannot be read against a band.
fn qualifies(facts: &RunFacts, classification: &Classification) -> bool {
    match classification.role {
        RunRole::Race | RunRole::Quality => return false,
        RunRole::Long => {
            // A long run that carries a tempo or a progression block is the
            // hard work, and the hard work is not the usual.
            if !classification.marks.is_empty() || classification.sublabel.is_some() {
                return false;
            }
        }
        RunRole::Easy => {}
    }
    if facts.moving_s < MIN_RUN_S {
        return false;
    }
    match facts.avg_heart_rate_bpm {
        None => false,
        Some(bpm) => bpm > 0.0 && bpm.is_finite(),
    }
}

/// Whether a point sits inside the band, after the warm-up.
///
/// The pace is inside a sane range as well: a stretch at a walking pace, or
/// at a sprint, is not an easy stretch whatever the heart rate says.
fn inside(point: &Point, from_bpm: f64, to_bpm: f64) -> bool {
    if point.elapsed_s < WARMUP_S {
        return false;
    }
    let Some(heart_rate) = point.heart_rate_bpm else {
        return false;
    };
    if heart_rate < from_bpm || heart_rate > to_bpm {
        return false;
    }
    if !point.pace.is_finite() {
        return false;
    }
    point.pace >= PACE_FAST_S && point.pace <= PACE_SLOW_S
}
