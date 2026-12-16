//! The classifier: what a run was.
//!
//! **A port, not a rewrite.** The cascade lives in the lab (`stride-mvp`,
//! `src/core/classify.ts`); the written contract is its semantics document
//! (`docs/classifier-semantics.md`), and the golden cases are one synthetic
//! run per rule (`test/semantics.test.ts`). The **rules** are ported as they
//! are. The **numbers** are the rig's own: the heart-rate bands come from
//! the ladder's rungs and the paces from the ladder's equivalents, both
//! built by [`crate::training_paces`] — so a decision here and a decision
//! there read the same facts.
//!
//! ## What a decision carries
//!
//! | | |
//! |---|---|
//! | [`rule`] | which rule decided it — the first rule of the cascade that matched |
//! | [`role`] | the vocabulary: easy, long, quality, race |
//! | [`sublabel`] | the finer reading inside the role |
//! | [`reading`] | the reading **beside** the role: a faster run is still an easy run |
//! | [`confidence`] | how much the evidence supports it |
//! | [`evidence`] | the sentences that say why, in numbers |
//! | [`checks`] | the measured value beside the band it is read against |
//! | [`marks`] | the stretches inside the run that carry the hard work |
//!
//! ## The two facts the caller passes in
//!
//! * **The declared race** — the athlete's own race, with its distance and
//!   its day. A run is that race when it is that distance, within three per
//!   cent, on that day. A run that only *looks* like a race — a standard
//!   distance at race pace or race effort — is not a race: it falls through
//!   to the rules below, and the decision says so. That is the blind spot
//!   the reference names, and it is carried on the decision so the app can
//!   say how big it is.
//! * **The window's median steady pace** — the statistic the faster-run
//!   reading is read against. A run at least 45 s/km quicker than it is an
//!   easy run or a long run that was faster than the usual steady pace, and
//!   it carries that reading beside its role.
//!
//! ## The kinds
//!
//! A measure that groups by kind needs one kind per run, and the kinds are
//! exclusive: **race → long run → quality → faster run → easy**. The order
//! is [`KIND_ORDER`], and a long run that is also faster than the usual
//! steady pace is a long run.

//! ## The two properties that matter to the product
//!
//! * **A classifier is a function of a run *and a context*.** The long-run
//!   rule reads the calendar week — its distance, its longest run, how many
//!   runs it held — so a run's role can change when the week changes. A
//!   role is therefore computed at read time and **never stored**: a stored
//!   role would be a value *as of a week*, and the reader would not know
//!   which week.
//! * **Every decision says why.** The evidence is the sentence, the check is
//!   the measurement, and the citation is where the band came from. A reader
//!   who disagrees with a role can see the number that produced it.
//!
//! ## What it refuses
//!
//! No verdict, no score and no grade: a role describes what the run was. No
//! guess: a workout the vocabulary does not know stays unclassified. No
//! physiological claim: the bands are the athlete's own, and the rule reads
//! them without interpreting them. And no pace-to-heart-rate conversion
//! anywhere: the pace is read where the pace was measured.

use serde::{Deserialize, Serialize};

use crate::date::Date;
use crate::strings;
use crate::training_paces::{BandBasis, HeartRateBand, Ladder, PaceBand, Rule, RungKind};
use crate::units;
use crate::vo2;

/// The seconds per kilometre quicker than the window's median steady pace
/// that make a run a faster run.
///
/// The reference's own number. It is read against the window's median
/// steady pace and against nothing else.
pub const FASTER_DELTA_S: f64 = 45.0;

/// The share a run's distance may differ by and still be the declared race.
///
/// A watch measures a race a little differently every time — a kilometre
/// either way is the watch, not the race.
pub const DECLARED_RACE_TOLERANCE: f64 = 0.03;

/// The three kilometres: the fast end of the VO2max band.
const THREE_K: f64 = 3_000.0;

/// The five kilometres: the slow end of the VO2max band.
const FIVE_K: f64 = vo2::FIVE_K;

/// The distances a run may be a race at, and the share of the distance the
/// run may differ by and still be it.
const RACE_DISTANCES: [f64; 6] = [
    vo2::FIVE_K,
    vo2::TEN_K,
    vo2::FIFTEEN_K,
    vo2::TEN_MILE,
    vo2::HALF_MARATHON,
    vo2::MARATHON,
];

/// The share a run's distance may differ by and still be the race distance.
const RACE_TOLERANCE: f64 = 0.03;

/// The moving speed below which a stretch is not a run.
const MOVING_MS: f64 = 0.5;

/// The role a run is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunRole {
    /// The rest of the week.
    Easy,
    /// The week's long run.
    Long,
    /// The hard work.
    Quality,
    /// A race.
    Race,
}

impl RunRole {
    /// The role's name, as the surface prints it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Easy => "Easy",
            Self::Long => "Long run",
            Self::Quality => "Quality",
            Self::Race => "Race",
        }
    }
}

/// The rule that decided a run.
///
/// The cascade is ordered, and every run is decided by exactly one rule.
/// Naming the rule is what lets a reader see *why* a run is what it is — and
/// it lets a rule that decides nothing be seen to do so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleId {
    /// The athlete set the type themselves.
    Marked,
    /// The race the athlete declared.
    Race,
    /// A hard step in the watch's own workout.
    WorkoutSteps,
    /// Three or more efforts at or inside the VO2max pace.
    Vo2,
    /// Fifteen minutes or more at or inside the threshold pace.
    Lt,
    /// Seventy-five minutes of moving time, or the longest run of the week.
    Long,
    /// Short fast bursts inside an otherwise easy run.
    Strides,
    /// Everything else.
    Easy,
}

impl RuleId {
    /// The rule's name, as the surface prints it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Marked => "Marked by you",
            Self::Race => "Race",
            Self::WorkoutSteps => "Structured workout",
            Self::Vo2 => "Intervals / VO2max",
            Self::Lt => "Tempo / threshold",
            Self::Long => "Long run",
            Self::Strides => "Easy, with strides",
            Self::Easy => "Easy",
        }
    }
}

/// How much the evidence supports a decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    /// The evidence is direct.
    High,
    /// The evidence is read from a series rather than from a record.
    Medium,
    /// The evidence is thin.
    Low,
}

/// The kind of a mark: the hard work inside a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarkKind {
    /// A hard effort.
    Quality,
    /// A threshold block.
    Lt,
    /// A short burst.
    Stride,
}

/// The kind a run is, for a measure that groups by kind.
///
/// The kinds are **exclusive**: a run is one kind. The order they are
/// decided in is [`KIND_ORDER`] — **race → long run → quality → faster run
/// → easy** — and it is written down here because that is where a measure
/// reads it.
///
/// A long run that is also faster than the usual steady pace is a **long
/// run**: the reading rides beside the role, it does not take the role's
/// place. The rig's own `quality` role sits between the long run and the
/// faster run, because a hard session is the hard work and is neither an
/// easy run nor a faster easy run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunKind {
    /// A race.
    Race,
    /// The week's long run.
    LongRun,
    /// The hard work.
    Quality,
    /// An easy run that was quicker than the window's usual steady pace.
    FasterRun,
    /// The rest of the week.
    Easy,
}

