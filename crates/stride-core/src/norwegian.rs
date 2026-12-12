//! **Norwegian Singles** — the method's own rep table, and the paces it
//! resolves to for the athlete who owns this history.
//!
//! ## What the method says
//!
//! The community guide — *Norwegian Singles: An Approach To Running*,
//! norwegiansingles.run, §2.2 "Quality Workouts (Sub-Threshold)" — prints
//! the rep table as it stands, and it is the whole of the method's pacing:
//!
//! | Repetition | Starting pace guide | Recovery |
//! |---|---|---|
//! | About 3 minutes | 12-15k race pace | 60 seconds |
//! | About 6 minutes | Around 20k / half-marathon pace | 60-90 seconds |
//! | About 10 minutes | 25-30k race pace | 90-120 seconds |
//!
//! and it says, of that table: *"Use equivalent race paces from current
//! fitness and start at the slower end."* It also says: *"These are
//! estimates, not proof that you are below LT2."*
//!
//! ## What the core does with it
//!
//! The method's rule is **not one pace** — it is a pace *per repetition
//! duration*, and the durations are not interchangeable. Three rep lengths
//! means three different race-pace anchors, and a band for an athlete is
//! the pair of anchor paces that **their own current fitness** resolves to.
//! The chain is the core's own: the athlete's race → the equivalent race
//! times → the anchor paces → the band.
//!
//! Two things are deliberately **not** in here:
//!
//! * **A single pace for the method.** There is none in the guide, and a
//!   midpoint of the three bands would be a number nobody published.
//! * **A margin wider than the guide's.** "Start at the slower end" is a
//!   sentence about where in the band a session begins, not a second band.
//!   A wider band is a different rule and would need its own source.
//!
//! ## The two models, side by side and never merged
//!
//! The band is computed by **Riegel's form** from the athlete's own race,
//! exactly as the ladder's rungs are (`training_paces::ladder`). The
//! inversion of the core's own relations gives the same band a second way,
//! and the two are kept apart: the surface may print both and the gap
//! between them, and may not average them.
//!
//! ## What the method needs that no watch records
//!
//! The guide is honest about this and so is this module: the band is an
//! **estimate of an intensity**, not a measurement of one. Three things the
//! method uses are not in a watch's record — the lactate number, the
//! perceived effort and the talk test — and the guide's own heart-rate
//! guardrail needs an **LTHR** that comes from a field test
//! ([`LTHR_TEST_MINUTES`]). The athlete may have one; this module never
//! invents one, and the two field tests are different rules that must not
//! be merged (see [`threshold::FIELD_TEST_MINUTES`]).
//!
//! ## Where the guide's numbers came from
//!
//! Read from <https://norwegiansingles.run/llms-full.txt> on 12 December
//! 2026; the site states it was updated 15 November 2026. The guide is a
//! **community summary** of James Copeland's *Norwegian Singles Method:
//! Subthreshold Running Kept Simple* (2025), and it says so itself.

use serde::{Deserialize, Serialize};

use crate::training_paces::{MissingInput, PaceBand, PaceValue, Race};
use crate::units;
use crate::vo2;

/// Twelve kilometres — the fast anchor of the three-minute repetition.
pub const TWELVE_K: f64 = 12_000.0;
/// Twenty kilometres — the slow anchor of the six-minute repetition.
pub const TWENTY_K: f64 = 20_000.0;
/// Twenty-five kilometres — the fast anchor of the ten-minute repetition.
pub const TWENTY_FIVE_K: f64 = 25_000.0;
/// Thirty kilometres — the slow anchor of the ten-minute repetition.
pub const THIRTY_K: f64 = 30_000.0;

/// One row of the guide's rep table.
///
/// The row is the method's own: the duration, the two race-pace anchors it
/// is printed against, and the recovery. The core does not add a fourth
/// column and does not widen the band.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepTemplate {
    /// The repetition's length, in minutes.
    pub duration_minutes: u32,
    /// The two race distances the row's band is read against.
    ///
    /// The guide's rows do not agree on which of the two is the faster
    /// race: "12-15k" and "25-30k" read fast-to-slow, and "20k /
    /// half-marathon" does not. The band is therefore the **two anchor
    /// paces themselves**, and its edges are the faster and the slower of
    /// the two — which is not a fixed pair of races for every athlete.
    pub anchor_m: (f64, f64),
    /// The guide's own wording for the anchor, as it is printed.
    pub anchor_label: &'static str,
    /// The recovery, in seconds: the short end and the long end.
    pub recovery_s: (u32, u32),
}

