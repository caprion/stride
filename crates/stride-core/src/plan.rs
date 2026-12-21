//! The plan engine: what the athlete intends to do, and what happened.
//!
//! A plan is a set of dated sessions with a source. The source is always
//! named: a baseline is inferred from the athlete's history, while a
//! prescribed or typed plan is an intent the athlete wrote down. The core
//! owns the baseline, the week, the adherence, the results and the distance
//! comparison, so the API and the app cannot answer those questions in two
//! different ways.
//!
//! The rules that shape this module:
//!
//! * a **baseline is not a prescription**. It never produces a "not done",
//!   never a shortfall and never a verdict; it says what the athlete
//!   usually does;
//! * "done" and "not done" are facts, not grades;
//! * a distance comparison appears only when the gap from the target is
//!   beyond ten per cent, and it is neutral in either direction;
//! * no value is `None`, never `0`: a session without a target has no target;
//! * everything time-dependent is an argument. There is no clock here.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::band;
use crate::date::Date;
use crate::strings;
use crate::training_paces;
use crate::units;
use crate::vo2;

/// The fewest weeks of history a usual week may be inferred from.
///
/// Eight weeks is enough to see a weekly shape without turning one unusual
/// week into the athlete's habit. The threshold is the same one the old
/// plan-source oracle used.
pub const MIN_BASELINE_WEEKS: usize = 8;

/// The fewest usable runs a baseline needs.
///
/// A run with no distance cannot describe a usual distance, so it does not
/// count towards this minimum.
pub const MIN_BASELINE_RUNS: usize = 12;

/// The gap from the target above which a distance comparison is news.
///
/// Contract §5: the comparison is shown only when the gap exceeds ten per
/// cent. Exactly ten per cent is not beyond ten per cent.
pub const DISTANCE_COMPARISON_THRESHOLD: f64 = 0.10;

/// Where a plan came from. The app names the source; it never hides it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanSource {
    /// Inferred from the athlete's own history. A baseline, never a
    /// prescription.
    Baseline,
    /// Imported from a plan the athlete wrote down.
    Prescribed,
    /// Typed into the app.
    Typed,
}

impl PlanSource {
    /// The stable name of this source.
    pub fn as_str(self) -> &'static str {
        match self {
            PlanSource::Baseline => "baseline",
            PlanSource::Prescribed => "prescribed",
            PlanSource::Typed => "typed",
        }
    }

    /// The catalogue id of this source's banner.
    pub fn banner_id(self) -> &'static str {
        match self {
            PlanSource::Baseline => "statement.plan.source.baseline",
            PlanSource::Prescribed => "statement.plan.source.prescribed",
            PlanSource::Typed => "statement.plan.source.typed",
        }
    }

    /// The source banner: "your usual week, inferred from your history".
    pub fn banner(self) -> String {
        strings::render(self.banner_id(), &[]).unwrap_or_default()
    }
}

/// What a session is.
///
/// The first five are the **app's own kinds** — the buckets the surface
/// draws, and the kinds the baseline engine infers from the athlete's own
/// history. The rest are **the method's kinds**: the book's own
/// vocabulary, read cell by cell from the programme's schedule
/// (`exploration/plan-bases-spec.md` §2).
///
/// The method's kind travels as **data**, not as a label: the ledger
/// compares a session's kind against the watch's own evidence, and a label
/// cannot be compared. Two names live side by side and never both lead:
///
/// * the **runner's wording** — [`SessionKind::word`] — is what the surface
///   prints: "tempo", "long run", "easy, with strides";
/// * the **method's own name** — [`SessionKind::method_name`] — rides beside
///   it: "LT", "endurance", "GA+speed".
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionKind {
    /// An easy run.
    Easy,
    /// A long run.
    Long,
    /// A quality session.
    Quality,
    /// A rest day.
    Rest,
    /// A kind the athlete named themselves.
    Other(String),
    /// The book's rest or cross-training day — the day that is not a run.
    #[serde(rename = "rest_cross")]
    RestCross,
    /// The book's general aerobic run: "GA".
    #[serde(rename = "ga")]
    GeneralAerobic,
    /// The book's general aerobic run with speed work: "GA+s".
    #[serde(rename = "ga_speed")]
    GeneralAerobicSpeed,
    /// The book's endurance run — the long run.
    Endurance,
    /// The book's progression long run: the last miles at the threshold
    /// pace.
    ProgressionLongRun,
    /// The book's lactate-threshold run — the tempo.
    #[serde(rename = "lt")]
    Threshold,
    /// The book's VO₂max intervals.
    #[serde(rename = "vo2max")]
    Vo2Max,
    /// The book's speed repetitions.
    SpeedRepetitions,
    /// The book's recovery run.
    Recovery,
    /// The book's race-pace run.
    RacePace,
    /// The book's race-pace run with strides.
    RacePaceSpeed,
    /// The book's tune-up race.
    TuneUpRace,
    /// The book's goal race.
    GoalRace,
}