/// The kinds, in the order they are decided.
pub const KIND_ORDER: [RunKind; 5] = [
    RunKind::Race,
    RunKind::LongRun,
    RunKind::Quality,
    RunKind::FasterRun,
    RunKind::Easy,
];

impl RunKind {
    /// The kind's name, as the surface prints it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Race => "Race",
            Self::LongRun => "Long run",
            Self::Quality => "Quality",
            Self::FasterRun => "Faster run",
            Self::Easy => "Easy",
        }
    }

    /// The kind's key, as the core's own name for it.
    ///
    /// The key is the `serde` spelling of the kind, so a kind the
    /// vocabulary grows later travels under its own name and every reader
    /// of it — a measure that groups by kind, a surface that draws one —
    /// never has to learn about it.
    pub fn key(self) -> &'static str {
        match self {
            Self::Race => "race",
            Self::LongRun => "long_run",
            Self::Quality => "quality",
            Self::FasterRun => "faster_run",
            Self::Easy => "easy",
        }
    }

    /// The kind a key names.
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "race" => Some(Self::Race),
            "long_run" => Some(Self::LongRun),
            "quality" => Some(Self::Quality),
            "faster_run" => Some(Self::FasterRun),
            "easy" => Some(Self::Easy),
            _ => None,
        }
    }

    /// The kind a decision is grouped by.
    pub fn of(classification: &Classification) -> Self {
        match classification.role {
            RunRole::Race => Self::Race,
            RunRole::Long => Self::LongRun,
            RunRole::Quality => Self::Quality,
            RunRole::Easy => {
                if classification.reading.is_some() {
                    Self::FasterRun
                } else {
                    Self::Easy
                }
            }
        }
    }
}

/// A race the athlete declared: its distance and the day it was run.
///
/// The declaration is the athlete's own. A run is that race when it is that
/// distance, within a small tolerance, on that day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeclaredRace {
    /// The declared race's distance, in metres.
    pub distance_m: f64,
    /// The day the race was run.
    pub date: Date,
}

/// A reading beside the role.
///
/// The role says what the run **was** — easy, long, quality, race. A reading
/// says what it was **in the window it is judged in**: a run that was
/// quicker than the window's usual steady pace is still an easy run, and the
/// reading says so beside the role.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reading {
    /// The run was quicker than the window's usual steady pace.
    Faster {
        /// The run's pace, in seconds per kilometre.
        pace_s: f64,
        /// The window's median steady pace, in seconds per kilometre.
        median_steady_pace_s: f64,
        /// The seconds per kilometre quicker than the window's median steady
        /// pace.
        delta_s: f64,
    },
}

impl Reading {
    /// The reading's name, as the surface prints it beside the role.
    pub fn label(&self) -> String {
        match self {
            Self::Faster { .. } => say("statement.classifier.reading.faster", &[]),
        }
    }
}

/// A run that looked like a race and was not declared as one.
///
/// This is the blind spot the reference names: many older runs were never
/// marked, so a race among them is counted as a steady run. The run is
/// decided by the rules below the race rule, and this says what it looked
/// like — so the count of them can be stated rather than hidden.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UndeclaredRace {
    /// The standard distance the run looked like.
    pub distance_m: f64,
    /// The run's pace, in seconds per kilometre.
    pub pace_s: f64,
}

/// Where a measured value sits against the band it is read against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Position {
    /// Inside the band.
    Inside,
    /// Above the band.
    Above,
    /// Below the band.
    Below,
    /// Faster than the band.
    Faster,
    /// Slower than the band.
    Slower,
}

/// One sample of a run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// Seconds from the start of the run.
    pub elapsed_s: f64,
    /// The cumulative distance, in metres. `None` = no reading.
    pub distance_m: Option<f64>,
    /// The speed, in metres per second. `None` = no reading.
    pub speed_ms: Option<f64>,
    /// The heart rate, in beats per minute. `None` = no reading.
    pub heart_rate_bpm: Option<f64>,
}

/// How hard the watch recorded a workout step to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepIntensity {
    /// Ordinary running.
    Active,
    /// A recovery step.
    Recovery,
    /// A warm-up step.
    Warmup,
    /// A cool-down step.
    Cooldown,
    /// A rest step.
    Rest,
}

/// A workout step: the watch's own record of what the session was.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// The step's own text, as the watch recorded it.
    ///
    /// It is the source's text, not the athlete's: the watch writes the
    /// step's note, and the rig carries it as it was reported.
    pub text: String,
    /// How hard the step was.
    pub intensity: StepIntensity,
    /// The pace the step asked for, in seconds per kilometre, when it asked
    /// for one.
    pub target_pace_s_per_km: Option<f64>,
}

/// One lap of a run, with the workout step it belongs to when the watch
/// recorded one.
#[derive(Clone, Debug, PartialEq)]
pub struct Lap {
    /// The lap's number, from one.
    pub index: usize,
    /// Seconds from the start of the run.
    pub start_s: f64,
    /// The distance at the start of the lap, in metres.
    pub start_distance_m: f64,
    /// The lap's duration, in seconds.
    pub duration_s: f64,
    /// The lap's distance, in metres.
    pub distance_m: f64,
    /// The lap's average heart rate. `None` = no reading.
    pub avg_heart_rate_bpm: Option<f64>,
    /// The workout step the lap belongs to, when the watch recorded one.
    pub step: Option<Step>,
}

/// What is known about one run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunFacts {
    /// The run's distance, in metres.
    pub distance_m: f64,
    /// The run's moving time, in seconds.
    pub moving_s: f64,
    /// The run's average heart rate. `None` = no reading.
    pub avg_heart_rate_bpm: Option<f64>,
    /// The run's name, as the athlete's watch recorded it.
    pub name: String,
    /// The day the run was run. `None` = no date.
    pub date: Option<Date>,
    /// The run's samples, in order.
    pub samples: Vec<Sample>,
    /// The run's laps, in order.
    pub laps: Vec<Lap>,
    /// The type the athlete set by hand, when they set one.
    pub override_role: Option<RunRole>,
}

/// The context a run is judged in.
///
/// The week is part of it: the long-run rule reads the week, so the same
/// run can be a long run in one week and an easy run in another. So are the
/// two facts the athlete's own history has to supply: the **declared race**
/// and the **window's median steady pace**. Both are window-relative, so
/// both are computed at read time and passed in — never stored.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClassifyContext {
    /// The athlete's ladder: their race, the equivalents and the rungs.
    pub ladder: Option<Ladder>,
    /// The athlete's maximum heart rate.
    pub max_heart_rate: Option<f64>,
    /// The distance of the week the run sits in, in metres.
    pub week_distance_m: f64,
    /// The distance of the week's longest run, in metres.
    pub week_longest_m: f64,
    /// How many runs the week holds.
    pub week_runs: usize,
    /// Whether the week the run sits in is over.
    ///
    /// A week that is still running makes "the week's longest run" a
    /// **provisional** reading: the run may stop being the longest by
    /// Sunday. The caller knows the calendar and says so; the classifier
    /// reads it and the evidence says which week it read.
    pub week_complete: bool,
    /// The window's median steady pace, in seconds per kilometre.
    pub median_steady_pace_s: Option<f64>,
    /// The race the athlete declared, when there is one.
    pub declared_race: Option<DeclaredRace>,
}

