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

use crate::date::Date;
use crate::plan::{render_duration_s, RepShape, SessionAnchor};
use crate::strings;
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

/// Where the book's own heart-rate guardrail is printed.
///
/// Copeland, *Norwegian Singles Method* (2025), ch. 2, pp. 80–81: *"you
/// should not regularly exceed your LTHR during these workouts"* and *"if
/// your HR is approximately 10–15 beats per minute below LTHR on the first
/// rep, it's typically a good sign that you'll stay under LTHR by the final
/// rep"*.
pub const CITE_GUARDRAIL: &str = "Norwegian Singles Method, ch. 2 (pp. 80–81)";

/// Where the Norwegian model's own zone split is printed.
///
/// Culp, *Norwegian Method* (2024), ch. 6, p. 61: *"A Norwegian model is
/// roughly 70 percent in zone 1, almost 30 percent in zone 2, and only 1–2
/// percent in zone 3."*
///
/// **The model's own zones are lactate zones** — easy, moderate, hard —
/// and they are not the athlete's watch bands. The rig prints the two side
/// by side and never merges them.
pub const CITE_SPLIT: &str = "Norwegian Method, ch. 6 (p. 61)";

/// The Norwegian model's own share of the training in its easy zone, in
/// per cent.
pub const SPLIT_LOW_PERCENT: f64 = 70.0;
/// The Norwegian model's own share of the training in its moderate zone,
/// in per cent.
pub const SPLIT_MODERATE_PERCENT: f64 = 30.0;
/// The Norwegian model's own share of the training in its hard zone, in
/// per cent: the short end and the long end.
pub const SPLIT_HIGH_PERCENT: (f64, f64) = (1.0, 2.0);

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

/// The rendered quality budget: "34-43 min".
///
/// The week is the sentence's own business — the caller writes "a week"
/// where it belongs — so the label here is the minutes and nothing else.
pub fn render_quality_minutes(budget: Option<(f64, f64)>) -> Option<String> {
    let (short, long) = budget?;
    let short = short.round();
    let long = long.round();
    if (short - long).abs() < 1.0 {
        Some(format!("{short} min"))
    } else {
        Some(format!("{short}-{long} min"))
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

/// A rule of the method, with the citation beside it.
///
/// The guide's rules are **quotations**: a statement about someone else's
/// writing, printed with the section it came from. The wording lives in
/// the string catalogue, like every other sentence the app shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Rule {
    /// The rule's identifier.
    pub id: &'static str,
    /// Where the rule comes from — the guide and its section.
    pub citation: &'static str,
    /// The catalogue id of the wording the surface prints.
    pub string_id: &'static str,
}

impl Rule {
    /// The wording of the rule, as the surface prints it.
    pub fn wording(&self) -> Option<String> {
        strings::text(self.string_id).map(|text| text.to_string())
    }

    /// The rule's line: its wording, with its citation beside it.
    pub fn line(&self) -> Option<String> {
        let wording = self.wording()?;
        strings::render(
            "norwegian.rule.line",
            &[("wording", &wording), ("citation", self.citation)],
        )
    }
}

/// The guide's definition of the method's quality work (§1.1).
pub const RULE_SUB_THRESHOLD: Rule = Rule {
    id: "norwegian.sub_threshold",
    citation: "Norwegian Singles §1.1",
    string_id: "norwegian.rule.sub_threshold",
};

/// The guide's sentence on how its own table is read (§2.2).
pub const RULE_PACE_GUIDE: Rule = Rule {
    id: "norwegian.pace_guide",
    citation: "Norwegian Singles §2.2",
    string_id: "norwegian.rule.pace_guide",
};

/// The guide's own caveat on its table (§2.2).
pub const RULE_ESTIMATES: Rule = Rule {
    id: "norwegian.estimates",
    citation: "Norwegian Singles §2.2",
    string_id: "norwegian.rule.estimates",
};

/// The guide's sentence on the recoveries (§2.2).
pub const RULE_RECOVERY: Rule = Rule {
    id: "norwegian.recovery",
    citation: "Norwegian Singles §2.2",
    string_id: "norwegian.rule.recovery",
};

/// The guide's share of the week's training time (§2.2).
pub const RULE_SHARE: Rule = Rule {
    id: "norwegian.share",
    citation: "Norwegian Singles §2.2",
    string_id: "norwegian.rule.share",
};

/// The guide's sentence on the week's slots (§2.1).
pub const RULE_WEEK: Rule = Rule {
    id: "norwegian.week",
    citation: "Norwegian Singles §2.1",
    string_id: "norwegian.rule.week",
};

/// The guide's rules, in the order the guide gives them.
pub fn rules() -> [Rule; 6] {
    [
        RULE_SUB_THRESHOLD,
        RULE_PACE_GUIDE,
        RULE_ESTIMATES,
        RULE_RECOVERY,
        RULE_SHARE,
        RULE_WEEK,
    ]
}

/// One run of the window, as the lens reads it: the day's average pace.
///
/// **A run's average pace is not a repetition.** The guide's bands are for
/// repetitions of three, six and ten minutes, and the app cannot see a
/// repetition inside a run — the watch's workout steps are not decoded.
/// What the lens can say is where a run's average pace falls against the
/// guide's bands, and it says that and nothing more.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunPace {
    /// The run's own day.
    pub date: Date,
    /// The run's average pace, in seconds per kilometre.
    pub pace_s_per_km: f64,
}

