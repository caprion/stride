//! The compression reading: what a short race predicts at a long distance,
//! against what the long race did.
//!
//! ## What the reading is
//!
//! The zone-compression idea, in the one form the rig can support: **the
//! gap between a short race's pace and a long race's pace**, read through
//! the rig's own chain — [`vo2::effort_from_race`] for the fitness number,
//! [`vo2::time_for_vdot`] for the prediction, and [`vo2::percent_max_at`]
//! for the share of the maximum each race held.
//!
//! The reading is **a statement about two of the athlete's own races**:
//!
//! | | |
//! |---|---|
//! | the **short race** | the athlete's own, below the goal distance |
//! | the **long race** | the athlete's own, at the goal distance |
//! | the **prediction** | what the short race's fitness number predicts at the long distance |
//! | the **gap** | the prediction against what happened — in seconds and in s/km |
//! | the **drop** | the two races' fitness numbers, one against the other |
//!
//! ## The two races it is read from
//!
//! * the **long race** is the athlete's declared race **at the goal
//!   distance** — the distance of the race they pointed at. A race at that
//!   distance that they ran more than once is read at the one the chain
//!   gives the **highest fitness number**;
//! * the **short race** is the athlete's declared race **below the goal
//!   distance**, read the same way.
//!
//! Both are the athlete's **declared** races. A race the athlete has not
//! typed is not a race: a run's pace is not a declaration, and the rig
//! never infers one from the training.
//!
//! ## What it refuses
//!
//! * **No physiological label.** The rig has no lactate and never converts
//!   pace into a heart rate, so the reading names no threshold, no zone and
//!   no "VO₂max": it states the arithmetic and stops.
//! * **No band and no label.** A band calibrated on one set of races
//!   describes **that set**, not the athlete: the same athlete reads
//!   differently depending on which of their races the app can see. So the
//!   reading is the drop, the two races it was read from, and nothing else.
//! * **No other athlete.** The rig holds the athlete's own races, and the
//!   tree holds no real name.
//! * **No verdict.** The reading states what two races say; it concludes
//!   nothing about the athlete.
//!
//! ## What is missing stays missing
//!
//! A race with no time, a race too old to compare with the other one, a
//! pair of races the chain cannot relate — each says so in its own words,
//! and none of them is a zero.

use serde::{Deserialize, Serialize};

use crate::date::Date;
use crate::strings;
use crate::training_paces::{race_label, Race};
use crate::units;
use crate::vo2;

/// The most days between the two races the reading compares.
///
/// Two years. The rig has no age and no season, and a fitness number
/// changes over the years: two races further apart than this are two facts
/// rather than a comparison.
pub const MAX_COMPARISON_DAYS: i64 = 730;

/// The metres a race's distance may differ by and still be the race at the
/// goal distance.
const DISTANCE_TOLERANCE_M: f64 = 1.0;

/// One race the reading was read from.
///
/// Every field is a value: a race in the reading is one the chain could
/// measure, so it carries a fitness number and a share of the maximum.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompressionRace {
    /// The race's distance, in metres.
    pub distance_m: f64,
    /// The race's finish time, in seconds.
    pub time_s: f64,
    /// The day of the race.
    pub date: Date,
    /// The pace the race was run at, in seconds per kilometre.
    pub pace_s_per_km: f64,
    /// The share of the maximum the race held, as a fraction.
    pub percent_max: f64,
    /// The fitness number the chain gives the race.
    pub vdot: f64,
}

impl CompressionRace {
    /// The distance's name, as the surface prints it: "10K".
    pub fn label(&self) -> &'static str {
        race_label(self.distance_m)
    }

    /// The finish time, as the surface prints it: "41:36".
    pub fn time_text(&self) -> String {
        units::format_race_time(self.time_s)
    }
}