/// One stretch inside a run that carries the hard work.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    /// What the stretch is.
    pub kind: MarkKind,
    /// Seconds from the start of the run.
    pub start_s: f64,
    /// Seconds from the start of the run, at the end of the stretch.
    pub end_s: f64,
    /// The stretch's duration, in seconds.
    pub duration_s: f64,
    /// The stretch's distance, in metres.
    pub distance_m: f64,
}

/// One measured value beside the band it is read against.
#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    /// What was measured.
    pub what: String,
    /// The band it is read against.
    pub range: String,
    /// The measurement.
    pub actual: String,
    /// Where the measurement sits against the band.
    pub position: Position,
    /// A note the measurement earned, when it earned one.
    pub note: Option<String>,
    /// Where the band comes from.
    pub cite: String,
}

/// A run's classification.
#[derive(Clone, Debug, PartialEq)]
pub struct Classification {
    /// The rule that decided it.
    pub rule: RuleId,
    /// The role it was given.
    pub role: RunRole,
    /// The finer reading inside the role.
    pub sublabel: Option<String>,
    /// The reading beside the role, when the run carries one.
    pub reading: Option<Reading>,
    /// How much the evidence supports it.
    pub confidence: Confidence,
    /// The sentences that say why.
    pub evidence: Vec<String>,
    /// The stretches that carry the hard work.
    pub marks: Vec<Mark>,
    /// The measurements, beside their bands.
    pub checks: Vec<Check>,
    /// The run looked like a race and was not declared as one.
    pub undeclared_race: Option<UndeclaredRace>,
}

/// Decide what a run was.
///
/// The cascade is tried in order and the first rule that matches decides.
/// The order is the contract: a rule that is moved changes what a run is.
///
/// Around the cascade sit the two facts the caller passes in: the
/// **declared race** and the **window's median steady pace**. A race is a
/// race when it was declared; a run that only looks like one falls through
/// to the rules below and says so. A run that was at least 45 s/km quicker
/// than the window's median steady pace carries that reading beside its
/// role.
pub fn classify(facts: &RunFacts, context: &ClassifyContext) -> Classification {
    let declared = is_declared_race(facts, context);
    // A run the athlete marked by hand was declared by the athlete, so it is
    // never part of the blind spot.
    let look = if declared || facts.override_role.is_some() {
        None
    } else {
        looks_like_race(facts, context)
    };
    let mut classification = decide(facts, context, declared);

    if let Some(reading) = faster_reading(facts, classification.role, context) {
        classification.evidence.push(faster_line(reading));
        classification.reading = Some(reading);
    }
    if let Some(look) = look {
        classification.evidence.push(undeclared_race_line(look));
        classification.undeclared_race = Some(look);
    }
    classification
}