impl SessionKind {
    /// The word the plan uses for this kind — the runner's wording.
    ///
    /// The method's own kinds are named the way a runner names them: a
    /// threshold run is a "tempo", a repetition session is "speed
    /// repetitions", the general aerobic day with strides is "easy, with
    /// strides". The book's own word rides beside it, never in place of it.
    pub fn word(&self) -> String {
        let id = match self {
            SessionKind::Easy => "statement.plan.kind.easy",
            SessionKind::Long => "statement.plan.kind.long",
            SessionKind::Quality => "statement.plan.kind.quality",
            SessionKind::Rest => "statement.plan.kind.rest",
            SessionKind::Other(_) => "statement.plan.kind.other",
            SessionKind::RestCross => "statement.plan.kind.rest_cross",
            SessionKind::GeneralAerobic => "statement.plan.kind.ga",
            SessionKind::GeneralAerobicSpeed => "statement.plan.kind.ga_speed",
            SessionKind::Endurance => "statement.plan.kind.endurance",
            SessionKind::ProgressionLongRun => "statement.plan.kind.progression_long_run",
            SessionKind::Threshold => "statement.plan.kind.lt",
            SessionKind::Vo2Max => "statement.plan.kind.vo2max",
            SessionKind::SpeedRepetitions => "statement.plan.kind.speed_repetitions",
            SessionKind::Recovery => "statement.plan.kind.recovery",
            SessionKind::RacePace => "statement.plan.kind.race_pace",
            SessionKind::RacePaceSpeed => "statement.plan.kind.race_pace_speed",
            SessionKind::TuneUpRace => "statement.plan.kind.tune_up_race",
            SessionKind::GoalRace => "statement.plan.kind.goal_race",
        };
        let value = match self {
            SessionKind::Other(name) if name.trim().is_empty() => "other".to_string(),
            SessionKind::Other(name) => name.clone(),
            _ => String::new(),
        };
        strings::render(id, &[("kind", &value)]).unwrap_or_default()
    }

    /// The method's own name for this kind, as the book prints it.
    ///
    /// "GA", "GA+speed", "endurance", "LT", "VO₂max", "the tune-up race".
    /// The app's own kinds have no method's name: they are the app's, and
    /// the method never wrote them.
    pub fn method_name(&self) -> Option<String> {
        let id = match self {
            SessionKind::RestCross => "statement.plan.method.rest_cross",
            SessionKind::GeneralAerobic => "statement.plan.method.ga",
            SessionKind::GeneralAerobicSpeed => "statement.plan.method.ga_speed",
            SessionKind::Endurance => "statement.plan.method.endurance",
            SessionKind::ProgressionLongRun => "statement.plan.method.progression_long_run",
            SessionKind::Threshold => "statement.plan.method.lt",
            SessionKind::Vo2Max => "statement.plan.method.vo2max",
            SessionKind::SpeedRepetitions => "statement.plan.method.speed_repetitions",
            SessionKind::Recovery => "statement.plan.method.recovery",
            SessionKind::RacePace => "statement.plan.method.race_pace",
            SessionKind::RacePaceSpeed => "statement.plan.method.race_pace_speed",
            SessionKind::TuneUpRace => "statement.plan.method.tune_up_race",
            SessionKind::GoalRace => "statement.plan.method.goal_race",
            _ => return None,
        };
        strings::text(id).map(|text| text.to_string())
    }

    /// The kind's key: the name it travels under.
    ///
    /// The method's keys are the book's own abbreviations, so a row read
    /// from the catalogue and a row stored by the app say the same thing.
    pub fn key(&self) -> &'static str {
        match self {
            SessionKind::Easy => "easy",
            SessionKind::Long => "long",
            SessionKind::Quality => "quality",
            SessionKind::Rest => "rest",
            SessionKind::Other(_) => "other",
            SessionKind::RestCross => "rest_cross",
            SessionKind::GeneralAerobic => "ga",
            SessionKind::GeneralAerobicSpeed => "ga_speed",
            SessionKind::Endurance => "endurance",
            SessionKind::ProgressionLongRun => "progression_long_run",
            SessionKind::Threshold => "lt",
            SessionKind::Vo2Max => "vo2max",
            SessionKind::SpeedRepetitions => "speed_repetitions",
            SessionKind::Recovery => "recovery",
            SessionKind::RacePace => "race_pace",
            SessionKind::RacePaceSpeed => "race_pace_speed",
            SessionKind::TuneUpRace => "tune_up_race",
            SessionKind::GoalRace => "goal_race",
        }
    }

    /// The kind with this key, when the core knows it.
    ///
    /// A key the core does not know is `None` — never a kind the athlete
    /// never chose.
    pub fn from_key(key: &str) -> Option<SessionKind> {
        let kind = match key {
            "easy" => SessionKind::Easy,
            "long" => SessionKind::Long,
            "quality" => SessionKind::Quality,
            "rest" => SessionKind::Rest,
            "rest_cross" => SessionKind::RestCross,
            "ga" => SessionKind::GeneralAerobic,
            "ga_speed" => SessionKind::GeneralAerobicSpeed,
            "endurance" => SessionKind::Endurance,
            "progression_long_run" => SessionKind::ProgressionLongRun,
            "lt" => SessionKind::Threshold,
            "vo2max" => SessionKind::Vo2Max,
            "speed_repetitions" => SessionKind::SpeedRepetitions,
            "recovery" => SessionKind::Recovery,
            "race_pace" => SessionKind::RacePace,
            "race_pace_speed" => SessionKind::RacePaceSpeed,
            "tune_up_race" => SessionKind::TuneUpRace,
            "goal_race" => SessionKind::GoalRace,
            _ => return None,
        };
        Some(kind)
    }

    /// Whether this kind is a run.
    ///
    /// A rest or cross-training day is not a run: it leaves no trace in the
    /// record, and it carries no pace.
    pub fn is_run(&self) -> bool {
        !matches!(self, SessionKind::Rest | SessionKind::RestCross)
    }

    /// The kind of day this kind makes: a hard day, an easy day, or
    /// neither.
    ///
    /// **A day off is neither.** The rig does not call a rest day easy, and
    /// it does not call it hard: a block placed on a day off is a finding
    /// about the plan, and the rig states it as one.
    ///
    /// The book's own words decide the hard days: the tempo, the
    /// intervals, the speed repetitions, the race paces, the long run and
    /// the races are hard; the easy run, the general aerobic run, the
    /// endurance run and the recovery run are easy.
    pub fn day(&self) -> Option<crate::training::TrainingDay> {
        use crate::training::TrainingDay;
        match self {
            SessionKind::Quality
            | SessionKind::Long
            | SessionKind::ProgressionLongRun
            | SessionKind::Threshold
            | SessionKind::Vo2Max
            | SessionKind::SpeedRepetitions
            | SessionKind::RacePace
            | SessionKind::RacePaceSpeed
            | SessionKind::TuneUpRace
            | SessionKind::GoalRace => Some(TrainingDay::Hard),
            SessionKind::Easy
            | SessionKind::GeneralAerobic
            | SessionKind::GeneralAerobicSpeed
            | SessionKind::Endurance
            | SessionKind::Recovery => Some(TrainingDay::Easy),
            SessionKind::Rest | SessionKind::RestCross | SessionKind::Other(_) => None,
        }
    }
}

