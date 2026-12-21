//! The response shapes — one type per route.
//!
//! The shapes are the contract: the app consumes them, so they are written
//! down here and nowhere else. Four rules shape every one of them.
//!
//! * **The core's sentences travel as text.** A direction word, the
//!   arithmetic, the direction of travel, the "Rest" line, a pattern
//!   sentence and the three statements are rendered by `stride-core` and
//!   arrive here already written. There is no template in this crate and no
//!   hole in a string: a sentence with a `{placeholder}` in it is the
//!   core's business, not this crate's.
//! * **The core's values travel as text and as a number.** A domain value
//!   crosses the wire as a [`RenderedValue`]: the core's words *and* the
//!   raw number a chart draws. There is no `format:` hint — a hint tells
//!   the app how to render, which is the hole the contract closes.
//! * **"No value" is `null`.** A missing measurement is `None`, never `0`.
//!   The fields that may be absent are `Option`, and the fields that are
//!   always there are not.
//! * **Every response carries `generated_at`.** The app shows staleness
//!   rather than silently showing old numbers.
//!
//! The names are the app's own (`frontend/src/lib/types.ts`): where the app
//! types a route, this crate answers with exactly that shape — the same
//! keys, the same nullability — so the two cannot drift.

use serde::{Deserialize, Serialize};

/// A domain value, as the core renders it.
///
/// `text` is the core's words ("8.4 km", "42 m", "148 bpm"); `raw` is the
/// number, for a chart. `raw` is `None` when there is no value, and then
/// `text` is empty — never "0", never "0 km".
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RenderedValue {
    /// The core's words.
    pub text: String,
    /// The number, for a chart. `None` when there is no value.
    #[serde(serialize_with = "serialize_raw")]
    pub raw: Option<f64>,
}

/// A number the way the contract writes it.
///
/// The contract's §2: *JSON output carries no `NaN`, no `Infinity`, and no
/// trailing `.0` on an integer-valued float.* A distance of 6 439 metres
/// is `6439`, not `6439.0`.
///
/// It is not only the contract. **The two hosts hand the app the same
/// bytes**, and a number written two ways is two answers: the rig's
/// serializer would write `162.0` where the phone's writes `162`, and the
/// app could not tell which host it was talking to. One number, one way of
/// writing it, on both sides.
fn serialize_raw<S>(raw: &Option<f64>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    match raw {
        None => serializer.serialize_none(),
        Some(value) if !value.is_finite() => serializer.serialize_none(),
        Some(value) if value.fract() == 0.0 && value.abs() < 9.0e15 => {
            serializer.serialize_i64(*value as i64)
        }
        Some(value) => serializer.serialize_f64(*value),
    }
}

// ---------------------------------------------------------------- activities

/// One run, as the feed shows it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActivitySummary {
    /// The run's id.
    pub id: i64,
    /// The run's title.
    pub name: String,
    /// The normalised sport.
    pub sport_type: String,
    /// When the run started, in UTC.
    pub start_time: String,
    /// The athlete's local date.
    pub local_date: String,
    /// The distance, as the core renders it.
    pub distance: RenderedValue,
    /// The moving time, as the core renders it.
    pub duration: RenderedValue,
    /// The average heart rate, as the core renders it.
    pub heart_rate: Option<RenderedValue>,
    /// The elevation gain, as the core renders it.
    pub elevation_gain: Option<RenderedValue>,
    /// The pace, as the core renders it.
    pub pace: Option<RenderedValue>,
    /// The group the run is in, and that group's totals.
    pub group: ActivityGroupTotals,
    /// The one sentence about what the run was.
    ///
    /// The core's story engine writes it — descriptive, never a verdict —
    /// and it is never empty: a row without a sentence is a spreadsheet.
    pub story: String,
    /// The route, as `[latitude, longitude]` pairs.
    pub geo_points: Vec<[f64; 2]>,
}

/// The totals of a group of runs.
///
/// The feed is grouped by the API — the API is the one that knows the
/// totals — and the app labels the groups.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActivityGroupTotals {
    /// The group's key: the day the group starts.
    pub key: String,
    /// The group's distance, as the core renders it.
    pub distance: RenderedValue,
    /// The group's time, as the core renders it.
    pub duration: RenderedValue,
}

/// The feed, windowed by date.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActivityListResponse {
    /// The runs in the page, newest first.
    pub activities: Vec<ActivitySummary>,
    /// The cursor of the next page. `null` when the feed has ended.
    pub next_cursor: Option<String>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One split of a run.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Split {
    /// The lap's number, from one.
    ///
    /// It is a **lap**, not a kilometre: the number counts the laps the
    /// watch recorded, and a lap is not a distance. The field says which,
    /// because the reader of the answer should not have to know.
    pub lap_index: i64,
    /// The split's distance, as the core renders it.
    pub distance: RenderedValue,
    /// The split's duration, as the core renders it.
    pub duration: RenderedValue,
    /// The average heart rate over the split, as the core renders it.
    pub heart_rate: Option<RenderedValue>,
    /// The lap's pace, when it has a positive distance and duration.
    pub pace: Option<RenderedValue>,
}

/// One point of the run's series.
///
/// **One series, one axis.** The seconds from the start are the x-axis
/// of every reading of the run: the pace, the heart rate, the distance
/// and the altitude. The distance is here so that a run's ground can be
/// read against the time it was covered, and the kind is here so that
/// the stretches the athlete was not running are visible as such.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SamplePoint {
    /// The seconds from the start of the run.
    pub offset_s: f64,
    /// The distance from the start, as the core renders it.
    pub distance_m: Option<RenderedValue>,
    /// The pace over the sample, as the core renders it.
    pub pace: Option<RenderedValue>,
    /// The heart rate over the sample, as the core renders it.
    pub heart_rate: Option<RenderedValue>,
    /// The altitude over the sample, as the core renders it.
    pub altitude_m: Option<RenderedValue>,
    /// What the athlete was doing: "run", "walk" or "stand".
    ///
    /// **The ingest classifies, and the core reads.** The kind is the
    /// classification the zones and the pace bands already measure, so
    /// the chart and the table cannot disagree about a stopped stretch.
    pub kind: Option<&'static str>,
}

/// The plan's line under a run: what was planned and what was run.
///
/// The line is **the core's statement**: "8.4 km · 1.6 km less than the 10
/// km target". It is absent when the gap from the target is within ten per
/// cent — 10.2 km against a 10 km target is not news, and neither here nor
/// on Today.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanLine {
    /// The line, already written.
    pub text: String,
}

/// One run, in full.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActivityDetail {
    /// The run, as the feed shows it.
    #[serde(flatten)]
    pub summary: ActivitySummary,
    /// The run's splits.
    pub splits: Vec<Split>,
    /// The run's series: the pace, the heart rate, the distance, the
    /// altitude and the movement kind, over the run's own time.
    pub samples: Vec<SamplePoint>,
    /// The plan's line under the run, when the plan had one.
    pub plan_line: Option<PlanLine>,
    /// The athlete's own note about the run.
    pub note: Option<String>,
    /// The one extra thing the detail knows: the run's own shape, in the
    /// core's words. `null` when there is nothing more to say than the
    /// sentence.
    pub why: Option<String>,
}

// --------------------------------------------------------------- physiology

/// One day of wellness.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PhysiologyDay {
    /// The athlete's local date.
    pub date: String,
    /// The sleep, as the core renders it.
    pub sleep: Option<RenderedValue>,
    /// The deep sleep, as the core renders it.
    pub deep_sleep: Option<RenderedValue>,
    /// The REM sleep, as the core renders it.
    pub rem_sleep: Option<RenderedValue>,
    /// The light sleep, as the core renders it.
    pub light_sleep: Option<RenderedValue>,
    /// The time awake, as the core renders it.
    pub awake: Option<RenderedValue>,
    /// The heart-rate variability, as the core renders it.
    pub hrv: Option<RenderedValue>,
    /// The resting heart rate, as the core renders it.
    pub resting_hr: Option<RenderedValue>,
    /// The average stress, as the core renders it.
    pub stress: Option<RenderedValue>,
    /// Where the row came from.
    pub source: String,
}

/// The days of wellness.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PhysiologyDays {
    /// The days, oldest first.
    pub days: Vec<PhysiologyDay>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One night of sleep.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SleepDay {
    /// The athlete's local date.
    pub date: String,
    /// The sleep, as the core renders it.
    pub sleep: Option<RenderedValue>,
    /// The deep sleep, as the core renders it.
    pub deep_sleep: Option<RenderedValue>,
    /// The REM sleep, as the core renders it.
    pub rem_sleep: Option<RenderedValue>,
    /// The light sleep, as the core renders it.
    pub light_sleep: Option<RenderedValue>,
    /// The time awake, as the core renders it.
    pub awake: Option<RenderedValue>,
}

/// The nights of sleep.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SleepDays {
    /// The nights, oldest first.
    pub days: Vec<SleepDay>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One morning's heart-rate variability.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HrvDay {
    /// The athlete's local date.
    pub date: String,
    /// The heart-rate variability, as the core renders it.
    pub hrv: Option<RenderedValue>,
    /// The resting heart rate, as the core renders it.
    pub resting_hr: Option<RenderedValue>,
}

/// The mornings.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HrvDays {
    /// The mornings, oldest first.
    pub days: Vec<HrvDay>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The most recent day of wellness.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LatestPhysiology {
    /// The day itself. `null` when nothing has been synced.
    pub day: Option<PhysiologyDay>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// Where one kind of measurement comes from.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SourceInfo {
    /// The measurement's name: `sleep`, `hrv`, `resting_hr`.
    pub name: String,
    /// How many days of it there are.
    pub days: i64,
    /// The most recent day of it.
    pub latest: Option<String>,
}

/// The sources of the wellness measurements.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sources {
    /// The sources.
    pub sources: Vec<SourceInfo>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The band a direction was measured against.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VitalBand {
    /// The lower edge: the usual, less one and a half deviations.
    pub lower: f64,
    /// The upper edge: the usual, plus one and a half deviations.
    pub upper: f64,
    /// How many nights the band was measured from.
    pub nights: usize,
}

/// One vital, as the core renders it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VitalReading {
    /// Which vital this is: `sleep`, `hrv`, `resting_hr`.
    pub key: String,
    /// The label the app shows.
    pub label: String,
    /// The value, rendered: "6 h 10 m", "48 ms", "63 bpm".
    pub value_text: Option<String>,
    /// The direction word: "could be better".
    pub direction_text: Option<String>,
    /// The arithmetic: "1 h 10 m less than your usual".
    pub deviation_text: Option<String>,
    /// The direction of travel: "3rd night down".
    pub travel_text: Option<String>,
    /// What the row says when there is no comparison to make.
    pub status_text: Option<String>,
    /// The band, for the chart.
    pub band: Option<VitalBand>,
}

/// The "Rest" row, as the core renders it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RestReading {
    /// The label of the row.
    pub label: String,
    /// The line, already written.
    pub line: Option<String>,
}

/// One night of history, for the charts.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HistoryPoint {
    /// The athlete's local date.
    pub date: String,
    /// The value that night. `null` when there was none.
    pub value: Option<f64>,
    /// The core-rendered value for axes and tooltips, with its unit.
    pub text: Option<String>,
}

/// The history of the three vitals.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct VitalsHistory {
    /// The nights of sleep.
    pub sleep: Vec<HistoryPoint>,
    /// The mornings of HRV.
    pub hrv: Vec<HistoryPoint>,
    /// The mornings of resting heart rate.
    pub resting_hr: Vec<HistoryPoint>,
}

/// A pattern: a fact about the past, with its sample size.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PatternReading {
    /// The pattern's id.
    pub id: String,
    /// The sentence, already written.
    pub text: String,
    /// How many comparable days it was read from.
    pub sample_size: usize,
}

/// The vitals and their directions — the same snapshot Today and Body read.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VitalsSnapshot {
    /// The day the snapshot is of.
    pub date: String,
    /// When this answer was produced.
    pub generated_at: String,
    /// The "Rest" row.
    pub rest: RestReading,
    /// The three vitals, in the order the app shows them.
    pub vitals: Vec<VitalReading>,
    /// The history, for the charts.
    pub history: VitalsHistory,
    /// The patterns, with their sample sizes.
    pub patterns: Vec<PatternReading>,
}

// ------------------------------------------------------------------ fitness

/// One run's fingerprint: the run's own mechanics, as **observations**.
///
/// The fingerprint is what the run's laps say about the run — the cadence,
/// the pace and the heart rate as they moved across it, and the shares of
/// the moving time in the athlete's own zones. Every observation is either
/// a value or the reason it has none; **there is no score**, because a
/// weighted mean of a run's numbers is a grade and a grade is a verdict.
///
/// The numbers are the core's: the computation lives in `stride-core`, and
/// this payload carries what the core rendered.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Fingerprint {
    /// The run's id.
    pub activity_id: i64,
    /// The athlete's local date.
    pub local_date: String,
    /// The basis the numbers were computed on: the run's own laps and its
    /// moving samples. `None` when there is nothing to compute them from.
    pub basis: Option<String>,
    /// How many laps the analysis used: the running ones, and the ones long
    /// enough to measure. A fragment — a lap too short for its pace to mean
    /// anything — is left out, and is not counted.
    pub laps: usize,
    /// The observations, in the order the app shows them. Empty when the
    /// run has no file to read.
    pub observations: Vec<FingerprintObservation>,
    /// The zone distribution: the shares of the moving time in the
    /// athlete's own zones.
    pub zones: FingerprintZones,
    /// Why there is no value at all, in the core's words.
    pub unavailable: Option<String>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One observation of a run's mechanics.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FingerprintObservation {
    /// The observation's key: `cadence`, `cadence_variability`, and so on.
    pub key: String,
    /// The label, in the core's own words.
    pub label: String,
    /// The value, as the core renders it. `None` when there is no value.
    pub value: Option<RenderedValue>,
    /// Why there is no value, in the core's words. `Some` exactly when
    /// `value` is `None`.
    pub reason: Option<String>,
}

/// The zone distribution of a run, against the athlete's **stored** model.
///
/// The shares are of the time **in the zones**: the time outside them — no
/// heart-rate reading, or a reading at or below the first floor — is
/// reported on its own, because it is not part of any zone.
///
/// **No value is the absence of the whole result**: a run with no stored
/// model has no shares, and says why in the core's words.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FingerprintZones {
    /// The model the shares were computed against, named and dated.
    /// `None` when no model has been read.
    pub model: Option<ZoneModel>,
    /// The shares, one per zone. Empty when there is no value.
    pub shares: Vec<ZoneShare>,
    /// The time outside the zones. Absent when there is no value.
    pub outside: Option<RenderedValue>,
    /// Why there is no value, in the core's words.
    pub unavailable: Option<String>,
    /// Where the model came from, in the core's words.
    pub source: Option<String>,
}

/// One zone's share of the moving time.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ZoneShare {
    /// The zone's name, as the core names it: "Z1".
    pub label: String,
    /// The zone's share of the time in the zones, as the core renders it.
    pub share: RenderedValue,
    /// The time spent in the zone, as the core renders it.
    pub time: Option<RenderedValue>,
}

/// One point of a trend.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TrendPoint {
    /// The athlete's local date.
    pub date: String,
    /// The value on that day, as the core renders it.
    pub value: Option<RenderedValue>,
}

/// One measured trend.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Trend {
    /// The metric's name.
    pub metric: String,
    /// The metric's label.
    pub label: String,
    /// The unit the values are in.
    pub unit: String,
    /// The points, oldest first.
    pub points: Vec<TrendPoint>,
    /// The median of the points, when there are any.
    pub baseline: Option<RenderedValue>,
}

/// The measured trends.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Trends {
    /// The trends.
    pub trends: Vec<Trend>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One heart-rate band of a run.
///
/// The bands are the athlete's own zones: their edges are the floors of
/// the **stored zone model**, not tenths of this run's maximum heart rate.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ZoneBand {
    /// The band's name, as the core names it: "Z2".
    pub label: String,
    /// The band's range, in the core's words: "106-121 bpm".
    pub range: Option<String>,
    /// The band's lower edge, in beats per minute — the number the core
    /// rendered the range from, for a chart to draw.
    pub from_bpm: Option<i64>,
    /// The band's upper edge, in beats per minute. `None` for the top band
    /// when the model carries no maximum heart rate: that band has no
    /// upper edge.
    pub to_bpm: Option<i64>,
    /// The time spent in the band, as the core renders it: "12 m". The
    /// number beside the words is the time in **seconds**.
    pub time: Option<RenderedValue>,
}

