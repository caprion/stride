//! The units, the rounding and the human rendering.
//!
//! `docs/contract/core-contract.md` §1 (units), §3 (rounding) and §5 (human
//! rendering) are the source of truth. Every rounding helper in the crate
//! lives here and nowhere else: a second copy of "round half to even" in
//! another module is a second answer to the same question, and the contract's
//! table is the contract.
//!
//! The human rendering is the one the athlete reads: "6 h 10 m", not "6.166 h";
//! "14 below your usual", not "−13.7%".
//!
//! This module is also the **one** owner of the domain values' rendering.
//! Contract §8: the core renders the domain's sentences *and* its numbers;
//! the frontend renders chrome. A second implementation of "how do we say 30
//! seconds" is the same disease as a second implementation of the FIT decoder,
//! so the API sends the rendered value and nobody downstream rounds it again.
//!
//! Each renderer says which rounding rule it obeys, next to the rule.

use serde::{Deserialize, Serialize};

use crate::strings;

/// Round half to even at `decimals` places.
///
/// This is Python's `round(value, digits)`, which is what the reference
/// implementation used: the *decimal* value of the double is rounded, and an
/// exact tie goes to the even digit. Rust's `{:.N}` formatting does the same
/// over the exact binary value, so formatting and parsing back is a faithful
/// `round()`.
///
/// A port that rounds halves away from zero differs from the reference on
/// exact ties, and a tie is exactly where a golden file notices.
pub fn round_half_even(value: f64, decimals: usize) -> f64 {
    if !value.is_finite() {
        return value;
    }
    let text = format!("{value:.decimals$}");
    text.parse::<f64>().unwrap_or(value)
}

/// Contract §3: the times (`running_time_s`, `moving_time_s`, …) to one decimal.
pub fn round_time_s(value: f64) -> f64 {
    round_half_even(value, 1)
}

/// Contract §3: `running_distance_m` to one decimal.
pub fn round_distance_m(value: f64) -> f64 {
    round_half_even(value, 1)
}

/// Contract §3: a lap's `running_distance_m` to two decimals.
pub fn round_lap_distance_m(value: f64) -> f64 {
    round_half_even(value, 2)
}

/// Contract §3: a lap's `avg_cadence` / `max_cadence` to one decimal.
pub fn round_cadence(value: f64) -> f64 {
    round_half_even(value, 1)
}

/// Contract §3: `pace_s_per_km` (and any derived pace) to two decimals.
pub fn round_pace_s_per_km(value: f64) -> f64 {
    round_half_even(value, 2)
}

/// Contract §3: GPS degrees to seven decimals.
pub fn round_gps_degrees(value: f64) -> f64 {
    round_half_even(value, 7)
}

/// Contract §3: heart rate is truncated to an integer — not rounded.
pub fn truncate_heart_rate(value: f64) -> i64 {
    value.trunc() as i64
}

/// Contract §3: the distance sums Progress reports (`km` totals, `delta_km`)
/// to two decimals.
pub fn round_km(value: f64) -> f64 {
    round_half_even(value, 2)
}

/// The human rendering of a duration (contract §5).
///
/// "6 h 10 m", not "6.166 h". Under an hour: "42 m". Minutes are rounded to
/// the nearest minute, and an exact zero minutes is left out — a person says
/// "1 h", not "1 h 00 m".
pub fn format_duration(seconds: f64) -> String {
    if !seconds.is_finite() {
        return String::new();
    }
    let minutes = round_half_even(seconds / 60.0, 0) as i64;
    let sign = if minutes < 0 { "-" } else { "" };
    let (hours, rest) = (minutes.abs() / 60, minutes.abs() % 60);
    match (hours, rest) {
        (0, rest) => format!("{sign}{rest} m"),
        (hours, 0) => format!("{sign}{hours} h"),
        (hours, rest) => format!("{sign}{hours} h {rest} m"),
    }
}

/// The human rendering of a distance, in kilometres, without the decimals a
/// person would leave out: "6 km", "8.4 km".
pub fn format_distance_km_short(metres: f64) -> String {
    if !metres.is_finite() {
        return String::new();
    }
    let rounded = round_half_even(metres / 1000.0, 1);
    // `-0.0` and `0.0` are the same number; only one of them may be shown.
    let rounded = if rounded == 0.0 { 0.0 } else { rounded };
    let text = format!("{rounded:.1}");
    let trimmed = text.strip_suffix(".0").unwrap_or(&text);
    trimmed.to_string()
}