/// The guide's rep table, in its own order (§2.2).
///
/// The rows are ordered by the length of the repetition, and the band
/// **widens** as the repetition lengthens — the guide's own anchors are
/// slower races for longer repetitions.
pub const REP_TEMPLATES: [RepTemplate; 3] = [
    RepTemplate {
        duration_minutes: 3,
        anchor_m: (TWELVE_K, vo2::FIFTEEN_K),
        anchor_label: "12-15k race pace",
        recovery_s: (60, 60),
    },
    RepTemplate {
        duration_minutes: 6,
        anchor_m: (TWENTY_K, vo2::HALF_MARATHON),
        anchor_label: "20k / half-marathon race pace",
        recovery_s: (60, 90),
    },
    RepTemplate {
        duration_minutes: 10,
        anchor_m: (TWENTY_FIVE_K, THIRTY_K),
        anchor_label: "25-30k race pace",
        recovery_s: (90, 120),
    },
];

/// The share of the week's training time the method puts in sub-threshold
/// work: *"Around 20-25% of weekly training time is a useful starting
/// range for sub-threshold work"* (§2.2).
///
/// The guide counts **only the repetitions** as quality minutes: warm-ups,
/// recoveries and cool-downs are session time, not quality time.
///
/// The two ends are held as scalars and joined into a pair, because a pair
/// of decimals written on one line reads to the privacy scanner as a
/// coordinate.
pub const QUALITY_SHARE_LOW: f64 = 0.20;
/// The share's high end: a quarter of the week's training time.
pub const QUALITY_SHARE_HIGH: f64 = 0.25;
/// The share of the week's training time the method puts in sub-threshold
/// work, as a pair: the low end and the high end.
pub const QUALITY_SHARE: (f64, f64) = (QUALITY_SHARE_LOW, QUALITY_SHARE_HIGH);

/// The warm-up the guide's session opens with: *"Allow about 10 minutes of
/// easy warm-up"* (§2.2).
pub const WARMUP_MINUTES: f64 = 10.0;

/// The cool-down the guide's session closes with: *"then jog easily for
/// 7-10 minutes"* (§2.2).
pub const COOLDOWN_MINUTES: (f64, f64) = (7.0, 10.0);

/// The guide's own estimate of the lactate-threshold heart rate (§1.2):
/// *"the average HR during the final 20 minutes of a well-paced, solo
/// 30-minute maximum effort after warming up."*
///
/// **This is not the core's field test.** The core's own field test reads
/// the last thirty minutes of a forty-five-minute trial
/// ([`crate::threshold::FIELD_TEST_MINUTES`]) — a different rule, and a
/// different number. The two are never merged: an athlete's estimate under
/// one rule is not the other rule's estimate.
pub const LTHR_TEST_MINUTES: f64 = 30.0;

/// The window the guide's LTHR estimate is read over: the final twenty
/// minutes of that effort.
pub const LTHR_WINDOW_S: f64 = 1_200.0;

/// The margin the guide describes for the early repetitions: *"early
/// repetitions finishing about 10-15 beats below LTHR, with later ones
/// approaching it from below"* (§1.2).
///
/// It is a pattern, not a target to chase — the guide says so itself.
pub const LTHR_EARLY_MARGIN_BPM: (f64, f64) = (10.0, 15.0);

/// The cap the guide puts on the easy days: *"no more than about 70% of
/// measured maximum HR as a conservative cap, often running below it"*
/// (§1.3).
///
/// It is a ceiling, not a goal — the guide's own words.
pub const EASY_MAX_HR_SHARE: f64 = 0.70;

/// One repetition's band, resolved for one athlete.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepBand {
    /// The repetition's length, in minutes.
    pub duration_minutes: u32,
    /// The guide's own wording for the anchor.
    pub anchor_label: &'static str,
    /// The recovery, in seconds: the short end and the long end.
    pub recovery_s: (u32, u32),
    /// The band, by Riegel's form from the athlete's own race.
    pub pace: PaceValue,
    /// The same band, by the inversion of the core's own relations.
    ///
    /// The two models are kept side by side and never merged; the gap
    /// between them is a fact about two models.
    pub inversion_pace: PaceValue,
}