/// The anchor a session was run at: a race pace.
///
/// An anchor is **a distance**: "half-marathon effort" is the half
/// marathon's pace, and "10K effort" the 10K's. The rig names two
/// anchors — the two race paces its own ladder hangs on — and an anchor
/// the vocabulary does not name is **no anchor**: the session keeps its
/// words, and it carries no pace.
///
/// The vocabulary is closed on purpose. A plan file names anchors in its
/// own words, and a word the rig does not know names nothing — the rig
/// never guesses what an anchor was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionAnchor {
    /// The 10K's race pace.
    TenK,
    /// The half marathon's race pace.
    HalfMarathon,
}

impl SessionAnchor {
    /// The anchors the vocabulary names, in the order the rig names them.
    pub const ALL: [SessionAnchor; 2] = [SessionAnchor::TenK, SessionAnchor::HalfMarathon];

    /// The words that say a distance is a pace rather than a race.
    const PACE_WORDS: [&'static str; 3] = ["pace", "effort", "efforts"];

    /// The anchor's distance, in metres.
    pub fn distance_m(self) -> f64 {
        match self {
            SessionAnchor::TenK => vo2::TEN_K,
            SessionAnchor::HalfMarathon => vo2::HALF_MARATHON,
        }
    }

    /// The anchor's own name, in the rig's vocabulary: "10K", "half marathon".
    ///
    /// The name is the ladder's own — the rig prints a distance under one
    /// name everywhere it prints it at all.
    pub fn label(self) -> &'static str {
        training_paces::race_label(self.distance_m())
    }

    /// The anchor at this distance, when the vocabulary names it.
    pub fn at_distance_m(distance_m: f64) -> Option<SessionAnchor> {
        SessionAnchor::ALL
            .into_iter()
            .find(|anchor| (anchor.distance_m() - distance_m).abs() < 1.0)
    }

    /// The anchor the words name, when they name one.
    ///
    /// An anchor is a **race pace**, so the words must name a distance the
    /// vocabulary knows *and* say that the distance is a pace — "effort",
    /// "pace". A session that names a distance and nothing else has named
    /// a race, not an anchor.
    pub fn of_words(text: &str) -> Option<SessionAnchor> {
        if !SessionAnchor::PACE_WORDS
            .iter()
            .any(|word| carries_word(text, word))
        {
            return None;
        }
        SessionAnchor::ALL.into_iter().find(|anchor| {
            anchor_words(*anchor)
                .iter()
                .all(|word| carries_word(text, word))
        })
    }
}

/// The words an anchor is named by.
fn anchor_words(anchor: SessionAnchor) -> Vec<&'static str> {
    match anchor {
        SessionAnchor::TenK => vec!["10k"],
        SessionAnchor::HalfMarathon => vec!["half", "marathon"],
    }
}

/// Whether the text carries the word, on word boundaries.
///
/// "10k" is not "10km", and "pacing" is not "pace": the words are read as
/// words, the way a plan writes them.
fn carries_word(text: &str, word: &str) -> bool {
    text.split(|character: char| !character.is_alphanumeric())
        .any(|piece| piece.eq_ignore_ascii_case(word))
}

/// The repetitions of a session: how many, how long each, the recovery
/// between them, and the anchor they were run at.
///
/// The shape is **additional**: the athlete's own words stay exactly as
/// they were written, and this is what the rig reads beside them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepShape {
    /// How many repetitions the session holds.
    pub reps: u32,
    /// The length of one repetition, in seconds.
    pub duration_s: u32,
    /// The recovery between the repetitions, in seconds.
    ///
    /// `None` when the session named no recovery: a session with no
    /// recovery is not a session with a zero recovery.
    pub recovery_s: Option<u32>,
    /// The anchor the repetitions were run at, when the session named one.
    pub anchor: Option<SessionAnchor>,
}

/// One slot of a strength session: a name, and the exercises it holds.
///
/// The name is the plan's own: the rig keeps the words it wrote.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StrengthSlot {
    /// The slot's own name, in the words the plan used.
    pub name: String,
    /// How many exercises the slot holds.
    pub exercises: u32,
}

/// What a session carries beside its words: the shape of the work.
///
/// A session has **one** shape, and it is either repetitions or the
/// strength block's slots. A shape the rig could not read is **no shape**
/// at all — the session keeps its words and nothing is invented for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SessionShape {
    /// The repetitions: a count, a length, a recovery and an anchor.
    Reps(RepShape),
    /// The strength block's slots, in the order the plan wrote them.
    Strength {
        /// The slots.
        slots: Vec<StrengthSlot>,
    },
}