/// A number in its own scale, with no decimals: "48", "63".
pub fn format_whole(value: f64) -> String {
    if !value.is_finite() {
        return String::new();
    }
    let rounded = round_half_even(value, 0);
    if rounded == 0.0 {
        // `-0.0` and `0.0` are the same number; only one of them may be shown.
        return "0".to_string();
    }
    format!("{rounded}")
}

/// A number in its own scale, with a fixed number of decimals: "45.2",
/// "0.87".
///
/// The half-even rule of contract §3, and the decimals the caller names.
/// A negative zero is written as a zero: `-0.0` and `0.0` are the same
/// number, and only one of them may be shown.
pub fn format_decimal(value: f64, decimals: usize) -> String {
    if !value.is_finite() {
        return String::new();
    }
    let rounded = round_half_even(value, decimals);
    let rounded = if rounded == 0.0 { 0.0 } else { rounded };
    format!("{rounded:.decimals$}")
}

/// An average count, to one decimal using the shared half-even rule.
pub fn render_average(value: Option<f64>) -> Option<String> {
    let value = value.filter(|value| value.is_finite() && *value >= 0.0)?;
    Some(format!("{:.1}", round_half_even(value, 1)))
}

/// A number truncated to an integer: "148" from 148.7.
///
/// Contract §3: a heart rate is **truncated**, never rounded — 148.7 is 148.
pub fn format_truncated(value: f64) -> String {
    if !value.is_finite() {
        return String::new();
    }
    format!("{}", truncate_heart_rate(value))
}

/// The dense form of a pace: "5:02" from 302 seconds per kilometre.
///
/// The seconds are rounded half to even to a whole second (the contract's
/// rounding rule, applied to the pace), and the seconds are written with two
/// digits, because a pace is read as a clock, not as a decimal.
pub fn format_pace(seconds_per_km: f64) -> String {
    if !seconds_per_km.is_finite() || seconds_per_km <= 0.0 {
        return String::new();
    }
    let total = round_half_even(seconds_per_km, 0) as i64;
    let (minutes, seconds) = (total / 60, total.rem_euclid(60));
    format!("{minutes}:{seconds:02}")
}

/// The hour of the day, as it is written: "04:00" from 4.
///
/// The hour is the athlete's own local hour and the minutes are always
/// zero — the cut points of the day are on the hour. The form is the
/// clock's: two digits, a colon, two digits, so the hours of two buckets
/// line up when they are written side by side.
pub fn format_hour(hour: u32) -> String {
    format!("{:02}:00", hour % 24)
}

/// The dense form of a **race time**: "41:36" from 2 496 seconds, and
/// "1:03:56" from 3 836 seconds.
///
/// A race time is read as a clock, not as a duration: `format_duration` would
/// write "41 m" for forty-one minutes, which is not how a finish time is
/// written. The seconds are rounded half to even to a whole second, as a
/// pace's are, and the hours are written only when there are any.
pub fn format_race_time(seconds: f64) -> String {
    if !seconds.is_finite() || seconds <= 0.0 {
        return String::new();
    }
    let total = round_half_even(seconds, 0) as i64;
    let hours = total / 3_600;
    let minutes = (total % 3_600) / 60;
    let rest = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{rest:02}")
    } else {
        format!("{minutes}:{rest:02}")
    }
}

/// The rendered value of a range of distances: "0-5 km".
///
/// The range is a range of the contract's own unit, and the decimals are
/// the ones a distance is written with.
pub fn render_distance_range(from_m: Option<f64>, to_m: Option<f64>) -> Option<String> {
    let from = from_m?;
    let to = to_m?;
    if !from.is_finite() || !to.is_finite() {
        return None;
    }
    let from = format_distance_km_short(from);
    let to = format_distance_km_short(to);
    strings::render("value.distance_range", &[("from", &from), ("to", &to)])
}