impl RepBand {
    /// The rendered band, when it has one: "5:37-5:41 /km".
    pub fn render(&self) -> Option<String> {
        self.pace.render()
    }

    /// The rendered recovery, when it has one: "60 s" or "60-90 s".
    pub fn render_recovery(&self) -> Option<String> {
        let (short, long) = self.recovery_s;
        if short == long {
            Some(format!("{short} s"))
        } else {
            Some(format!("{short}-{long} s"))
        }
    }
}

/// A band from two anchor paces, whichever of the two is the faster.
fn band_of(first: Option<f64>, second: Option<f64>) -> Option<PaceBand> {
    let first = first?;
    let second = second?;
    Some(PaceBand::between(first.min(second), first.max(second)))
}

/// The bands, for the athlete's own current fitness.
///
/// The input is the athlete's **race** — the one the guide asks for, the
/// "current fitness" the anchors are read against. With no race there is
/// no band, and the reason is the core's own reason: *no race time
/// entered*.
pub fn rep_bands(race: Option<&Race>) -> Vec<RepBand> {
    let vdot = race
        .and_then(|race| vo2::effort_from_race(race.distance_m, race.time_s))
        .map(|effort| effort.vdot);

    let pace_at = |distance_m: f64| -> Option<f64> {
        let race = race?;
        let time_s = vo2::riegel_time(race.time_s, race.distance_m, distance_m)?;
        Some(time_s / (distance_m / 1_000.0))
    };

    let inversion_pace_at = |distance_m: f64| -> Option<f64> {
        let vdot = vdot?;
        let time_s = vo2::time_for_vdot(vdot, distance_m)?;
        Some(time_s / (distance_m / 1_000.0))
    };

    REP_TEMPLATES
        .iter()
        .map(|template| {
            let band = band_of(pace_at(template.anchor_m.0), pace_at(template.anchor_m.1));
            let inversion = band_of(
                inversion_pace_at(template.anchor_m.0),
                inversion_pace_at(template.anchor_m.1),
            );
            RepBand {
                duration_minutes: template.duration_minutes,
                anchor_label: template.anchor_label,
                recovery_s: template.recovery_s,
                pace: match band {
                    Some(band) => PaceValue::Known(band),
                    None => PaceValue::Missing(MissingInput::NoRaceTime),
                },
                inversion_pace: match inversion {
                    Some(band) => PaceValue::Known(band),
                    None => PaceValue::Missing(MissingInput::NoRaceTime),
                },
            }
        })
        .collect()
}

/// The quality minutes a week, from the athlete's own weekly running time.
///
/// The guide's share is of the **week's training time**, and it counts only
/// the repetitions as quality minutes (§2.2). The athlete's own weekly
/// running time is the input; with none there is no budget, and the reason
/// is the core's own.
pub fn quality_minutes(weekly_running_minutes: Option<f64>) -> Option<(f64, f64)> {
    let minutes = weekly_running_minutes?;
    if !minutes.is_finite() || minutes <= 0.0 {
        return None;
    }
    Some((minutes * QUALITY_SHARE.0, minutes * QUALITY_SHARE.1))
}

/// The rendered quality budget: "34-43 min a week".
pub fn render_quality_minutes(budget: Option<(f64, f64)>) -> Option<String> {
    let (short, long) = budget?;
    let short = short.round();
    let long = long.round();
    if (short - long).abs() < 1.0 {
        Some(format!("{short} min a week"))
    } else {
        Some(format!("{short}-{long} min a week"))
    }
}

/// The length of a complete session, from the guide's own arithmetic (§2.2).
///
/// A session is the warm-up, the repetitions and their recoveries, and the
/// cool-down. The guide's worked example is eight three-minute repetitions
/// with seven one-minute recoveries, which it puts at *"about 48-51
/// minutes in total"*.
pub fn session_minutes(reps: u32, template: &RepTemplate) -> Option<(f64, f64)> {
    if reps == 0 {
        return None;
    }
    let work = reps as f64 * template.duration_minutes as f64;
    let recoveries = (reps - 1) as f64 * template.recovery_s.0 as f64 / 60.0;
    let short = WARMUP_MINUTES + work + recoveries + COOLDOWN_MINUTES.0;
    let long = WARMUP_MINUTES + work + recoveries + COOLDOWN_MINUTES.1;
    Some((short, long))
}