/// The heart-rate zones of a run, computed from the athlete's **stored**
/// zone model.
///
/// The model is the athlete's own configuration, read from Garmin and
/// stored with the day it was read. The payload names it — its sport, its
/// method, its maximum heart rate, its five floors and the day it was read
/// — so a number can say where it came from and when.
///
/// **No value is the absence of the whole result**: a run with no stored
/// model has no bands and no time outside them, and says why in the core's
/// words. It is never band 1 and never a zero.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FitnessZones {
    /// The basis the times were computed on: "moving".
    pub basis: Option<String>,
    /// The watch's own model, in force on the run's day. `None` when no
    /// model has been read; present even when the model cannot be used, so
    /// the reader can see which model was rejected.
    ///
    /// This is the **other fact**: the bands the times were computed on are
    /// named by `bands_basis`, and the two are never mixed inside one
    /// answer.
    pub model: Option<ZoneModel>,
    /// The bands from the heart rates the athlete entered, where a
    /// declaration is in force.
    pub bands: Option<DeclaredBandsRow>,
    /// The basis the bands came from — **one** of the two, never both.
    pub bands_basis: Option<BandsBasisRow>,
    /// The day the athlete's own zones begin to apply, in the core's own
    /// words: "your watch's zones apply to the runs from 25 Nov 2026".
    ///
    /// `None` when no model has ever been read: there is no such day, and
    /// the reason the answer carries stands as it is.
    pub apply_from: Option<String>,
    /// The five bands, each with the time spent in it. Empty when there is
    /// no value.
    pub zones: Vec<ZoneBand>,
    /// The time outside the zones: no heart-rate reading, or a reading at
    /// or below the first floor. Absent when there is no value.
    pub outside: Option<RenderedValue>,
    /// The time the athlete was not moving: the stretches they stood
    /// still. Absent when there is no value, and zero when they never
    /// stopped.
    ///
    /// It is kept apart from the zones so that the zones and the outside
    /// add up to the time the athlete actually moved, and so that a run
    /// can never claim more time in a zone than it spent moving.
    pub stopped: Option<RenderedValue>,
    /// Why there is no value, in the core's words.
    pub unavailable: Option<String>,
}

/// The athlete's zone model: a dated fact about their configuration.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ZoneModel {
    /// The sport Garmin reported the model for: "DEFAULT".
    pub sport: String,
    /// The training method the model was set with: "HR_MAX".
    pub training_method: String,
    /// The maximum heart rate the model was built on, when Garmin reported
    /// one: "178 bpm".
    pub max_heart_rate: Option<RenderedValue>,
    /// The five floors, in beats per minute.
    pub floors: ZoneModelFloors,
    /// When the model was read from Garmin: "2026-05-10T06:30:00Z".
    pub read_at: String,
    /// The day the model was read, in the athlete's own calendar, in the
    /// api's own date rendering: "10 May 2026".
    ///
    /// The api renders the day; the core's canonical form stays inside the
    /// core, and the surface shows the api's.
    pub read_on: String,
    /// The model's own source line, in the core's words: the method it was
    /// set with, the maximum heart rate it was built on and the day it was
    /// read — "your zone model · HR_MAX · max heart rate 178 bpm · read on
    /// 10 May 2026".
    pub source: Option<String>,
}

/// The five floors of a zone model.
///
/// The floors are the **exclusive lower bounds** of the zones: the interval
/// of zone *n* is `(floor_n, floor_{n+1}]`, and a reading at or below the
/// first floor is outside the zones.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ZoneModelFloors {
    /// The floor of zone 1: "106 bpm".
    pub zone1: RenderedValue,
    /// The floor of zone 2: "121 bpm".
    pub zone2: RenderedValue,
    /// The floor of zone 3: "135 bpm".
    pub zone3: RenderedValue,
    /// The floor of zone 4: "149 bpm".
    pub zone4: RenderedValue,
    /// The floor of zone 5: "163 bpm".
    pub zone5: RenderedValue,
}

// ------------------------------------------------------------ classification

/// What kind of run a run was.
///
/// **A role is a description, not a verdict.** It says what the run was,
/// and the evidence says why: the numbers the rule was read against, and
/// the band each one was measured against. There is no score and no
/// grade, and the role is **computed on read** — it is a function of the
/// run *and* the week it sits in, so it is never stored.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RunClassification {
    /// The run's id.
    pub activity_id: i64,
    /// The run's own day, in the athlete's calendar.
    pub local_date: String,
    /// The role the run was given: "easy", "long", "quality", "race".
    ///
    /// The key is the core's own name for the role, so a role the
    /// vocabulary grows later travels under its own name.
    pub role: String,
    /// The role in the core's own words: "a long run".
    ///
    /// Absent when the vocabulary has no words for the role yet, and the
    /// key is then the name to show.
    pub role_label: Option<String>,
    /// The finer reading inside the role, in the core's own words.
    pub sublabel: Option<String>,
    /// The reading **beside** the role, in the core's own words.
    ///
    /// "Faster than the usual steady pace" — a fact about the run in the
    /// window it was judged in, and never a role of its own. `None` when
    /// the run carries no reading.
    pub reading: Option<String>,
    /// How much the evidence supports the decision: "high", "medium" or
    /// "low".
    pub confidence: String,
    /// The rule that decided it: the first rule of the cascade that
    /// matched.
    pub rule: String,
    /// The sentences that say why, in the core's own words.
    pub evidence: Vec<String>,
    /// The measurements, beside the bands they were read against.
    pub checks: Vec<ClassificationCheck>,
    /// The week the run sits in — the context the decision was read in.
    pub week: ClassificationWeek,
    /// The line the decision was read against, in the core's own words.
    pub source: Option<String>,
    /// The lines behind a click: the race the paces come from and the zone
    /// model the bands come from.
    pub sources: Vec<SourceLine>,
    /// What the ladder could not read, in the core's own words.
    ///
    /// **Empty when the ladder reads.** A run with no race and no zone
    /// model is still classified: the rules that read the ladder say so,
    /// and nothing is guessed.
    pub missing: Vec<String>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One measured value beside the band it was read against.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ClassificationCheck {
    /// What was measured, in the core's own words.
    pub what: String,
    /// The band it was read against.
    pub range: String,
    /// The measurement.
    pub actual: String,
    /// Where the measurement sits against the band: "inside", "above",
    /// "below", "faster" or "slower".
    pub position: String,
    /// A note the measurement earned, when it earned one.
    pub note: Option<String>,
    /// Where the band comes from.
    pub cite: String,
}

/// The week a run sits in.
///
/// The long-run rule reads the week, so the week is part of the decision's
/// context and travels with it. It is a **query over the stored
/// activities**, never a stored fact: the week a run sits in is the week
/// the store holds now.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ClassificationWeek {
    /// The Monday the week starts on.
    pub from: String,
    /// The Sunday the week ends on.
    pub to: String,
    /// The week's distance, as the core renders it.
    pub distance: RenderedValue,
    /// The distance of the week's longest run, as the core renders it.
    pub longest: RenderedValue,
    /// How many runs the week holds.
    pub runs: i64,
    /// The week, in the core's own words.
    pub line: String,
}

// ------------------------------------------------------------ the judgement

/// The run against the plan's own target for the day.
///
/// **A set of facts, not a mark.** The marker is the check the answer
/// leads with, the checks are every measurement the lenses produced, and
/// the commentary is one short line per lens — each naming where that
/// lens is printed. There is no score and no verdict anywhere in it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RunJudgement {
    /// The run's id.
    pub activity_id: i64,
    /// The run's own day, in the athlete's calendar.
    pub local_date: String,
    /// Where the run stands against the plan: `judged`, `no_plan` or
    /// `no_session`.
    pub state: String,
    /// The plan's session for the run's day.
    ///
    /// `null` when the plan holds no session for that day.
    pub session: Option<JudgementSession>,
    /// The check the answer leads with.
    ///
    /// `null` when no lens had both sides of a comparison: the answer
    /// then says which value was missing and why.
    pub marker: Option<ClassificationCheck>,
    /// Every check the lenses produced, in the order they were read.
    pub checks: Vec<ClassificationCheck>,
    /// The commentary: one short line per lens.
    pub commentary: Vec<JudgementLine>,
    /// The values that are not there, each with its reason.
    pub missing: Vec<String>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The plan's session for the run's day.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct JudgementSession {
    /// The day of the session.
    pub date: String,
    /// The plan's own vocabulary: `easy`, `long`, `quality`.
    pub kind: String,
    /// The session's target, as the core renders it.
    pub target: Option<RenderedValue>,
    /// The shape of the session: what the session says about itself.
    ///
    /// `null` when the session carries no shape.
    pub shape: Option<stride_core::plan::ShapeReading>,
}

/// One line of the commentary: a lens, its sentence and its source.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct JudgementLine {
    /// The lens the line came from: `plan`, `guide`, `method` or `week`.
    pub lens: String,
    /// The sentence itself — a fact, and nothing more.
    pub sentence: String,
    /// Where the lens is printed.
    pub cite: String,
}

// ---------------------------------------------------------------- the film

/// One sample of a run's film.
///
/// The sample is the run's own: decoded from its FIT file on read, and
/// never stored. It carries the zone it sits in, measured against the
/// athlete's **stored** zone model.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FilmSample {
    /// The time from the start of the run, as the core renders it: "42 m".
    ///
    /// The number beside the words is the time in **seconds**, and it is
    /// the number the film's timeline draws on.
    pub elapsed: RenderedValue,
    /// The distance from the start, as the core renders it: "3.2 km".
    ///
    /// The number beside the words is the distance in **metres**. It is
    /// `null` when the file carries no distance for that sample.
    pub distance: Option<RenderedValue>,
    /// The pace over the sample, as the core renders it: "5:24 /km".
    pub pace: Option<RenderedValue>,
    /// The heart rate over the sample, as the core renders it: "148 bpm".
    pub heart_rate: Option<RenderedValue>,
    /// The zone the sample sits in: the index of the band in the film's
    /// `zones`, counted from zero.
    ///
    /// `null` when the reading is **outside the zones** — at or below the
    /// first floor, or not there at all — and when the athlete has no
    /// usable zone model, in which case the whole ribbon is absent.
    pub zone: Option<i64>,
}

/// One point of the run's ground.
///
/// The ground is on the film's own time axis: the point says how far into
/// the run it is, so the pace, the heart rate and the ground share one
/// cursor.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FilmGround {
    /// The seconds from the start of the run.
    pub offset_s: f64,
    /// The altitude, as the core renders it: "926 m".
    pub elevation: RenderedValue,
}

/// One split of a run, as the film draws it.
///
/// The split carries the time it **began**: a split is a place on the
/// timeline, and the film can be played from it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FilmSplit {
    /// The lap's number, from one — a lap, not a kilometre marker.
    pub lap_index: i64,
    /// The seconds from the start of the run to the start of the split.
    pub offset_s: f64,
    /// The split's distance, as the core renders it.
    pub distance: RenderedValue,
    /// The split's duration, as the core renders it.
    pub duration: RenderedValue,
    /// The average heart rate over the split, as the core renders it.
    pub heart_rate: Option<RenderedValue>,
    /// The split's pace, as the core renders it.
    pub pace: Option<RenderedValue>,
}

/// One band of the athlete's zones, as the film draws it.
///
/// The band is the model's own: its name and its range are the core's, and
/// its edges are the numbers the core rendered the range from.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FilmZone {
    /// The band's name, as the core names it: "Z2".
    pub label: String,
    /// The band's range, in the core's words: "106-121 bpm".
    pub range: Option<String>,
    /// The band's lower edge, in beats per minute — for drawing.
    pub from_bpm: Option<i64>,
    /// The band's upper edge, in beats per minute. `None` for the top band
    /// when the model carries no maximum heart rate.
    pub to_bpm: Option<i64>,
}

/// A run's film: the run, playable.
///
/// The series is the run's own, decoded from its FIT file on read: the
/// samples with their pace, their heart rate and **the zone each one sits
/// in**, the ground, and the splits. The zone model the zones were
/// measured against is named and dated beside them.
///
/// **No value is the absence of the whole result.** A run with no file has
/// no series at all, and says why in the core's words. It is never a zero
/// and never a band.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RunFilm {
    /// The run's id.
    pub activity_id: i64,
    /// The athlete's local date of the run.
    pub local_date: String,
    /// The basis the series was read on: "samples".
    pub basis: Option<String>,
    /// The zone model the zones were measured against, named and dated.
    /// `None` when no model has been read.
    pub model: Option<ZoneModel>,
    /// The five bands of the athlete's zones. Empty when there is no usable
    /// model, and then the ribbon is absent.
    pub zones: Vec<FilmZone>,
    /// The name of the space **outside** the zones, in the core's words:
    /// "outside your zones". `None` when there is no usable model.
    pub outside_label: Option<String>,
    /// The run's samples.
    pub samples: Vec<FilmSample>,
    /// The run's ground.
    pub ground: Vec<FilmGround>,
    /// The run's splits.
    pub splits: Vec<FilmSplit>,
    /// Why there is no film at all, in the core's words.
    pub unavailable: Option<String>,
    /// Why the zones have no value, in the core's words. The film itself
    /// may still be there: the pace, the heart rate and the ground do not
    /// need a zone model.
    pub zones_unavailable: Option<String>,
    /// When the answer was produced.
    pub generated_at: String,
}

// -------------------------------------------------------------------- stats

/// One set of totals.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Totals {
    /// How many runs there are.
    pub activity_count: i64,
    /// The distance, as the core renders it.
    pub distance: Option<RenderedValue>,
    /// The elevation gain, as the core renders it.
    pub elevation_gain: Option<RenderedValue>,
    /// The moving time, as the core renders it.
    pub duration: Option<RenderedValue>,
    /// The average pace, as the core renders it.
    pub avg_pace: Option<RenderedValue>,
    /// The average heart rate, as the core renders it.
    pub heart_rate: Option<RenderedValue>,
}

/// The totals, over four windows.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StatsSummary {
    /// Every run there is.
    pub all_time: Totals,
    /// The runs of this year.
    pub this_year: Totals,
    /// The runs of this month.
    pub this_month: Totals,
    /// The runs of this week.
    pub this_week: Totals,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One week of running.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeekTotals {
    /// The first day of the week.
    pub week_start: String,
    /// How many runs there are.
    pub activity_count: i64,
    /// The distance, as the core renders it.
    pub distance: Option<RenderedValue>,
    /// The moving time, as the core renders it.
    pub duration: Option<RenderedValue>,
    /// The elevation gain, as the core renders it.
    pub elevation_gain: Option<RenderedValue>,
    /// The average pace, as the core renders it.
    pub avg_pace: Option<RenderedValue>,
}

/// The weeks of running.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeeklyStats {
    /// The weeks, oldest first.
    pub weeks: Vec<WeekTotals>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One week of pace.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PaceWeek {
    /// The first day of the week.
    pub week_start: String,
    /// How many runs there are.
    pub run_count: i64,
    /// The median pace, as the core renders it.
    pub median_pace: Option<RenderedValue>,
    /// The fastest pace, as the core renders it.
    pub best_pace: Option<RenderedValue>,
}

/// The pace, week by week.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PaceTrends {
    /// The weeks, oldest first.
    pub weeks: Vec<PaceWeek>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One week of climbing.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ElevationWeek {
    /// The first day of the week.
    pub week_start: String,
    /// The elevation gain, as the core renders it.
    pub elevation_gain: Option<RenderedValue>,
}

/// The climbing, week by week.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ElevationStats {
    /// The weeks, oldest first.
    pub weeks: Vec<ElevationWeek>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One personal record.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PersonalRecord {
    /// The record's key: `progress.best.5k` and the like.
    pub key: String,
    /// The record's label.
    pub label: String,
    /// The value, as the core renders it.
    pub value: Option<RenderedValue>,
    /// The run the record was set in.
    pub activity_id: i64,
    /// The day the record was set on.
    pub activity_date: String,
}

/// The personal records.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PersonalRecords {
    /// The records.
    pub records: Vec<PersonalRecord>,
    /// When this answer was produced.
    pub generated_at: String,
}

// --------------------------------------------------------------------- plan

/// One planned session.
///
/// The app's shape, field for field: the session's own title, the session
/// already rendered by the core, the target and the actual as rendered
/// values, and the plain status — *done*, *planned* or *not done*.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanSession {
    /// The day of the session.
    pub date: String,
    /// The plan's own vocabulary: `easy`, `long`, `tempo`, `rest`.
    pub session_type: String,
    /// The session's own title, in the athlete's words.
    pub title: Option<String>,
    /// The session, already rendered: "Today — 10 km · easy".
    pub sentence: String,
    /// The target, as the core renders it.
    pub target: Option<RenderedValue>,
    /// What was actually run, as the core renders it.
    pub actual: Option<RenderedValue>,
    /// The kind of run that happened on this session's day.
    ///
    /// "a long run" — and nothing at all when the day held no run, or
    /// when the run's kind could not be read.
    pub run_kind: Option<String>,
    /// The kind comparison: what happened against what the plan
    /// prescribed.
    ///
    /// **A statement, not a mark.** The run's kind is a fact about the run
    /// and the plan's kind is a fact about the plan; the two are different
    /// axes, and the week says how they stand together.
    pub kind_comparison: Option<String>,
    /// `done`, `planned` or `not_done`.
    pub status: String,
    /// Where the plan came from: `baseline`, `prescribed` or `typed`.
    pub source: String,
    /// The shape of the session: what the session says about itself.
    ///
    /// The repetitions, the recovery, the anchor and the strength slots,
    /// and — for a session with repetitions — the guide's own row for the
    /// repetition's length beside what the session asked for.
    ///
    /// `null` when the session carries no shape.
    pub shape: Option<stride_core::plan::ShapeReading>,
    /// The training block the day carries: the gym work or the
    /// plyometric work.
    ///
    /// `null` when the day carries no block. The block rides beside the
    /// run: it never replaces the session's own words.
    pub training: Option<PlanTraining>,
}