/// The rendered value of a share of a whole: "72.53%".
///
/// A share is a percentage of something the athlete did — the time in the
/// zones, the moving time of a weekday. The precision is two decimals,
/// the precision the comparison is made at, so that two windows a
/// hundredth apart do not read as a move.
pub fn render_share(percent: Option<f64>) -> Option<String> {
    let percent = percent?;
    if !percent.is_finite() {
        return None;
    }
    let value = format_decimal(percent, 2);
    strings::render("value.share", &[("value", &value)])
}

/// The rendered value of a distance: "8.4 km".
///
/// The rounding: one decimal, with the decimals a person leaves out dropped —
/// the app's own form, "8.4 km" and "5 km". A distance of no value renders
/// nothing at all: `None`, never "0 km".
pub fn render_distance(metres: Option<f64>) -> Option<String> {
    let metres = metres?;
    if !metres.is_finite() {
        return None;
    }
    let value = format_distance_km_short(metres);
    strings::render("value.distance", &[("value", &value)])
}

/// The rendered value of a distance in a week: "23.1 km a week".
///
/// The **rate** of a window's distance: the same training, a week at a
/// time, in a thirty-day window and in a ninety-day one. The rate names
/// its own unit — a number that does not say what it is says nothing.
pub fn render_distance_per_week(metres_per_week: Option<f64>) -> Option<String> {
    let metres = metres_per_week?;
    if !metres.is_finite() {
        return None;
    }
    let value = format_distance_km_short(metres);
    strings::render("value.distance_per_week", &[("value", &value)])
}

/// The rendered value of a share of a window's days: "70.0% of the days".
///
/// The **rate** of a window's consistency: the share of the window's days
/// that carry a run, so that a short window and a long one can be read
/// against each other.
///
/// The share is written with one decimal: a whole per cent would round two
/// different shares to the same number in a long window, and a table that
/// says two numbers are the same and that they moved is a table that
/// contradicts itself.
pub fn render_share_of_days(percent: Option<f64>) -> Option<String> {
    let percent = percent?;
    if !percent.is_finite() {
        return None;
    }
    let value = format_decimal(percent, 1);
    strings::render("value.share_of_days", &[("value", &value)])
}

/// The rendered value of a duration: "6 h 10 m", "42 m".
///
/// The rounding: minutes to the nearest minute, half to even, and an exact
/// zero minutes left out — a person says "1 h", not "1 h 00 m" (contract §5).
/// A duration of no value renders nothing at all.
pub fn render_duration(seconds: Option<f64>) -> Option<String> {
    let seconds = seconds?;
    if !seconds.is_finite() {
        return None;
    }
    let value = format_duration(seconds);
    strings::render("value.duration", &[("value", &value)])
}

/// The rendered value of a heart rate: "148 bpm".
///
/// The rounding: truncated to an integer, never rounded (contract §3) — 148.7
/// is 148. A heart rate of no value renders nothing at all.
pub fn render_heart_rate(bpm: Option<f64>) -> Option<String> {
    let bpm = bpm?;
    if !bpm.is_finite() {
        return None;
    }
    let value = format_truncated(bpm);
    strings::render("value.heart_rate", &[("value", &value)])
}

/// The rendered value of a pace: "5:02 /km".
///
/// The rounding: the seconds are rounded half to even to a whole second and
/// written as a clock ("5:02"). A pace of no value renders nothing at all —
/// never "0:00".
pub fn render_pace(seconds_per_km: Option<f64>) -> Option<String> {
    let seconds_per_km = seconds_per_km?;
    if !seconds_per_km.is_finite() || seconds_per_km <= 0.0 {
        return None;
    }
    let value = format_pace(seconds_per_km);
    strings::render("value.pace", &[("value", &value)])
}

/// The rendered value of a range of paces: "4:30–5:00 /km".
///
/// The range is a range of the contract's own pace unit, and the seconds
/// are written as a clock, the way a pace is read.
pub fn render_pace_range(from_s_per_km: f64, to_s_per_km: f64) -> Option<String> {
    let from = format_pace(from_s_per_km);
    let to = format_pace(to_s_per_km);
    if from.is_empty() || to.is_empty() {
        return None;
    }
    strings::render("value.pace_range", &[("from", &from), ("to", &to)])
}

/// The rendered value of an elevation: "128 m".
///
/// The rounding: a whole number of metres, half to even. An elevation of no
/// value renders nothing at all.
pub fn render_elevation(metres: Option<f64>) -> Option<String> {
    let metres = metres?;
    if !metres.is_finite() {
        return None;
    }
    let value = format_whole(metres);
    strings::render("value.elevation", &[("value", &value)])
}