/// The cascade: the first rule that matches decides.
fn decide(facts: &RunFacts, context: &ClassifyContext, declared: bool) -> Classification {
    // 1. The athlete's own marking. Nothing else is consulted.
    if let Some(role) = facts.override_role {
        let mut evidence = vec![say("statement.classifier.evidence.marked", &[])];
        evidence.push(facts_line(facts, context));
        let mut checks = Vec::new();
        if role == RunRole::Easy {
            checks = easy_checks(facts, context, false);
        }
        return Classification {
            rule: RuleId::Marked,
            role,
            sublabel: Some(say("statement.classifier.sublabel.marked", &[])),
            reading: None,
            confidence: Confidence::High,
            evidence,
            marks: Vec::new(),
            checks,
            undeclared_race: None,
        };
    }

    let pace = pace_of(facts);
    let share = heart_rate_share(facts, context);

    // 2. A race: the race the athlete declared.
    //
    // A race is a race when it was declared. A run that only looks like one
    // — a standard distance at race pace or race effort — is not a race: it
    // falls through to the rules below, and the decision says so.
    if declared {
        if let Some(declared_race) = context.declared_race {
            let name = standard_distance(facts.distance_m)
                .map(distance_name)
                .map(str::to_string)
                .unwrap_or_else(|| {
                    units::render_distance(Some(declared_race.distance_m)).unwrap_or_default()
                });
            let mut evidence = vec![say(
                "statement.classifier.evidence.race.declared",
                &[
                    (
                        "distance",
                        &units::render_distance(Some(declared_race.distance_m)).unwrap_or_default(),
                    ),
                    ("date", &declared_race.date.to_iso()),
                ],
            )];
            evidence.push(facts_line(facts, context));
            evidence.push(heart_rate_line(facts, context));
            return Classification {
                rule: RuleId::Race,
                role: RunRole::Race,
                sublabel: Some(name),
                reading: None,
                confidence: Confidence::High,
                evidence,
                marks: Vec::new(),
                checks: Vec::new(),
                undeclared_race: None,
            };
        }
    }

    // 3. A hard step in the watch's own workout.
    let threshold_cap = threshold_slow_pace(context).map(|pace| pace * 1.05);
    let hard_steps: Vec<&Lap> = facts
        .laps
        .iter()
        .filter(|lap| {
            lap.step.as_ref().is_some_and(|step| {
                (hard_notes(&step.text)
                    || step
                        .target_pace_s_per_km
                        .is_some_and(|target| threshold_cap.is_some_and(|cap| target <= cap)))
                    && lap.distance_m >= 100.0
                    && lap.duration_s >= 30.0
                    && !matches!(
                        step.intensity,
                        StepIntensity::Recovery | StepIntensity::Warmup | StepIntensity::Cooldown
                    )
            })
        })
        .collect();

    if !hard_steps.is_empty() {
        let work_s: f64 = hard_steps.iter().map(|lap| lap.duration_s).sum();
        let work_m: f64 = hard_steps.iter().map(|lap| lap.distance_m).sum();
        let work_pace = if work_m > 0.0 {
            work_s / (work_m / 1000.0)
        } else {
            f64::NAN
        };
        let name = facts.name.to_lowercase();
        let notes = hard_steps
            .iter()
            .filter_map(|lap| lap.step.as_ref())
            .map(|step| step.text.to_lowercase())
            .collect::<Vec<String>>()
            .join(" ");
        let hills = name.contains("hill") || notes.contains("uphill");
        let time_trial = name.contains("time trial") || notes.contains("time trial");
        let mixed = name.contains("superset");
        let marks: Vec<Mark> = hard_steps
            .iter()
            .map(|lap| Mark {
                kind: if hills || mixed {
                    MarkKind::Quality
                } else {
                    MarkKind::Lt
                },
                start_s: lap.start_s,
                end_s: lap.start_s + lap.duration_s,
                duration_s: lap.duration_s,
                distance_m: lap.distance_m,
            })
            .collect();

        if is_long(facts, context) && !hills && !time_trial && !mixed && hard_steps.len() <= 2 {
            let mut evidence = vec![long_why(facts, context)];
            evidence.push(say(
                "statement.classifier.evidence.steps.block",
                &[
                    (
                        "distance",
                        &units::render_distance(Some(work_m)).unwrap_or_default(),
                    ),
                    (
                        "duration",
                        &units::render_duration(Some(work_s)).unwrap_or_default(),
                    ),
                    (
                        "pace",
                        &units::render_pace(Some(work_pace)).unwrap_or_default(),
                    ),
                ],
            ));
            evidence.push(heart_rate_line(facts, context));
            return Classification {
                rule: RuleId::WorkoutSteps,
                role: RunRole::Long,
                sublabel: Some(say("statement.classifier.sublabel.steady_block", &[])),
                reading: None,
                confidence: Confidence::High,
                evidence,
                marks,
                checks: Vec::new(),
                undeclared_race: None,
            };
        }

        let sublabel = if hills {
            "statement.classifier.sublabel.hills"
        } else if time_trial {
            "statement.classifier.sublabel.time_trial"
        } else if mixed {
            "statement.classifier.sublabel.mixed"
        } else if work_s >= 15.0 * 60.0 && hard_steps.len() <= 3 {
            "statement.classifier.sublabel.tempo"
        } else {
            "statement.classifier.sublabel.structured"
        };
        let mut evidence = vec![say(
            "statement.classifier.evidence.steps",
            &[
                ("count", &hard_steps.len().to_string()),
                (
                    "distance",
                    &units::render_distance(Some(work_m)).unwrap_or_default(),
                ),
                (
                    "duration",
                    &units::render_duration(Some(work_s)).unwrap_or_default(),
                ),
                (
                    "pace",
                    &units::render_pace(Some(work_pace)).unwrap_or_default(),
                ),
            ],
        )];
        evidence.push(say("statement.classifier.evidence.steps.source", &[]));
        evidence.push(heart_rate_line(facts, context));
        return Classification {
            rule: RuleId::WorkoutSteps,
            role: RunRole::Quality,
            sublabel: Some(say(sublabel, &[])),
            reading: None,
            confidence: Confidence::High,
            evidence,
            marks,
            checks: Vec::new(),
            undeclared_race: None,
        };
    }

    // 4 and 5. The physiology: the VO2max efforts and the threshold blocks.
    if context.ladder.is_some() {
        let vo2_cap = vo2_band(context).map(|band| band.slow_s_per_km * 1.03);
        let threshold_cap = threshold_slow_pace(context).map(|pace| pace * 1.05);

        // 4. Three or more efforts at or inside the VO2max pace.
        let vo2_laps: Vec<&Lap> = facts
            .laps
            .iter()
            .filter(|lap| {
                lap.distance_m > 0.0
                    && (90.0..=380.0).contains(&lap.duration_s)
                    && vo2_cap.is_some_and(|cap| lap_pace(lap) <= cap)
                    && !matches!(
                        lap.step.as_ref().map(|step| step.intensity),
                        Some(StepIntensity::Rest) | Some(StepIntensity::Recovery)
                    )
            })
            .collect();
        let via_laps = vo2_laps.len() >= 3;
        let vo2_segments: Vec<Segment> = if via_laps {
            vo2_laps.iter().map(|lap| segment_of(lap)).collect()
        } else {
            segments(
                &rolling_pace(&facts.samples, 30.0),
                |point| vo2_cap.is_some_and(|cap| point.pace <= cap),
                100.0,
                10.0,
                380.0,
            )
        };

        if vo2_segments.len() >= 3 {
            let work_s: f64 = vo2_segments.iter().map(|segment| segment.duration_s).sum();
            let work_m: f64 = vo2_segments.iter().map(|segment| segment.distance_m).sum();
            let work_pace = if work_m > 0.0 {
                work_s / (work_m / 1000.0)
            } else {
                f64::NAN
            };
            let mut evidence = vec![say(
                "statement.classifier.evidence.vo2",
                &[
                    ("count", &vo2_segments.len().to_string()),
                    (
                        "pace",
                        &units::render_pace(Some(work_pace)).unwrap_or_default(),
                    ),
                    (
                        "band",
                        &vo2_band(context)
                            .and_then(|band| band.render())
                            .unwrap_or_default(),
                    ),
                ],
            )];
            evidence.push(say(
                if via_laps {
                    "statement.classifier.evidence.vo2.laps"
                } else {
                    "statement.classifier.evidence.vo2.rolling"
                },
                &[],
            ));
            evidence.push(heart_rate_line(facts, context));
            let checks = vo2_band(context)
                .map(|band| {
                    vec![Check {
                        what: say(
                            "statement.classifier.check.vo2",
                            &[("count", &vo2_segments.len().to_string())],
                        ),
                        range: band.render().unwrap_or_default(),
                        actual: units::render_pace(Some(work_pace)).unwrap_or_default(),
                        position: position(
                            work_pace,
                            band.fast_s_per_km,
                            band.slow_s_per_km,
                            Position::Faster,
                            Position::Slower,
                        ),
                        note: None,
                        cite: vo2_cite(),
                    }]
                })
                .unwrap_or_default();
            return Classification {
                rule: RuleId::Vo2,
                role: RunRole::Quality,
                sublabel: Some(say("statement.classifier.sublabel.vo2", &[])),
                reading: None,
                confidence: if via_laps {
                    Confidence::High
                } else {
                    Confidence::Medium
                },
                evidence,
                marks: vo2_segments
                    .iter()
                    .map(|segment| Mark {
                        kind: MarkKind::Quality,
                        start_s: segment.start_s,
                        end_s: segment.end_s,
                        duration_s: segment.duration_s,
                        distance_m: segment.distance_m,
                    })
                    .collect(),
                checks,
                undeclared_race: None,
            };
        }

        // 5. The threshold: the laps where they are, the rolling pace where
        // they are not.
        let threshold_laps = lap_blocks(
            &facts.laps,
            |lap| {
                lap.distance_m > 0.0
                    && threshold_cap.is_some_and(|cap| lap_pace(lap) <= cap)
                    && !matches!(
                        lap.step.as_ref().map(|step| step.intensity),
                        Some(StepIntensity::Rest) | Some(StepIntensity::Recovery)
                    )
            },
            5.0 * 60.0,
        );
        let threshold_segments: Vec<Segment> = if !threshold_laps.is_empty() {
            threshold_laps
        } else {
            segments(
                &rolling_pace(&facts.samples, 60.0),
                |point| threshold_cap.is_some_and(|cap| point.pace <= cap),
                5.0 * 60.0,
                30.0,
                f64::INFINITY,
            )
        };
        let threshold_s: f64 = threshold_segments
            .iter()
            .map(|segment| segment.duration_s)
            .sum();
        let threshold_m: f64 = threshold_segments
            .iter()
            .map(|segment| segment.distance_m)
            .sum();

        // A long run that finishes with such a block is a long run.
        if is_long(facts, context) {
            let late_from = facts.distance_m * (2.0 / 3.0);
            let late: Vec<&Segment> = threshold_segments
                .iter()
                .filter(|segment| segment.start_distance_m + segment.distance_m >= late_from)
                .collect();
            let late_m: f64 = late.iter().map(|segment| segment.distance_m).sum();
            if late_m >= 3200.0 {
                let late_s: f64 = late.iter().map(|segment| segment.duration_s).sum();
                let late_pace = if late_m > 0.0 {
                    late_s / (late_m / 1000.0)
                } else {
                    f64::NAN
                };
                let mut evidence = vec![long_why(facts, context)];
                evidence.push(say(
                    "statement.classifier.evidence.progression",
                    &[
                        (
                            "distance",
                            &units::render_distance(Some(late_m)).unwrap_or_default(),
                        ),
                        (
                            "pace",
                            &units::render_pace(Some(late_pace)).unwrap_or_default(),
                        ),
                    ],
                ));
                evidence.push(heart_rate_line(facts, context));
                return Classification {
                    rule: RuleId::Lt,
                    role: RunRole::Long,
                    sublabel: Some(say("statement.classifier.sublabel.progression", &[])),
                    reading: None,
                    confidence: Confidence::Medium,
                    evidence,
                    marks: late
                        .iter()
                        .map(|segment| Mark {
                            kind: MarkKind::Lt,
                            start_s: segment.start_s,
                            end_s: segment.end_s,
                            duration_s: segment.duration_s,
                            distance_m: segment.distance_m,
                        })
                        .collect(),
                    checks: Vec::new(),
                    undeclared_race: None,
                };
            }
        }

        if threshold_s >= 15.0 * 60.0 {
            let threshold_pace = if threshold_m > 0.0 {
                threshold_s / (threshold_m / 1000.0)
            } else {
                f64::NAN
            };
            let mut evidence = vec![say(
                "statement.classifier.evidence.lt",
                &[
                    (
                        "duration",
                        &units::render_duration(Some(threshold_s)).unwrap_or_default(),
                    ),
                    (
                        "pace",
                        &units::render_pace(Some(threshold_pace)).unwrap_or_default(),
                    ),
                    ("count", &threshold_segments.len().to_string()),
                ],
            )];
            if let Some(band) = threshold_band(context) {
                evidence.push(say(
                    "statement.classifier.evidence.lt.band",
                    &[
                        ("band", &band.render().unwrap_or_default()),
                        (
                            "tolerance",
                            &units::render_pace(Some(band.slow_s_per_km * 1.05))
                                .unwrap_or_default(),
                        ),
                    ],
                ));
            }
            evidence.push(heart_rate_line(facts, context));
            let checks = threshold_band(context)
                .map(|band| {
                    vec![Check {
                        what: say(
                            "statement.classifier.check.lt",
                            &[("count", &threshold_segments.len().to_string())],
                        ),
                        range: band.render().unwrap_or_default(),
                        actual: units::render_pace(Some(threshold_pace)).unwrap_or_default(),
                        position: position(
                            threshold_pace,
                            band.fast_s_per_km,
                            band.slow_s_per_km,
                            Position::Faster,
                            Position::Slower,
                        ),
                        note: (threshold_pace > band.slow_s_per_km
                            && threshold_pace <= band.slow_s_per_km * 1.05)
                            .then(|| say("statement.classifier.check.lt.tolerance", &[])),
                        cite: threshold_cite(),
                    }]
                })
                .unwrap_or_default();
            return Classification {
                rule: RuleId::Lt,
                role: RunRole::Quality,
                sublabel: Some(say("statement.classifier.sublabel.lt", &[])),
                reading: None,
                confidence: Confidence::High,
                evidence,
                marks: threshold_segments
                    .iter()
                    .map(|segment| Mark {
                        kind: MarkKind::Lt,
                        start_s: segment.start_s,
                        end_s: segment.end_s,
                        duration_s: segment.duration_s,
                        distance_m: segment.distance_m,
                    })
                    .collect(),
                checks,
                undeclared_race: None,
            };
        }
    }

    // 6. The long run.
    if is_long(facts, context) {
        let mut evidence = vec![long_why(facts, context)];
        evidence.push(say(
            "statement.classifier.evidence.pace",
            &[("pace", &units::render_pace(Some(pace)).unwrap_or_default())],
        ));
        evidence.push(heart_rate_line(facts, context));
        return Classification {
            rule: RuleId::Long,
            role: RunRole::Long,
            sublabel: None,
            reading: None,
            confidence: Confidence::High,
            evidence,
            marks: Vec::new(),
            checks: long_checks(facts, context),
            undeclared_race: None,
        };
    }

    // 7. Easy, with strides.
    if let Some(cap) = vo2_band(context).map(|band| band.slow_s_per_km) {
        let bursts = segments(
            &rolling_pace(&facts.samples, 6.0),
            |point| point.pace <= cap,
            8.0,
            3.0,
            60.0,
        );
        if bursts.len() >= 4 {
            let mut evidence = vec![say(
                "statement.classifier.evidence.strides",
                &[("count", &bursts.len().to_string())],
            )];
            evidence.push(say(
                "statement.classifier.evidence.strides.overall",
                &[("pace", &units::render_pace(Some(pace)).unwrap_or_default())],
            ));
            evidence.push(heart_rate_line(facts, context));
            return Classification {
                rule: RuleId::Strides,
                role: RunRole::Easy,
                sublabel: Some(say("statement.classifier.sublabel.strides", &[])),
                reading: None,
                confidence: Confidence::Medium,
                evidence,
                marks: bursts
                    .iter()
                    .map(|segment| Mark {
                        kind: MarkKind::Stride,
                        start_s: segment.start_s,
                        end_s: segment.end_s,
                        duration_s: segment.duration_s,
                        distance_m: segment.distance_m,
                    })
                    .collect(),
                checks: easy_checks(facts, context, false),
                undeclared_race: None,
            };
        }
    }

    // 8. Easy — and the recovery reading inside it.
    let recovery = recovery_reading(facts, context);
    let mut evidence = vec![say(
        "statement.classifier.evidence.pace",
        &[("pace", &units::render_pace(Some(pace)).unwrap_or_default())],
    )];
    evidence.push(heart_rate_line(facts, context));
    Classification {
        rule: RuleId::Easy,
        role: RunRole::Easy,
        sublabel: recovery.then(|| say("statement.classifier.sublabel.recovery", &[])),
        reading: None,
        confidence: if share.is_none() {
            Confidence::Low
        } else {
            Confidence::High
        },
        evidence,
        marks: Vec::new(),
        checks: easy_checks(facts, context, recovery),
        undeclared_race: None,
    }
}