/// The training block a day carries: the gym work or the plyometric work.
///
/// The block is the athlete's own: the rig resolves the id the plan wrote
/// against the athlete's own blocks, and it invents nothing. A block the
/// rig does not hold is a block the rig does not guess at — `missing` says
/// so in the rig's own words.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanTraining {
    /// The block's id, as the plan wrote it.
    pub id: String,
    /// The block's name, when the rig holds the block.
    pub name: Option<String>,
    /// What kind of training it is: `gym` or `plyo`.
    pub kind: Option<String>,
    /// The kind of day it belongs on: `hard` or `easy`.
    pub day: Option<String>,
    /// How long it takes, in minutes.
    pub minutes: Option<u32>,
    /// When the block sits against the run: "after the run", "before the
    /// run".
    pub when: Option<String>,
    /// The athlete's own note about it.
    pub guidance: Option<String>,
    /// Its movements, in the order the athlete wrote them.
    pub exercises: Vec<PlanExercise>,
    /// Where the block sits against the day it is on, in the rig's words.
    pub placement: Option<String>,
    /// What the rig says when it holds no block by that id.
    pub missing: Option<String>,
}

/// One movement in a training block.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanExercise {
    /// The movement's own name, in the athlete's words.
    pub name: String,
    /// How many sets of it.
    pub sets: u32,
    /// What one set is, in the athlete's words.
    pub reps: String,
    /// The load: "RPE 7", "bodyweight", "light band".
    pub load: String,
    /// The movement as the rig prints it.
    pub line: String,
}

/// One plan block.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanBlockRow {
    /// The block's id. `null` for the baseline, which is not stored.
    pub id: Option<i64>,
    /// The block's name.
    pub name: String,
    /// Where the block came from.
    pub source: String,
    /// The first day of the block.
    pub start_date: String,
    /// The last day of the block. `null` when the block is open-ended.
    pub end_date: Option<String>,
    /// The block's goal.
    pub goal: Option<String>,
    /// `active` or `archived`.
    pub status: String,
    /// How many sessions the block holds.
    pub session_count: usize,
    /// Whether the block is a **baseline**: inferred from the athlete's own
    /// history rather than written down.
    ///
    /// It changes what the app may say about the plan: a baseline is a
    /// source, not a prescription.
    pub is_baseline: bool,
}

/// What is adopted: the plan in force, and the facts about it.
///
/// The plan's programme, its tier, its dates, what it was paced with, and
/// the tier's entry requirement beside the athlete's own mileage. The
/// entry requirement and the athlete's own mileage are **three facts side
/// by side, unranked** (B2): the app states them and never compares them.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AdoptionInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The plan in force. `null` when no plan has been adopted.
    pub plan: Option<AdoptedPlanRow>,
    /// Why there is no plan, in the core's own words.
    pub unavailable: Option<String>,
}

/// The adopted plan, as the answer carries it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AdoptedPlanRow {
    /// The programme's catalogue id.
    pub programme_id: String,
    /// The catalogue version the plan was adopted from.
    pub programme_version: String,
    /// The programme's own name: "half marathon tier 2".
    pub label: String,
    /// Whose method it is: "Pfitzinger".
    pub method: String,
    /// The tier the athlete chose: "tier 2".
    pub tier: String,
    /// The goal race's own distance, as the core renders it.
    pub goal_distance: RenderedValue,
    /// The distance's name: "half marathon".
    pub goal_label: String,
    /// The day of the goal race.
    pub race_date: String,
    /// The day of the goal race, as the app shows it.
    pub race_date_label: String,
    /// The plan's first day.
    pub start_date: String,
    /// The plan's last day.
    pub end_date: String,
    /// The day the plan was adopted.
    pub adopted_on: String,
    /// Where the plan came from. An adopted programme is a prescription.
    pub source: String,
    /// What the plan was paced with.
    pub pacing: PacingRow,
    /// The tier's entry requirement beside the athlete's own mileage.
    pub entry: EntryRow,
}

/// What the plan was paced with, and where the numbers came from.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PacingRow {
    /// Do the plan's sessions carry paces?
    pub paced: bool,
    /// The threshold the plan was paced with: its value and the day it was
    /// read.
    pub threshold: Option<SourceRow>,
    /// The race the plan's own rule was read from.
    pub rule: Option<SourceRow>,
    /// The reason the sessions that need a race have no pace.
    pub missing: Option<String>,
    /// The line: "paced with the threshold of 3 Nov 2026 · 165 bpm".
    pub threshold_line: Option<String>,
    /// The line: "paced with the plan's rule on your 10K of 12 Oct 2026".
    pub rule_line: Option<String>,
}

/// One thing the plan's numbers came from: a value and the day it was read.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SourceRow {
    /// The value, as the core rendered it: "165 bpm".
    pub value: String,
    /// The day it was read.
    pub date: String,
    /// The day it was read, as the app shows it.
    pub date_label: String,
    /// Where the value came from: the watch's own zone model, a race, a
    /// field test, or a number the athlete brought.
    pub source: Option<String>,
    /// The base the choice was made for: "pfitzinger" or "eighty_twenty".
    pub base: Option<String>,
}

/// The tier's entry requirement, beside the athlete's own mileage.
///
/// Three facts, side by side, unranked. The app states them and never
/// compares them.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EntryRow {
    /// "this level asks for 64.4-80.5 km a week".
    pub requirement: Option<String>,
    /// "this plan runs 74-101.4 km a week".
    pub plan_band: Option<String>,
    /// "your last 4 weeks: 60.8, 61.1, 50.8, 6 km".
    pub athlete: Option<String>,
}

/// The adopted plan's week: its sessions, and what they were paced with.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AdoptedWeekRow {
    /// The week's number: eleven down to one, zero for race week.
    pub week: i32,
    /// The weeks to go.
    pub weeks_to_go: Option<i32>,
    /// The week's own label: "3 weeks to go".
    pub label: String,
    /// The first day of the week.
    pub start_date: String,
    /// The last day of the week.
    pub end_date: String,
    /// The week's sessions, in date order.
    pub sessions: Vec<AdoptedSessionRow>,
    /// The plan's own source.
    pub source: String,
    /// The line: "the Pfitzinger half marathon tier 2 plan".
    pub source_line: String,
    /// What the plan was paced with.
    pub pacing: PacingRow,
    /// The tier's entry requirement beside the athlete's own mileage.
    pub entry: EntryRow,
    /// The race week, moved to the day the athlete races.
    pub shift: Option<ShiftRow>,
}

/// The race week, moved to the day the athlete races.
///
/// The move is a **fact**: the week says how far it moved and which
/// sessions it left out.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ShiftRow {
    /// The days the week moved: negative is earlier.
    pub days: i64,
    /// The line: "your race is on Saturday · this week's sessions are
    /// earlier a day".
    pub line: Option<String>,
    /// The sessions that are not in this week.
    pub dropped: Vec<String>,
}

/// One session of the adopted plan, as the plan reads it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AdoptedSessionRow {
    /// The day the session falls on.
    pub date: String,
    /// The day's name: "Wednesday".
    pub weekday: String,
    /// The runner's wording for the kind: "tempo".
    pub kind: String,
    /// The method's own name, when the kind is one of the method's.
    pub method_kind: Option<String>,
    /// The distance, as the core renders it: "17.7 km".
    pub distance: Option<String>,
    /// The session's pace: "4:16–4:21 /km".
    pub pace: Option<String>,
    /// The second end of a session with two: the long run's finish pace.
    pub finish_pace: Option<String>,
    /// The cell's own detail: "3 × 8 min, jog 3".
    pub detail: Option<String>,
    /// The line the surface leads with: "17.7 km · tempo".
    pub label: String,
    /// The session, already rendered: "Today — 17.7 km · tempo".
    pub sentence: String,
    /// The line with the pace beside it, when the session has one.
    pub line: Option<String>,
    /// The reason the session has no pace, when it has none.
    pub no_pace: Option<String>,
    /// On a progression long run: the last miles at the threshold pace.
    pub lt_last: Option<String>,
    /// The distance that was run on this session's day.
    pub actual: Option<RenderedValue>,
    /// The difference between the distance run and the distance planned.
    ///
    /// "2.4 km less than the 17.7 km target" — and nothing at all when
    /// the gap is within ten per cent, because there is no news in it.
    pub difference: Option<String>,
    /// The pace that was run, read against the plan's pace.
    ///
    /// Absent unless **both** of them exist: the general aerobic day
    /// carries a heart-rate band and no pace, and a run is never compared
    /// against a pace that is not there.
    pub pace_comparison: Option<String>,
    /// The kind of run that happened on this session's day.
    ///
    /// "a long run" — and absent when the day held no run, or when the
    /// run's kind could not be read.
    pub run_kind: Option<String>,
    /// The kind comparison: what happened against what the plan
    /// prescribed.
    ///
    /// **A statement, not a mark.** The run's kind is a fact about the
    /// run, the plan's kind is a fact about the plan, and the two are
    /// different axes: the week says how they stand together and never
    /// which of them was right.
    pub kind_comparison: Option<String>,
    /// The plain status of the session: `done`, `not_done` or `planned`.
    ///
    /// Absent for a day that is not a run: a rest day is neither done nor
    /// not done.
    pub status: Option<String>,
}

/// The plan's week against the week that happened.
///
/// **A fact, not a verdict.** Where the week stands against the plan, the
/// plan's own source, what it was paced with, the tier's entry requirement
/// beside the athlete's own mileage, and the week's totals.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanWeekAgainst {
    /// Where the week stands: `none`, `before`, `running` or `after`.
    pub state: String,
    /// The state's own sentence: "no plan has been adopted".
    pub state_line: Option<String>,
    /// The line that points at the programmes there are to adopt.
    pub choose: Option<String>,
    /// The plan's own source: "the Pfitzinger half marathon tier 2 plan".
    pub source_line: Option<String>,
    /// What the plan was paced with.
    pub paced_with: Option<String>,
    /// The tier's entry requirement beside the athlete's own mileage.
    pub entry: Option<EntryRow>,
    /// The week's totals, against the plan's.
    pub totals: Option<PlanWeekTotals>,
}

/// The week's totals, against the plan's.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanWeekTotals {
    /// The distance the plan asked for, over the days that have gone.
    pub planned: RenderedValue,
    /// The distance that was run, over the same days.
    pub actual: RenderedValue,
    /// The difference between the two, signed: the athlete's distance
    /// minus the plan's.
    pub difference: Option<RenderedValue>,
    /// The line: "38.4 km against the plan's 42 km".
    pub line: Option<String>,
}

/// The plan that was adopted.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AdoptionWritten {
    /// Whether the plan was adopted.
    pub adopted: bool,
    /// The plan, as the answer carries it.
    pub plan: AdoptedPlanRow,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The plan's week.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanWeek {
    /// The name of the block the week is in.
    pub block_name: String,
    /// Where the block came from.
    pub source: String,
    /// The first day of the week.
    pub week_start: String,
    /// The last day of the week.
    pub week_end: String,
    /// The athlete's day, as the api counts it.
    ///
    /// The app highlights it inside the week, and the app does not keep a
    /// clock of its own for it: the api's day is the athlete's day.
    pub today: String,
    /// The week's target, as the core renders it.
    pub target: Option<RenderedValue>,
    /// The week's sessions, in the order they fall.
    pub sessions: Vec<PlanSession>,
    /// How many of the week's sessions were run.
    pub adherence: Option<Adherence>,
    /// The week's counts, by status.
    ///
    /// Three numbers and never a percentage: the api counts them, so the
    /// app never counts the plan's sessions itself.
    pub counts: Counts,
    /// The adopted plan's week, when a plan is in force.
    ///
    /// The **adopted** plan is the athlete's own programme: the sessions
    /// it holds, their kinds, their distances, their paces where they have
    /// one, and the plan's own source. `null` when no plan is in force, or
    /// when the week is not in it.
    pub adopted: Option<AdoptedWeekRow>,
    /// The plan's week against the week that happened.
    ///
    /// It is there in every state — a plan that has not begun, a week
    /// that is running, a plan that has passed, and no plan at all — and
    /// it says which one it is.
    pub against: PlanWeekAgainst,
}

/// How many of the planned sessions were run.
///
/// A count, never a score: there is no percentage and no grade.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Adherence {
    /// How many were run.
    pub done: usize,
    /// How many were planned.
    pub planned: usize,
}

/// The count by status: planned, done and not done.
///
/// Three numbers and never a percentage: a percentage hides the count, and
/// the count is the fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Counts {
    /// How many were run.
    pub done: usize,
    /// How many were planned.
    pub planned: usize,
    /// How many were planned and did not happen.
    ///
    /// A **baseline** never counts here: an inferred week is not a
    /// prescription.
    pub not_done: usize,
}

/// The plan's blocks.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanBlocks {
    /// The blocks.
    pub blocks: Vec<PlanBlockRow>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The whole block in force, week by week.
///
/// **One answer for the whole plan.** The block's own span, the race it
/// ends on, and every week of the block in the block's own order — each
/// week with its dates, its target, its counts and its days.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanBlock {
    /// The block in force: its name, where it came from, its span and its
    /// goal.
    pub block: PlanBlockFacts,
    /// The athlete's day, as the api counts it.
    ///
    /// The app draws the week the athlete is in first, and it does not
    /// keep a clock of its own: the api's day is the athlete's day.
    pub today: String,
    /// The race the block ends on.
    ///
    /// The athlete's own race: the last one they declared that falls
    /// inside the block. `null` when the block holds no race.
    pub race: Option<PlanBlockRace>,
    /// Why the block holds no race, when it holds none.
    ///
    /// A missing value is named with its reason, and it is never a zero.
    pub race_unavailable: Option<String>,
    /// The weeks of the block, in the block's own order.
    pub weeks: Vec<PlanBlockWeek>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The block in force, as the whole-block answer carries it.
///
/// The span is the block's **own**: the first day and the last day the
/// plan named. A block with no day has no span, and it says so rather
/// than carrying an empty string.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanBlockFacts {
    /// The block's name.
    pub name: String,
    /// Where the block came from: `baseline`, `prescribed` or `typed`.
    pub source: String,
    /// The first day the plan named.
    pub start_date: Option<String>,
    /// The last day the plan named.
    pub end_date: Option<String>,
    /// The block's goal.
    pub goal: Option<String>,
    /// How many days the block holds.
    pub session_count: usize,
    /// Whether the block is a **baseline**: inferred from the athlete's own
    /// history rather than written down.
    pub is_baseline: bool,
}

/// One week of the block.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanBlockWeek {
    /// The week's number in the block, counted from one.
    pub week: usize,
    /// The Monday the week starts on.
    pub week_start: String,
    /// The Sunday the week ends on.
    pub week_end: String,
    /// Where the week stands against the athlete's day: `past`, `current`
    /// or `future`.
    ///
    /// A name and not a sentence: the week is over, the week is running,
    /// or the week is to come.
    pub state: String,
    /// The phase the plan names for the week, in the plan's own words.
    ///
    /// `null` when the plan names none. The rig never names one itself:
    /// a phase is the plan's word, not the app's.
    pub phase: Option<String>,
    /// The week's target, as the core renders it.
    pub target: Option<RenderedValue>,
    /// The week's counts, by status.
    ///
    /// Three numbers and never a percentage: the api counts them, so the
    /// app never counts the plan's sessions itself.
    pub counts: Counts,
    /// Whether the week holds the block's race.
    pub race: bool,
    /// The days the plan named, oldest first.
    ///
    /// The days that have gone carry what happened — the actual against
    /// the target, the status and the kind comparison — and the days to
    /// come carry the plan's intent.
    pub sessions: Vec<PlanSession>,
}

/// The race a block ends on.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanBlockRace {
    /// The day of the race.
    pub date: String,
    /// The athlete's own label for the race: "10K".
    pub label: String,
    /// The distance of the race, as the core renders it.
    pub distance: Option<RenderedValue>,
}

/// The plan in force.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CurrentPlan {
    /// The block in force. `null` when there is none.
    pub block: Option<PlanBlockRow>,
    /// The source of the plan in force, always named.
    ///
    /// `baseline` when the athlete has no plan of their own: the baseline is
    /// what the app infers from the athlete's own history, and it is a
    /// source rather than a prescription.
    pub source: String,
    /// Whether the plan in force is a baseline.
    pub is_baseline: bool,
    /// How many weeks of history the baseline was read from.
    ///
    /// `null` when the plan is not a baseline.
    pub baseline_weeks: Option<usize>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The plan's day.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanToday {
    /// The day.
    pub date: String,
    /// The session the plan has for the day. `null` when it has none.
    pub session: Option<PlanSession>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One plan source.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanSource {
    /// The source's name.
    pub name: String,
    /// How many blocks the source holds.
    pub blocks: usize,
    /// Whether the source has a block in force.
    pub active: bool,
}