/// The rendered value of a cadence: "172 spm".
///
/// The rounding: one decimal, half to even — the contract's rule for a
/// cadence. A cadence of no value renders nothing at all.
pub fn render_cadence(steps_per_minute: Option<f64>) -> Option<String> {
    let steps_per_minute = steps_per_minute?;
    if !steps_per_minute.is_finite() {
        return None;
    }
    let value = format!("{:.1}", round_cadence(steps_per_minute));
    strings::render("value.cadence", &[("value", &value)])
}

/// The rendered value of a percentage: "2.1 %".
///
/// The rounding: one decimal, half to even. A percentage of no value
/// renders nothing at all — never a zero.
pub fn render_percent(percentage: Option<f64>) -> Option<String> {
    let percentage = percentage?;
    if !percentage.is_finite() {
        return None;
    }
    let value = format!("{:.1}", round_half_even(percentage, 1));
    strings::render("value.percent", &[("value", &value)])
}

/// The rendered value of a length, in centimetres: "112 cm".
///
/// The rounding: whole centimetres, half to even. A length of no value
/// renders nothing at all.
pub fn render_length_cm(centimetres: Option<f64>) -> Option<String> {
    let centimetres = centimetres?;
    if !centimetres.is_finite() {
        return None;
    }
    let value = format_whole(centimetres);
    strings::render("value.length", &[("value", &value)])
}

/// The rendered value of the efficiency factor: "3.64 m/s per unit of max
/// heart rate".
///
/// The unit is written out, because the number alone would say nothing
/// about what was measured. The rounding: two decimals, half to even.
pub fn render_efficiency(efficiency: Option<f64>) -> Option<String> {
    let efficiency = efficiency?;
    if !efficiency.is_finite() {
        return None;
    }
    let value = format!("{:.2}", round_half_even(efficiency, 2));
    strings::render("value.efficiency", &[("value", &value)])
}

/// The rendered heart-rate band: "154-166 bpm".
///
/// The rule: both ends are truncated to an integer — a heart rate is
/// truncated, never rounded (contract §3) — and the band is written from the
/// lower end to the upper. A band with no lower end or no upper end is no
/// value at all: the bands cannot be computed, and the caller says so with
/// `zones.unavailable`.
///
/// The words and the numbers the chart draws come from the same pair — see
/// [`render_heart_rate_range_edges`] — so the label and the band on the chart
/// cannot disagree.
pub fn render_heart_rate_range(from: Option<f64>, to: Option<f64>) -> Option<String> {
    let (lower, upper) = render_heart_rate_range_edges(from, to)?;
    let lower = format_truncated(lower as f64);
    let upper = format_truncated(upper as f64);
    strings::render(
        "value.heart_rate_range",
        &[("from", &lower), ("to", &upper)],
    )
}

/// The edges of a heart-rate band, as the numbers: `(154, 166)`.
///
/// These are the numbers the words were rendered from — the same truncation,
/// decided in one place — so the band on the chart and the band the athlete
/// reads are the same band. `None` when either edge is missing.
pub fn render_heart_rate_range_edges(from: Option<f64>, to: Option<f64>) -> Option<(i64, i64)> {
    let from = from?;
    let to = to?;
    if !from.is_finite() || !to.is_finite() {
        return None;
    }
    Some((truncate_heart_rate(from), truncate_heart_rate(to)))
}

/// The rendered **band** of a heart rate: "128–148 bpm".
///
/// A band here is a **computed boundary** — the method's percentage of the
/// athlete's own maximum heart rate, or of the reserve — and not a measured
/// reading. Its edges are therefore **rounded to the nearest beat**, which
/// is what a boundary is written as: the athlete's own watch holds whole
/// numbers as its floors.
///
/// This is deliberately not [`render_heart_rate_range`], which truncates:
/// truncation is the contract's rule for a heart rate that was **measured**
/// (148.7 is 148), and a band edge is not a measurement. The two renderers
/// are siblings, not the same function twice.
pub fn render_heart_rate_band(from_bpm: f64, to_bpm: f64) -> Option<String> {
    if !from_bpm.is_finite() || !to_bpm.is_finite() {
        return None;
    }
    let from = units_round_beat(from_bpm);
    let to = units_round_beat(to_bpm);
    strings::render("value.heart_rate_band", &[("from", &from), ("to", &to)])
}