/// Whether the run is the race the athlete declared.
///
/// A race is a race when it was declared: the same distance, within a small
/// tolerance, on the declared day.
fn is_declared_race(facts: &RunFacts, context: &ClassifyContext) -> bool {
    let Some(declared) = context.declared_race else {
        return false;
    };
    if declared.distance_m <= 0.0 {
        return false;
    }
    let Some(date) = facts.date else {
        return false;
    };
    if date != declared.date {
        return false;
    }
    (facts.distance_m - declared.distance_m).abs() / declared.distance_m <= DECLARED_RACE_TOLERANCE
}

/// Whether the run looks like a race: a standard distance at race pace or race effort.
///
/// This is the blind spot the reference names: many older runs were never
/// marked, so a race among them is counted as a steady run.
fn looks_like_race(facts: &RunFacts, context: &ClassifyContext) -> Option<UndeclaredRace> {
    let distance = standard_distance(facts.distance_m)?;
    let equivalent = equivalent_pace(context, distance)?;
    let pace = pace_of(facts);
    if !pace.is_finite() {
        return None;
    }
    let fast_enough = pace <= equivalent * 1.05;
    let hard_enough = heart_rate_share(facts, context) >= Some(0.85);
    if !(fast_enough || hard_enough) {
        return None;
    }
    Some(UndeclaredRace {
        distance_m: distance,
        pace_s: pace,
    })
}