/// Why the reading has no numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Missing {
    /// The goal distance is not set.
    NoGoalDistance,
    /// The athlete has no race at the goal distance.
    NoGoalRace,
    /// The race at the goal distance carries no time.
    NoGoalRaceTime,
    /// The athlete has no race below the goal distance.
    NoShortRace,
    /// The race below the goal distance carries no time.
    NoShortRaceTime,
    /// The two races are too far apart to compare.
    TooFarApart,
    /// The chain cannot relate the two races.
    NoPrediction,
}

impl Missing {
    /// The reason, in the core's own words.
    pub fn reason(&self) -> Option<String> {
        let id = match self {
            Missing::NoGoalDistance => "compression.missing.goal_distance",
            Missing::NoGoalRace => "compression.missing.goal_race",
            Missing::NoGoalRaceTime => "compression.missing.goal_race_time",
            Missing::NoShortRace => "compression.missing.short_race",
            Missing::NoShortRaceTime => "compression.missing.short_race_time",
            Missing::TooFarApart => "compression.missing.too_far_apart",
            Missing::NoPrediction => "compression.missing.no_prediction",
        };
        strings::text(id).map(|text| text.to_string())
    }
}

/// The reading: two races, the prediction, and the difference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Compression {
    /// The short race: the athlete's own, below the goal distance.
    pub short: Option<CompressionRace>,
    /// The long race: the athlete's own, at the goal distance.
    pub long: Option<CompressionRace>,
    /// What the short race's fitness number predicts at the long distance,
    /// in seconds.
    pub predicted_time_s: Option<f64>,
    /// The pace the prediction is at, in seconds per kilometre.
    pub predicted_pace_s_per_km: Option<f64>,
    /// The difference between the prediction and what happened, in seconds.
    ///
    /// **Positive when the athlete was quicker than the prediction**: the
    /// short race's fitness number predicted a slower long race than the
    /// one they ran.
    pub gap_s: Option<f64>,
    /// The same difference, per kilometre of the long race.
    pub gap_s_per_km: Option<f64>,
    /// The drop: the short race's fitness number less the long race's.
    ///
    /// **Positive when the short race is worth more** — the reading's
    /// arithmetic, and never a band.
    pub drop_vdot: Option<f64>,
    /// Why there is no reading, when there is none.
    pub missing: Option<Missing>,
}

impl Compression {
    /// A reading with nothing in it but a reason.
    fn empty(missing: Missing) -> Compression {
        Compression {
            missing: Some(missing),
            ..Compression::default()
        }
    }

    /// The reason there is no reading, in the core's own words.
    pub fn reason(&self) -> Option<String> {
        self.missing.and_then(|missing| missing.reason())
    }