/// The plan's sources.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanSources {
    /// The sources.
    pub sources: Vec<PlanSource>,
    /// The source in force, always named.
    pub active_source: String,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The adherence, over a window.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanAdherence {
    /// How many of the planned sessions were run.
    pub adherence: Adherence,
    /// The count by status: planned, done and not done.
    pub counts: Counts,
    /// The weeks of the window.
    pub weeks: Vec<AdherenceWeek>,
    /// Whether the adherence is suspended.
    ///
    /// A pause suspends the count: the sessions of a paused week were not
    /// missed, and the answer says so rather than counting them.
    pub suspended: bool,
    /// Why the adherence is suspended, in the athlete's own word: `travel`,
    /// `sick` or `injured`.
    pub suspension_reason: Option<String>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One week of adherence.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AdherenceWeek {
    /// The first day of the week.
    pub week_start: String,
    /// How many of the week's sessions were run.
    pub done: usize,
    /// How many the week planned.
    pub planned: usize,
    /// How many the week planned and did not happen.
    pub not_done: usize,
}

/// One planned session and what happened.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanResult {
    /// The session's id.
    ///
    /// `null` for a session of the baseline: the baseline is inferred, and
    /// it is not stored.
    pub session_id: Option<i64>,
    /// The day of the session.
    pub date: String,
    /// The plan's own vocabulary.
    pub session_type: String,
    /// The session's label, as the core renders it.
    pub label: String,
    /// `done`, `planned` or `not_done`.
    pub status: String,
    /// The distance that was planned, as the core renders it.
    pub target: Option<RenderedValue>,
    /// The distance that was run, as the core renders it.
    pub actual: Option<RenderedValue>,
    /// The difference between the two, as the core states it.
    ///
    /// "2.4 km more than the 10 km target" — and nothing at all when the
    /// gap is within ten per cent: 10.2 km against a 10 km target is not
    /// news, and neither more nor less is good or bad.
    pub difference: Option<String>,
}

/// The plan's results.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanResults {
    /// The results, oldest first.
    pub results: Vec<PlanResult>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The answer to an import.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanImport {
    /// Whether the plan was imported.
    pub imported: bool,
    /// The block that was written.
    ///
    /// `null` when nothing was written.
    pub block_id: Option<i64>,
    /// How many sessions were written.
    pub sessions: usize,
    /// When this answer was produced.
    pub generated_at: String,
}

// ----------------------------------------------------------------- settings

/// The weekly goal.
///
/// **Blank means no goal.** There is no default: the app never invents a
/// number the athlete did not write, and a goal of zero would read as a
/// failure rather than as the absence of one.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SettingsGoal {
    /// The goal, as the core renders it: "40 km".
    ///
    /// `null` when there is no goal.
    pub value: Option<RenderedValue>,
    /// The goal in kilometres, for the field: 40.
    ///
    /// `null` when there is no goal.
    pub km: Option<f64>,
}

/// A pause in the plan: a start, an end and a reason.
///
/// The reason is one of three words, not free text: a run's note is the
/// only free text the product stores.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SettingsPause {
    /// The first day of the pause.
    pub start_date: String,
    /// The last day of the pause.
    pub end_date: String,
    /// Why: `travel`, `sick` or `injured`. `null` when there is no reason.
    pub reason: Option<String>,
}

/// The storage: what is on the device, and how big it is.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SettingsStorage {
    /// The size of the database, as the host renders it: "2.4 MB".
    pub size: Option<RenderedValue>,
    /// How many runs are in it.
    pub activity_count: i64,
    /// How many wellness days are in it.
    pub wellness_day_count: i64,
    /// How many planned sessions are in it.
    pub plan_session_count: i64,
    /// How many notes are in it — the only free text the app stores.
    pub note_count: i64,
}

/// The settings the athlete has set.
///
/// The goal, the pause and the storage. The connection is not here: it lives
/// on `/auth/status`, which owns it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SettingsState {
    /// The weekly goal.
    pub goal: SettingsGoal,
    /// The pause, when there is one.
    pub pause: Option<SettingsPause>,
    /// The challenges the athlete has set, in the order they were set.
    pub challenges: Vec<SettingsChallenge>,
    /// The storage.
    pub storage: SettingsStorage,
    /// The calendar the athlete's own hours are read in.
    pub calendar: SettingsCalendar,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The calendar the athlete's own hours are read in.
///
/// **The offset in force, and where it came from.** The offset is the
/// athlete's own when they stated one, and the machine's own when they did
/// not — and the answer says which, so the screen can say it too.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SettingsCalendar {
    /// The offset in force, in minutes from UTC.
    pub offset_minutes: i32,
    /// The offset the machine itself is in, in minutes from UTC.
    pub machine_offset_minutes: i32,
    /// Where the offset in force comes from: "stated" or "machine".
    pub source: String,
    /// The offset in force, as it is written: "UTC+05:30".
    pub offset_label: String,
    /// The machine's own offset, as it is written: "UTC+05:30".
    pub machine_offset_label: String,
    /// The offset the athlete stated, as they stated it: "+05:30".
    pub stated_offset: Option<String>,
}

/// One challenge of the athlete's own, as the settings carry it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SettingsChallenge {
    /// How it is measured: "week_distance" or "run_distance".
    pub kind: String,
    /// The target, in kilometres.
    pub km: f64,
    /// The athlete's own words for it, when they gave any.
    pub label: Option<String>,
}

/// The answer to exporting a backup.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SettingsExportResult {
    /// Whether the backup was written.
    pub exported: bool,
    /// How big it is, as the host renders it: "2.4 MB".
    pub size: Option<RenderedValue>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The answer to deleting everything.
///
/// The typed confirmation is the caller's: the word has to arrive with the
/// request, so the answer can only say what happened.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SettingsDeleteResult {
    /// Whether the data was deleted.
    pub deleted: bool,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The answer to writing a note on a run.
///
/// A note is the only free text the product stores, and it belongs to the
/// run it is about.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NoteResult {
    /// The note as it stands now: the athlete's own words.
    pub note: Option<String>,
    /// When this answer was produced.
    pub generated_at: String,
}

// ------------------------------------------------------------------- export

/// The export that was written.
///
/// The router's own shape: the rig is the one that reads an export back,
/// and it wants to know what was written and where.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExportWritten {
    /// The name of the directory the export was written into.
    ///
    /// The name, not the path: the path is the rig's own, and the athlete
    /// moves the file, not the router.
    pub directory: String,
    /// How many rows the export holds.
    pub rows: i64,
    /// How many rows each table holds.
    pub tables: std::collections::BTreeMap<String, i64>,
    /// The schema version of the export.
    pub schema_version: i64,
    /// The size of the exported database, in bytes.
    pub database_bytes: u64,
    /// The SHA-256 of the exported database.
    pub database_sha256: String,
    /// When the export was made.
    pub created_at: String,
    /// When this answer was produced.
    pub generated_at: String,
}

/// What an import read.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ImportRead {
    /// How many runs were written.
    pub activities: usize,
    /// How many days of wellness were written.
    pub wellness: usize,
    /// How many plan blocks were written.
    pub plan_blocks: usize,
    /// How many planned sessions were written.
    pub plan_sessions: usize,
    /// How many notes were written.
    pub notes: usize,
    /// How many rows there were in all.
    pub rows: usize,
    /// When this answer was produced.
    pub generated_at: String,
}

// ------------------------------------------------------------------ insights

/// The plan's session for today.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TodayInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The day.
    pub date: String,
    /// The plan's own session for the day.
    pub planned: Option<PlanSession>,
    /// The plan's other sessions — unranked, unlinked.
    pub options: Vec<PlanSession>,
    /// The last run.
    pub last_run: Option<ActivitySummary>,
    /// The distance comparison, when there is one.
    ///
    /// The core states it, and states it only when the gap from the target
    /// is beyond 10%: "2.4 km more than the 10 km target". Within 10% it is
    /// absent — a 2% difference is not news.
    pub distance_comparison: Option<String>,
    /// This week's running.
    pub week: WeekRunning,
}

/// This week's running.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeekRunning {
    /// The distance, as the core renders it.
    pub distance: RenderedValue,
    /// How many runs there were.
    pub sessions: usize,
    /// Recorded activity counts for each calendar day, including future days.
    pub days: Vec<RunningDay>,
    /// The same elapsed days of the previous calendar week.
    ///
    /// The comparison is **like for like**: the week to date against the
    /// same days of the week before, so the two windows are the same
    /// length. A week to date against a whole week would compare a part
    /// with the whole.
    pub previous: PreviousWeek,
    /// This week's distance against the previous week's, as the core
    /// renders the difference: the sign is the number's own.
    pub difference: Option<RenderedValue>,
}

/// The totals of a stretch of days.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PreviousWeek {
    /// The first day of the stretch, in the athlete's own calendar.
    pub from: String,
    /// The last day of the stretch, in the athlete's own calendar.
    pub to: String,
    /// The distance, as the core renders it.
    pub distance: RenderedValue,
    /// How many runs there were.
    pub sessions: usize,
}

/// One marker in the current calendar week.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RunningDay {
    /// The local date.
    pub date: String,
    /// Runs already recorded on this day, not a coverage or rest-day claim.
    pub sessions: usize,
    /// The recorded distance, not a coverage or rest-day claim.
    pub distance: RenderedValue,
}

/// One week of volume.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeeklyVolume {
    /// The first day of the week.
    pub week_start: String,
    /// The distance, as the core renders it.
    pub distance: RenderedValue,
}

/// One week of pace at a heart rate.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PaceAtHr {
    /// The first day of the week.
    pub week_start: String,
    /// The median pace of the week, as the core renders it.
    pub pace: Option<RenderedValue>,
    /// The median heart rate of the week, as the core renders it.
    pub heart_rate: Option<RenderedValue>,
}

/// One best.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Best {
    /// The catalogue key that names the row.
    pub key: String,
    /// The value, as the core renders it.
    pub value: String,
    /// The day it was set on.
    pub date: String,
}

/// One week of consistency.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Consistency {
    /// The first day of the week.
    pub week_start: String,
    /// How many runs there were.
    pub sessions: usize,
}

/// The Progress screen's data.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProgressInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The local calendar date used by the core's weekly grouping.
    pub date: String,
    /// Totals for the selected calendar-week window.
    pub period: ProgressPeriod,
    /// The headline, already written.
    pub headline: String,
    /// The evidence under it.
    pub headline_note: Option<String>,
    /// The volume, week by week.
    pub weekly_volume: Vec<WeeklyVolume>,
    /// The typical week, as the core renders it.
    pub typical_week: Option<RenderedValue>,
    /// The pace at a heart rate, week by week.
    pub pace_at_hr: Vec<PaceAtHr>,
    /// The bests.
    pub bests: Vec<Best>,
    /// The consistency, week by week.
    pub consistency: Vec<Consistency>,
    /// The sessions a week, as the core renders them.
    pub sessions_per_week: Option<RenderedValue>,
    /// The plan's adherence.
    pub adherence: Option<Adherence>,
    /// How many more weeks the charts need before they can draw a trend.
    ///
    /// `null` when they have what they need — and `null` until the core
    /// has a rule for how long a trend is: the number is the core's rule,
    /// and this crate does not keep a second one.
    pub weeks_needed: Option<i64>,
    /// The Eddington number, over the window the screen is showing.
    ///
    /// `None` when the window holds no distance: a window with no
    /// distance has no number, and absence is not zero.
    pub eddington: Option<ProgressEddington>,
}

/// The Eddington number and its two companions, over the Progress window.
///
/// The number is the largest *E* such that at least *E* days in the window
/// covered at least *E* kilometres — consistency over peaks. It is counted
/// in kilometres, the contract's unit, and the count travels with the
/// days still needed for the next number and the longest distance in a
/// day.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProgressEddington {
    /// The number: the largest *E* with at least *E* days at or above *E*
    /// kilometres in the window.
    pub number: u32,
    /// The days still needed to reach the next number.
    pub days_needed_for_next: u32,
    /// The longest distance in a day in the window, as the core renders it.
    pub longest_day: Option<RenderedValue>,
}

/// Recorded activity within a selected progress window.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProgressPeriod {
    /// First included local date.
    pub from: String,
    /// Last included local date.
    pub to: String,
    /// Total recorded distance.
    pub distance: RenderedValue,
    /// Total recorded moving time.
    pub duration: RenderedValue,
    /// Number of recorded sessions.
    pub sessions: usize,
    /// Calendar weeks containing recorded sessions.
    pub recorded_weeks: usize,
}

/// One chip about a run.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Chip {
    /// The chip's key.
    pub key: String,
    /// The chip's label.
    pub label: String,
    /// The chip's value, as the core renders it.
    pub value: Option<RenderedValue>,
}

/// The chips of one run.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Chips {
    /// The run the chips are about.
    pub activity_id: i64,
    /// The chips.
    pub chips: Vec<Chip>,
    /// When this answer was produced.
    pub generated_at: String,
}

// ------------------------------------------------------------------- compare

/// One row of the metric diff.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CompareMetric {
    /// The metric's key.
    pub key: String,
    /// The catalogue key that names the row.
    pub label_key: String,
    /// The first run's value, as the core renders it.
    pub a: Option<RenderedValue>,
    /// The second run's value, as the core renders it.
    pub b: Option<RenderedValue>,
    /// B − A, in the metric's own unit.
    pub delta: Option<RenderedValue>,
}

/// The identity of a run, in a comparison.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CompareRun {
    /// The run's id.
    pub id: i64,
    /// The run's label.
    pub label: String,
    /// The day of the run.
    pub date: String,
    /// The distance, as the core renders it.
    pub distance: RenderedValue,
    /// The one sentence about what the run meant.
    pub story: Option<String>,
}

/// One run's series, in a comparison.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CompareSeries {
    /// The first run's series.
    pub a: Vec<SamplePoint>,
    /// The second run's series.
    pub b: Vec<SamplePoint>,
}

/// The comparison itself.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CompareResponse {
    /// The basis, already written: "Same distance, 12 days apart".
    pub basis_text: String,
    /// The rows of the diff.
    pub metrics: Vec<CompareMetric>,
    /// The first run.
    pub a: CompareRun,
    /// The second run.
    pub b: CompareRun,
    /// The two series.
    pub series: CompareSeries,
}

/// A run that can be compared against.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CompareCandidate {
    /// The run's id.
    pub id: i64,
    /// The run's label.
    pub label: String,
    /// The day of the run.
    pub date: String,
    /// The distance, as the core renders it.
    pub distance: RenderedValue,
}

// ---------------------------------------------------------------------- app

/// The health of the sync window.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HealthDaily {
    /// The day.
    pub date: String,
    /// When this answer was produced.
    pub generated_at: String,
    /// Whether the data is older than the window.
    pub stale: bool,
}

/// The liveness of the app.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Health {
    /// Whether the router is answering.
    pub ok: bool,
    /// The service's name.
    pub service: String,
    /// The service's version.
    pub version: String,
    /// Whether a Garmin key is held.
    pub garmin_connected: bool,
    /// How many runs are stored.
    pub activities: i64,
    /// How many days of wellness are stored.
    pub wellness_days: i64,
    /// How many planned sessions are stored.
    pub plan_sessions: i64,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The state of the last sync.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SyncStatus {
    /// When the last sync succeeded.
    pub last_sync_at: Option<String>,
    /// The last failure, when there was one.
    pub last_error: Option<String>,
    /// How many runs are stored.
    pub activity_count: i64,
    /// The newest Garmin activity the app has already pulled.
    ///
    /// The pull is a delta: the next one asks Garmin for what is after
    /// this, so a known run is never downloaded twice.
    pub cursor: Option<String>,
    /// The runs the last pull downloaded.
    pub pulled: Option<i64>,
    /// The runs the last pull recognised and did not download again.
    pub skipped: Option<i64>,
    /// The runs Garmin no longer lists, marked and not resurrected.
    pub deleted: Option<i64>,
    /// Checked date ranges, including successful no-data days.
    pub history: Option<SyncHistoryCoverage>,
    /// Whether a bounded history job still has dated work to do.
    pub more_pending: bool,
}

/// Independently checkpointed import resources.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SyncHistoryCoverage {
    /// Activity listing coverage, not an upstream retention guarantee.
    pub activities: Option<SyncResourceCoverage>,
    /// Wellness endpoint coverage, not measurement availability.
    pub wellness: Option<SyncResourceCoverage>,
}

/// One contiguous checked range and its next older date.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SyncResourceCoverage {
    /// The fixed oldest requested date.
    pub target_from: String,
    /// The oldest date checked without a gap.
    pub checked_from: Option<String>,
    /// The newest date checked.
    pub checked_to: Option<String>,
    /// The next date to check, or null when the target is exhausted.
    pub next_date: Option<String>,
}

/// A surfaced failure after partial data has landed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SyncFailure {
    /// The router error code.
    pub code: String,
    /// A credential-free explanation.
    pub detail: String,
    /// The status used by the native failure classifier.
    pub status: u16,
    /// A provider-supplied retry delay, when present.
    pub retry_after_seconds: Option<u64>,
}