impl SessionShape {
    /// The repetitions, when the shape is repetitions.
    pub fn reps(&self) -> Option<&RepShape> {
        match self {
            SessionShape::Reps(shape) => Some(shape),
            SessionShape::Strength { .. } => None,
        }
    }

    /// The slots, when the shape is a strength block's slots.
    pub fn slots(&self) -> Option<&[StrengthSlot]> {
        match self {
            SessionShape::Strength { slots } => Some(slots),
            SessionShape::Reps(_) => None,
        }
    }
}

/// One dated intent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanSession {
    /// The day the session belongs to.
    pub date: Date,
    /// What kind of session it is.
    pub kind: SessionKind,
    /// The target distance, in metres. `None` means the session has no
    /// distance target; it never means zero.
    pub target_distance_m: Option<f64>,
    /// The label as the app reads it: "10 km · easy".
    pub label: String,
    /// The shape of the session: its repetitions, or its strength slots.
    ///
    /// `None` when the session carries no shape — the words it was written
    /// in are all it has, and that is enough.
    pub shape: Option<SessionShape>,
    /// The training block the day carries: the gym work or the
    /// plyometric work, by the block's own id.
    ///
    /// `None` when the day carries no block. The block is **additional**: it
    /// rides beside the run, and it never replaces the session's own words.
    pub training: Option<String>,
}

impl PlanSession {
    /// A dated intent, with its label rendered by the core.
    pub fn new(date: Date, kind: SessionKind, target_distance_m: Option<f64>) -> Self {
        let target_distance_m =
            target_distance_m.filter(|distance| distance.is_finite() && *distance >= 0.0);
        let mut planned = Self {
            date,
            kind,
            target_distance_m,
            label: String::new(),
            shape: None,
            training: None,
        };
        planned.label = session_label(&planned);
        planned
    }

    /// A dated intent that carries a shape.
    ///
    /// The label is rendered by the core, exactly as it is for a session
    /// without a shape: the shape is additional, and it never replaces the
    /// session's own words.
    pub fn with_shape(
        date: Date,
        kind: SessionKind,
        target_distance_m: Option<f64>,
        shape: Option<SessionShape>,
    ) -> Self {
        let mut planned = Self::new(date, kind, target_distance_m);
        planned.shape = shape;
        planned
    }

    /// A dated intent that carries a training block.
    ///
    /// The block is the gym work or the plyometric work the day holds. It
    /// rides beside the run and never in place of it: the label is rendered
    /// exactly as it is for a day with no block.
    pub fn with_training(
        date: Date,
        kind: SessionKind,
        target_distance_m: Option<f64>,
        shape: Option<SessionShape>,
        training: Option<String>,
    ) -> Self {
        let mut planned = Self::new(date, kind, target_distance_m);
        planned.shape = shape;
        planned.training = training;
        planned
    }
}

/// The repetitions of a session, as the rig states them: "2 x 10 min".
pub fn shape_reps_line(shape: &RepShape) -> Option<String> {
    let reps = shape.reps.to_string();
    let duration = render_duration_s(shape.duration_s);
    strings::render(
        "plan.shape.reps",
        &[("reps", &reps), ("duration", &duration)],
    )
}

/// The recovery of a session, as the rig states it: "2 min recovery".
pub fn shape_recovery_line(shape: &RepShape) -> Option<String> {
    let recovery = shape.recovery_s?;
    let recovery = render_duration_s(recovery);
    strings::render("plan.shape.recovery", &[("recovery", &recovery)])
}

/// The anchor of a session, as the rig states it: "half marathon pace".
pub fn shape_anchor_line(shape: &RepShape) -> Option<String> {
    let anchor = shape.anchor?;
    let anchor = anchor.label();
    strings::render("plan.shape.anchor", &[("anchor", anchor)])
}

/// A length of time, as the rig states it: "10 min", or "30 s".
///
/// The guide's own table counts in minutes, and a plan writes minutes;
/// the seconds are there for the repetition that is not a whole minute.
pub fn render_duration_s(seconds: u32) -> String {
    if seconds % 60 == 0 {
        format!("{} min", seconds / 60)
    } else {
        format!("{seconds} s")
    }
}

/// The shape of a session, as the rig states it.
///
/// The session's own lines — the repetitions, the recovery, the anchor,
/// the strength slots — and, for a session with repetitions, **the guide's
/// own row** for the repetition's length beside **what the session asked
/// for**.
///
/// The two facts sit side by side and neither is a verdict: a ten-minute
/// repetition anchored at the half-marathon pace is a fact about two
/// tables, and the rig states it and stops there.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ShapeReading {
    /// The repetitions, as the rig states them: "2 x 10 min".
    pub reps: Option<String>,
    /// The recovery between them, as the rig states it: "2 min recovery".
    pub recovery: Option<String>,
    /// The anchor they were run at, as the rig states it: "half marathon pace".
    pub anchor: Option<String>,
    /// The strength slots, in the plan's own words.
    pub slots: Option<Vec<StrengthSlot>>,
    /// The guide's own row for the repetition's length, with the band it
    /// resolves to for this athlete.
    pub table: Option<String>,
    /// What the session asked for, with the band it resolves to for this
    /// athlete.
    pub asked: Option<String>,
}