/// The faster-run reading.
///
/// The reading is read against the window's median steady pace, and only the
/// runs the steady measure measures carry it: the steady measure leaves out
/// races and quality sessions, so neither is read against the usual steady
/// pace.
fn faster_reading(facts: &RunFacts, role: RunRole, context: &ClassifyContext) -> Option<Reading> {
    let median = context.median_steady_pace_s?;
    if !median.is_finite() || median <= 0.0 {
        return None;
    }
    if matches!(role, RunRole::Race | RunRole::Quality) {
        return None;
    }
    if facts.distance_m <= 0.0 || facts.moving_s <= 0.0 {
        return None;
    }
    let pace = pace_of(facts);
    if !pace.is_finite() {
        return None;
    }
    let delta = median - pace;
    if delta < FASTER_DELTA_S {
        return None;
    }
    Some(Reading::Faster {
        pace_s: pace,
        median_steady_pace_s: median,
        delta_s: delta,
    })
}

/// The sentence the faster-run reading says.
fn faster_line(reading: Reading) -> String {
    let Reading::Faster {
        pace_s: _,
        median_steady_pace_s,
        delta_s,
    } = reading;
    say(
        "statement.classifier.evidence.faster",
        &[
            ("delta", &units::format_decimal(delta_s, 0)),
            (
                "pace",
                &units::render_pace(Some(median_steady_pace_s)).unwrap_or_default(),
            ),
        ],
    )
}

/// The sentence that says a run looked like a race and was not declared as one.
fn undeclared_race_line(look: UndeclaredRace) -> String {
    say(
        "statement.classifier.evidence.undeclared_race",
        &[
            ("race", distance_name(look.distance_m)),
            (
                "pace",
                &units::render_pace(Some(look.pace_s)).unwrap_or_default(),
            ),
        ],
    )
}

/// Whether the run is the week's long run.
fn is_long(facts: &RunFacts, context: &ClassifyContext) -> bool {
    if facts.moving_s >= 75.0 * 60.0 {
        return true;
    }
    context.week_runs >= 2
        && facts.distance_m >= context.week_longest_m
        && context.week_distance_m > 0.0
        && facts.distance_m / context.week_distance_m >= 0.25
        && facts.moving_s >= 60.0 * 60.0
}

/// The sentence that says why the run is the long run.
fn long_why(facts: &RunFacts, context: &ClassifyContext) -> String {
    if facts.moving_s >= 75.0 * 60.0 {
        return say(
            "statement.classifier.evidence.long.time",
            &[(
                "duration",
                &units::render_duration(Some(facts.moving_s)).unwrap_or_default(),
            )],
        );
    }
    let id = if context.week_complete {
        "statement.classifier.evidence.long.week"
    } else {
        "statement.classifier.evidence.long.week.so.far"
    };
    say(
        id,
        &[
            (
                "share",
                &units::format_decimal(facts.distance_m / context.week_distance_m * 100.0, 0),
            ),
            (
                "duration",
                &units::render_duration(Some(facts.moving_s)).unwrap_or_default(),
            ),
        ],
    )
}

/// The easy band's check, and the recovery band's.
fn easy_checks(facts: &RunFacts, context: &ClassifyContext, recovery: bool) -> Vec<Check> {
    let Some(avg) = facts.avg_heart_rate_bpm else {
        return Vec::new();
    };
    let Some((band, rule)) = band_of(
        context,
        if recovery {
            RungKind::Recovery
        } else {
            RungKind::GeneralAerobic
        },
    ) else {
        return Vec::new();
    };
    let (what, range) = if recovery {
        (
            say("statement.classifier.check.recovery", &[]),
            say(
                "statement.classifier.check.recovery.range",
                &[("hi", &band_ceiling(band))],
            ),
        )
    } else {
        (
            say("statement.classifier.check.easy", &[]),
            say(
                "statement.classifier.check.easy.range",
                &[
                    ("lo", &band_edge(band, Edge::Low)),
                    ("hi", &band_edge(band, Edge::High)),
                    ("lo_pct", &band_share(band, Edge::Low)),
                    ("hi_pct", &band_share(band, Edge::High)),
                ],
            ),
        )
    };
    let position = match band {
        HeartRateBand::Range {
            from_bpm, to_bpm, ..
        } => {
            if avg < from_bpm {
                Position::Below
            } else if avg > to_bpm {
                Position::Above
            } else {
                Position::Inside
            }
        }
        HeartRateBand::Below { below_bpm, .. } => {
            if avg < below_bpm {
                Position::Inside
            } else {
                Position::Above
            }
        }
    };
    let note = if matches!(band, HeartRateBand::Range { .. }) {
        let share_above = moving_share_above(facts, band);
        if share_above >= Some(0.12) {
            Some(say(
                "statement.classifier.check.easy.above",
                &[
                    (
                        "share",
                        &units::format_decimal(share_above.unwrap_or(0.0) * 100.0, 0),
                    ),
                    ("hi", &band_edge(band, Edge::High)),
                ],
            ))
        } else {
            None
        }
    } else {
        None
    };
    vec![Check {
        what,
        range,
        actual: units::render_heart_rate(Some(avg)).unwrap_or_default(),
        position,
        note,
        cite: rule.citation.to_string(),
    }]
}

/// The long run's own check.
fn long_checks(facts: &RunFacts, context: &ClassifyContext) -> Vec<Check> {
    let Some(avg) = facts.avg_heart_rate_bpm else {
        return Vec::new();
    };
    let Some((band, rule)) = band_of(context, RungKind::LongRun) else {
        return Vec::new();
    };
    let HeartRateBand::Range {
        from_bpm, to_bpm, ..
    } = band
    else {
        return Vec::new();
    };
    vec![Check {
        what: say("statement.classifier.check.long", &[]),
        range: say(
            "statement.classifier.check.easy.range",
            &[
                ("lo", &band_edge(band, Edge::Low)),
                ("hi", &band_edge(band, Edge::High)),
                ("lo_pct", &band_share(band, Edge::Low)),
                ("hi_pct", &band_share(band, Edge::High)),
            ],
        ),
        actual: units::render_heart_rate(Some(avg)).unwrap_or_default(),
        position: if avg < from_bpm {
            Position::Below
        } else if avg > to_bpm {
            Position::Above
        } else {
            Position::Inside
        },
        note: None,
        cite: rule.citation.to_string(),
    }]
}

/// Whether the run was mostly easier than the recovery band.
fn recovery_reading(facts: &RunFacts, context: &ClassifyContext) -> bool {
    let Some((band, _rule)) = band_of(context, RungKind::Recovery) else {
        return false;
    };
    let HeartRateBand::Below { below_bpm, .. } = band else {
        return false;
    };
    let points = rolling_pace(&facts.samples, 30.0);
    let share = heart_rate_share_of(&points, |hr| hr < below_bpm);
    share.is_some_and(|value| value >= 0.85) && facts.moving_s <= 50.0 * 60.0
}

/// The share of the moving time above the band.
fn moving_share_above(facts: &RunFacts, band: HeartRateBand) -> Option<f64> {
    let HeartRateBand::Range { to_bpm, .. } = band else {
        return None;
    };
    let points = rolling_pace(&facts.samples, 30.0);
    heart_rate_share_of(&points, |hr| hr > to_bpm)
}