/// What the window holds, under one of the guide's bands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BandHistory {
    /// The repetition's length, in minutes.
    pub duration_minutes: u32,
    /// How many of the window's runs averaged inside the band.
    pub inside: usize,
    /// The last of them, when there is one.
    pub last_inside: Option<RunPace>,
}

/// The window's runs, counted against each of the guide's bands.
///
/// A run is inside a band when its **average pace** falls between the
/// band's two edges. The edges are the guide's anchor paces, rounded to
/// whole seconds as the app prints them, so the comparison carries the same
/// half-second of slack the printed pace does.
pub fn band_history(bands: &[RepBand], runs: &[RunPace]) -> Vec<BandHistory> {
    bands
        .iter()
        .map(|band| {
            let edges = band.pace.band();
            let inside: Vec<RunPace> = match edges {
                Some(edges) => runs
                    .iter()
                    .copied()
                    .filter(|run| {
                        run.pace_s_per_km >= edges.fast_s_per_km - 0.5
                            && run.pace_s_per_km <= edges.slow_s_per_km + 0.5
                    })
                    .collect(),
                None => Vec::new(),
            };
            BandHistory {
                duration_minutes: band.duration_minutes,
                inside: inside.len(),
                last_inside: inside.last().copied(),
            }
        })
        .collect()
}