/// The reading of a session's shape, for one athlete.
///
/// The athlete's own race is what resolves the paces: with no race there
/// is no band, and the reason is the core's own.
pub fn shape_reading(shape: &SessionShape, race: Option<&training_paces::Race>) -> ShapeReading {
    let mut reading = ShapeReading {
        reps: None,
        recovery: None,
        anchor: None,
        slots: None,
        table: None,
        asked: None,
    };
    match shape {
        SessionShape::Reps(reps) => {
            reading.reps = shape_reps_line(reps);
            reading.recovery = shape_recovery_line(reps);
            reading.anchor = shape_anchor_line(reps);
            // The guide's own table, and what the session asked for.
            let rep_reading = crate::norwegian::rep_reading(reps, race);
            reading.table = crate::norwegian::table_line(&rep_reading)
                .or_else(|| crate::norwegian::no_row_line(&rep_reading));
            reading.asked = crate::norwegian::asked_line(&rep_reading);
        }
        SessionShape::Strength { slots } => {
            reading.slots = Some(slots.clone());
        }
    }
    reading
}

/// A block of sessions: one source and one date range.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanBlock {
    /// Where the block came from.
    pub source: PlanSource,
    /// The block's name.
    pub name: String,
    /// The dated sessions in the block, oldest first.
    pub sessions: Vec<PlanSession>,
}

impl PlanBlock {
    /// A block whose sessions are put in date order.
    pub fn new(source: PlanSource, name: String, mut sessions: Vec<PlanSession>) -> Self {
        sessions.sort_by_key(|session| session.date);
        Self {
            source,
            name,
            sessions,
        }
    }
}

/// What actually happened, as the plan engine needs to see it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunFact {
    /// The athlete-local day of the run.
    pub date: Date,
    /// The distance run, in metres. `None` means the distance is absent, not
    /// zero.
    pub distance_m: Option<f64>,
}

impl RunFact {
    /// One run fact.
    pub fn new(date: Date, distance_m: Option<f64>) -> Self {
        Self { date, distance_m }
    }
}

/// The plain status of a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    /// A run happened on the session's day.
    Done,
    /// The day has not arrived, or no prescription exists to call it not
    /// done.
    Planned,
    /// A prescribed session's day arrived without a run.
    NotDone,
}

/// The count of a plan's adherence. It is a count, never a score.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Adherence {
    /// How many sessions the plan contains.
    pub planned: usize,
    /// How many of them have a run on their day.
    pub done: usize,
    /// How many prescribed sessions have passed without a run.
    ///
    /// This is always zero for a baseline: a baseline is not a prescription.
    pub not_done: usize,
}

impl Adherence {
    /// The adherence line: "7 of 8 sessions run".
    ///
    /// `None` when there is no plan. A zero-plan count never becomes "0 of
    /// 0 sessions run".
    pub fn line(&self) -> Option<String> {
        if self.planned == 0 {
            return None;
        }
        let done = self.done.to_string();
        let planned = self.planned.to_string();
        strings::render(
            "statement.plan.adherence",
            &[("done", &done), ("planned", &planned)],
        )
    }

    /// The baseline line: "3 sessions in your usual week".
    ///
    /// It states what happened and never implies a shortfall.
    pub fn baseline_line(&self) -> Option<String> {
        if self.planned == 0 {
            return None;
        }
        if self.done == 1 {
            return strings::render("statement.plan.adherence.baseline.one", &[]);
        }
        let done = self.done.to_string();
        strings::render("statement.plan.adherence.baseline", &[("done", &done)])
    }

    /// The line appropriate to the plan's source.
    pub fn line_for(&self, source: PlanSource) -> Option<String> {
        match source {
            PlanSource::Baseline => self.baseline_line(),
            PlanSource::Prescribed | PlanSource::Typed => self.line(),
        }
    }
}

/// One session's intent, what happened, and the difference between them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SessionResult {
    /// The intent.
    pub session: PlanSession,
    /// Whether a run happened on the session's day.
    pub ran: bool,
    /// The distance actually run, in metres, when there is one.
    pub actual: Option<f64>,
    /// The neutral distance difference, when it is beyond ten per cent.
    pub difference: Option<String>,
    /// The result line: "8.4 km of a 10 km target".
    pub line: Option<String>,
    /// The plain status of the session.
    pub status: SessionStatus,
}

impl SessionResult {
    /// The intent.
    pub fn intent(&self) -> &PlanSession {
        &self.session
    }

    /// The distance actually run, in metres.
    pub fn actual_distance_m(&self) -> Option<f64> {
        self.actual
    }
}

/// The label of an intent: "10 km · easy".
///
/// A session with no target says so: "easy · no distance target". The
/// target is never rendered as zero.
pub fn session_label(session: &PlanSession) -> String {
    let kind = session.kind.word();
    let target = session
        .target_distance_m
        .filter(|distance| distance.is_finite() && *distance >= 0.0)
        .and_then(|distance| units::render_distance(Some(distance)));
    match target {
        Some(distance) => strings::render(
            "statement.plan.session.label",
            &[("distance", &distance), ("kind", &kind)],
        )
        .unwrap_or_default(),
        None => strings::render("statement.plan.session.no_target", &[("kind", &kind)])
            .unwrap_or_default(),
    }
}

/// The source banner for a plan.
pub fn source_banner(source: PlanSource) -> String {
    source.banner()
}

/// The name of a weekday: "Monday".
pub fn day_label(day: Date) -> String {
    let id = match weekday_index(day) {
        0 => "statement.plan.day.monday",
        1 => "statement.plan.day.tuesday",
        2 => "statement.plan.day.wednesday",
        3 => "statement.plan.day.thursday",
        4 => "statement.plan.day.friday",
        5 => "statement.plan.day.saturday",
        _ => "statement.plan.day.sunday",
    };
    strings::render(id, &[]).unwrap_or_default()
}