/// The share of the moving time under a predicate.
fn heart_rate_share_of(points: &[Point], predicate: impl Fn(f64) -> bool) -> Option<f64> {
    let mut yes = 0.0;
    let mut all = 0.0;
    for point in points {
        let Some(hr) = point.heart_rate_bpm else {
            continue;
        };
        if !point.pace.is_finite() {
            continue;
        }
        all += point.weight_s;
        if predicate(hr) {
            yes += point.weight_s;
        }
    }
    if all > 60.0 {
        Some(yes / all)
    } else {
        None
    }
}

/// The run's average heart rate as a share of the maximum.
fn heart_rate_share(facts: &RunFacts, context: &ClassifyContext) -> Option<f64> {
    let max = context.max_heart_rate?;
    let avg = facts.avg_heart_rate_bpm?;
    if max <= 0.0 {
        return None;
    }
    Some(avg / max)
}

/// The line that says what the run was.
fn facts_line(facts: &RunFacts, context: &ClassifyContext) -> String {
    let pace = pace_of(facts);
    let distance = units::render_distance(Some(facts.distance_m)).unwrap_or_default();
    let pace = units::render_pace(Some(pace)).unwrap_or_default();
    match (facts.avg_heart_rate_bpm, heart_rate_share(facts, context)) {
        (Some(avg), Some(share)) => say(
            "statement.classifier.evidence.facts.hr",
            &[
                ("distance", &distance),
                ("pace", &pace),
                (
                    "hr",
                    &units::render_heart_rate(Some(avg)).unwrap_or_default(),
                ),
                ("share", &units::format_decimal(share * 100.0, 0)),
            ],
        ),
        _ => say(
            "statement.classifier.evidence.facts",
            &[("distance", &distance), ("pace", &pace)],
        ),
    }
}

/// The line that says what the heart rate was.
fn heart_rate_line(facts: &RunFacts, context: &ClassifyContext) -> String {
    match (facts.avg_heart_rate_bpm, heart_rate_share(facts, context)) {
        (Some(avg), Some(share)) => say(
            "statement.classifier.evidence.hr",
            &[
                (
                    "hr",
                    &units::render_heart_rate(Some(avg)).unwrap_or_default(),
                ),
                ("share", &units::format_decimal(share * 100.0, 0)),
            ],
        ),
        _ => say("statement.classifier.evidence.hr.none", &[]),
    }
}

/// The run's pace, in seconds per kilometre.
fn pace_of(facts: &RunFacts) -> f64 {
    if facts.distance_m > 0.0 {
        facts.moving_s / (facts.distance_m / 1000.0)
    } else {
        f64::NAN
    }
}

/// A lap's pace, in seconds per kilometre.
fn lap_pace(lap: &Lap) -> f64 {
    if lap.distance_m > 0.0 {
        lap.duration_s / (lap.distance_m / 1000.0)
    } else {
        f64::NAN
    }
}

/// The distance a run may be and still be a race at.
fn standard_distance(distance_m: f64) -> Option<f64> {
    RACE_DISTANCES
        .iter()
        .copied()
        .find(|known| (distance_m - known).abs() / known <= RACE_TOLERANCE)
}

/// The name of a race distance.
fn distance_name(distance_m: f64) -> &'static str {
    if (distance_m - vo2::FIVE_K).abs() < 1.0 {
        "5K"
    } else if (distance_m - vo2::TEN_K).abs() < 1.0 {
        "10K"
    } else if (distance_m - vo2::FIFTEEN_K).abs() < 1.0 {
        "15K"
    } else if (distance_m - vo2::TEN_MILE).abs() < 1.0 {
        "10 mi"
    } else if (distance_m - vo2::HALF_MARATHON).abs() < 1.0 {
        "HM"
    } else {
        "Marathon"
    }
}

/// The equivalent pace for a distance, in seconds per kilometre.
fn equivalent_pace(context: &ClassifyContext, distance_m: f64) -> Option<f64> {
    let ladder = context.ladder.as_ref()?;
    ladder
        .equivalents
        .iter()
        .find(|equivalent| (equivalent.distance_m - distance_m).abs() < 1.0)
        .and_then(|equivalent| equivalent.riegel_pace_s_per_km())
}

/// The threshold band, as the ladder states it.
fn threshold_band(context: &ClassifyContext) -> Option<PaceBand> {
    let ladder = context.ladder.as_ref()?;
    ladder
        .rungs
        .iter()
        .find(|rung| rung.kind == RungKind::LactateThreshold)
        .and_then(|rung| rung.pace.band())
}

/// The slow edge of the threshold band: the pace at or faster than which a
/// stretch counts as threshold.
fn threshold_slow_pace(context: &ClassifyContext) -> Option<f64> {
    threshold_band(context).map(|band| band.slow_s_per_km)
}

/// Where the threshold band comes from.
fn threshold_cite() -> String {
    crate::training_paces::RULE_THRESHOLD.citation.to_string()
}

/// The VO2max band: the 3K-to-5K race pace, as the rule states it.
fn vo2_band(context: &ClassifyContext) -> Option<PaceBand> {
    let ladder = context.ladder.as_ref()?;
    let race = ladder.race.as_ref()?;
    let three = vo2::riegel_time(race.time_s, race.distance_m, THREE_K)?;
    let five = vo2::riegel_time(race.time_s, race.distance_m, FIVE_K)?;
    let three_pace = three / (THREE_K / 1000.0);
    let five_pace = five / (FIVE_K / 1000.0);
    Some(PaceBand::between(three_pace, five_pace))
}

/// Where the VO2max band comes from.
fn vo2_cite() -> String {
    crate::training_paces::RULE_VO2MAX.citation.to_string()
}

/// The heart-rate band of a rung, and the rule it comes from.
fn band_of(context: &ClassifyContext, kind: RungKind) -> Option<(HeartRateBand, Rule)> {
    let ladder = context.ladder.as_ref()?;
    let rung = ladder.rungs.iter().find(|rung| rung.kind == kind)?;
    Some((rung.heart_rate.band()?, rung.rule))
}

/// The edge of a band, as the surface prints it.
fn band_edge(band: HeartRateBand, edge: Edge) -> String {
    match band {
        HeartRateBand::Range {
            from_bpm, to_bpm, ..
        } => {
            let value = match edge {
                Edge::Low => from_bpm,
                Edge::High => to_bpm,
            };
            units::render_heart_rate(Some(value)).unwrap_or_default()
        }
        HeartRateBand::Below { below_bpm, .. } => {
            units::render_heart_rate(Some(below_bpm)).unwrap_or_default()
        }
    }
}

/// The share of the maximum a band's edge stands for.
///
/// The band is a share of the athlete's maximum heart rate, so the edge's
/// share is that edge read against the maximum the band was computed on.
fn band_share(band: HeartRateBand, edge: Edge) -> String {
    let (value, max_hr) = match band {
        HeartRateBand::Range {
            from_bpm,
            to_bpm,
            basis,
        } => (
            match edge {
                Edge::Low => from_bpm,
                Edge::High => to_bpm,
            },
            basis_max_hr(&basis),
        ),
        HeartRateBand::Below { below_bpm, basis } => (below_bpm, basis_max_hr(&basis)),
    };
    match max_hr {
        Some(max_hr) if max_hr > 0.0 => units::format_decimal(value / max_hr * 100.0, 0),
        _ => units::format_decimal(value, 0),
    }
}