/// What a pull brought in.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SyncRun {
    /// How many runs the pull brought in.
    pub activities: usize,
    /// The runs the pull recognised and did not download again.
    pub skipped: usize,
    /// The runs Garmin no longer lists, marked and not resurrected.
    pub deleted: usize,
    /// How many days of wellness the pull brought in.
    pub wellness_days: usize,
    /// Whether all requested dated history is checked without a failure.
    pub complete: bool,
    /// Whether another bounded history job is needed.
    pub more_pending: bool,
    /// A partial failure; normal budget pauses are not failures.
    pub failure: Option<SyncFailure>,
    /// When the pull finished.
    pub finished_at: String,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One run that came from Garmin.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SyncedRun {
    /// The run's id.
    pub id: i64,
    /// The run's title.
    pub name: String,
    /// The day of the run.
    pub local_date: String,
    /// The distance, as the core renders it.
    pub distance: Option<RenderedValue>,
    /// When the run was synced.
    pub updated_at: String,
}

/// The runs that came from Garmin.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SyncedRuns {
    /// The runs, newest first.
    pub runs: Vec<SyncedRun>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The state of one kind of sync.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SyncHistoryEntry {
    /// Which kind of data.
    pub kind: String,
    /// When the last sync of this kind succeeded.
    pub last_success_at: Option<String>,
    /// When the disposable access value ends.
    pub token_expires_at: Option<String>,
}

/// The sync history.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SyncHistory {
    /// The kinds of data that are synced.
    pub entries: Vec<SyncHistoryEntry>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The sync settings.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SyncSettings {
    /// How many days a pull reaches back.
    pub sync_days: i64,
    /// How many months of history the app keeps.
    pub history_months: i64,
    /// How many days of health data the app keeps.
    pub health_history_days: i64,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The state of the connection.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AuthStatus {
    /// Whether a Garmin key is held.
    pub connected: bool,
    /// The method the key is used with.
    pub method: Option<String>,
    /// Where the key comes from.
    pub key_source: String,
    /// The last four characters of the key — and never the key.
    ///
    /// `null` when no key is held.
    pub key_last4: Option<String>,
    /// When the last sync succeeded.
    pub last_sync_at: Option<String>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The answer to a connection.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AuthConnect {
    /// Whether the key is held.
    pub connected: bool,
    /// The method the key is used with.
    pub method: Option<String>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The answer to a key test.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AuthTest {
    /// Whether Garmin accepted the key.
    pub ok: bool,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The answer to importing a FIT file.
///
/// A file that is already in the log is a duplicate, and a duplicate adds
/// no row — it is reported, once, in one line.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FitImport {
    /// Whether the file became a run.
    pub imported: bool,
    /// Whether the file was a run that is already in the log.
    pub duplicate: bool,
    /// The run the file is: the one it became, or the one already there.
    pub activity_id: Option<i64>,
    /// The run's day, when the file was a duplicate.
    pub date: Option<String>,
    /// The run's distance, as the core renders it: "10.2 km".
    pub distance: Option<RenderedValue>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One day of the calendar.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CalendarDay {
    /// The athlete's local date.
    pub date: String,
    /// The day of the month.
    pub day: u32,
    /// The runs of the day.
    pub activities: Vec<ActivitySummary>,
    /// The distance of the day, as the core renders it.
    pub distance: Option<RenderedValue>,
    /// The moving time of the day, as the core renders it.
    pub duration: Option<RenderedValue>,
}

/// The local month calendar.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Calendar {
    /// The year.
    pub year: i32,
    /// The month, from one.
    pub month: u32,
    /// The days of the month.
    pub days: Vec<CalendarDay>,
    /// When this answer was produced.
    pub generated_at: String,
}

// ------------------------------------------------------------------- load

/// The training load over the selected window.
///
/// The load is a **series** and a **scenario**, never a verdict: the
/// numbers, the assumption they were made under, and what a run of rest
/// days is expected to do with them. There is no band name, no risk and
/// nothing that tells the athlete what to do.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LoadInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The athlete's local date.
    pub date: String,
    /// The window the numbers describe.
    pub window: LoadWindow,
    /// The load itself.
    ///
    /// `None` when the load has no value — and then `unavailable` says
    /// why. A missing zone model is never a zero and never a guessed
    /// maximum heart rate.
    pub load: Option<LoadSeries>,
    /// Why there is no load. `None` when there is one.
    pub unavailable: Option<String>,
    /// The recovery scenario.
    ///
    /// `None` when there is no load: there is nothing to project.
    pub scenario: Option<LoadScenario>,
}

/// The window the load's numbers describe.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LoadWindow {
    /// The first day of the window, in the athlete's own calendar.
    pub from: String,
    /// The first day of the window, as the api writes a date.
    pub from_label: String,
    /// The last day of the window, in the athlete's own calendar.
    pub to: String,
    /// The last day of the window, as the api writes a date.
    pub to_label: String,
    /// How many calendar weeks the window covers.
    pub weeks: i64,
    /// How many days of history the series was warmed with, before the
    /// window.
    ///
    /// The chronic series is weighted over forty-two days, so the series
    /// needs a warm-up: without it the numbers at the start of the window
    /// would be the numbers of a series that began there. The days are
    /// read and weighed, and they are not part of the window's series.
    pub warmup_days: i64,
}

/// The load of the days in the window.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LoadSeries {
    /// The days of the window the record covers, oldest first.
    pub days: Vec<LoadDay>,
    /// The state of the two series at each of those days, oldest first.
    pub states: Vec<LoadState>,
    /// The seven-day values at the last day of the series.
    ///
    /// `None` when the last seven days are not all there with a load: a
    /// week with a missing day has no impulse, no monotony and no strain,
    /// because absence is not zero.
    pub week: Option<LoadWeek>,
    /// The assumptions the numbers were made under.
    pub assumptions: LoadAssumption,
}

/// One day of the load.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LoadDay {
    /// The day, in the athlete's own calendar.
    pub date: String,
    /// The day, as the api writes a date.
    pub label: String,
    /// The day's load, as the core renders it.
    ///
    /// `None` when the day has no load: it is not covered by the record,
    /// or nothing on it could be weighed.
    pub load: Option<RenderedValue>,
    /// Why the day has no load. `Some` exactly when `load` is `None`.
    pub reason: Option<String>,
}

/// The state of the two series at a day.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LoadState {
    /// The day, in the athlete's own calendar.
    pub date: String,
    /// The day, as the api writes a date.
    pub label: String,
    /// The acute load: the seven-day weighted average.
    pub acute: RenderedValue,
    /// The chronic load: the forty-two-day weighted average.
    pub chronic: RenderedValue,
    /// The form: the chronic load minus the acute load.
    pub form: RenderedValue,
    /// The acute-to-chronic ratio.
    pub ratio: RenderedValue,
}

/// The seven-day values.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LoadWeek {
    /// The sum of the seven days' loads.
    pub impulse: RenderedValue,
    /// The monotony: the mean of the seven days over their standard
    /// deviation.
    pub monotony: RenderedValue,
    /// The strain: the seven-day sum times the monotony.
    pub strain: RenderedValue,
}

/// The assumptions the load's numbers rest on.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LoadAssumption {
    /// The Banister coefficient the model used.
    pub banister_k: f64,
    /// The maximum heart rate the zone model was built on.
    pub max_heart_rate_bpm: f64,
    /// The threshold heart rate: the zone-5 floor of the stored model.
    pub threshold_hr_bpm: f64,
    /// The day the zone model was read, in the athlete's own calendar.
    pub zone_model_read_on: String,
    /// The day the zone model was read, as the api writes a date.
    pub zone_model_read_on_label: String,
    /// The acute window, in days.
    pub acute_window_days: i64,
    /// The chronic window, in days.
    pub chronic_window_days: i64,
    /// How many days the scenario projects forward.
    pub forecast_days: i64,
    /// The assumptions as a sentence, in the core's own words.
    pub statement: String,
}

/// The recovery scenario.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LoadScenario {
    /// How many complete rest days the ratio is expected to need to be back
    /// inside its band. `None` when seven rest days do not bring it back.
    pub days_to_ratio_band: Option<u32>,
    /// How many days the form is expected to need to turn positive.
    /// `None` when seven rest days do not turn it positive.
    pub days_to_positive_form: Option<u32>,
    /// The band of the ratio, as a range: "0.8 to 1.3".
    pub band: String,
    /// The scenario as a sentence, in the core's own words.
    pub statement: String,
    /// The assumption the scenario rests on, in the core's own words.
    pub assumption: String,
    /// The projection itself, one entry per projected day.
    pub projection: Vec<LoadProjection>,
}

/// One projected day of the scenario.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LoadProjection {
    /// The day of the projection: one is the day after the series ends.
    pub day: u32,
    /// The projected form.
    pub form: RenderedValue,
    /// The projected acute-to-chronic ratio.
    pub ratio: RenderedValue,
}

// ---------------------------------------------------------------- rolling

/// The rolling view: a window of history and what it holds.
///
/// The window is **the last *N* days ending on the day the answer is
/// about**, and the comparison period is **the same *N* days ending a day
/// earlier**. The comparison is a comparison: two numbers side by side and
/// the difference between them, never a verdict.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RollingInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The athlete's local calendar date the answer is about.
    pub date: String,
    /// The window the answer is about.
    pub window: RollingWindow,
    /// The period the window is compared against.
    pub comparison: RollingWindow,
    /// The distance of the window and of the period before it.
    pub distance: WindowComparison,
    /// The moving time of the window and of the period before it.
    pub duration: WindowComparison,
    /// The runs of the window and of the period before it.
    pub sessions: SessionComparison,
    /// The split of the training across the athlete's own zones.
    pub zones: ZoneSplit,
    /// The buckets of the distance breakdown: the runs, by how far they
    /// went.
    pub distances: Vec<DistanceBucketRow>,
    /// The athlete's shape over the window: seven facets, each with the
    /// way it moved against the window before it.
    pub profile: Vec<ProfileFacet>,
    /// What usually happened on each day of the week.
    pub weekday: Vec<WeekdayRow>,
    /// What usually happened in each time of day.
    pub daytime: Vec<DaytimeRow>,
    /// What each month of the history holds, newest first.
    pub months: Vec<PeriodRow>,
    /// What each year of the history holds, newest first.
    pub years: Vec<PeriodRow>,
}

/// A window of days.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RollingWindow {
    /// The first day of the window, in the athlete's own calendar.
    pub from: String,
    /// The same day, as the api writes a date: "18 Feb 2026".
    pub from_label: String,
    /// The last day of the window.
    pub to: String,
    /// The same day, as the api writes a date: "13 May 2026".
    pub to_label: String,
    /// How many days the window covers.
    pub days: i64,
}

/// A value in a window, in the window before it, and the difference.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WindowComparison {
    /// The value in the window.
    pub current: Option<RenderedValue>,
    /// The value in the window before it.
    pub previous: Option<RenderedValue>,
    /// The difference between the two, sign and all.
    pub difference: Option<RenderedValue>,
}

/// A count in a window, in the window before it, and the difference.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SessionComparison {
    /// The runs in the window.
    pub current: usize,
    /// The runs in the window before it.
    pub previous: usize,
    /// The difference between the two, as the core renders it: "+3", "−3".
    pub difference: Option<RenderedValue>,
}

/// The split of the training across the athlete's own zones.
///
/// The shares are facts: what share of the time in the zones was spent in
/// the low band, the moderate band and the high band. There is no target
/// range beside them and nothing that says whether the split is any good.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ZoneSplit {
    /// The models the window's runs were measured against, oldest first.
    ///
    /// **Each run is measured against the model that was in force on its
    /// own day**, so a window that spans a change of the athlete's
    /// configuration holds more than one model — and this names them all.
    pub models: Vec<ZoneModelSource>,
    /// The one source line the screen names: the model's own line when the
    /// window was measured against one model, and the line that names them
    /// all when it was measured against several.
    pub source: Option<String>,
    /// The shares, when there is a value.
    pub shares: Option<Vec<ZoneShareRow>>,
    /// The distribution: the time in each of the five zones and the share
    /// of the time in the zones it holds.
    pub distribution: Option<Vec<ZoneDistributionRow>>,
    /// Why there is no split, in the core's own words.
    pub unavailable: Option<String>,
    /// The window's weeks, and the band each one held.
    ///
    /// **One row per calendar week of the window**, oldest first, and the
    /// time in each of the three bands that week. A week with no time in
    /// a band is **no value for that band** — never a zero — so the
    /// absence can be drawn as the white space it is.
    pub weeks: Vec<ZoneWeekRow>,
}

/// One week of the window, and the bands it held.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ZoneWeekRow {
    /// The Monday the week starts on.
    pub week_start: String,
    /// The same day, as the api writes a date: "10 May 2026".
    pub week_start_label: String,
    /// The runs the week holds.
    pub sessions: usize,
    /// The time in each of the three bands, that week.
    pub bands: Vec<ZoneWeekBand>,
}

/// One band of one week.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ZoneWeekBand {
    /// The band's key: "low", "moderate" or "high".
    pub key: String,
    /// The band's name, in the core's words: "Z1–Z2 low".
    pub label: String,
    /// The time in the band that week, as the core renders it.
    ///
    /// Absent when the week held no time in the band: that is no value,
    /// and never a zero.
    pub time: Option<RenderedValue>,
}

/// One zone of the distribution.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ZoneDistributionRow {
    /// The zone's label: "Z1".
    pub zone: String,
    /// The range the zone covers, as the core renders it: "106-121 bpm".
    pub range: Option<String>,
    /// The time in the zone, as the core renders it.
    pub time: RenderedValue,
    /// The zone's share of the time in the zones.
    pub share: Option<RenderedValue>,
}

/// One bucket of the distance breakdown.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DistanceBucketRow {
    /// The bucket's key: "0-5".
    pub key: String,
    /// The bucket's range, as the core renders it: "0-5 km".
    pub label: String,
    /// The runs that fell into the bucket.
    pub sessions: usize,
    /// The distance of those runs.
    pub distance: RenderedValue,
    /// The elevation gain of those runs.
    pub elevation: RenderedValue,
    /// The moving time of those runs.
    pub duration: RenderedValue,
}

/// One facet of the athlete's shape.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProfileFacet {
    /// The facet's key: "volume", "consistency" and so on.
    pub key: String,
    /// The facet's name, in the core's words: "Sport variety".
    pub label: String,
    /// The comparable value: the rate, for the facets that grow with the
    /// window, and the average of the runs for the ones that do not.
    /// Null when it cannot be computed.
    pub value: Option<RenderedValue>,
    /// The window's own total: what the window holds.
    pub total: Option<RenderedValue>,
    /// The comparable value in the window before it, of the same length.
    pub previous: Option<RenderedValue>,
    /// Which way it moved: "up", "down" or "steady".
    pub movement: Option<String>,
}

/// The zone model a split was measured against.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ZoneModelSource {
    /// The day the model was read, in the athlete's own calendar.
    pub read_on: String,
    /// The same day, as the api writes a date: "10 May 2026".
    pub read_on_label: String,
    /// The model's own source line, in the core's words.
    pub source: Option<String>,
}

/// One band's share of the time in the zones.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ZoneShareRow {
    /// The band's key: "low", "moderate" or "high".
    pub key: String,
    /// The band's name, in the core's words: "Z1–Z2 low".
    pub label: String,
    /// The share of the time in the zones, as the core renders it.
    pub share: Option<RenderedValue>,
    /// The share in the window before it.
    pub previous_share: Option<RenderedValue>,
    /// Which way it moved: "up", "down" or "steady".
    pub trend: Option<String>,
}

/// What usually happened on one day of the week.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeekdayRow {
    /// The day's name, in the core's words: "Monday".
    pub weekday: String,
    /// How many runs fell on it.
    pub sessions: usize,
    /// The distance of those runs.
    pub distance: RenderedValue,
    /// The moving time of those runs.
    pub duration: RenderedValue,
    /// The day's share of the moving time.
    pub share: Option<RenderedValue>,
}

/// What usually happened in one time of day.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DaytimeRow {
    /// The bucket's key: "morning", "afternoon", "evening" or "night".
    pub key: String,
    /// The bucket's name, in the core's words.
    pub label: String,
    /// The hour the bucket starts at, in the athlete's own local time.
    pub from_hour: u32,
    /// The hour the bucket ends at.
    pub to_hour: u32,
    /// How many runs fell into it.
    pub sessions: usize,
    /// The distance of those runs.
    pub distance: RenderedValue,
    /// The moving time of those runs.
    pub duration: RenderedValue,
}

/// What a month or a year of the history holds.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PeriodRow {
    /// The period's key: "2026-04" for a month, "2026" for a year.
    pub key: String,
    /// The period's name, as the api writes it: "April 2026" or "2026".
    pub label: String,
    /// How many runs fell into it.
    pub sessions: usize,
    /// The distance of those runs.
    pub distance: RenderedValue,
    /// The moving time of those runs.
    pub duration: RenderedValue,
    /// The elevation gain of those runs.
    pub elevation: RenderedValue,
}

// ---------------------------------------------------------------- streaks