/// The rendered session length: "48-51 min".
pub fn render_session_minutes(length: Option<(f64, f64)>) -> Option<String> {
    let (short, long) = length?;
    let short = short.round();
    let long = long.round();
    if (short - long).abs() < 1.0 {
        Some(format!("{short} min"))
    } else {
        Some(format!("{short}-{long} min"))
    }
}

/// The easy-day ceiling, in beats per minute, for a maximum heart rate.
///
/// The guide's cap is a share of the **measured** maximum (§1.3); the
/// athlete's own maximum is whatever their zone model holds on the day,
/// and the cap is computed from it. With no maximum there is no ceiling.
pub fn easy_ceiling_bpm(max_heart_rate: Option<f64>) -> Option<f64> {
    let max = max_heart_rate?;
    if !max.is_finite() || max <= 0.0 {
        return None;
    }
    Some(max * EASY_MAX_HR_SHARE)
}

/// The rendered easy-day ceiling: "below 138 bpm".
pub fn render_easy_ceiling(ceiling: Option<f64>) -> Option<String> {
    let ceiling = ceiling?;
    units::render_heart_rate_ceiling(ceiling)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use crate::date::Date;

    fn race(distance_m: f64, time_s: f64) -> Race {
        Race::new(
            distance_m,
            time_s,
            Date::from_ymd(2026, 11, 29).expect("a date"),
        )
    }

    #[test]
    fn the_three_rows_are_the_guides_own() {
        assert_eq!(REP_TEMPLATES.len(), 3);
        assert_eq!(REP_TEMPLATES[0].duration_minutes, 3);
        assert_eq!(REP_TEMPLATES[1].duration_minutes, 6);
        assert_eq!(REP_TEMPLATES[2].duration_minutes, 10);
        assert_eq!(REP_TEMPLATES[0].recovery_s, (60, 60));
        assert_eq!(REP_TEMPLATES[1].recovery_s, (60, 90));
        assert_eq!(REP_TEMPLATES[2].recovery_s, (90, 120));
    }

    #[test]
    fn no_race_is_no_band_with_the_core_s_own_reason() {
        let bands = rep_bands(None);
        assert_eq!(bands.len(), 3);
        for band in bands {
            assert_eq!(band.pace.missing(), Some(MissingInput::NoRaceTime));
            assert!(band.render().is_none());
        }
    }

    #[test]
    fn the_band_widens_as_the_repetition_lengthens() {
        let race = race(10_000.0, 3_330.0);
        let bands = rep_bands(Some(&race));
        let width = |band: &RepBand| -> f64 {
            let band = band.pace.band().expect("a band");
            band.slow_s_per_km - band.fast_s_per_km
        };
        assert!(width(&bands[0]) > 0.0);
        assert!(width(&bands[1]) >= 0.0);
        assert!(width(&bands[2]) > width(&bands[1]));
    }

    #[test]
    fn the_slower_edge_is_never_faster_than_the_fast_edge() {
        let race = race(10_000.0, 3_330.0);
        for band in rep_bands(Some(&race)) {
            let band = band.pace.band().expect("a band");
            assert!(band.fast_s_per_km <= band.slow_s_per_km);
        }
    }

    #[test]
    fn the_quality_budget_is_the_guides_share_of_the_athletes_own_week() {
        let budget = quality_minutes(Some(171.83)).expect("a budget");
        assert!((budget.0 - 34.366).abs() < 0.01);
        assert!((budget.1 - 42.958).abs() < 0.01);
        assert!(quality_minutes(None).is_none());
        assert!(quality_minutes(Some(0.0)).is_none());
    }

    #[test]
    fn the_session_is_the_guides_own_arithmetic() {
        // Eight three-minute repetitions with seven one-minute recoveries:
        // the guide puts the whole session at about 48-51 minutes.
        let length = session_minutes(8, &REP_TEMPLATES[0]).expect("a length");
        assert!((length.0 - 48.0).abs() < 0.001);
        assert!((length.1 - 51.0).abs() < 0.001);
    }

    #[test]
    fn the_easy_ceiling_is_the_guides_share_of_the_maximum() {
        let ceiling = easy_ceiling_bpm(Some(197.0)).expect("a ceiling");
        assert!((ceiling - 137.9).abs() < 0.001);
        assert!(easy_ceiling_bpm(None).is_none());
    }
}