/// The maximum heart rate a band was computed on.
fn basis_max_hr(basis: &BandBasis) -> Option<f64> {
    match basis {
        BandBasis::MaxHeartRate { max_hr } => Some(*max_hr),
        BandBasis::Reserve { max_hr, .. } => Some(*max_hr),
    }
}

/// The ceiling of a band, as the surface prints it.
fn band_ceiling(band: HeartRateBand) -> String {
    match band {
        HeartRateBand::Below { below_bpm, .. } => {
            units::render_heart_rate(Some(below_bpm)).unwrap_or_default()
        }
        HeartRateBand::Range { to_bpm, .. } => {
            units::render_heart_rate(Some(to_bpm)).unwrap_or_default()
        }
    }
}

/// Which edge of a band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edge {
    /// The band's lower edge.
    Low,
    /// The band's upper edge.
    High,
}

/// Whether the step's own text names hard work.
fn hard_notes(text: &str) -> bool {
    let notes = text.to_lowercase();
    [
        "uphill",
        "fast as you can",
        "still run hard",
        "race goal",
        "time trial",
        "best effort",
        "tempo",
        "threshold",
        "interval",
    ]
    .iter()
    .any(|needle| notes.contains(needle))
}

/// Where a measured value sits against a band.
fn position(
    value: f64,
    fast: f64,
    slow: f64,
    when_faster: Position,
    when_slower: Position,
) -> Position {
    if value < fast {
        when_faster
    } else if value > slow {
        when_slower
    } else {
        Position::Inside
    }
}

/// One point of a rolling pace.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// Seconds from the start of the run.
    pub elapsed_s: f64,
    /// The cumulative distance, in metres.
    pub distance_m: f64,
    /// The pace over the window, in seconds per kilometre. `NaN` when the
    /// window was too short or the athlete was not moving.
    pub pace: f64,
    /// The heart rate. `None` = no reading.
    pub heart_rate_bpm: Option<f64>,
    /// The seconds this point owns.
    pub weight_s: f64,
}

/// One stretch of a run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    /// Seconds from the start of the run.
    pub start_s: f64,
    /// Seconds from the start of the run, at the end of the stretch.
    pub end_s: f64,
    /// The stretch's duration, in seconds.
    pub duration_s: f64,
    /// The stretch's distance, in metres.
    pub distance_m: f64,
    /// The distance at the start of the stretch, in metres.
    pub start_distance_m: f64,
}

/// The rolling pace over a window, in seconds per kilometre.
///
/// A window that is too short, or a stretch the athlete was not moving
/// through, has no pace: the point carries `NaN`, and the measures that
/// read pace skip it.
///
/// **This is the rig's own rolling pace**, and it is shared: the
/// classifier's rules read it, and the measure engine's steady rule reads
/// the same points, so the two cannot disagree about where a stretch was.
pub fn rolling_pace(samples: &[Sample], window_s: f64) -> Vec<Point> {
    let kept: Vec<&Sample> = samples
        .iter()
        .filter(|sample| sample.distance_m.is_some())
        .collect();
    let mut points = Vec::with_capacity(kept.len());
    let mut first = 0usize;
    for index in 0..kept.len() {
        while first < index && kept[index].elapsed_s - kept[first].elapsed_s > window_s {
            first += 1;
        }
        let weight_s = if index == 0 {
            0.0
        } else {
            (kept[index].elapsed_s - kept[index - 1].elapsed_s).min(5.0)
        };
        let span = kept[index].elapsed_s - kept[first].elapsed_s;
        let travelled =
            kept[index].distance_m.unwrap_or(0.0) - kept[first].distance_m.unwrap_or(0.0);
        let pace = if span >= window_s * 0.5 && travelled / span > MOVING_MS {
            span / (travelled / 1000.0)
        } else {
            f64::NAN
        };
        points.push(Point {
            elapsed_s: kept[index].elapsed_s,
            distance_m: kept[index].distance_m.unwrap_or(0.0),
            pace,
            heart_rate_bpm: kept[index].heart_rate_bpm,
            weight_s,
        });
    }
    points
}

/// The stretches where the condition holds.
///
/// A stretch is closed when the condition stops holding for longer than the
/// gap, and a stretch longer than `max_duration_s` is not a stretch at all.
///
/// **This is the rig's own reading of a stretch**, and it is shared: the
/// classifier's rules read it, and the measure engine's steady rule reads
/// the same stretches, so the two cannot disagree about where a stretch
/// was.
pub fn segments(
    points: &[Point],
    inside: impl Fn(&Point) -> bool,
    min_duration_s: f64,
    max_gap_s: f64,
    max_duration_s: f64,
) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    let mut last = 0usize;
    for index in 0..points.len() {
        if !inside(&points[index]) {
            continue;
        }
        if let Some(open) = start {
            if points[index].elapsed_s - points[last].elapsed_s > max_gap_s {
                if let Some(segment) = close(points, open, last, min_duration_s, max_duration_s) {
                    out.push(segment);
                }
                start = None;
            }
        }
        if start.is_none() {
            start = Some(index);
        }
        last = index;
    }
    if let Some(open) = start {
        if let Some(segment) = close(points, open, last, min_duration_s, max_duration_s) {
            out.push(segment);
        }
    }
    out
}

/// The stretch between two points, when it is long enough and short enough.
fn close(
    points: &[Point],
    open: usize,
    last: usize,
    min_duration_s: f64,
    max_duration_s: f64,
) -> Option<Segment> {
    let duration_s = points[last].elapsed_s - points[open].elapsed_s;
    if duration_s < min_duration_s || duration_s > max_duration_s {
        return None;
    }
    Some(Segment {
        start_s: points[open].elapsed_s,
        end_s: points[last].elapsed_s,
        duration_s,
        distance_m: points[last].distance_m - points[open].distance_m,
        start_distance_m: points[open].distance_m,
    })
}

/// The stretches of consecutive laps that hold, and are long enough.
fn lap_blocks(laps: &[Lap], holds: impl Fn(&Lap) -> bool, min_duration_s: f64) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut current: Option<Segment> = None;
    for lap in laps {
        if holds(lap) {
            let segment = Segment {
                start_s: lap.start_s,
                end_s: lap.start_s + lap.duration_s,
                duration_s: lap.duration_s,
                distance_m: lap.distance_m,
                start_distance_m: lap.start_distance_m,
            };
            match &mut current {
                Some(open) => {
                    open.end_s = segment.end_s;
                    open.duration_s += segment.duration_s;
                    open.distance_m += segment.distance_m;
                }
                None => current = Some(segment),
            }
        } else if let Some(open) = current {
            if open.duration_s >= min_duration_s {
                out.push(open);
            }
            current = None;
        }
    }
    if let Some(open) = current {
        if open.duration_s >= min_duration_s {
            out.push(open);
        }
    }
    out
}

/// The segment of a lap.
fn segment_of(lap: &Lap) -> Segment {
    Segment {
        start_s: lap.start_s,
        end_s: lap.start_s + lap.duration_s,
        duration_s: lap.duration_s,
        distance_m: lap.distance_m,
        start_distance_m: lap.start_distance_m,
    }
}

/// A sentence from the catalogue.
///
/// A sentence that is not in the catalogue renders as nothing: the
/// catalogue is the contract, and a hole in it is a hole in the answer.
fn say(id: &str, args: &[(&str, &str)]) -> String {
    strings::render(id, args).unwrap_or_default()
}