    /// The reading's own sentences, in the core's words.
    ///
    /// The order is the reading's order: what the short race predicts,
    /// what happened against it, what each race held of the maximum, and
    /// the drop.
    pub fn lines(&self) -> Vec<String> {
        [
            self.prediction_line(),
            self.gap_line(),
            self.percent_max_line(),
            self.drop_line(),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// The prediction, in the core's own words: "your 10K predicts 1:32:00
    /// for the half marathon".
    pub fn prediction_line(&self) -> Option<String> {
        let short = self.short?;
        let long = self.long?;
        let time = self.predicted_time_s?;
        strings::render(
            "compression.predicted",
            &[
                ("short", short.label()),
                ("time", &units::format_race_time(time)),
                ("long", long.label()),
            ],
        )
    }

    /// The difference, in the core's own words: "you ran 43 s quicker than
    /// that".
    pub fn gap_line(&self) -> Option<String> {
        let gap = self.gap_s?;
        // The direction is the difference **as it is written**: a gap of
        // four tenths of a second is the same time to the second.
        let seconds = units::format_whole(gap.abs());
        let id = if seconds == "0" {
            return strings::render("compression.gap.same", &[]);
        } else if gap > 0.0 {
            "compression.gap.quicker"
        } else {
            "compression.gap.slower"
        };
        strings::render(id, &[("seconds", &seconds)])
    }

    /// What each race held of the maximum, in the core's own words.
    pub fn percent_max_line(&self) -> Option<String> {
        let short = self.short?;
        let long = self.long?;
        strings::render(
            "compression.percent_max",
            &[
                ("short", short.label()),
                ("short_share", &share_text(short.percent_max)),
                ("long", long.label()),
                ("long_share", &share_text(long.percent_max)),
            ],
        )
    }

    /// The drop, in the core's own words: "your 10K carries 1.5 VDOT points
    /// more than your half marathon".
    pub fn drop_line(&self) -> Option<String> {
        let short = self.short?;
        let long = self.long?;
        let drop = self.drop_vdot?;
        // The direction is the difference **as it is written**: two races
        // that read the same to one decimal read the same.
        let points = units::format_decimal(drop.abs(), 1);
        let id = if points == "0.0" {
            return strings::render(
                "compression.drop.same",
                &[("short", short.label()), ("long", long.label())],
            );
        } else if drop > 0.0 {
            "compression.drop.more"
        } else {
            "compression.drop.less"
        };
        strings::render(
            id,
            &[
                ("short", short.label()),
                ("long", long.label()),
                ("drop", &points),
            ],
        )
    }

    /// The drop, as the surface prints it: "+1.5 VDOT points".
    pub fn drop_text(&self) -> Option<String> {
        let drop = self.drop_vdot?;
        let sign = sign_of(drop);
        let value = units::format_decimal(drop.abs(), 1);
        strings::render(
            "value.vdot_difference",
            &[("sign", sign), ("value", &value)],
        )
    }

    /// The difference in seconds, as the surface prints it: "+43 s".
    pub fn gap_seconds_text(&self) -> Option<String> {
        let gap = self.gap_s?;
        let sign = sign_of(gap);
        let value = units::format_whole(gap.abs());
        strings::render(
            "value.seconds_difference",
            &[("sign", sign), ("value", &value)],
        )
    }

    /// The difference per kilometre, as the surface prints it: "+2 s/km".
    pub fn gap_pace_text(&self) -> Option<String> {
        units::render_difference(self.gap_s_per_km, units::ValueUnit::Pace)
    }
}

/// The reading, read from the athlete's own races.
///
/// `goal_distance_m` is the distance the reading is about: the distance of
/// the athlete's goal race. The races are the athlete's **declared** ones —
/// the ones they typed — and a race the chain cannot measure is not a race
/// for this reading.
pub fn reading(races: &[Race], goal_distance_m: Option<f64>) -> Compression {
    let goal = match goal_distance_m {
        Some(goal) if goal.is_finite() && goal > 0.0 => goal,
        _ => return Compression::empty(Missing::NoGoalDistance),
    };

    // The races at the goal distance, and the races below it.
    let goal_races: Vec<&Race> = races
        .iter()
        .filter(|race| (race.distance_m - goal).abs() < DISTANCE_TOLERANCE_M)
        .collect();
    let short_races: Vec<&Race> = races
        .iter()
        .filter(|race| race.distance_m < goal - DISTANCE_TOLERANCE_M)
        .collect();

    // The two races the reading is read from.
    let long = strongest(&goal_races);
    let short = strongest(&short_races);

    // The reason the reading has no numbers, when it has none. A race that
    // is not there is missing, and the reason says which one and why.
    let missing = match (long.is_some(), short.is_some()) {
        (false, _) => Some(if goal_races.is_empty() {
            Missing::NoGoalRace
        } else {
            Missing::NoGoalRaceTime
        }),
        (true, false) => Some(if short_races.is_empty() {
            Missing::NoShortRace
        } else {
            Missing::NoShortRaceTime
        }),
        (true, true) => None,
    };

    match (short, long) {
        (Some(short), Some(long)) => compared(short, long),
        // The race that is there is still named: the missing one is the one
        // that is missing.
        (short, long) => Compression {
            short,
            long,
            missing,
            ..Compression::default()
        },
    }
}

/// The reading, read from two races the chain can measure.
fn compared(short: CompressionRace, long: CompressionRace) -> Compression {
    // Two races further apart than the bound are two facts, and the app
    // has no age and no season to say anything more about them.
    let apart = long.date.days_since(short.date).abs();
    if apart > MAX_COMPARISON_DAYS {
        return Compression {
            short: Some(short),
            long: Some(long),
            missing: Some(Missing::TooFarApart),
            ..Compression::default()
        };
    }

    // What the short race's fitness number predicts at the long distance.
    let predicted_time_s = match vo2::time_for_vdot(short.vdot, long.distance_m) {
        Some(time) => time,
        None => {
            return Compression {
                short: Some(short),
                long: Some(long),
                missing: Some(Missing::NoPrediction),
                ..Compression::default()
            }
        }
    };

    // The difference: the prediction against what happened.
    let gap_s = predicted_time_s - long.time_s;
    let gap_s_per_km = gap_s / (long.distance_m / 1_000.0);

    Compression {
        short: Some(short),
        long: Some(long),
        predicted_time_s: Some(predicted_time_s),
        predicted_pace_s_per_km: Some(predicted_time_s / (long.distance_m / 1_000.0)),
        gap_s: Some(gap_s),
        gap_s_per_km: Some(gap_s_per_km),
        drop_vdot: Some(short.vdot - long.vdot),
        missing: None,
    }
}

/// The strongest of a set of races: the one the chain gives the highest
/// fitness number, and the latest of those.
///
/// A race the chain cannot measure — no time, or a distance that is not a
/// number — is not a race here, and it is never a zero.
fn strongest(races: &[&Race]) -> Option<CompressionRace> {
    let mut best: Option<CompressionRace> = None;
    for race in races {
        let effort = match vo2::effort_from_race(race.distance_m, race.time_s) {
            Some(effort) => effort,
            None => continue,
        };
        let candidate = CompressionRace {
            distance_m: race.distance_m,
            time_s: race.time_s,
            date: race.date,
            pace_s_per_km: race.time_s / (race.distance_m / 1_000.0),
            percent_max: effort.percent_max,
            vdot: effort.vdot,
        };
        let better = match best {
            None => true,
            Some(current) => (candidate.vdot, candidate.date) > (current.vdot, current.date),
        };
        if better {
            best = Some(candidate);
        }
    }
    best
}

/// The sign of a difference, as the core writes it.
fn sign_of(value: f64) -> &'static str {
    if value > 0.0 {
        "+"
    } else if value < 0.0 {
        "\u{2212}"
    } else {
        ""
    }
}

/// A share of the maximum, as the core writes it: "89.3 %".
fn share_text(share: f64) -> String {
    units::render_percent(Some(share * 100.0)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn race(distance_m: f64, time_s: f64, date: &str) -> Race {
        Race::new(distance_m, time_s, Date::parse(date).expect("a date"))
    }

    #[test]
    fn the_prediction_is_the_chain_s_own_inversion() {
        // A 10K in 48:00 predicts a half marathon through the chain's own
        // relations, and the reading reports the difference against the
        // half the athlete ran.
        let races = vec![
            race(vo2::TEN_K, 2_880.0, "2026-03-14"),
            race(vo2::HALF_MARATHON, 5_940.0, "2026-04-19"),
        ];
        let reading = reading(&races, Some(vo2::HALF_MARATHON));
        let short = reading.short.expect("a short race");
        let long = reading.long.expect("a long race");
        assert_eq!(short.distance_m, vo2::TEN_K);
        assert_eq!(long.distance_m, vo2::HALF_MARATHON);

        let predicted = reading.predicted_time_s.expect("a prediction");
        let own = vo2::time_for_vdot(short.vdot, vo2::HALF_MARATHON).expect("a time");
        assert!((predicted - own).abs() < 1e-9);

        // The gap is the prediction against what happened.
        let gap = reading.gap_s.expect("a gap");
        assert!((gap - (predicted - 5_940.0)).abs() < 1e-9);
        let per_km = reading.gap_s_per_km.expect("a gap per kilometre");
        assert!((per_km - gap / (vo2::HALF_MARATHON / 1_000.0)).abs() < 1e-9);
    }

    #[test]
    fn the_drop_is_the_two_fitness_numbers() {
        let races = vec![
            race(vo2::TEN_K, 2_880.0, "2026-03-14"),
            race(vo2::HALF_MARATHON, 5_940.0, "2026-04-19"),
        ];
        let reading = reading(&races, Some(vo2::HALF_MARATHON));
        let short = reading.short.expect("a short race");
        let long = reading.long.expect("a long race");
        let drop = reading.drop_vdot.expect("a drop");
        assert!((drop - (short.vdot - long.vdot)).abs() < 1e-9);
    }

    #[test]
    fn each_race_holds_the_share_the_relation_gives_its_own_duration() {
        let races = vec![
            race(vo2::TEN_K, 2_880.0, "2026-03-14"),
            race(vo2::HALF_MARATHON, 5_940.0, "2026-04-19"),
        ];
        let reading = reading(&races, Some(vo2::HALF_MARATHON));
        let short = reading.short.expect("a short race");
        let long = reading.long.expect("a long race");
        assert!((short.percent_max - vo2::percent_max_at(2_880.0 / 60.0)).abs() < 1e-12);
        assert!((long.percent_max - vo2::percent_max_at(5_940.0 / 60.0)).abs() < 1e-12);
        // The shorter race holds more of the maximum.
        assert!(short.percent_max > long.percent_max);
    }

    #[test]
    fn the_strongest_of_the_short_races_is_the_one_the_chain_reads_highest() {
        // A 5K in 24:00 and a 10K in 48:00: the same speed over twice the
        // time, so the chain reads the 10K the higher fitness number — and
        // the 10K is the short race.
        let races = vec![
            race(vo2::FIVE_K, 1_440.0, "2026-03-14"),
            race(vo2::TEN_K, 2_880.0, "2026-02-14"),
            race(vo2::HALF_MARATHON, 5_940.0, "2026-04-19"),
        ];
        let reading = reading(&races, Some(vo2::HALF_MARATHON));
        let short = reading.short.expect("a short race");
        let five = vo2::effort_from_race(vo2::FIVE_K, 1_440.0).expect("an effort");
        let ten = vo2::effort_from_race(vo2::TEN_K, 2_880.0).expect("an effort");
        assert!(ten.vdot > five.vdot);
        assert!((short.vdot - ten.vdot).abs() < 1e-9);
    }

    #[test]
    fn a_race_with_no_time_is_not_a_race() {
        let races = vec![
            race(vo2::TEN_K, 0.0, "2026-03-14"),
            race(vo2::HALF_MARATHON, 5_940.0, "2026-04-19"),
        ];
        let reading = reading(&races, Some(vo2::HALF_MARATHON));
        assert_eq!(reading.missing, Some(Missing::NoShortRaceTime));
        assert!(reading.short.is_none());
        assert!(reading.gap_s.is_none());
        assert!(reading.drop_vdot.is_none());
    }

    #[test]
    fn a_race_at_the_goal_distance_with_no_time_says_so() {
        let races = vec![
            race(vo2::TEN_K, 2_880.0, "2026-03-14"),
            race(vo2::HALF_MARATHON, 0.0, "2026-04-19"),
        ];
        let reading = reading(&races, Some(vo2::HALF_MARATHON));
        assert_eq!(reading.missing, Some(Missing::NoGoalRaceTime));
    }

    #[test]
    fn no_race_at_the_goal_distance_says_so() {
        let races = vec![race(vo2::TEN_K, 2_880.0, "2026-03-14")];
        let reading = reading(&races, Some(vo2::HALF_MARATHON));
        assert_eq!(reading.missing, Some(Missing::NoGoalRace));
    }

    #[test]
    fn no_race_below_the_goal_distance_says_so() {
        let races = vec![race(vo2::HALF_MARATHON, 5_940.0, "2026-04-19")];
        let reading = reading(&races, Some(vo2::HALF_MARATHON));
        assert_eq!(reading.missing, Some(Missing::NoShortRace));
    }

    #[test]
    fn no_goal_distance_says_so() {
        let races = vec![race(vo2::TEN_K, 2_880.0, "2026-03-14")];
        assert_eq!(reading(&races, None).missing, Some(Missing::NoGoalDistance));
        assert_eq!(
            reading(&races, Some(0.0)).missing,
            Some(Missing::NoGoalDistance)
        );
    }

    #[test]
    fn two_races_too_far_apart_are_not_compared() {
        let races = vec![
            race(vo2::TEN_K, 2_880.0, "2023-03-14"),
            race(vo2::HALF_MARATHON, 5_940.0, "2026-04-19"),
        ];
        let reading = reading(&races, Some(vo2::HALF_MARATHON));
        assert_eq!(reading.missing, Some(Missing::TooFarApart));
        // The two races are still named: the reader sees what there is.
        assert!(reading.short.is_some());
        assert!(reading.long.is_some());
        assert!(reading.gap_s.is_none());
        assert!(reading.drop_vdot.is_none());
    }

    #[test]
    fn two_races_within_the_bound_are_compared() {
        let races = vec![
            race(vo2::TEN_K, 2_880.0, "2024-06-14"),
            race(vo2::HALF_MARATHON, 5_940.0, "2026-04-19"),
        ];
        let reading = reading(&races, Some(vo2::HALF_MARATHON));
        assert_eq!(reading.missing, None);
        assert!(reading.gap_s.is_some());
    }

    #[test]
    fn the_reading_names_no_zone_and_no_band() {
        let races = vec![
            race(vo2::TEN_K, 2_880.0, "2026-03-14"),
            race(vo2::HALF_MARATHON, 5_940.0, "2026-04-19"),
        ];
        let reading = reading(&races, Some(vo2::HALF_MARATHON));
        let mut words = reading.lines().join(" ").to_lowercase();
        words.push_str(&reading.reason().unwrap_or_default().to_lowercase());
        for banned in [
            "lt1",
            "lt2",
            "vvo2",
            "zone",
            "compression",
            "threshold",
            "speed demon",
            "rising",
            "flat",
            "typical",
        ] {
            assert!(
                !words.contains(banned),
                "the reading says {banned}: {words}"
            );
        }
    }

    #[test]
    fn the_lines_are_the_core_s_own_words() {
        let races = vec![
            race(vo2::TEN_K, 2_880.0, "2026-03-14"),
            race(vo2::HALF_MARATHON, 5_940.0, "2026-04-19"),
        ];
        let reading = reading(&races, Some(vo2::HALF_MARATHON));
        let lines = reading.lines();
        assert_eq!(lines.len(), 4);
        assert!(lines[0].starts_with("your 10K predicts "));
        for line in &lines {
            assert!(!line.contains('{'), "the line carries a hole: {line}");
            assert!(!line.contains('}'), "the line carries a hole: {line}");
        }
    }

    #[test]
    fn every_reason_is_the_core_s_own_words() {
        for missing in [
            Missing::NoGoalDistance,
            Missing::NoGoalRace,
            Missing::NoGoalRaceTime,
            Missing::NoShortRace,
            Missing::NoShortRaceTime,
            Missing::TooFarApart,
            Missing::NoPrediction,
        ] {
            let reason = missing.reason().expect("a reason");
            assert!(!reason.is_empty());
            assert!(!reason.contains('{'), "the reason carries a hole: {reason}");
        }
    }
}