/// The streaks of the athlete's history.
///
/// A streak is a count and the days it covers: nothing more. There is no
/// "you are consistent" here — the number is the number.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StreakInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The athlete's local calendar date the answer is about.
    pub date: String,
    /// The streaks of days.
    pub days: StreakDetail,
    /// The streaks of weeks.
    pub weeks: StreakDetail,
    /// The streaks of months.
    pub months: MonthStreakDetail,
}

/// The streaks of months: the current one and the longest one.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MonthStreakDetail {
    /// The streak that is still going. `None` when there is none: a streak
    /// of zero months is no streak.
    pub current: Option<MonthStreakValue>,
    /// The longest one in the history.
    pub longest: Option<MonthStreakValue>,
}

/// One streak of months: how long it is, and the months it covers.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MonthStreakValue {
    /// How many months the streak runs.
    pub count: u32,
    /// The month it started, as `YYYY-MM`.
    pub start: String,
    /// The same month, as the api writes a month: "November 2025".
    pub start_label: String,
    /// The month it ended, when it ended in the past.
    pub end: Option<String>,
    /// The same month, as the api writes a month.
    pub end_label: Option<String>,
}

/// The streaks of one kind: the current one and the longest one.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StreakDetail {
    /// The streak that is still going. `None` when there is none: a streak
    /// of zero days is no streak.
    pub current: Option<StreakValue>,
    /// The longest one in the history.
    pub longest: Option<StreakValue>,
}

/// One streak: how long it is, and the days it covers.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StreakValue {
    /// How many days (or weeks) the streak runs.
    pub count: u32,
    /// The day it started, in the athlete's own calendar.
    pub start: String,
    /// The same day, as the api writes a date: "2 May 2026".
    pub start_label: String,
    /// The day it ended, when it ended in the past.
    pub end: Option<String>,
    /// The same day, as the api writes a date.
    pub end_label: Option<String>,
}

// ------------------------------------------------------------------ heatmap

/// The heatmap: a grid over the stored positions.
///
/// **Computed on the device.** Nothing is fetched for it and nothing is
/// sent with it: the cells are made of the positions the athlete's own
/// runs carry, decoded from their stored FIT files on read.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeatmapInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The athlete's local date.
    pub date: String,
    /// How many runs carried a position and were counted.
    pub runs: u32,
    /// How many runs carried a position but are **outside** the picture:
    /// the places the athlete ran in, and the picture does not cover.
    pub runs_outside: u32,
    /// Whether the store holds runs this answer did not read.
    ///
    /// The answer is bounded: it reads the newest runs only, and this says
    /// so rather than letting a partial map read as the whole history.
    pub more_runs: bool,
    /// The size of one cell on the ground, as the core renders it.
    ///
    /// `None` when there is no cell: there is nothing to size.
    pub cell_size: Option<RenderedValue>,
    /// The cells, north to south and west to east.
    pub cells: Vec<HeatmapCell>,
    /// The box the cells cover.
    pub extent: Option<HeatmapExtent>,
    /// Why there is no heatmap. `None` when there is one.
    pub unavailable: Option<String>,
}

/// One cell of the heatmap.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeatmapCell {
    /// The cell's column in the grid.
    pub x: u32,
    /// The cell's row in the grid.
    pub y: u32,
    /// The cell's southern edge.
    pub south: f64,
    /// The cell's western edge.
    pub west: f64,
    /// The cell's northern edge.
    pub north: f64,
    /// The cell's eastern edge.
    pub east: f64,
    /// How many runs went through this cell.
    ///
    /// A count of runs, never a path: the cell does not know the order,
    /// the time or the way the run went through it.
    pub runs: u32,
}

/// The box the heatmap's cells cover.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct HeatmapExtent {
    /// The southern edge.
    pub south: f64,
    /// The western edge.
    pub west: f64,
    /// The northern edge.
    pub north: f64,
    /// The eastern edge.
    pub east: f64,
}

/// The window a window-shaped answer describes.
///
/// **The Progress window**: the last `weeks` calendar weeks through the day
/// the answer is about, the current week in it and partial. Every
/// window-shaped answer names the window it covers, so that a number is
/// never read apart from the period it describes.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct InsightWindow {
    /// The first day of the window, in the athlete's own calendar.
    pub from: String,
    /// The same day, as the api writes a date: "31 Aug 2026".
    pub from_label: String,
    /// The last day of the window.
    pub to: String,
    /// The same day, as the api writes a date: "20 Nov 2026".
    pub to_label: String,
    /// How many calendar weeks the window covers.
    pub weeks: i64,
}

/// The bands the window's moving time falls into.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ChallengeInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The athlete's local date.
    pub date: String,
    /// The window the weeks cover.
    pub window: ChallengeWindow,
    /// The challenges, each with the weeks against it.
    pub challenges: Vec<ChallengeRow>,
    /// Why there is no value, in the core's own words.
    pub unavailable: Option<String>,
}

/// The window the challenge grid covers.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ChallengeWindow {
    /// The first day of the window, in the athlete's own calendar.
    pub from: String,
    /// The same day, as the api writes a date: "4 May 2026".
    pub from_label: String,
    /// The last day of the window.
    pub to: String,
    /// The same day, as the api writes a date.
    pub to_label: String,
    /// How many weeks the window covers.
    pub weeks: i64,
}

/// One challenge, and the weeks against it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ChallengeRow {
    /// The challenge's own key: its kind and its target.
    pub key: String,
    /// How it is measured: "week_distance" or "run_distance".
    pub kind: String,
    /// The name the core gives it, or the athlete's own words.
    pub label: String,
    /// The target, as the core renders it: "40 km".
    pub target: RenderedValue,
    /// How many weeks in a row it was met, at the end of the window.
    pub streak: Option<RenderedValue>,
    /// The weeks, oldest first.
    pub weeks: Vec<ChallengeWeekRow>,
}

/// One week against one challenge.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ChallengeWeekRow {
    /// The Monday the week starts on.
    pub week_start: String,
    /// The same day, as the api writes a date.
    pub label: String,
    /// Whether the week reached the target.
    pub met: bool,
    /// What the week measured, as the core renders it.
    pub measured: RenderedValue,
}

/// The year: the months, the calendar of the days, and what changed.
///
/// **The calendar colours days, never places.** The days carry the zone
/// mix of that day's runs and nothing else: no position, no place name and
/// nothing that says where the athlete ran. Where they ran is the
/// heatmap's surface, and it has its own screen and its own disclosure.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct YearInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The athlete's local calendar date the answer is about.
    pub date: String,
    /// The window the answer is about: the last twelve calendar months.
    pub window: YearWindow,
    /// The period the window is compared against: the same number of days,
    /// ending a day earlier.
    pub comparison: YearWindow,
    /// The months of the window, oldest first.
    pub months: Vec<YearMonth>,
    /// Every day of the window, oldest first.
    pub days: Vec<YearDay>,
    /// What changed, in the core's own sentences.
    ///
    /// The sentences are written by the core's catalogue and travel to the
    /// app already rendered: the app writes no sentence of its own.
    pub changed: Vec<String>,
}

/// A window of days, as the year names it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct YearWindow {
    /// The first day of the window, in the athlete's own calendar.
    pub from: String,
    /// The same day, as the api writes a date: "1 Jun 2025".
    pub from_label: String,
    /// The last day of the window.
    pub to: String,
    /// The same day, as the api writes a date: "13 May 2026".
    pub to_label: String,
    /// How many days the window covers.
    pub days: i64,
}

/// One month of the year.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct YearMonth {
    /// The month's key: "2026-05".
    pub key: String,
    /// The month's label, as the api writes it: "May 2026".
    pub label: String,
    /// How many runs fell in the month.
    pub sessions: usize,
    /// The month's distance. `None` when the month holds no run.
    pub distance: Option<RenderedValue>,
    /// The month's moving time. `None` when it holds no run.
    pub duration: Option<RenderedValue>,
    /// The month's elevation gain. `None` when it holds no run.
    pub elevation: Option<RenderedValue>,
    /// The longest run of the month. `None` when it holds no run.
    pub longest: Option<RenderedValue>,
    /// The training load's form at the month's end.
    pub form: Option<RenderedValue>,
    /// The weeks the month touches, oldest first.
    pub weeks: Vec<YearWeek>,
    /// The mix of the zones the month was trained in: each zone's share of
    /// the time in the zones.
    ///
    /// Empty when the month holds no time in the zones: that is no value,
    /// never a row of zeros.
    pub mix: Vec<YearZoneShare>,
    /// The share of the time in the zones that was in the high zones
    /// (Z4–Z5). `None` when the month holds no time in the zones.
    pub high: Option<RenderedValue>,
}

/// One calendar week inside a month.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct YearWeek {
    /// The first day of the week — a Monday.
    pub start: String,
    /// The same day, as the api writes a date: "4 May 2026".
    pub start_label: String,
    /// The distance of the week's days that fall in the month. `None` when
    /// the week holds no run in the month.
    pub distance: Option<RenderedValue>,
    /// How many runs fell in the week's days that are in the month.
    pub sessions: usize,
}

/// One zone's share of the time in the zones.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct YearZoneShare {
    /// The zone, as the core writes it: "Z1".
    pub zone: String,
    /// The zone's share of the time in the zones. `None` when there is no
    /// time in the zones at all.
    pub share: Option<RenderedValue>,
}

/// One day of the calendar.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct YearDay {
    /// The day, in the athlete's own calendar.
    pub date: String,
    /// How many runs fell on the day.
    pub sessions: usize,
    /// The day's distance. `None` on a day with no run.
    pub distance: Option<RenderedValue>,
    /// The share of the day's time in the zones that was in the high zones
    /// (Z4–Z5) — what the calendar colours the day by.
    ///
    /// `None` when the day's runs carry no time in the zones: no value,
    /// never a share of zero.
    pub high: Option<RenderedValue>,
}

/// One run's update.
///
/// The update is a model's own reading of the run: it is **attributed**,
/// it is not the product's voice, and it is kept with the checks it passed
/// and the hash of the payload it was written from.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RunUpdate {
    /// The writer's model, by name.
    pub writer: String,
    /// The reviewer's model, by name.
    pub reviewer: String,
    /// The SHA-256 of the payload the model was given.
    pub payload_hash: String,
    /// The model's own words.
    pub draft: String,
    /// The checks it passed, and what they found.
    pub checks: Vec<UpdateCheck>,
    /// The verdict: `ship`.
    pub verdict: String,
    /// When the update was made.
    pub created_at: String,
}

/// One check, and what it found.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UpdateCheck {
    /// The check's name: `groundedness`, `direction` or `register`.
    pub check: String,
    /// What the check found, in the core's own words. Empty when it found
    /// nothing.
    pub findings: Vec<String>,
}

/// The stored update of a run.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RunUpdateResponse {
    /// The run's id.
    pub activity_id: i64,
    /// The update, when the run has one.
    pub update: Option<RunUpdate>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The payload of a run: the facts a model may use, and nothing else.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UpdatePayloadResponse {
    /// The run's id.
    pub activity_id: i64,
    /// The hash of the payload's rendered text. `None` when there is no
    /// payload.
    pub payload_hash: Option<String>,
    /// The payload, as the core builds it. `None` when there is no value.
    pub payload: Option<stride_core::update::Payload>,
    /// The payload as the model reads it: the core's own wording.
    pub text: String,
    /// Why there is no payload, in the core's own words.
    pub unavailable: Option<String>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// What the rig should send to a model next.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UpdateRequestResponse {
    /// The role the prompt is for: `writer`, `reviewer` or `repair`.
    pub role: String,
    /// The prompt, in the core's own words.
    pub prompt: String,
    /// The hash of the payload the model is given.
    pub payload_hash: String,
    /// The payload as the model reads it.
    pub payload: String,
    /// The checks' findings, when the draft had any.
    pub findings: Vec<String>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The update's own settings.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UpdateSettingsResponse {
    /// Is the feature on? It is off until the athlete turns it on.
    pub enabled: bool,
    /// May anything leave the machine? It may not, until the athlete says
    /// so.
    pub allow_remote: bool,
    /// The writer's model, by name.
    pub writer_model: String,
    /// The writer's family.
    pub writer_family: String,
    /// The base URL the writer is called at.
    pub writer_base_url: String,
    /// The reviewer's model, by name.
    pub reviewer_model: String,
    /// The reviewer's family.
    pub reviewer_family: String,
    /// The base URL the reviewer is called at.
    pub reviewer_base_url: String,
    /// The environment variable the key is read from. The key itself is
    /// never in the answer.
    pub key_env: String,
    /// When these settings were last written.
    pub updated_at: String,
    /// When this answer was produced.
    pub generated_at: String,
}

// -------------------------------------------- the ladder, the curve, the threshold, the ledger

/// One source line, behind the click.
///
/// **The source line is hoisted**: every answer carries **one** line for
/// the screen to name, and the lines it was built from travel behind a
/// click. A line is the core's own sentence, and the day beside it is the
/// api's own rendering of the day the source was read or run.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SourceLine {
    /// What the source is: `race` or `zone_model`.
    pub kind: String,
    /// The line, in the core's own words.
    pub line: Option<String>,
    /// The day the source was read or run, in the athlete's own calendar.
    pub date: Option<String>,
    /// The same day, as the api writes a date: "3 Nov 2026".
    pub date_label: Option<String>,
}

/// The rule a number comes from.
///
/// The rule carries its **identifier**, its **citation** — the chapter it
/// comes from — and the **wording** the surface prints beside the number.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuleRow {
    /// The rule's identifier: "book.lt_pace_band".
    pub id: String,
    /// Where the rule comes from: "ch. 1, ch. 7".
    pub citation: String,
    /// The wording, in the core's own words.
    pub line: Option<String>,
}

/// A pace, or the reason there is none.
///
/// **A missing pace is `null` with a reason**, never a band of zero: the
/// method fixes no pace for some rungs, and an input the athlete has not
/// given makes the others no values.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PaceRow {
    /// The band, in the core's own words: "4:16–4:21 /km".
    pub value: Option<String>,
    /// The fast edge, in seconds per kilometre.
    pub fast_s_per_km: Option<f64>,
    /// The slow edge, in seconds per kilometre.
    pub slow_s_per_km: Option<f64>,
    /// Why there is no value, in the core's own words.
    pub missing: Option<String>,
}

/// A heart-rate band, or the reason there is none.
///
/// The band is the athlete's own: the method's share of **their**
/// maximum heart rate, or of their heart-rate reserve.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeartRateRow {
    /// The band, in the core's own words: "146–167 bpm".
    pub value: Option<String>,
    /// The lower edge, in beats per minute.
    pub from_bpm: Option<f64>,
    /// The upper edge, in beats per minute.
    pub to_bpm: Option<f64>,
    /// The ceiling, in beats per minute, when the band is a ceiling.
    pub below_bpm: Option<f64>,
    /// The maximum heart rate the band was computed on.
    pub max_heart_rate: Option<f64>,
    /// The resting heart rate the reserve was computed on.
    pub resting_heart_rate: Option<f64>,
    /// Why there is no value, in the core's own words.
    pub missing: Option<String>,
}

/// One rung of the ladder.
///
/// A rung is **two things**: a pace where the method states one, and a
/// heart-rate band where it states one. The two are never turned into one
/// another, and a rung with no pace says so.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RungRow {
    /// What the rung is: "lactate_threshold", "recovery", …
    pub kind: String,
    /// The rung's name, in the core's own words.
    pub label: String,
    /// The rule the rung's numbers come from.
    pub rule: RuleRow,
    /// What the rung's numbers hang on: "goal_race", "threshold_band", …
    pub anchor: String,
    /// The pace the rung is run at.
    pub pace: PaceRow,
    /// The pace the long run finishes at — the second end of the one rung.
    pub finish_pace: PaceRow,
    /// The band, as a share of the athlete's maximum heart rate.
    pub heart_rate: HeartRateRow,
    /// The same band as a share of the athlete's heart-rate reserve.
    pub heart_rate_reserve: HeartRateRow,
}

/// A race the athlete typed.
///
/// A race is an **observation**, not a verdict: the athlete types it, and
/// the app never invents one and never infers one from the training.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RaceRow {
    /// The race's id.
    pub id: i64,
    /// The athlete's own label for the race: "10K".
    pub label: String,
    /// The distance, as the core renders it.
    pub distance: RenderedValue,
    /// The finish time, as the core renders it.
    pub time: RenderedValue,
    /// The pace the race was run at.
    pub pace: Option<RenderedValue>,
    /// The day of the race, in the athlete's own calendar.
    pub date: String,
    /// The same day, as the api writes a date: "12 Oct 2026".
    pub date_label: String,
    /// The athlete's own words for the race.
    pub name: Option<String>,
    /// Where the race came from: "typed".
    pub source: String,
    /// The day the race was entered.
    pub entered_on: String,
    /// The day the row was last changed.
    pub updated_on: String,
    /// Do the paces come from this race? At most one race carries it.
    pub anchor: bool,
}