/// The Monday of the calendar week containing a day.
pub fn week_start(day: Date) -> Date {
    day.add_days(-weekday_index(day))
}

/// The sessions in the calendar week containing a day, oldest first.
///
/// The week is Monday through Sunday, the same week the API's plan routes
/// use. A day without an intent has no session: absence is not converted
/// into a rest day.
pub fn week_of(block: &PlanBlock, day: Date) -> Vec<PlanSession> {
    let start = week_start(day);
    let end = start.add_days(6);
    let mut sessions: Vec<PlanSession> = block
        .sessions
        .iter()
        .filter(|session| session.date >= start && session.date <= end)
        .cloned()
        .collect();
    sessions.sort_by_key(|session| session.date);
    sessions
}

/// The session on a day, when the plan has one.
pub fn today_of(block: &PlanBlock, day: Date) -> Option<&PlanSession> {
    block.sessions.iter().find(|session| session.date == day)
}

/// The adherence count for a block.
///
/// A baseline never has a "not done": it describes what the athlete
/// usually does, not what they were told to do. For a prescribed or typed
/// plan, every session without a matching run is counted as not done.
pub fn adherence_of(block: &PlanBlock, actual: &[RunFact]) -> Adherence {
    let planned = block.sessions.len();
    let done = block
        .sessions
        .iter()
        .filter(|session| actual.iter().any(|fact| fact.date == session.date))
        .count();
    let not_done = match block.source {
        PlanSource::Baseline => 0,
        PlanSource::Prescribed | PlanSource::Typed => planned.saturating_sub(done),
    };
    Adherence {
        planned,
        done,
        not_done,
    }
}

/// The adherence count as of a day.
///
/// Only a prescribed session whose day has passed can be "not done". A
/// future session is still planned, and a baseline never produces a
/// shortfall.
pub fn adherence_of_at(block: &PlanBlock, actual: &[RunFact], day: Date) -> Adherence {
    let planned = block.sessions.len();
    let done = block
        .sessions
        .iter()
        .filter(|session| actual.iter().any(|fact| fact.date == session.date))
        .count();
    let not_done = match block.source {
        PlanSource::Baseline => 0,
        PlanSource::Prescribed | PlanSource::Typed => block
            .sessions
            .iter()
            .filter(|session| session.date < day)
            .filter(|session| !actual.iter().any(|fact| fact.date == session.date))
            .count(),
    };
    Adherence {
        planned,
        done,
        not_done,
    }
}

/// The result of every session in a block.
///
/// The result line states the actual and the target neutrally. The separate
/// difference is present only when the gap is beyond ten per cent.
pub fn results_of(block: &PlanBlock, actual: &[RunFact]) -> Vec<SessionResult> {
    block
        .sessions
        .iter()
        .map(|session| session_result(block.source, session, actual, None))
        .collect()
}

/// The results of a block as of a day.
///
/// A prescribed session is "not done" only after its day has passed. A
/// baseline session without a run stays "planned": there was no prescription
/// to miss.
pub fn results_of_at(block: &PlanBlock, actual: &[RunFact], day: Date) -> Vec<SessionResult> {
    block
        .sessions
        .iter()
        .map(|session| session_result(block.source, session, actual, Some(day)))
        .collect()
}

/// One session's result.
fn session_result(
    source: PlanSource,
    session: &PlanSession,
    actual: &[RunFact],
    day: Option<Date>,
) -> SessionResult {
    let facts: Vec<&RunFact> = actual
        .iter()
        .filter(|fact| fact.date == session.date)
        .collect();
    let ran = !facts.is_empty();
    let distances: Vec<f64> = facts
        .iter()
        .filter_map(|fact| fact.distance_m)
        .filter(|distance| distance.is_finite() && *distance >= 0.0)
        .collect();
    let actual_distance_m = if distances.is_empty() {
        None
    } else {
        Some(distances.iter().sum())
    };
    let difference = distance_comparison(actual_distance_m, session.target_distance_m);
    let line = result_line(ran, actual_distance_m, session.target_distance_m);
    let status = if ran {
        SessionStatus::Done
    } else {
        let has_passed = day.map(|day| session.date < day).unwrap_or(true);
        match source {
            // A baseline is not a prescription, so it never says "not done".
            PlanSource::Baseline => SessionStatus::Planned,
            PlanSource::Prescribed | PlanSource::Typed => {
                if has_passed {
                    SessionStatus::NotDone
                } else {
                    SessionStatus::Planned
                }
            }
        }
    };
    SessionResult {
        session: session.clone(),
        ran,
        actual: actual_distance_m,
        difference,
        line,
        status,
    }
}

/// The result line for one session.
fn result_line(ran: bool, actual_m: Option<f64>, target_m: Option<f64>) -> Option<String> {
    let actual = actual_m.and_then(|distance| units::render_distance(Some(distance)));
    let target = target_m.and_then(|distance| units::render_distance(Some(distance)));
    match (ran, actual, target) {
        (true, Some(actual), Some(target)) => strings::render(
            "statement.plan.result.target",
            &[("actual", &actual), ("target", &target)],
        ),
        (true, Some(actual), None) => {
            strings::render("statement.plan.result.no_target", &[("actual", &actual)])
        }
        (false, None, Some(target)) => {
            strings::render("statement.plan.result.no_run", &[("target", &target)])
        }
        (false, None, None) => strings::render("statement.plan.result.empty", &[]),
        (true, None, Some(target)) => strings::render(
            "statement.plan.result.no_distance_with_target",
            &[("target", &target)],
        ),
        (true, None, None) => strings::render("statement.plan.result.no_distance", &[]),
        // A run with a distance and no target was handled above. This arm
        // keeps the match exhaustive if a future value is added.
        (false, Some(_), _) => None,
    }
}