/// The rendered **ceiling** of a heart rate: "below 139 bpm".
///
/// The method states some bands as a ceiling rather than a band — the
/// recovery run is "below 76 % of your maximum heart rate" — and a ceiling
/// is written as one.
pub fn render_heart_rate_ceiling(below_bpm: f64) -> Option<String> {
    if !below_bpm.is_finite() {
        return None;
    }
    let value = units_round_beat(below_bpm);
    strings::render("value.heart_rate_below", &[("value", &value)])
}

/// A heart-rate edge, rounded to the nearest beat.
fn units_round_beat(value: f64) -> String {
    format!("{}", round_half_even(value, 0) as i64)
}

/// The rendered name of a band: "Z1".
///
/// The bands are numbered from one, so a band with no number has no label.
/// The number is the api's; the word is the core's.
pub fn render_zone_label(index: usize) -> Option<String> {
    if index == 0 {
        return None;
    }
    let index = index.to_string();
    strings::render("value.zone_label", &[("index", &index)])
}

/// The rendered version: "Version 0.10.0".
///
/// The version is not a unit and not the core's business — it comes from the
/// build environment, and the server owns where it comes from. *How it is
/// shown* is the core's: the wording lives in the catalogue, and this is the
/// only place a version string is put together.
pub fn render_version(version: &str) -> Option<String> {
    let version = version.trim();
    if version.is_empty() {
        return None;
    }
    strings::render("status.version", &[("version", version)])
}

/// The unit a metric is measured in.
///
/// A difference between two values is rendered in the unit of the metric it
/// belongs to, so the core has to know which unit that is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValueUnit {
    /// A distance, in kilometres.
    Distance,
    /// A duration.
    Duration,
    /// A pace, in seconds per kilometre.
    Pace,
    /// A heart rate, in beats per minute.
    HeartRate,
    /// A percentage of something.
    Percent,
    /// A count, with no unit.
    Count,
}

/// The rendered difference between two values: "+2.4 km".
///
/// The difference is signed — the plan's Δ column, and "swapping A and B
/// flips the sign of every delta" — and the magnitude is rendered by the
/// unit's own renderer, so a difference is never a second form of a value.
///
/// The rounding is the unit's own rule: a distance to one decimal, a duration
/// to the nearest minute, a pace to a whole second per kilometre (a
/// difference of clock times reads as nothing), a heart rate truncated, a
/// count whole. A difference of no value renders nothing at all.
pub fn render_difference(difference: Option<f64>, unit: ValueUnit) -> Option<String> {
    let difference = difference?;
    if !difference.is_finite() {
        return None;
    }
    let sign = if difference > 0.0 {
        "+"
    } else if difference < 0.0 {
        "\u{2212}"
    } else {
        ""
    };
    let magnitude = difference.abs();
    let value = match unit {
        ValueUnit::Distance => render_distance(Some(magnitude))?,
        ValueUnit::Duration => render_duration(Some(magnitude))?,
        ValueUnit::Pace => {
            let seconds = format!("{}", round_half_even(magnitude, 0) as i64);
            strings::render("value.pace_difference", &[("value", &seconds)])?
        }
        ValueUnit::HeartRate => render_heart_rate(Some(magnitude))?,
        ValueUnit::Percent => render_percent(Some(magnitude))?,
        ValueUnit::Count => format_whole(magnitude),
    };
    strings::render("value.difference", &[("sign", sign), ("value", &value)])
}