/// One equivalent race time, and the two ways it was reached.
///
/// The two models are kept side by side and never merged: the gap between
/// them is a fact about two models.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EquivalentRow {
    /// The distance's name: "10K", "half marathon".
    pub distance: String,
    /// The time by Riegel's form, as the core renders it.
    pub time: Option<String>,
    /// The time by the inversion of the relations, as the core renders it.
    pub vdot_time: Option<String>,
    /// The pace by Riegel's form, in the core's own words.
    pub pace: Option<String>,
    /// The gap between the two models, in seconds.
    pub difference_s: Option<f64>,
}

/// The ladder: the rungs, the anchors and the chain that produced them.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PacesInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The athlete's local calendar date the answer is about.
    pub date: String,
    /// The window the answer is shown over.
    pub window: InsightWindow,
    /// The one source line the screen names.
    pub source: Option<String>,
    /// The lines behind the click.
    pub sources: Vec<SourceLine>,
    /// The chain that produced the number, in the core's own words.
    pub chain: Option<String>,
    /// The race the paces come from.
    pub race: Option<RaceRow>,
    /// The equivalent race times.
    pub equivalents: Vec<EquivalentRow>,
    /// The rungs, fastest first.
    pub rungs: Vec<RungRow>,
    /// The Norwegian Singles lens: the guide's rule, and the athlete's own
    /// numbers under it.
    pub norwegian: NorwegianRow,
    /// The hard-session bands: the polarised scale, as paces.
    pub hard_session: HardSessionRow,
    /// Why there is no value at all, in the core's own words.
    pub unavailable: Option<String>,
}

/// The hard-session bands: the polarised scale, as paces.
///
/// **The scale is the 80/20 product's own documentation**, and the zones
/// are resolved against the athlete's threshold band. A zone with no
/// threshold to anchor on carries its shares and no paces.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HardSessionRow {
    /// Where the scale is printed from.
    pub source: String,
    /// The zones, in the scale's own order.
    pub zones: Vec<HardSessionZoneRow>,
}

/// One zone of the scale, resolved for the athlete.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HardSessionZoneRow {
    /// The zone's key.
    pub key: String,
    /// The zone's name.
    pub label: String,
    /// The zone's share of threshold speed, in the core's own words:
    /// "95-100 %".
    pub share: String,
    /// Whether the scale asks the runner to avoid this zone.
    pub avoided: bool,
    /// The zone's paces, when the athlete has a threshold to anchor them on.
    pub pace: Option<PaceRow>,
}

/// The Norwegian Singles lens.
///
/// **Two blocks that never touch.** The guide's published rule is quoted
/// with its section; the athlete's own runs are counted under the guide's
/// bands. There is no arrow between them, no verdict, and no comparison
/// the app draws.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NorwegianRow {
    /// The race the bands are read against.
    pub source: Option<String>,
    /// The guide's own rules, each with the section it comes from.
    pub rules: Vec<RuleRow>,
    /// The three repetitions, and the bands they resolve to.
    pub reps: Vec<NorwegianRepRow>,
    /// The guide's session shapes.
    pub sessions: Vec<NorwegianSessionRow>,
    /// The guide's share, on the athlete's own week.
    pub budget: Option<String>,
    /// The guide's easy-day ceiling, in the app's own words.
    pub ceiling: Option<String>,
    /// The window's fastest run, in the app's own words.
    pub fastest: Option<String>,
    /// The second model, beside the first and never merged with it.
    pub inversion: Option<String>,
    /// What the view cannot check.
    pub caveats: Vec<String>,
    /// Why there is no value at all, in the core's own words.
    pub unavailable: Option<String>,
}

/// One repetition of the guide's table, resolved for the athlete.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NorwegianRepRow {
    /// The repetition's length, in minutes.
    pub duration_minutes: u32,
    /// The guide's own wording for the anchor.
    pub anchor: String,
    /// The band, by Riegel's form from the athlete's own race.
    pub pace: PaceRow,
    /// The same band, by the inversion of the core's own relations.
    pub inversion: PaceRow,
    /// The recovery between repetitions.
    pub recovery: String,
    /// What the window holds under this band.
    pub inside: Option<String>,
    /// The last run inside the band, or the absence of one.
    pub last: Option<String>,
}

/// One of the guide's session shapes.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NorwegianSessionRow {
    /// How many repetitions.
    pub reps: u32,
    /// How long each repetition is, in minutes.
    pub duration_minutes: u32,
    /// The sentence: the session's own length, and the quality minutes in it.
    pub line: String,
}

/// One point of the physiological-cost curve.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CurvePointRow {
    /// The duration, in minutes.
    pub minutes: f64,
    /// The share of the maximum the duration holds: the core's words and
    /// the number a chart draws.
    pub percent_max: RenderedValue,
    /// The pace that costs it, in the core's own words.
    pub pace: Option<RenderedValue>,
}

/// One of the athlete's own races, as a point on the curve.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CurveRaceRow {
    /// The distance's name: "10K".
    pub label: String,
    /// The finish time, as the core renders it.
    pub time: String,
    /// The duration, in minutes.
    pub minutes: f64,
    /// The share of the maximum the race held.
    pub percent_max: RenderedValue,
    /// The pace the race was run at.
    pub pace: Option<RenderedValue>,
    /// The day of the race, in the athlete's own calendar.
    pub date: String,
    /// The same day, as the api writes a date.
    pub date_label: String,
}

/// One of the method's own sessions, as a band on the curve.
///
/// The band is the method's: its duration and its prescribed pace. The
/// general-aerobic day is **not** here: the method fixes no pace and no
/// duration for it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CurveSessionRow {
    /// What the session is: "threshold", "recovery", "long_run".
    pub kind: String,
    /// The session's name, in the core's own words.
    pub label: String,
    /// The first minute of the band's duration.
    pub from_minutes: Option<f64>,
    /// The last minute of the band's duration.
    pub to_minutes: Option<f64>,
    /// The pace the session is run at.
    pub pace: Option<PaceRow>,
    /**
     * The share of the maximum the session's **fast** end costs.
     *
     * The curve's vertical axis is the share of the maximum, so the
     * session needs it to be placed — and the core's own relation
     * computes it, so the app never does.
     */
    pub from_percent_max: Option<RenderedValue>,
    /// The share of the maximum the session's **slow** end costs.
    pub to_percent_max: Option<RenderedValue>,
    /// The rule the session comes from.
    pub rule: RuleRow,
    /// Why the band has no value, in the core's own words.
    pub missing: Option<String>,
}

/// The physiological-cost curve: the share of the maximum against time.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CurveInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The athlete's local calendar date the answer is about.
    pub date: String,
    /// The window the answer is shown over.
    pub window: InsightWindow,
    /// The one source line the screen names.
    pub source: Option<String>,
    /// The lines behind the click.
    pub sources: Vec<SourceLine>,
    /// The curve's own points.
    pub curve: Vec<CurvePointRow>,
    /// The athlete's own races, as points on the curve.
    pub races: Vec<CurveRaceRow>,
    /// The method's own sessions, as bands on the curve.
    pub sessions: Vec<CurveSessionRow>,
    /// The field test's place in time.
    pub field_test: Option<CurvePointRow>,
    /// The pace equivalents.
    pub equivalents: Vec<EquivalentRow>,
    /// Why there is no value at all, in the core's own words.
    pub unavailable: Option<String>,
}

/// The compression reading: two of the athlete's own races, and what the
/// short one predicts for the long one.
///
/// **A statement, and nothing else.** There is no band, no label and no
/// verdict here: the answer carries the two races, the prediction, the
/// difference and the drop, and the core's own sentences say what they
/// are.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CompressionInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The athlete's local calendar date the answer is about.
    pub date: String,
    /// The one source line the screen names.
    pub source: Option<String>,
    /// The lines behind the click: the two races the reading was read from.
    pub sources: Vec<SourceLine>,
    /// The short race: the athlete's own, below the goal distance.
    pub short: Option<CompressionRaceRow>,
    /// The long race: the athlete's own, at the goal distance.
    pub long: Option<CompressionRaceRow>,
    /// What the short race predicts at the long distance.
    pub predicted: Option<CompressionPredictionRow>,
    /// The difference between the prediction and what happened.
    pub gap: Option<CompressionGapRow>,
    /// The drop: the two races' fitness numbers, one against the other.
    pub drop: Option<RenderedValue>,
    /// The reading's own sentences, in the core's words.
    pub lines: Vec<String>,
    /// Why there is no reading, in the core's own words.
    pub unavailable: Option<String>,
}

/// One of the athlete's own races, as the reading reads it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CompressionRaceRow {
    /// The distance's name: "10K".
    pub label: String,
    /// The finish time, as the core renders it.
    pub time: RenderedValue,
    /// The pace the race was run at.
    pub pace: Option<RenderedValue>,
    /// The share of the maximum the race held.
    pub percent_max: Option<RenderedValue>,
    /// The day of the race, in the athlete's own calendar.
    pub date: String,
    /// The same day, as the api writes a date.
    pub date_label: String,
}

/// What the short race predicts at the long distance.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CompressionPredictionRow {
    /// The predicted time, as the core renders it.
    pub time: RenderedValue,
    /// The predicted pace, as the core renders it.
    pub pace: Option<RenderedValue>,
}

/// The difference between the prediction and what happened.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CompressionGapRow {
    /// The difference in seconds, sign and all: "+43 s".
    pub seconds: RenderedValue,
    /// The difference per kilometre of the long race: "+2 s/km".
    pub s_per_km: RenderedValue,
}

/// One candidate: a value, a date, and the rule that computed it.
///
/// **The note that says what the candidate cannot know is not here.**
/// That line is the explanation, and the explanation is not product
/// content: the card carries the value, the source and the date, and the
/// core keeps the wording for the notes to read.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CandidateRow {
    /// Where the candidate comes from: "watch_zone_model", "race", …
    pub source: String,
    /// The source's name, in the runner's words.
    pub label: String,
    /// The value, in the core's own words.
    pub value: Option<String>,
    /// The heart rate, in beats per minute.
    pub heart_rate_bpm: Option<f64>,
    /// The pace band, when the candidate carries one.
    pub pace: Option<PaceRow>,
    /// The day of the fact the value came from.
    pub date: Option<String>,
    /// The same day, as the api writes a date.
    pub date_label: Option<String>,
    /// The rule that computed the value, where a rule did.
    pub rule: Option<RuleRow>,
    /// Why there is no value, in the core's own words.
    pub missing: Option<String>,
}

/// The choice in force, and the choices that came before it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ChoiceRow {
    /// Where the choice came from.
    pub source: String,
    /// The source's name, in the runner's words.
    pub label: String,
    /// The value, in the core's own words.
    pub value: Option<String>,
    /// The heart rate, in beats per minute.
    pub heart_rate_bpm: Option<f64>,
    /// The pace band, when the choice carries one.
    pub pace: Option<PaceRow>,
    /// The base the choice was made for: "pfitzinger", "eighty_twenty".
    pub base: String,
    /// The athlete's own label for a typed number.
    pub typed_label: Option<String>,
    /// The day of the fact the number came from.
    pub origin_date: Option<String>,
    /// The day the choice was made.
    pub entered_on: String,
    /// The day the row was last changed.
    pub updated_on: String,
    /// Is this the choice in force now?
    pub in_force: bool,
}

/// One choice in the dated history.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HistoryRow {
    /// The day the choice was made, in the athlete's own calendar.
    pub date: String,
    /// The same day, as the api writes a date: "3 Nov 2026".
    pub date_label: String,
    /// The choice's own sentence, in the core's words.
    pub line: Option<String>,
    /// The value, in the core's own words.
    pub value: Option<String>,
    /// The base the choice was made for.
    pub base: String,
    /// Is this the choice in force now?
    pub in_force: bool,
}

/// The threshold: the four candidates, the choice in force, and the history.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ThresholdInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The athlete's local calendar date the answer is about.
    pub date: String,
    /// The window the answer is shown over.
    pub window: InsightWindow,
    /// The one source line the screen names.
    pub source: Option<String>,
    /// The lines behind the click.
    pub sources: Vec<SourceLine>,
    /// The four candidates, in the product's own order.
    pub candidates: Vec<CandidateRow>,
    /// The choice in force.
    pub in_force: Option<ChoiceRow>,
    /// The choices in their dated history, newest first.
    pub history: Vec<HistoryRow>,
    /// Why there is no value at all, in the core's own words.
    pub unavailable: Option<String>,
}

/// One of the athlete's own bands, over the period.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct KindRow {
    /// The band's key: "low", "moderate" or "high".
    pub key: String,
    /// The band's name, in the core's own words: "Z1–Z2 low".
    pub label: String,
    /// The time in the band.
    pub time: Option<RenderedValue>,
    /// The share of the measured moving time.
    pub share: Option<RenderedValue>,
    /// The runs that carried the band.
    pub runs: usize,
    /// When the band last happened, over the athlete's own history.
    pub last: Option<LastRow>,
}

/// When a kind last happened.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LastRow {
    /// The day, in the athlete's own calendar.
    pub date: String,
    /// The same day, as the api writes a date: "20 Oct 2026".
    pub date_label: String,
    /// The days between that day and the end of the window.
    pub days_before_end: Option<i64>,
}

/// One band of a week, in the weeks matrix.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeekBandRow {
    /// The band's key: "low", "moderate" or "high".
    pub key: String,
    /// The band's name, in the core's own words.
    pub label: String,
    /// The time in the band that week.
    ///
    /// **A band a week held none has no value**: the absence is drawn as
    /// white space, never as a zero.
    pub time: Option<RenderedValue>,
}

/// One week of the weeks matrix.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LedgerWeekRow {
    /// The Monday the week begins on, in the athlete's own calendar.
    pub week_start: String,
    /// The same day, as the api writes a date: "7 Sep 2026".
    pub week_start_label: String,
    /// The bands that week, in the product's own order.
    pub bands: Vec<WeekBandRow>,
}

/// What the period covers.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CoverageRow {
    /// The runs in the period.
    pub runs: usize,
    /// The runs that carried heart-rate samples.
    pub with_heart_rate: usize,
    /// The runs the app could measure — a zone model was in force **and the
    /// run carried a heart rate**: a run with no heart rate carries no
    /// measurement, and a zero would be an absence.
    pub measured: usize,
    /// The runs that carried the source's own zone minutes.
    pub with_source_zones: usize,
}

/// The longest run in the period.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LongestRow {
    /// The day of the run, in the athlete's own calendar.
    pub date: String,
    /// The same day, as the api writes a date: "21 Nov 2026".
    pub date_label: String,
    /// The run's distance.
    pub distance: Option<RenderedValue>,
    /// How long the run moved.
    pub time: RenderedValue,
    /// The share of the period's moving time.
    pub share: Option<RenderedValue>,
}

/// The repeated work: the runs the watch recorded as workouts.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RepeatedRow {
    /// The time in those runs.
    pub time: RenderedValue,
    /// The runs.
    pub runs: usize,
    /// The last day one of them was run.
    pub last_on: Option<String>,
    /// The same day, as the api writes a date.
    pub last_on_label: Option<String>,
}

/// One of the watch's own zones, over the period.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SourceZoneRow {
    /// The watch's zone, one through five.
    pub zone: usize,
    /// The time in it.
    pub time: Option<RenderedValue>,
    /// The share of the source's own zone minutes.
    pub share: Option<RenderedValue>,
    /// The runs that carried it.
    pub runs: usize,
}

/// One week of the source's own matrix.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SourceWeekRow {
    /// The Monday the week begins on, in the athlete's own calendar.
    pub week_start: String,
    /// The same day, as the api writes a date: "7 Sep 2026".
    pub week_start_label: String,
    /// The time in each of the watch's five zones, that week.
    pub zones: Vec<Option<RenderedValue>>,
}

/// Where both bases exist.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OverlapRow {
    /// The first day of the overlap, in the athlete's own calendar.
    pub from: String,
    /// The same day, as the api writes a date.
    pub from_label: String,
    /// The last day of the overlap.
    pub to: String,
    /// The same day, as the api writes a date.
    pub to_label: String,
    /// The runs in the overlap.
    pub runs: usize,
    /// The app's own zone time over the overlap — over the time the athlete
    /// was running.
    pub app_moving: RenderedValue,
    /// The source's own zone minutes over the overlap — over the whole run.
    pub source_elapsed: RenderedValue,
    /// The distance between the two measurements, in seconds.
    pub difference: RenderedValue,
}

/// The ledger: the athlete's own bands, the shape rows, and the two bases.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StimulusInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The athlete's local calendar date the answer is about.
    pub date: String,
    /// The window the answer covers.
    pub window: InsightWindow,
    /// The one source line the screen names.
    pub source: Option<String>,
    /// The lines behind the click.
    pub sources: Vec<SourceLine>,
    /// The kinds' rows, in the product's own order.
    pub kinds: Vec<KindRow>,
    /// The weeks matrix: the band each week held.
    pub weeks: Vec<LedgerWeekRow>,
    /// What the period covers.
    pub coverage: CoverageRow,
    /// The longest run in the period.
    pub longest: Option<LongestRow>,
    /// The repeated work in the period.
    pub repeated: Option<RepeatedRow>,
    /// Why the repeated-work row has no value, in the core's own words.
    pub repeated_missing: Option<String>,
    /// The watch's own zone minutes: the source's own basis.
    pub source_zones: Vec<SourceZoneRow>,
    /// The source's own weeks matrix.
    pub source_weeks: Vec<SourceWeekRow>,
    /// Where both bases exist.
    pub overlap: Option<OverlapRow>,
    /// Why there is no overlap, in the core's own words.
    ///
    /// **An empty overlap is a fact to state**, not a hole to hide: the
    /// period where the app can check its own zone arithmetic against the
    /// watch's own record is named, even when there is none.
    pub overlap_missing: Option<String>,
    /// Whether the store holds runs this answer did not read.
    ///
    /// The answer is bounded, and says so rather than letting a partial
    /// history read as the whole of it.
    pub more_runs: bool,
    /// Why there is no value at all, in the core's own words.
    pub unavailable: Option<String>,
}