/// The distance comparison, when there is one.
///
/// The comparison states the gap neutrally: "2.4 km more than the 10 km
/// target", and "1.4 km less than the 10 km target" for a run that fell
/// short. It is absent when either value is absent and when the gap is within
/// ten per cent of the target — 10.2 km against 10 km is not news, and neither
/// more nor less is good or bad.
///
/// The contract says the comparison is symmetric for over and under, and this
/// is the one place the rule lives: [`crate::statement::distance_comparison`]
/// reaches it from here.
pub fn distance_comparison(actual_m: Option<f64>, target_m: Option<f64>) -> Option<String> {
    let actual = actual_m?;
    let target = target_m?;
    if !actual.is_finite() || !target.is_finite() || actual < 0.0 || target <= 0.0 {
        return None;
    }
    let gap = (actual - target).abs();
    if gap / target <= DISTANCE_COMPARISON_THRESHOLD {
        return None;
    }
    let gap_text = format!("{} km", units::format_distance_km_short(gap));
    let target_text = format!("{} km", units::format_distance_km_short(target));
    let id = if actual >= target {
        "statement.distance.more"
    } else {
        "statement.distance.less"
    };
    strings::render(id, &[("gap", &gap_text), ("target", &target_text)])
}

/// The distance comparison with the actual distance in front of it:
/// "12.4 km · 2.4 km more than the 10 km target".
pub fn distance_comparison_line(actual_m: Option<f64>, target_m: Option<f64>) -> Option<String> {
    let comparison = distance_comparison(actual_m, target_m)?;
    let actual = actual_m?;
    let distance = format!("{} km", units::format_distance_km_short(actual));
    strings::render(
        "statement.distance.line",
        &[("distance", &distance), ("comparison", &comparison)],
    )
}

/// The line shown when history is too thin to infer a usual week.
pub fn baseline_not_enough_history() -> String {
    strings::render("statement.plan.baseline.not_enough_history", &[]).unwrap_or_default()
}

/// Infer the athlete's usual week from their history.
///
/// The engine reads the last `weeks` calendar weeks before the most recent
/// usable run. It needs at least eight weeks and twelve usable runs; a
/// thinner history yields `None` rather than an invented plan.
///
/// From the usable history it reads:
///
/// * the typical number of sessions in a week (the median weekly count,
///   including weeks with no run);
/// * the typical distance for each weekday that recurs (the median distance
///   on that weekday);
/// * the typical kind: the longest recurring run is long, the second
///   longest is quality, and the rest are easy.
///
/// The block's name states how many weeks were actually used. The sessions
/// are dated in the week containing the most recent usable run, so the
/// result is deterministic and needs no clock.
pub fn baseline_from_history(runs: &[RunFact], weeks: usize) -> Option<PlanBlock> {
    let anchor = runs
        .iter()
        .filter_map(|run| usable_distance(run).map(|distance| (run.date, distance)))
        .map(|(date, _)| date)
        .max()?;
    baseline_from_history_at(runs, weeks, anchor)
}