/// The ordinal of a count: 1st, 2nd, 3rd, 4th, 11th, 21st.
pub fn ordinal(count: usize) -> String {
    let suffix = match (count % 100, count % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{count}{suffix}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages_preserve_fractional_counts_without_inventing_missing_values() {
        assert_eq!(render_average(Some(3.25)), Some("3.2".to_string()));
        assert_eq!(render_average(Some(3.75)), Some("3.8".to_string()));
        for value in [None, Some(f64::NAN), Some(f64::INFINITY), Some(-1.0)] {
            assert_eq!(render_average(value), None);
        }
    }

    #[test]
    fn the_rendered_values_are_the_apps_own_forms() {
        // A distance: one decimal, the decimals a person leaves out dropped.
        assert_eq!(render_distance(Some(8400.0)), Some("8.4 km".to_string()));
        assert_eq!(render_distance(Some(5000.0)), Some("5 km".to_string()));
        // A duration: minutes to the nearest minute.
        assert_eq!(render_duration(Some(2520.0)), Some("42 m".to_string()));
        assert_eq!(
            render_duration(Some(6.0 * 3600.0 + 10.0 * 60.0)),
            Some("6 h 10 m".to_string())
        );
        // A heart rate: truncated, never rounded.
        assert_eq!(render_heart_rate(Some(148.7)), Some("148 bpm".to_string()));
        assert_eq!(render_heart_rate(Some(148.2)), Some("148 bpm".to_string()));
        // A pace: a clock, not a decimal.
        assert_eq!(render_pace(Some(302.0)), Some("5:02 /km".to_string()));
        // An elevation: whole metres.
        assert_eq!(render_elevation(Some(128.0)), Some("128 m".to_string()));
    }

    #[test]
    fn a_difference_is_signed_and_in_the_metrics_own_unit() {
        assert_eq!(
            render_difference(Some(2400.0), ValueUnit::Distance),
            Some("+2.4 km".to_string())
        );
        assert_eq!(
            render_difference(Some(-600.0), ValueUnit::Distance),
            Some("\u{2212}0.6 km".to_string())
        );
        assert_eq!(
            render_difference(Some(0.0), ValueUnit::Distance),
            Some("0 km".to_string())
        );
        assert_eq!(
            render_difference(Some(2520.0), ValueUnit::Duration),
            Some("+42 m".to_string())
        );
        // A pace difference is a count of seconds per kilometre, not a clock:
        // a difference of clock times reads as nothing.
        assert_eq!(
            render_difference(Some(6.0), ValueUnit::Pace),
            Some("+6 s/km".to_string())
        );
        // A heart rate is truncated, as everywhere else.
        assert_eq!(
            render_difference(Some(5.7), ValueUnit::HeartRate),
            Some("+5 bpm".to_string())
        );
        assert_eq!(
            render_difference(Some(3.0), ValueUnit::Count),
            Some("+3".to_string())
        );
        assert_eq!(render_difference(None, ValueUnit::Distance), None);
    }

    #[test]
    fn a_heart_rate_band_is_written_from_the_lower_end_to_the_upper() {
        assert_eq!(
            render_heart_rate_range(Some(154.0), Some(166.0)),
            Some("154-166 bpm".to_string())
        );
        // Truncated, never rounded: 154.9 is 154.
        assert_eq!(
            render_heart_rate_range(Some(154.9), Some(166.9)),
            Some("154-166 bpm".to_string())
        );
        // A band with no end is no value at all: the bands are unavailable.
        assert_eq!(render_heart_rate_range(Some(154.0), None), None);
        assert_eq!(render_heart_rate_range(None, Some(166.0)), None);
        assert_eq!(render_heart_rate_range(None, None), None);
    }

    #[test]
    fn a_band_s_label_and_its_edges_come_from_the_same_numbers() {
        // The words are what the athlete reads; the numbers are what the
        // chart draws; they are the same pair.
        assert_eq!(
            render_heart_rate_range(Some(154.9), Some(166.9)),
            Some("154-166 bpm".to_string())
        );
        assert_eq!(
            render_heart_rate_range_edges(Some(154.9), Some(166.9)),
            Some((154, 166))
        );
        assert_eq!(render_heart_rate_range_edges(Some(154.0), None), None);
    }

    #[test]
    fn a_band_is_named_from_its_number() {
        assert_eq!(render_zone_label(1), Some("Z1".to_string()));
        assert_eq!(render_zone_label(5), Some("Z5".to_string()));
        // The bands are numbered from one.
        assert_eq!(render_zone_label(0), None);
    }

    #[test]
    fn the_version_is_shown_with_its_label() {
        assert_eq!(render_version("0.10.0"), Some("Version 0.10.0".to_string()));
        assert_eq!(
            render_version("  0.10.0  "),
            Some("Version 0.10.0".to_string())
        );
        // No version, no sentence.
        assert_eq!(render_version(""), None);
        assert_eq!(render_version("   "), None);
    }

    #[test]
    fn a_missing_value_renders_nothing_at_all() {
        assert_eq!(render_distance(None), None);
        assert_eq!(render_duration(None), None);
        assert_eq!(render_heart_rate(None), None);
        assert_eq!(render_pace(None), None);
        assert_eq!(render_elevation(None), None);
        // And a pace of zero is no value, never "0:00".
        assert_eq!(render_pace(Some(0.0)), None);
        assert_eq!(render_pace(Some(-1.0)), None);
    }

    #[test]
    fn a_rendered_value_carries_no_hole() {
        for rendered in [
            render_distance(Some(8400.0)),
            render_duration(Some(2520.0)),
            render_heart_rate(Some(148.7)),
            render_pace(Some(302.0)),
            render_elevation(Some(128.0)),
        ] {
            let rendered = match rendered {
                Some(rendered) => rendered,
                None => continue,
            };
            assert!(
                crate::strings::lint::check_rendered_statement(&rendered).is_empty(),
                "\"{rendered}\" still carries a hole"
            );
        }
    }

    #[test]
    fn rounding_is_half_to_even_like_the_reference() {
        // Python: round(2.5) == 2, round(3.5) == 4, round(0.125, 2) == 0.12.
        assert_eq!(round_half_even(2.5, 0), 2.0);
        assert_eq!(round_half_even(3.5, 0), 4.0);
        assert_eq!(round_half_even(-2.5, 0), -2.0);
        assert_eq!(round_half_even(0.125, 2), 0.12);
        assert_eq!(round_half_even(0.135, 2), 0.14);
        assert_eq!(round_half_even(1.005, 2), 1.0);
    }

    #[test]
    fn the_contract_table_is_reproduced_exactly() {
        // §3, in the order the table gives it.
        assert_eq!(round_time_s(1234.5678), 1234.6);
        assert_eq!(round_distance_m(2490.6666), 2490.7);
        assert_eq!(round_lap_distance_m(2490.6666), 2490.67);
        assert_eq!(round_cadence(90.0), 90.0);
        assert_eq!(round_cadence(89.949), 89.9);
        assert_eq!(round_pace_s_per_km(305.5555), 305.56);
        assert_eq!(round_gps_degrees(-35.123456789), -35.1234568);
        assert_eq!(truncate_heart_rate(144.9), 144);
        assert_eq!(truncate_heart_rate(63.9), 63);
        assert_eq!(round_km(12.3456), 12.35);
    }

    #[test]
    fn a_duration_is_read_as_a_person_reads_it() {
        // §5: "6 h 10 m", not "6.166 h"; "42 m" under an hour.
        assert_eq!(format_duration(6.0 * 3600.0 + 10.0 * 60.0), "6 h 10 m");
        assert_eq!(format_duration(42.0 * 60.0), "42 m");
        assert_eq!(format_duration(60.0 * 60.0), "1 h");
        assert_eq!(format_duration(0.0), "0 m");
        // Minutes are rounded to the nearest minute.
        assert_eq!(format_duration(90.0), "2 m");
        assert_eq!(
            format_duration(6.0 * 3600.0 + 10.0 * 60.0 + 20.0),
            "6 h 10 m"
        );
    }

    #[test]
    fn a_whole_number_carries_no_decimal_point() {
        assert_eq!(format_whole(48.0), "48");
        assert_eq!(format_whole(48.4), "48");
        assert_eq!(format_whole(48.6), "49");
        assert_eq!(format_whole(-0.2), "0");
    }

    #[test]
    fn a_distance_is_read_without_the_decimals_a_person_would_leave_out() {
        assert_eq!(format_distance_km_short(6000.0), "6");
        assert_eq!(format_distance_km_short(8400.0), "8.4");
        assert_eq!(format_distance_km_short(0.0), "0");
    }

    #[test]
    fn ordinals_read_as_ordinals() {
        assert_eq!(ordinal(1), "1st");
        assert_eq!(ordinal(2), "2nd");
        assert_eq!(ordinal(3), "3rd");
        assert_eq!(ordinal(4), "4th");
        assert_eq!(ordinal(11), "11th");
        assert_eq!(ordinal(21), "21st");
    }
}