// ------------------------------------------- the athlete's own facts, and the plan's bases

/// The athlete's own races, newest first.
///
/// **The athlete's own facts are never synced.** They are typed into the
/// app and stored locally, and the app never infers a race from the
/// training.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RacesInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The races the athlete typed, newest first.
    pub races: Vec<RaceRow>,
}

/// The race that was written.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RaceWritten {
    /// The race, as it is now stored.
    pub race: RaceRow,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The choice that was made.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ChoiceWritten {
    /// The choice, as it is now stored: the one in force.
    pub choice: ChoiceRow,
    /// When this answer was produced.
    pub generated_at: String,
}

// --------------------------------------- the athlete's own declared heart rates

/// The athlete's own heart rates: the declaration in force, the bands it
/// yields, the watch's own floors, and the difference between the two.
///
/// **The two facts are never blended.** The answer carries them side by
/// side, says which one the bands come from, and states the difference as
/// a fact.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeartRatesInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The declaration in force, when there is one.
    pub declaration: Option<DeclarationRow>,
    /// The bands the declaration yields, when it yields any.
    pub bands: Option<DeclaredBandsRow>,
    /// The watch's own floors, when a model has been read.
    pub watch: Option<WatchBandsRow>,
    /// The difference between the two, boundary by boundary, when both
    /// exist.
    pub difference: Option<Vec<BoundaryRow>>,
    /// The declarations that came before, newest first.
    pub history: Vec<DeclarationRow>,
    /// The five sources a number can come from, in the runner's words.
    ///
    /// The list is the core's, and the app's picker reads it: the wording
    /// of the sources is never written twice.
    pub sources: Vec<HeartRateSourceRow>,
    /// The two kinds of heart rate, in the runner's words: "your maximum
    /// heart rate" and "your resting heart rate".
    ///
    /// The app's fields are labelled with them, so the wording of the two
    /// facts is never written twice.
    pub kinds: Vec<HeartRateKindRow>,
    /// Why there are no bands, in the core's own words.
    pub unavailable: Option<String>,
}

/// One of the five sources a heart rate can come from.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeartRateSourceRow {
    /// The source's name, as it is stored: "watch".
    pub key: String,
    /// The source, in the runner's words: "from my watch".
    pub label: String,
}

/// One of the two kinds of heart rate.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeartRateKindRow {
    /// The kind's name, as it is stored: "max".
    pub key: String,
    /// The kind, in the runner's words: "your maximum heart rate".
    pub label: String,
}

/// The declaration that was written.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeclarationWritten {
    /// The declaration, as it is now stored: the one in force.
    pub declaration: DeclarationRow,
    /// When this answer was produced.
    pub generated_at: String,
}

/// One declaration: the athlete's own statement about their heart rates.
///
/// **A pair entered together is one declaration**, and the two rows it
/// carries are the two numbers it holds.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeclarationRow {
    /// The declaration's own id.
    pub id: i64,
    /// The maximum heart rate, when the declaration carries one.
    pub max: Option<DeclaredRateRow>,
    /// The resting heart rate, when the declaration carries one.
    pub resting: Option<DeclaredRateRow>,
    /// The day the declaration was made.
    pub entered_on: String,
    /// The day the declaration was made, in the app's own date rendering:
    /// "24 Nov 2026".
    pub entered_on_label: String,
    /// The entry, in the core's own words: "entered on 24 Nov 2026".
    pub entered: String,
    /// The day the declaration was last changed.
    pub updated_on: String,
    /// Whether this declaration is the one in force.
    pub in_force: bool,
}

/// One declared heart rate: the value, where it came from, and the day it
/// was measured.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeclaredRateRow {
    /// The kind of heart rate, in the runner's words: "your maximum heart
    /// rate".
    pub label: String,
    /// The value, in beats per minute.
    pub value_bpm: f64,
    /// The value as the core renders it: "186 bpm".
    pub value: Option<RenderedValue>,
    /// Where it came from: "watch", "test", "doctor_lab", "partner_watch"
    /// or "typed".
    pub source: String,
    /// Where it came from, in the runner's words: "from a test".
    pub source_label: String,
    /// The day it was measured, when the athlete said.
    pub measured_on: Option<String>,
    /// The day it was measured, in the app's own date rendering.
    pub measured_on_label: Option<String>,
}

/// The bands the athlete's declared heart rates yield.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeclaredBandsRow {
    /// The bands, in the runner's words: "the bands from the heart rates
    /// you entered".
    pub label: String,
    /// The five floors, in beats per minute.
    pub floors: ZoneModelFloors,
    /// The maximum heart rate the bands were built on.
    pub max_heart_rate: Option<RenderedValue>,
    /// The range the ladder was applied to: "reserve" (both numbers) or
    /// "max_share" (the maximum alone).
    pub range: String,
    /// The range, in the runner's words: "from your maximum heart rate and
    /// your resting heart rate".
    pub range_label: String,
    /// The day the declaration was entered.
    pub entered_on: String,
    /// The bands' own source line, in the core's words.
    pub source: Option<String>,
}

/// The watch's own floors: the configuration in the watch, read once and
/// dated.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WatchBandsRow {
    /// The watch's own zones, in the runner's words: "your watch's zones".
    pub label: String,
    /// The five floors, in beats per minute.
    pub floors: ZoneModelFloors,
    /// The maximum heart rate the watch's model was built on.
    pub max_heart_rate: Option<RenderedValue>,
    /// The day the model was read.
    pub read_on: String,
    /// The day's own rendering: "3 Nov 2026".
    pub read_on_label: String,
    /// The model's own source line, in the core's words.
    pub source: Option<String>,
}

/// One boundary's difference between the two sets of floors.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BoundaryRow {
    /// The band: 1 to 5.
    pub zone: usize,
    /// The floor of the declared band.
    pub declared_bpm: f64,
    /// The floor of the watch's band.
    pub watch_bpm: f64,
    /// The difference: the declared floor less the watch's.
    pub difference_bpm: f64,
    /// The difference as the core renders it: "+4 bpm".
    pub difference: Option<RenderedValue>,
}

/// The basis the bands came from — **one** of the two, never both.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BandsBasisRow {
    /// The basis: "declared" or "watch".
    pub kind: String,
    /// The basis, in the runner's words: "the bands from the heart rates
    /// you entered" or "your watch's zones".
    pub label: String,
    /// The basis's own source line, in the core's words.
    pub source: Option<String>,
    /// The day the basis was dated: the day the declaration was entered,
    /// or the day the watch's model was read.
    pub dated_on: String,
    /// The day's own rendering: "24 Nov 2026".
    pub dated_on_label: String,
}

/// One adoptable programme.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BaseRow {
    /// The template's identifier: "pfitzinger.10k.tier1".
    pub id: String,
    /// The template's name, in the runner's words: "10K tier 1".
    pub label: String,
    /// The base's name: "Pfitzinger".
    pub method: String,
    /// The goal distance.
    pub distance: RenderedValue,
    /// The distance's name: "10K".
    pub distance_label: String,
    /// The tier's entry requirement: the weekly distance, as the core
    /// renders it: "48–67 km".
    pub entry_requirement: Option<String>,
    /// The entry requirement, in the core's own words.
    ///
    /// "this level asks for 48–67 km a week" — the programme's own line,
    /// and the one the screen states **beside** the athlete's own mileage.
    pub entry_line: Option<String>,
    /// The lower edge of the entry requirement, in metres.
    pub entry_from_m: Option<f64>,
    /// The upper edge of the entry requirement, in metres.
    pub entry_to_m: Option<f64>,
    /// How many weeks the programme runs.
    pub weeks: usize,
}

/// The programmes the app can adopt.
///
/// A programme is **an intent**, not a baseline: it is what the athlete
/// adopts, and the app never suggests one. The tier's entry requirement is
/// carried beside the athlete's own mileage, and the athlete picks.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BasesInsight {
    /// When this answer was produced.
    pub generated_at: String,
    /// The programmes.
    pub bases: Vec<BaseRow>,
    /// The athlete's own recent weekly mileage, in the core's own words.
    ///
    /// "your last 4 weeks: 60.8, 61.1, 50.8, 6 km" — the fact the tier's
    /// entry requirement is stated beside. **The app never compares the
    /// two**: the requirement and the mileage are two facts, side by side.
    pub athlete_mileage: Option<String>,
    /// Why there is no programme to adopt, in the core's own words.
    pub unavailable: Option<String>,
}

/// A measure's answer.
///
/// **A measure is a number with a sample size.** The answer carries the
/// series, the comparison series, and how many runs each bucket holds: a
/// median over two runs and a median over ninety are not the same fact.
///
/// It carries **no score, no grade and no verdict**, and **nothing is
/// stored**: the measure is computed on read, inside the window it is
/// about.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MeasureAnswer {
    /// The measure's id, as the route names it.
    pub measure: String,
    /// The measure's name, in the core's own words.
    pub label: String,
    /// What the measure measures, as the core's own name for it.
    pub metric: String,
    /// Which runs counted, as the core's own name for it.
    pub filter: String,
    /// How the runs were folded, as the core's own name for it.
    pub aggregate: String,
    /// The buckets the runs were folded into, as the core's own name for
    /// it.
    pub grouping: String,
    /// The window the answer covers.
    pub window: MeasureWindow,
    /// The span the answer is read against.
    ///
    /// **The comparison is always named**, so the reader always knows which
    /// span they are looking at.
    pub comparison: MeasureComparison,
    /// The series: one bucket per group.
    pub buckets: Vec<MeasureBucket>,
    /// The comparison series: the same buckets, over the comparison span.
    pub comparison_buckets: Vec<MeasureBucket>,
    /// How many runs the window holds.
    pub sample_size: i64,
    /// How many runs the comparison holds.
    pub comparison_sample_size: i64,
    /// The sentence that says the answer, in the core's own words.
    pub headline: Option<String>,
    /// Why there is no number, when there is none.
    ///
    /// "Not enough qualifying runs in this window." — never a zero.
    pub unavailable: Option<String>,
    /// The line the answer was read against, in the core's own words.
    pub source: Option<String>,
    /// The lines behind a click: the race the paces come from and the zone
    /// model the bands come from.
    pub sources: Vec<SourceLine>,
    /// When this answer was produced.
    pub generated_at: String,
}

/// The window a measure covers.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MeasureWindow {
    /// The first day of the window.
    pub from: String,
    /// The last day of the window.
    pub to: String,
    /// The window's name, in the core's own words: "Last 4 weeks".
    pub label: String,
    /// How many days the window covers.
    pub days: i64,
}

/// The span a measure is read against.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MeasureComparison {
    /// Which comparison, as the core's own name for it: "previous_span",
    /// "same_period_last_year" or "none".
    pub kind: String,
    /// The comparison's name, in the core's own words: "the 4 weeks before".
    pub label: String,
    /// The span itself, when the comparison has one.
    pub window: Option<MeasureWindow>,
}

/// One bucket of a measure's series.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MeasureBucket {
    /// The bucket's key: a day, a month, a year or a kind.
    pub key: String,
    /// The bucket's name, in the core's own words.
    pub label: String,
    /// The numbers the bucket carries.
    pub values: Vec<MeasureValue>,
    /// How many runs the bucket holds.
    ///
    /// **The sample size is part of the fact.**
    pub sample_size: i64,
}

/// One number a bucket carries.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MeasureValue {
    /// What the number is, in the core's own words.
    pub label: String,
    /// The number, as the core renders it.
    ///
    /// **A value that is not there is `null`**, never a text of "0".
    pub value: Option<RenderedValue>,
}

// ---------------------------------------------------------------- the checkpoint

/// The checkpoint: the week that ended, against the plan.
///
/// **A week against the plan, not a report card.** There is no score, no
/// grade and no verdict in it, and the app never says which branch of the
/// plan's own rule the week falls in: the rig states the facts, the plan
/// states its rule, and the athlete decides.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CheckpointAnswer {
    /// The day the checkpoint is for — the Sunday of the week.
    pub date: String,
    /// The first day of the week.
    pub week_start: String,
    /// The last day of the week.
    pub week_end: String,
    /// Where the checkpoint stands: `no_plan`, `not_started`, `running` or
    /// `complete`.
    pub state: String,
    /// The state's own sentence.
    pub state_line: Option<String>,
    /// The plan in force.
    pub plan: Option<CheckpointPlan>,
    /// The week's sessions, each with what happened on it.
    ///
    /// The same rows the plan's own week carries.
    pub sessions: Vec<PlanSession>,
    /// The week's counts, by status.
    pub counts: Counts,
    /// The week's totals, against the plan's.
    pub totals: Option<CheckpointTotals>,
    /// The readings the week carries.
    ///
    /// **A number with its sample size.** A reading that is not there is
    /// named in `missing`, with its reason.
    pub evidence: Vec<CheckpointEvidence>,
    /// The plan's own rule, quoted.
    pub rule: Option<CheckpointRule>,
    /// The athlete's own decision, as the athlete wrote it.
    pub decision: Option<CheckpointDecision>,
    /// The amendment: the sessions it changed and the findings it made.
    pub amendment: Option<CheckpointAmendment>,
    /// The values the checkpoint does not have, and why.
    pub missing: Vec<CheckpointMissing>,
    /// When the answer was read.
    pub generated_at: String,
}

/// The plan the checkpoint is about.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CheckpointPlan {
    /// The plan's name.
    pub name: String,
    /// Where the plan came from: `prescribed`, `typed` or `baseline`.
    pub source: String,
    /// The plan's own words, when it carries any.
    pub notes: Option<String>,
}

/// The week's totals, against the plan's.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CheckpointTotals {
    /// The distance the plan asked for, over the days that have gone.
    pub planned: RenderedValue,
    /// The distance that was run, over the same days.
    pub actual: RenderedValue,
    /// The difference between the two, signed: the athlete's distance
    /// minus the plan's.
    pub difference: Option<RenderedValue>,
    /// The line: "38.4 km against the plan's 42 km".
    pub line: Option<String>,
}

/// One reading the week carries.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CheckpointEvidence {
    /// The lens the reading came from: `week`, `steady`, `stimulus`,
    /// `load` or `vitals`.
    pub lens: String,
    /// What was measured.
    pub what: String,
    /// The reading itself.
    pub value: Option<String>,
    /// What the reading is read against.
    pub previous: Option<String>,
    /// How many comparable days the reading was made from.
    ///
    /// **The sample size is part of the fact.**
    pub sample: Option<i64>,
    /// The reading's own reason, when it has one.
    pub note: Option<String>,
    /// Where the lens is printed.
    pub cite: String,
}

/// The plan's own rule, quoted.
///
/// The lines are the plan's own words, and the rig says nothing about
/// them.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CheckpointRule {
    /// Where the plan's own words are printed.
    pub cite: String,
    /// The plan's own words, line by line.
    pub lines: Vec<String>,
}

/// The athlete's own decision.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CheckpointDecision {
    /// The decision, in the athlete's own words.
    pub text: String,
    /// When the decision was made.
    pub at: Option<String>,
    /// The first day the decision touched.
    pub from: Option<String>,
    /// The last day the decision touched.
    pub to: Option<String>,
    /// How many sessions the decision changed.
    pub sessions: Option<i64>,
    /// Where the decision is printed.
    pub cite: String,
}

/// The amendment: what it changed, and what the rules said.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CheckpointAmendment {
    /// What the amendment did: `applied` or `refused`.
    pub state: String,
    /// The days the amendment touched.
    pub days: Vec<String>,
    /// The findings the amendment creates.
    ///
    /// **A finding is a fact about the plan**: it names the rule, the
    /// chapter and the numbers.
    pub findings: Vec<CheckpointFinding>,
    /// The findings the block already carried.
    pub existing: Vec<CheckpointFinding>,
    /// The rules that could not be read, and why.
    pub unread: Vec<CheckpointUnread>,
    /// The refusal's reason, when the amendment was refused.
    pub refusal: Option<String>,
}

/// One finding of the rule check.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CheckpointFinding {
    /// The rule the finding is about.
    pub rule_id: String,
    /// Where the rule is printed.
    pub citation: String,
    /// What the plan does, in plain numbers.
    pub line: String,
}

/// A rule the check could not read, and the reason.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CheckpointUnread {
    /// The rule that was not read.
    pub rule_id: String,
    /// Why it was not read.
    pub why: String,
}

/// A value the checkpoint does not have, and why.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CheckpointMissing {
    /// What is not there.
    pub what: String,
    /// Why it is not there.
    pub why: String,
}