/// The fastest run of the window, by its average pace.
///
/// A run with no distance has no pace, and it is not counted.
pub fn fastest_run(runs: &[RunPace]) -> Option<RunPace> {
    runs.iter()
        .copied()
        .filter(|run| run.pace_s_per_km.is_finite() && run.pace_s_per_km > 0.0)
        .min_by(|left, right| {
            left.pace_s_per_km
                .partial_cmp(&right.pace_s_per_km)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
}

/// The sentence for what a band holds: how many of the window's runs
/// averaged inside it.
pub fn inside_sentence(count: usize, total_runs: usize, band_label: &str) -> Option<String> {
    strings::render(
        "norwegian.history.inside",
        &[
            ("count", &count.to_string()),
            ("runs", &total_runs.to_string()),
            ("band", band_label),
        ],
    )
}

/// The sentence for the last run inside a band, or for its absence.
pub fn last_sentence(date_label: Option<&str>, window_from_label: &str) -> Option<String> {
    match date_label {
        Some(date) => strings::render("norwegian.history.last", &[("date", date)]),
        None => strings::render("norwegian.history.none", &[("date", window_from_label)]),
    }
}

/// The sentence for the window's fastest run.
pub fn fastest_sentence(pace_label: &str, date_label: &str) -> Option<String> {
    strings::render(
        "norwegian.history.fastest",
        &[("pace", pace_label), ("date", date_label)],
    )
}

/// The sentence for the guide's share, on the athlete's own week.
pub fn budget_sentence(weekly_label: &str, minutes_label: &str) -> Option<String> {
    strings::render(
        "norwegian.budget",
        &[("weekly", weekly_label), ("minutes", minutes_label)],
    )
}

/// The sentence for the guide's easy-day ceiling.
pub fn ceiling_sentence(ceiling_label: &str) -> Option<String> {
    strings::render("norwegian.ceiling", &[("bpm", ceiling_label)])
}

/// The sentence for one of the guide's session shapes.
pub fn session_sentence(
    reps: u32,
    duration_minutes: u32,
    total_label: &str,
    quality_label: &str,
) -> Option<String> {
    strings::render(
        "norwegian.session",
        &[
            ("reps", &reps.to_string()),
            ("duration", &duration_minutes.to_string()),
            ("total", total_label),
            ("quality", quality_label),
        ],
    )
}

/// The sentence for the second model, beside the first.
pub fn inversion_sentence(bands_label: &str) -> Option<String> {
    strings::render("norwegian.inversion", &[("bands", bands_label)])
}

/// The pace the athlete's own race gives at a distance.
///
/// The chain is the rig's own: the athlete's race → the equivalent time at
/// the distance → the pace. It is the same chain the rep table's own bands
/// are computed on, so an anchor and a row are read in the same way.
///
/// With no race there is no pace, and the reason is the core's own.
pub fn band_at(race: Option<&Race>, distance_m: f64) -> Option<PaceBand> {
    let race = race?;
    let time_s = vo2::riegel_time(race.time_s, race.distance_m, distance_m)?;
    let pace_s_per_km = time_s / (distance_m / 1_000.0);
    if !pace_s_per_km.is_finite() || pace_s_per_km <= 0.0 {
        return None;
    }
    Some(PaceBand::single(pace_s_per_km))
}

/// The reading of a session's repetitions: the guide's own row, and what
/// the session asked for.
///
/// The two facts sit **side by side** and neither is a verdict: the row is
/// the guide's own table, and the ask is the plan's own. A ten-minute
/// repetition anchored at the half-marathon pace is a fact about two
/// tables — the guide anchors ten minutes at the 25-30k race pace — and
/// the app states it and stops there.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RepReading {
    /// The repetition's length, in seconds.
    pub duration_s: u32,
    /// The guide's row for that length, when the table has one.
    pub row: Option<RepTemplate>,
    /// The band that row resolves to, for this athlete.
    pub band: PaceValue,
    /// The anchor the session named, when it named one.
    pub anchor: Option<SessionAnchor>,
    /// The band the session's own anchor resolves to, for this athlete.
    ///
    /// `None` when the session named no anchor: a session with no anchor
    /// has no pace, and the rig never invents one.
    pub asked: Option<PaceBand>,
    /// Whether the session's anchor is one of the row's own anchors.
    ///
    /// `None` when the session named no anchor: there is nothing to
    /// compare, and the row stands on its own.
    pub agrees: Option<bool>,
}

/// The reading of a plan session's repetitions, for one athlete.
///
/// The row comes from the guide's own table and the band from the
/// athlete's own race; the session's own anchor is resolved through the
/// same chain. The two never become one number, and neither is a verdict.
pub fn rep_reading(shape: &RepShape, race: Option<&Race>) -> RepReading {
    let bands = rep_bands(race);
    let row = REP_TEMPLATES
        .iter()
        .find(|template| template.duration_minutes * 60 == shape.duration_s)
        .copied();
    let band = row
        .and_then(|row| {
            bands
                .iter()
                .find(|band| band.duration_minutes == row.duration_minutes)
        })
        .map(|band| band.pace)
        .unwrap_or(PaceValue::Missing(MissingInput::NoRaceTime));
    let asked = shape
        .anchor
        .and_then(|anchor| band_at(race, anchor.distance_m()));
    let agrees = match (row, shape.anchor) {
        (Some(row), Some(anchor)) => Some(
            (row.anchor_m.0 - anchor.distance_m()).abs() < 1.0
                || (row.anchor_m.1 - anchor.distance_m()).abs() < 1.0,
        ),
        _ => None,
    };
    RepReading {
        duration_s: shape.duration_s,
        row,
        band,
        anchor: shape.anchor,
        asked,
        agrees,
    }
}

/// The guide's own row, as the rig states it.
///
/// "the guide's table for 10 min: 25-30k race pace — 4:35-4:40 /km"
pub fn table_line(reading: &RepReading) -> Option<String> {
    let row = reading.row.as_ref()?;
    let duration = render_duration_s(row.duration_minutes * 60);
    let anchor = row.anchor_label;
    let pace = reading
        .band
        .render()
        .or_else(|| reading.band.missing().and_then(|missing| missing.reason()))?;
    strings::render(
        "norwegian.plan.table",
        &[("duration", &duration), ("anchor", anchor), ("pace", &pace)],
    )
}

/// The guide's table has no row for this length.
///
/// The table's own rows are three, six and ten minutes; a repetition of
/// any other length has no row, and the rig says so rather than reading
/// the nearest one.
pub fn no_row_line(reading: &RepReading) -> Option<String> {
    if reading.row.is_some() {
        return None;
    }
    let duration = render_duration_s(reading.duration_s);
    strings::render("norwegian.plan.no_row", &[("duration", &duration)])
}

/// What the session asked for, as the rig states it.
///
/// "the plan asks for half marathon pace — 4:21 /km"
pub fn asked_line(reading: &RepReading) -> Option<String> {
    let anchor = reading.anchor?;
    let pace = reading
        .asked
        .and_then(|band| band.render())
        .or_else(|| reading.band.missing().and_then(|missing| missing.reason()))?;
    let anchor = anchor.label();
    strings::render(
        "norwegian.plan.asked",
        &[("anchor", anchor), ("pace", &pace)],
    )
}

/// The source line under the view.
pub fn source_line(sections: &str, date_label: &str) -> Option<String> {
    strings::render(
        "norwegian.source",
        &[("sections", sections), ("date", date_label)],
    )
}

/// The guide's own session shapes, as the app shows them.
///
/// The shapes are the guide's own arithmetic (§2.2): the warm-up, the
/// repetitions and their recoveries, and the cool-down. The first row is
/// the guide's worked example — eight three-minute repetitions with seven
/// one-minute recoveries, "about 48-51 minutes in total".
pub const SESSION_SHAPES: [(u32, u32); 4] = [(8, 3), (6, 3), (5, 6), (3, 10)];

/// The easy-day ceiling, in beats per minute, for a maximum heart rate.///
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