/// Infer the athlete's usual week for a particular week.
///
/// This is the time-injected form of [`baseline_from_history`]. The history
/// is read from the requested number of weeks before `day`; the resulting
/// sessions are dated in the calendar week containing `day`.
pub fn baseline_from_history_at(runs: &[RunFact], weeks: usize, day: Date) -> Option<PlanBlock> {
    if weeks < MIN_BASELINE_WEEKS {
        return None;
    }
    let requested_weeks = i64::try_from(weeks).unwrap_or(i64::MAX);
    let anchor_week = week_start(day);
    let window_start = anchor_week.add_days(-(requested_weeks.saturating_sub(1)) * 7);
    let usable: Vec<(Date, f64)> = runs
        .iter()
        .filter(|run| run.date >= window_start && run.date <= day)
        .filter_map(|run| usable_distance(run).map(|distance| (run.date, distance)))
        .collect();
    if usable.len() < MIN_BASELINE_RUNS {
        return None;
    }
    let first_week = usable.iter().map(|(date, _)| week_start(*date)).min()?;
    let spanned_weeks = anchor_week.days_since(first_week) / 7 + 1;
    if spanned_weeks < MIN_BASELINE_WEEKS as i64 {
        return None;
    }
    let weeks_used = usize::try_from(spanned_weeks).unwrap_or(weeks).min(weeks);

    // The weekly session counts include empty weeks between the first and
    // last observed week: an athlete who usually runs three times a week
    // should not have that usual week changed by one quiet week.
    let week_count = usize::try_from(spanned_weeks).unwrap_or(0);
    let mut weekly_counts = vec![0usize; week_count];
    for (date, _) in &usable {
        let index = date.days_since(first_week) / 7;
        if let Ok(index) = usize::try_from(index) {
            if let Some(count) = weekly_counts.get_mut(index) {
                *count += 1;
            }
        }
    }
    let typical_sessions = units::round_half_even(
        band::median(
            &weekly_counts
                .iter()
                .map(|count| *count as f64)
                .collect::<Vec<_>>(),
        )
        .unwrap_or(0.0),
        0,
    ) as usize;
    if typical_sessions == 0 {
        return None;
    }
    let typical_sessions = typical_sessions.min(7);

    // Group the usable runs by weekday. A weekday that appears in more
    // distinct weeks is more a part of the usual week than one that appears
    // often in a single week.
    let mut by_weekday: [Vec<(usize, f64)>; 7] = [
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    ];
    for (date, distance) in &usable {
        let weekday = usize::try_from(weekday_index(*date)).unwrap_or(0);
        let week = date.days_since(first_week) / 7;
        if let Ok(week) = usize::try_from(week) {
            by_weekday[weekday].push((week, *distance));
        }
    }
    let mut candidates: Vec<WeekdayCandidate> = Vec::new();
    for (weekday, entries) in by_weekday.iter().enumerate() {
        if entries.is_empty() {
            continue;
        }
        let mut weeks_seen: Vec<usize> = entries.iter().map(|(week, _)| *week).collect();
        weeks_seen.sort_unstable();
        weeks_seen.dedup();
        let distances: Vec<f64> = entries.iter().map(|(_, distance)| *distance).collect();
        let typical_distance = band::median(&distances)?;
        candidates.push(WeekdayCandidate {
            weekday,
            weeks_seen: weeks_seen.len(),
            entries: entries.len(),
            typical_distance,
        });
    }
    candidates.sort_by(|left, right| {
        right
            .weeks_seen
            .cmp(&left.weeks_seen)
            .then_with(|| right.entries.cmp(&left.entries))
            .then_with(|| right.typical_distance.total_cmp(&left.typical_distance))
            .then_with(|| left.weekday.cmp(&right.weekday))
    });
    candidates.truncate(typical_sessions);

    // The longest recurring distance is the long run; the second longest is
    // the quality run; the rest are easy runs.
    let mut by_distance = candidates.clone();
    by_distance.sort_by(|left, right| {
        left.typical_distance
            .total_cmp(&right.typical_distance)
            .then_with(|| left.weekday.cmp(&right.weekday))
    });
    let mut kinds: BTreeMap<usize, SessionKind> = BTreeMap::new();
    for (index, candidate) in by_distance.iter().enumerate() {
        let kind = if by_distance.len() == 1 {
            SessionKind::Easy
        } else if index + 1 == by_distance.len() {
            SessionKind::Long
        } else if index + 2 == by_distance.len() {
            SessionKind::Quality
        } else {
            SessionKind::Easy
        };
        kinds.insert(candidate.weekday, kind);
    }

    let mut sessions = Vec::with_capacity(candidates.len());
    for candidate in candidates {
        let date = anchor_week.add_days(candidate.weekday as i64);
        let kind = kinds
            .get(&candidate.weekday)
            .cloned()
            .unwrap_or(SessionKind::Easy);
        sessions.push(PlanSession::new(
            date,
            kind,
            Some(candidate.typical_distance),
        ));
    }
    sessions.sort_by_key(|session| session.date);

    let weeks_text = weeks_used.to_string();
    let name = strings::render(
        "statement.plan.baseline.description",
        &[("weeks", &weeks_text)],
    )
    .unwrap_or_default();
    Some(PlanBlock::new(PlanSource::Baseline, name, sessions))
}

/// A weekday's recurrence and typical distance.
#[derive(Clone, Copy, Debug)]
struct WeekdayCandidate {
    /// Monday is zero.
    weekday: usize,
    /// How many distinct weeks contain this weekday.
    weeks_seen: usize,
    /// How many runs occurred on this weekday.
    entries: usize,
    /// The median distance on this weekday.
    typical_distance: f64,
}

/// One adoptable programme: the method's own template.
///
/// A programme is **an intent**, not a baseline: it is what the athlete
/// adopts, and the app never suggests one. It carries the tier's **entry
/// requirement** — the weekly mileage the athlete is expected to be at —
/// beside the athlete's own mileage, and the athlete picks.
///
/// The summary is the programme's face. The weeks themselves live in the
/// catalogue ([`crate::plan_bases`]), which is where the programme's cells
/// are read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanBase {
    /// The template's identifier: "pfitzinger.10k.tier1".
    pub id: String,
    /// The template's name, in the runner's words: "10K tier 1".
    pub label: String,
    /// The base's name: "Pfitzinger".
    pub method: String,
    /// The goal distance, in metres.
    pub distance_m: f64,
    /// The distance's name: "10K".
    pub distance_label: String,
    /// The tier's entry requirement: the weekly distance, in metres.
    ///
    /// The book states it in miles; the core's own unit is the metre, and
    /// the conversion happens where the data is read.
    pub entry_m_per_week: Option<(f64, f64)>,
    /// How many weeks the programme runs.
    pub weeks: usize,
}

/// The programmes the app can adopt.
///
/// **The catalogue is the core's**, and it holds the four programmes that
/// were read cell by cell from the book's own tables. A programme the
/// catalogue does not hold is not offered: the app never invents one, and
/// the 80/20 base stays a spec until its schedule has been read
/// ([`crate::plan_bases`]).
pub fn bases() -> &'static [PlanBase] {
    crate::plan_bases::summaries()
}

/// The usable distance of a run: a finite, positive distance.
///
/// A run with no distance is a fact, but it cannot describe a usual
/// distance and therefore is not part of the distance inference.
fn usable_distance(run: &RunFact) -> Option<f64> {
    run.distance_m
        .filter(|distance| distance.is_finite() && *distance > 0.0)
}

/// The weekday index, Monday is zero.
///
/// 1970-01-01 was a Thursday, so three days are added before the epoch day
/// is reduced into the Monday-first week.
fn weekday_index(day: Date) -> i64 {
    day.epoch_day().saturating_add(3).rem_euclid(7)
}
