//! The run against the plan's own target for the day.
//!
//! **A judgement is a set of facts, not a mark.** The rig answers the
//! question "how did this run stand against the session the plan asked
//! for?" and it answers it the way it answers everything else: from the
//! facts, with the source beside each one, and without a verdict.
//!
//! ## What this module is
//!
//! The answer has three parts, and each part is the core's own:
//!
//! * the **checks** — one measured value beside the band it was read
//!   against, in the classifier's own shape (`what`, `range`, `actual`,
//!   `position`, `note`, `cite`). A check says where a number sits; it
//!   never says whether that is good;
//! * the **marker** — the one check the answer leads with, chosen by a
//!   stated rule and no other;
//! * the **commentary** — one short line per lens, each naming the lens
//!   it came from and where that lens is printed.
//!
//! ## The lenses
//!
//! | lens | what it reads | where it is printed |
//! |---|---|---|
//! | the plan | the session's own target | the plan's week |
//! | the guide | the Norwegian Singles rep table, its bands and its recoveries | Norwegian Singles §2.2 |
//! | the method | the guide's easy-day cap | Norwegian Singles §1.3 |
//! | the week | the week's distance, against the plan's | the plan's week |
//!
//! **The lenses never merge.** Each line is one model's own reading, and
//! two models that disagree are two lines — the rig prints the gap and
//! does not average it. Nothing here is a population average: every band
//! is resolved from the athlete's own race, which is the method's own
//! rule and Magness's own point — the population model is not the
//! individual.
//!
//! ## What is never here
//!
//! * **No grade.** There is no score, no verdict, no "well" and no "poor".
//!   A check's `position` is where a number sits against a band, and that
//!   is all it is.
//! * **No advice.** The rig never tells the athlete what to do. A rule of
//!   the method may be quoted — it is the athlete's own method — but the
//!   rig states it and stops.
//! * **No guess.** A value that is not there is named with its reason
//!   (`missing`), and never a zero.
//!
//! ## What the rig can and cannot read
//!
//! The **repetitions** are the watch's own: they come from the workout
//! steps in the run's own file, and they are there only when the watch
//! recorded the session as a workout. Without them the repetition checks
//! are absent and the answer says why — the guide's row for the plan's
//! repetition length is still printed, because the row is the guide's
//! and not the run's.

use crate::classify::{Check, Lap, Position, Step, StepIntensity};
use crate::date::Date;
use crate::norwegian;
use crate::plan::{PlanSession, RepShape, SessionKind};
use crate::strings;
use crate::training_paces::{PaceBand, PaceValue, Race};
use crate::units;

/// The lens of the plan's own session.
pub const LENS_PLAN: &str = "plan";
/// The lens of the Norwegian Singles guide.
pub const LENS_GUIDE: &str = "guide";
/// The lens of the method's own rules.
pub const LENS_METHOD: &str = "method";
/// The lens of the week the run sits in.
pub const LENS_WEEK: &str = "week";

/// Where the guide's rep table is printed.
pub const CITE_TABLE: &str = "Norwegian Singles §2.2";
/// Where the guide's easy-day cap is printed.
pub const CITE_EASY: &str = "Norwegian Singles §1.3";
/// Where the run stands against the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The run has a session to be read against.
    Judged,
    /// No plan is in force.
    NoPlan,
    /// The plan holds no session on the run's day.
    SessionAbsent,
}

impl State {
    /// The stable name of this state.
    pub fn as_str(self) -> &'static str {
        match self {
            State::Judged => "judged",
            State::NoPlan => "no_plan",
            State::SessionAbsent => "no_session",
        }
    }
}

/// One line of the commentary: a lens, its sentence and where it is from.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// The lens the line came from: `plan`, `guide`, `method` or `week`.
    pub lens: String,
    /// The sentence itself — a fact, and nothing more.
    pub sentence: String,
    /// Where the lens is printed.
    pub cite: String,
}

/// One repetition, as the watch's own steps record it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Repetition {
    /// The repetition's own number, from one.
    pub index: usize,
    /// How long it lasted, in seconds.
    pub duration_s: f64,
    /// How far it went, in metres.
    pub distance_m: f64,
    /// Its average heart rate, when the watch recorded one.
    pub avg_heart_rate_bpm: Option<f64>,
    /// The recovery that came **before** it, in seconds, when there was
    /// one: the gap between the repetition before it and this one.
    pub recovery_before_s: Option<f64>,
}

impl Repetition {
    /// The repetition's own pace, in seconds per kilometre.
    ///
    /// `None` when the repetition has no distance or no time: a pace is a
    /// fact about two numbers, and one of them being absent leaves no
    /// pace.
    pub fn pace_s_per_km(&self) -> Option<f64> {
        if !self.distance_m.is_finite() || self.distance_m <= 0.0 {
            return None;
        }
        if !self.duration_s.is_finite() || self.duration_s <= 0.0 {
            return None;
        }
        Some(self.duration_s / (self.distance_m / 1_000.0))
    }
}

/// What the rig reads a run against.
///
/// Every value is the caller's: the core holds no clock and reads no
/// store. A value that is not there is `None`, and it is never a zero.
#[derive(Clone, Debug, Default)]
pub struct Input<'a> {
    /// The plan's session for the run's day.
    pub session: Option<&'a PlanSession>,
    /// The session's own pace, when the plan gave the session one.
    ///
    /// A pace that applies to the **whole session**. The pace of a
    /// repetition is the guide's row's band, and it is read against the
    /// repetitions and never against the session's average.
    pub session_pace: Option<&'a PaceValue>,
    /// The session's shape, when the plan gave the session one.
    pub shape: Option<&'a RepShape>,
    /// The run's distance, in metres.
    pub distance_m: Option<f64>,
    /// The run's own pace, in seconds per kilometre.
    pub pace_s_per_km: Option<f64>,
    /// The run's average heart rate, in beats per minute.
    pub avg_heart_rate_bpm: Option<f64>,
    /// The repetitions the watch recorded, when it recorded them.
    pub repetitions: &'a [Repetition],
    /// The athlete's own race: what the guide's bands resolve from.
    pub race: Option<&'a Race>,
    /// The athlete's own maximum heart rate.
    pub max_heart_rate: Option<f64>,
    /// The distance the plan asked for, over the week.
    pub week_planned_m: Option<f64>,
    /// The distance that was run, over the same week.
    pub week_actual_m: Option<f64>,
    /// The week's running time in the athlete's own bands: the low band,
    /// the moderate band and the high band, in seconds.
    ///
    /// **The athlete's own heart-rate bands**, and not the Norwegian
    /// model's lactate zones: the two are printed side by side and never
    /// merged.
    pub week_bands: Option<[f64; 3]>,
    /// Where the plan's own numbers are printed.
    pub plan_cite: Option<String>,
    /// The kind the classifier gave the run, against the kind the plan
    /// prescribed.
    pub kind_comparison: Option<String>,
}

/// The run against the plan's own target for the day.
#[derive(Clone, Debug, PartialEq)]
pub struct Judgement {
    /// Where the run stands against the plan.
    pub state: State,
    /// The check the answer leads with.
    ///
    /// `None` when no lens had both sides of a comparison: the answer
    /// then says which value was missing and why.
    pub marker: Option<Check>,
    /// Every check the lenses produced, in the order they were read.
    pub checks: Vec<Check>,
    /// The commentary: one short line per lens.
    pub commentary: Vec<Line>,
    /// The values that are not there, each with its reason.
    pub missing: Vec<String>,
}

/// The answer: the run against the plan's own target for the day.
///
/// The rules of the answer:
///
/// * **the checks are the facts** — each one a measured value beside the
///   band it was read against, and each one naming where that band is
///   printed;
/// * **the marker is one of them** — the check that answers the
///   session's own question, chosen by a fixed order and never by how
///   good the answer looks;
/// * **the commentary is the lenses** — one line each, and each line
///   naming its own source.
///
/// A day the plan holds no session for is not a judgement: the answer
/// says so, and it says why.
pub fn judge(input: &Input<'_>) -> Judgement {
    let planned = match input.session {
        Some(session) => session,
        None => {
            return Judgement {
                state: State::SessionAbsent,
                marker: None,
                checks: Vec::new(),
                commentary: Vec::new(),
                missing: vec![missing_text("status.judgement.no_session")],
            }
        }
    };

    let mut checks: Vec<Check> = Vec::new();
    let mut commentary: Vec<Line> = Vec::new();
    let mut missing: Vec<String> = Vec::new();

    let cite = input
        .plan_cite
        .clone()
        .unwrap_or_else(|| "the plan".to_string());

    // The guide's own row for the plan's repetition length, and the band
    // it resolves to for this athlete. The row is the guide's, so it is
    // printed whether or not the run carries the repetitions.
    let reading = input
        .shape
        .map(|shape| norwegian::rep_reading(shape, input.race));
    let band = reading.as_ref().and_then(|reading| reading.band.band());
    if let Some(reading) = reading.as_ref() {
        if let Some(line) = norwegian::table_line(reading) {
            commentary.push(Line {
                lens: LENS_GUIDE.to_string(),
                sentence: line,
                cite: CITE_TABLE.to_string(),
            });
        }
        if band.is_none() {
            if let Some(reason) = reading.band.missing().and_then(|missing| missing.reason()) {
                push_missing(&mut missing, reason);
            }
        }
    }

    // The repetitions the watch recorded, against the guide's row.
    let repetitions = input.repetitions;
    if repetitions.is_empty() {
        push_missing(&mut missing, missing_text("norwegian.missing.steps"));
    } else {
        if let Some(band) = band {
            if let Some(first) = repetitions.first() {
                if let Some(check) = repetition_check("the first repetition's pace", first, &band) {
                    checks.push(check);
                }
            }
            if repetitions.len() > 1 {
                if let Some(last) = repetitions.last() {
                    if let Some(check) = repetition_check("the last repetition's pace", last, &band)
                    {
                        checks.push(check);
                    }
                }
            }
            if let Some(line) = repetitions_line(repetitions) {
                commentary.push(Line {
                    lens: LENS_GUIDE.to_string(),
                    sentence: line,
                    cite: CITE_TABLE.to_string(),
                });
            }
        }
        // The heart rate across the repetitions: the pattern the book's
        // own guardrail is read by.
        //
        // **The guardrail itself is not read here**: it is a rule about
        // the lactate threshold heart rate, and the rig has no LTHR — the
        // athlete's own threshold choice is a different rule, and two
        // rules are never merged. So the pattern is stated, and the
        // missing number is named.
        if let Some(line) = repetition_heart_rate_line(repetitions) {
            commentary.push(Line {
                lens: LENS_GUIDE.to_string(),
                sentence: line,
                cite: norwegian::CITE_GUARDRAIL.to_string(),
            });
            push_missing(&mut missing, missing_text("status.judgement.no_lthr"));
        }
        // The recovery between the repetitions, against the guide's own
        // recovery for that row.
        if let Some(row) = reading.as_ref().and_then(|reading| reading.row.as_ref()) {
            if let Some(check) = recovery_check(repetitions, row.recovery_s) {
                checks.push(check);
            }
        }
    }

    // The session's own pace, when the plan gave the session one and the
    // run has a pace to read against it.
    if let (Some(pace), Some(actual)) = (input.session_pace, input.pace_s_per_km) {
        if let Some(band) = pace.band() {
            if let Some(check) = pace_check("the session's pace", &band, actual, &cite) {
                checks.push(check);
            }
        }
    }

    // The easy-day cap, on the days the method calls easy.
    if is_easy(&planned.kind) {
        match (input.max_heart_rate, input.avg_heart_rate_bpm) {
            (Some(max), Some(avg)) => {
                if let Some(check) = ceiling_check(max, avg) {
                    checks.push(check);
                }
                let label = norwegian::easy_ceiling_bpm(Some(max))
                    .and_then(|ceiling| norwegian::render_easy_ceiling(Some(ceiling)));
                if let Some(label) = label {
                    if let Some(line) = norwegian::ceiling_sentence(&label) {
                        commentary.push(Line {
                            lens: LENS_METHOD.to_string(),
                            sentence: line,
                            cite: CITE_EASY.to_string(),
                        });
                    }
                }
            }
            (None, _) => push_missing(&mut missing, missing_text("pace.missing.max_hr")),
            (_, None) => push_missing(&mut missing, missing_text("status.judgement.no_hr")),
        }
    }

    // The session's own distance, against the plan's target.
    if let Some(target) = planned.target_distance_m {
        if let Some(actual) = input.distance_m {
            if let Some(check) = distance_check(target, actual, &cite) {
                checks.push(check);
            }
            if let Some(line) = distance_line(target, actual) {
                commentary.push(Line {
                    lens: LENS_PLAN.to_string(),
                    sentence: line,
                    cite: cite.clone(),
                });
            }
        }
    }

    // The week the run sits in, against the plan's week.
    if let (Some(planned), Some(actual)) = (input.week_planned_m, input.week_actual_m) {
        if let Some(check) = week_check(planned, actual, &cite) {
            checks.push(check);
        }
        if let Some(line) = week_line(planned, actual) {
            commentary.push(Line {
                lens: LENS_WEEK.to_string(),
                sentence: line,
                cite: cite.clone(),
            });
        }
    }

    // The athlete's own split of the week's running time, beside the
    // Norwegian model's own split.
    //
    // **Two models, side by side.** The athlete's bands are heart-rate
    // bands, measured against the model in force on the day; the model's
    // are lactate zones. The rig prints both and never merges them, and it
    // never averages them.
    if let Some(bands) = input.week_bands {
        if let Some(line) = split_line(&bands) {
            commentary.push(Line {
                lens: LENS_WEEK.to_string(),
                sentence: line,
                cite: "the zone model in force on the run's day".to_string(),
            });
        }
        if let Some(line) = model_split_line() {
            commentary.push(Line {
                lens: LENS_METHOD.to_string(),
                sentence: line,
                cite: norwegian::CITE_SPLIT.to_string(),
            });
        }
    }

    // The kind the run was, against the kind the plan prescribed.
    if let Some(comparison) = input.kind_comparison.clone() {
        commentary.push(Line {
            lens: LENS_PLAN.to_string(),
            sentence: comparison,
            cite: cite.clone(),
        });
    }

    // The marker: the check that answers the session's own question, in a
    // fixed order. The week's check is never the marker: it is about the
    // week, not about this session.
    let marker = marker_of(&checks);

    Judgement {
        state: State::Judged,
        marker,
        checks,
        commentary,
        missing,
    }
}

/// The week's distance, against the plan's week.
///
/// **Like for like**: the plan's days that have passed against the
/// athlete's days that have passed. A session of a day that is still
/// running is counted only when the athlete ran on it — the day is not
/// over, so the plan's ask for it has not been settled yet.
///
/// The pair is the plan's distance and the distance that was run. The
/// answer reads the two against each other; it never turns them into a
/// score.
pub fn week_totals(
    sessions: &[PlanSession],
    runs: &[(Date, f64)],
    week_start: Date,
    day: Date,
) -> Option<(f64, f64)> {
    if day < week_start {
        return None;
    }
    let planned: f64 = sessions
        .iter()
        .filter(|session| session.date >= week_start && session.date <= day)
        .filter(|session| session.date < day || runs.iter().any(|(held, _)| *held == session.date))
        .filter_map(|session| session.target_distance_m)
        .sum();
    let actual: f64 = runs
        .iter()
        .filter(|(held, _)| *held >= week_start && *held <= day)
        .map(|(_, distance)| *distance)
        .sum();
    Some((planned, actual))
}

/// The answer for a run with no plan in force.
///
/// The rig has nothing to read the run against, and it says so. It never
/// infers a session, and it never compares the run with a plan the
/// athlete did not write down.
pub fn without_a_plan() -> Judgement {
    Judgement {
        state: State::NoPlan,
        marker: None,
        checks: Vec::new(),
        commentary: Vec::new(),
        missing: vec![missing_text("status.judgement.no_plan")],
    }
}

/// The check the answer leads with.
///
/// The order is fixed and stated: the session's own pace, then the
/// repetitions' pace, then the easy-day cap, then the session's
/// distance. The first check in that order is the marker, and the
/// week's check is never it.
fn marker_of(checks: &[Check]) -> Option<Check> {
    const ORDER: [&str; 4] = [
        "the session's pace",
        "the first repetition's pace",
        "the easy-day cap",
        "the session's distance",
    ];
    for wanted in ORDER {
        if let Some(check) = checks.iter().find(|check| check.what == wanted) {
            return Some(check.clone());
        }
    }
    None
}

/// Whether the session is one of the method's easy days.
///
/// The method's own rule: an easy day is a day with no work in it, and
/// the easy-day cap is the guide's own rule for those days.
fn is_easy(kind: &SessionKind) -> bool {
    matches!(
        kind,
        SessionKind::Easy
            | SessionKind::GeneralAerobic
            | SessionKind::GeneralAerobicSpeed
            | SessionKind::Recovery
            | SessionKind::RestCross
    )
}

/// The session's distance, against the plan's target.
fn distance_check(target_m: f64, actual_m: f64, cite: &str) -> Option<Check> {
    let target = units::render_distance(Some(target_m))?;
    let actual = units::render_distance(Some(actual_m))?;
    let position = if (actual_m - target_m).abs() < 1.0 {
        Position::Inside
    } else if actual_m > target_m {
        Position::Above
    } else {
        Position::Below
    };
    Some(Check {
        what: "the session's distance".to_string(),
        range: format!("the plan's {target} target"),
        actual,
        position,
        note: None,
        cite: cite.to_string(),
    })
}

/// The session's own pace, against the plan's band.
fn pace_check(what: &str, band: &PaceBand, pace_s_per_km: f64, cite: &str) -> Option<Check> {
    if !pace_s_per_km.is_finite() || pace_s_per_km <= 0.0 {
        return None;
    }
    let range = band.render()?;
    let actual = units::render_pace(Some(pace_s_per_km))?;
    let position = if pace_s_per_km < band.fast_s_per_km {
        Position::Faster
    } else if pace_s_per_km > band.slow_s_per_km {
        Position::Slower
    } else {
        Position::Inside
    };
    Some(Check {
        what: what.to_string(),
        range: format!("the plan's {range}"),
        actual,
        position,
        note: None,
        cite: cite.to_string(),
    })
}

/// One repetition's pace, against the guide's band for that length.
fn repetition_check(what: &str, repetition: &Repetition, band: &PaceBand) -> Option<Check> {
    let pace = repetition.pace_s_per_km()?;
    let range = band.render()?;
    let actual = units::render_pace(Some(pace))?;
    let position = if pace < band.fast_s_per_km {
        Position::Faster
    } else if pace > band.slow_s_per_km {
        Position::Slower
    } else {
        Position::Inside
    };
    Some(Check {
        what: what.to_string(),
        range: format!("the guide's {range}"),
        actual,
        position,
        note: None,
        cite: CITE_TABLE.to_string(),
    })
}

/// The guide's easy-day cap, against the run's own average heart rate.
fn ceiling_check(max_heart_rate: f64, avg_heart_rate_bpm: f64) -> Option<Check> {
    let ceiling = norwegian::easy_ceiling_bpm(Some(max_heart_rate))?;
    let range = units::render_heart_rate_ceiling(ceiling)?;
    let actual = units::render_heart_rate(Some(avg_heart_rate_bpm))?;
    let position = if avg_heart_rate_bpm > ceiling {
        Position::Above
    } else {
        Position::Inside
    };
    Some(Check {
        what: "the easy-day cap".to_string(),
        range,
        actual,
        position,
        note: None,
        cite: CITE_EASY.to_string(),
    })
}

/// The recovery between the repetitions, against the guide's own.
fn recovery_check(repetitions: &[Repetition], guide_s: (u32, u32)) -> Option<Check> {
    let recovery = repetitions
        .iter()
        .filter_map(|repetition| repetition.recovery_before_s)
        .find(|seconds| seconds.is_finite() && *seconds > 0.0)?;
    let (short, long) = guide_s;
    let range = if short == long {
        format!("{short} s")
    } else {
        format!("{short}-{long} s")
    };
    let actual = units::format_duration(recovery);
    let position = if recovery < f64::from(short) {
        Position::Below
    } else if recovery > f64::from(long) {
        Position::Above
    } else {
        Position::Inside
    };
    Some(Check {
        what: "the recovery between the repetitions".to_string(),
        range: format!("the guide's {range}"),
        actual,
        position,
        note: None,
        cite: CITE_TABLE.to_string(),
    })
}

/// The week's distance, against the plan's week.
fn week_check(planned_m: f64, actual_m: f64, cite: &str) -> Option<Check> {
    let planned = units::render_distance(Some(planned_m))?;
    let actual = units::render_distance(Some(actual_m))?;
    let position = if (actual_m - planned_m).abs() < 1.0 {
        Position::Inside
    } else if actual_m > planned_m {
        Position::Above
    } else {
        Position::Below
    };
    Some(Check {
        what: "the week's distance".to_string(),
        range: format!("the plan's {planned}"),
        actual,
        position,
        note: None,
        cite: cite.to_string(),
    })
}

/// The repetitions' heart rate, from the first to the last.
///
/// The pattern the book's guardrail is read by: the early repetitions sit
/// below the lactate threshold heart rate, and the later ones approach it
/// from below. **The guardrail's number is not here** — the rig has no
/// LTHR — so what is stated is the athlete's own pattern, and the missing
/// number is named beside it.
fn repetition_heart_rate_line(repetitions: &[Repetition]) -> Option<String> {
    let first = repetitions
        .first()
        .and_then(|repetition| repetition.avg_heart_rate_bpm)?;
    let last = repetitions
        .last()
        .and_then(|repetition| repetition.avg_heart_rate_bpm)?;
    if !first.is_finite() || !last.is_finite() {
        return None;
    }
    let first_label = units::render_heart_rate(Some(first))?;
    let last_label = units::render_heart_rate(Some(last))?;
    let gap = units::round_half_even(last - first, 0) as i64;
    strings::render(
        "statement.judgement.repetition_hr",
        &[
            ("first", &first_label),
            ("last", &last_label),
            ("gap", &gap.to_string()),
        ],
    )
}

/// The athlete's own split of the week's running time.
///
/// The shares are of the time the athlete was **in a zone**, in their own
/// bands — the model in force on the day of the run.
fn split_line(bands: &[f64; 3]) -> Option<String> {
    let total: f64 = bands.iter().sum();
    if !total.is_finite() || total <= 0.0 {
        return None;
    }
    let share = |seconds: f64| -> Option<String> {
        let percent = seconds / total * 100.0;
        let value = units::format_decimal(units::round_half_even(percent, 1), 1);
        strings::render("value.percent", &[("value", &value)])
    };
    let low = share(bands[0])?;
    let moderate = share(bands[1])?;
    let high = share(bands[2])?;
    let low_label = crate::rolling::PolarisedZone::Low.label();
    let moderate_label = crate::rolling::PolarisedZone::Moderate.label();
    let high_label = crate::rolling::PolarisedZone::High.label();
    strings::render(
        "statement.judgement.split",
        &[
            ("low", &low),
            ("low_band", low_label),
            ("moderate", &moderate),
            ("moderate_band", moderate_label),
            ("high", &high),
            ("high_band", high_label),
        ],
    )
}

/// The Norwegian model's own split, in its own zones.
///
/// **The model's own numbers**, printed beside the athlete's own split and
/// never merged with it: the model's zones are lactate zones, and the
/// athlete's are heart-rate bands.
fn model_split_line() -> Option<String> {
    let (short, long) = norwegian::SPLIT_HIGH_PERCENT;
    let high = format!(
        "{}-{}",
        units::round_half_even(short, 0),
        units::round_half_even(long, 0)
    );
    strings::render(
        "statement.judgement.split.model",
        &[
            (
                "low",
                &units::format_decimal(norwegian::SPLIT_LOW_PERCENT, 0),
            ),
            (
                "moderate",
                &units::format_decimal(norwegian::SPLIT_MODERATE_PERCENT, 0),
            ),
            ("high", &high),
        ],
    )
}

/// The session's distance, as the commentary states it.
fn distance_line(target_m: f64, actual_m: f64) -> Option<String> {
    let target = units::render_distance(Some(target_m))?;
    let actual = units::render_distance(Some(actual_m))?;
    strings::render(
        "statement.judgement.distance",
        &[("actual", &actual), ("target", &target)],
    )
}

/// The repetitions, as the commentary states them.
fn repetitions_line(repetitions: &[Repetition]) -> Option<String> {
    let paces: Vec<f64> = repetitions
        .iter()
        .filter_map(|repetition| repetition.pace_s_per_km())
        .collect();
    if paces.is_empty() {
        return None;
    }
    let fastest = paces.iter().cloned().fold(f64::INFINITY, f64::min);
    let slowest = paces.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let from = units::render_pace(Some(fastest))?;
    let to = units::render_pace(Some(slowest))?;
    let gap = units::round_half_even(slowest - fastest, 0) as i64;
    strings::render(
        "statement.judgement.repetitions",
        &[
            ("count", &repetitions.len().to_string()),
            ("from", &from),
            ("to", &to),
            ("gap", &gap.to_string()),
        ],
    )
}

/// The week's distance, as the commentary states it.
fn week_line(planned_m: f64, actual_m: f64) -> Option<String> {
    let planned = units::render_distance(Some(planned_m))?;
    let actual = units::render_distance(Some(actual_m))?;
    strings::render(
        "statement.plan.week.totals",
        &[("actual", &actual), ("planned", &planned)],
    )
}

/// The text of a status, when the catalogue holds it.
fn missing_text(id: &str) -> String {
    strings::text(id).unwrap_or_default().to_string()
}

/// A missing value, named once.
fn push_missing(missing: &mut Vec<String>, reason: String) {
    if reason.is_empty() {
        return;
    }
    if !missing.iter().any(|held| held == &reason) {
        missing.push(reason);
    }
}

/// The repetitions a run's own file holds, when the watch recorded them.
///
/// **The rule, stated.** A lap belongs to a repetition when it carries a
/// workout step the watch graded as ordinary running — and not as a
/// warm-up, a recovery, a cool-down or a rest. Consecutive laps that
/// carry the **same** step are one repetition, and the gap between one
/// repetition and the next is the recovery that came before it.
///
/// The heart rate of a repetition is the time-weighted mean of its laps'
/// heart rates: the laps are of different lengths, and a plain mean
/// would weight a short lap like a long one.
pub fn repetitions_of(laps: &[Lap]) -> Vec<Repetition> {
    let mut out: Vec<Repetition> = Vec::new();
    let mut current: Option<Repetition> = None;
    let mut current_step: Option<Step> = None;
    let mut current_start_s: f64 = 0.0;
    let mut last_end_s: Option<f64> = None;

    for lap in laps {
        let step = lap.step.as_ref();
        let work = step.is_some_and(is_work_step);

        if work && current_step.as_ref() == step {
            if let Some(repetition) = current.as_mut() {
                let held_s = repetition.duration_s;
                repetition.avg_heart_rate_bpm = merge_heart_rate(
                    repetition.avg_heart_rate_bpm,
                    held_s,
                    lap.avg_heart_rate_bpm,
                    lap.duration_s,
                );
                repetition.duration_s += lap.duration_s;
                repetition.distance_m += lap.distance_m;
            }
            continue;
        }

        // The repetition, if there was one, ends here.
        if let Some(repetition) = current.take() {
            last_end_s = Some(current_start_s + repetition.duration_s);
            out.push(repetition);
        }
        current_step = None;

        if work {
            let recovery_before_s = last_end_s.map(|end| lap.start_s - end);
            current_start_s = lap.start_s;
            current = Some(Repetition {
                index: out.len() + 1,
                duration_s: lap.duration_s,
                distance_m: lap.distance_m,
                avg_heart_rate_bpm: lap.avg_heart_rate_bpm,
                recovery_before_s,
            });
            current_step = step.cloned();
        }
    }

    if let Some(repetition) = current.take() {
        out.push(repetition);
    }

    for (index, repetition) in out.iter_mut().enumerate() {
        repetition.index = index + 1;
    }
    out
}

/// Whether a step is the watch's word for ordinary running work.
fn is_work_step(step: &Step) -> bool {
    !matches!(
        step.intensity,
        StepIntensity::Recovery
            | StepIntensity::Warmup
            | StepIntensity::Cooldown
            | StepIntensity::Rest
    )
}

/// The time-weighted mean of two heart rates.
///
/// `held` is the mean so far and `held_s` the time it covers; the new
/// reading is weighted by its own lap's time.
fn merge_heart_rate(
    held: Option<f64>,
    held_s: f64,
    reading: Option<f64>,
    reading_s: f64,
) -> Option<f64> {
    match (held, reading) {
        (None, Some(reading)) => Some(reading),
        (Some(held), None) => Some(held),
        (Some(held), Some(reading)) => {
            let total = held_s + reading_s;
            if total <= 0.0 {
                return Some(held);
            }
            Some((held * held_s + reading * reading_s) / total)
        }
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use crate::date::Date;
    use crate::training_paces::Race;

    fn date(text: &str) -> Option<Date> {
        Date::parse(text)
    }

    fn race() -> Option<Race> {
        Some(Race::new(10_000.0, 3_300.0, date("2026-11-29")?))
    }

    fn a_session(kind: SessionKind, target_m: Option<f64>) -> Option<PlanSession> {
        Some(PlanSession::new(date("2026-12-16")?, kind, target_m))
    }

    fn an_input<'a>(session: &'a PlanSession) -> Input<'a> {
        Input {
            session: Some(session),
            ..Input::default()
        }
    }

    #[test]
    fn the_repetitions_heart_rate_is_stated_and_the_guardrail_s_number_is_named() {
        let planned = a_session(SessionKind::Quality, Some(12_000.0)).unwrap();
        let repetitions = vec![
            Repetition {
                index: 1,
                duration_s: 180.0,
                distance_m: 620.0,
                avg_heart_rate_bpm: Some(145.0),
                recovery_before_s: None,
            },
            Repetition {
                index: 2,
                duration_s: 180.0,
                distance_m: 600.0,
                avg_heart_rate_bpm: Some(163.0),
                recovery_before_s: Some(61.0),
            },
        ];
        let mut input = an_input(&planned);
        input.repetitions = &repetitions;
        let judgement = judge(&input);
        let line = judgement
            .commentary
            .iter()
            .find(|line| line.cite == norwegian::CITE_GUARDRAIL)
            .expect("the guardrail's line");
        assert!(line.sentence.contains("145 bpm"));
        assert!(line.sentence.contains("163 bpm"));
        assert!(line.sentence.contains("18 bpm apart"));
        // The guardrail's own number is not on record, and the answer says
        // so rather than inventing one.
        assert!(judgement
            .missing
            .iter()
            .any(|reason| reason.contains("lactate threshold heart rate")));
    }

    #[test]
    fn the_athlete_s_own_split_is_printed_beside_the_model_s_own() {
        let planned = a_session(SessionKind::Easy, Some(8_000.0)).unwrap();
        let mut input = an_input(&planned);
        input.week_bands = Some([7_200.0, 2_800.0, 100.0]);
        let judgement = judge(&input);
        let own = judgement
            .commentary
            .iter()
            .find(|line| line.sentence.contains("Z1"))
            .expect("the athlete's own split");
        assert!(own.sentence.contains("71.3 %"));
        let model = judgement
            .commentary
            .iter()
            .find(|line| line.cite == norwegian::CITE_SPLIT)
            .expect("the model's own split");
        assert!(model.sentence.contains("70 %"));
        assert!(model.sentence.contains("1-2 %"));
    }

    #[test]
    fn a_day_with_no_session_is_not_a_judgement() {
        let judgement = judge(&Input::default());
        assert_eq!(judgement.state, State::SessionAbsent);
        assert!(judgement.marker.is_none());
        assert!(judgement.checks.is_empty());
        assert!(!judgement.missing.is_empty());
    }

    #[test]
    fn the_distance_is_read_against_the_plan_s_target() {
        let planned = a_session(SessionKind::Quality, Some(12_000.0)).unwrap();
        let mut input = an_input(&planned);
        input.distance_m = Some(12_800.0);
        let judgement = judge(&input);
        let check = judgement
            .checks
            .iter()
            .find(|check| check.what == "the session's distance")
            .expect("the distance check");
        assert_eq!(check.range, "the plan's 12 km target");
        assert_eq!(check.actual, "12.8 km");
        assert_eq!(check.position, Position::Above);
    }

    #[test]
    fn the_marker_is_the_session_s_own_pace_when_the_plan_gave_one() {
        let planned = a_session(SessionKind::Threshold, Some(10_000.0)).unwrap();
        let mut input = an_input(&planned);
        input.distance_m = Some(10_200.0);
        input.pace_s_per_km = Some(330.0);
        let pace = PaceValue::Known(PaceBand::between(320.0, 340.0));
        input.session_pace = Some(&pace);
        let judgement = judge(&input);
        let marker = judgement.marker.expect("a marker");
        assert_eq!(marker.what, "the session's pace");
        assert_eq!(marker.position, Position::Inside);
    }

    #[test]
    fn the_easy_day_cap_is_read_only_on_an_easy_day() {
        let planned = a_session(SessionKind::Easy, Some(8_000.0)).unwrap();
        let mut input = an_input(&planned);
        input.distance_m = Some(8_000.0);
        input.avg_heart_rate_bpm = Some(150.0);
        input.max_heart_rate = Some(197.0);
        let judgement = judge(&input);
        let check = judgement
            .checks
            .iter()
            .find(|check| check.what == "the easy-day cap")
            .expect("the cap check");
        assert_eq!(check.position, Position::Above);
        assert_eq!(check.cite, CITE_EASY);

        // The same numbers on a quality day: no cap, and no ceiling.
        let quality = a_session(SessionKind::Quality, Some(8_000.0)).unwrap();
        let mut second = an_input(&quality);
        second.distance_m = Some(8_000.0);
        second.avg_heart_rate_bpm = Some(150.0);
        second.max_heart_rate = Some(197.0);
        let judgement = judge(&second);
        assert!(judgement
            .checks
            .iter()
            .all(|check| check.what != "the easy-day cap"));
    }

    #[test]
    fn the_repetitions_are_read_against_the_guide_s_row() {
        let planned = a_session(SessionKind::Quality, Some(12_000.0)).unwrap();
        let shape = RepShape {
            reps: 5,
            duration_s: 180,
            recovery_s: Some(60),
            anchor: None,
        };
        let repetitions = vec![
            Repetition {
                index: 1,
                duration_s: 180.0,
                distance_m: 620.0,
                avg_heart_rate_bpm: Some(145.0),
                recovery_before_s: None,
            },
            Repetition {
                index: 2,
                duration_s: 180.0,
                distance_m: 600.0,
                avg_heart_rate_bpm: Some(163.0),
                recovery_before_s: Some(61.0),
            },
        ];
        let race = race();
        let mut input = an_input(&planned);
        input.shape = Some(&shape);
        input.race = race.as_ref();
        input.repetitions = &repetitions;
        let judgement = judge(&input);
        let first = judgement
            .checks
            .iter()
            .find(|check| check.what == "the first repetition's pace")
            .expect("the first repetition");
        assert_eq!(first.cite, CITE_TABLE);
        assert!(first.range.starts_with("the guide's "));
        // The guide's row for three minutes is resolved from the
        // athlete's own race, and the repetition is read against it.
        assert!(judgement
            .commentary
            .iter()
            .any(|line| line.lens == LENS_GUIDE && line.sentence.contains("3 min")));
    }

    #[test]
    fn without_the_watch_s_steps_the_answer_says_why() {
        let planned = a_session(SessionKind::Quality, Some(12_000.0)).unwrap();
        let mut input = an_input(&planned);
        input.distance_m = Some(12_800.0);
        let judgement = judge(&input);
        assert!(judgement
            .missing
            .iter()
            .any(|reason| reason.contains("workout steps")));
    }

    #[test]
    fn the_week_s_check_is_never_the_marker() {
        let planned = a_session(SessionKind::Quality, Some(12_000.0)).unwrap();
        let mut input = an_input(&planned);
        input.distance_m = Some(12_800.0);
        input.week_planned_m = Some(45_000.0);
        input.week_actual_m = Some(38_400.0);
        input.week_bands = Some([7_200.0, 2_800.0, 100.0]);
        let repetitions = vec![
            Repetition {
                index: 1,
                duration_s: 180.0,
                distance_m: 620.0,
                avg_heart_rate_bpm: Some(145.0),
                recovery_before_s: None,
            },
            Repetition {
                index: 2,
                duration_s: 180.0,
                distance_m: 600.0,
                avg_heart_rate_bpm: Some(163.0),
                recovery_before_s: Some(61.0),
            },
        ];
        input.repetitions = &repetitions;
        let judgement = judge(&input);
        let marker = judgement.marker.expect("a marker");
        assert_eq!(marker.what, "the session's distance");
        assert!(judgement
            .checks
            .iter()
            .any(|check| check.what == "the week's distance"));
    }

    #[test]
    fn the_watch_s_steps_become_the_repetitions() {
        let work = Step {
            text: "Run 3 min".to_string(),
            intensity: StepIntensity::Active,
            target_pace_s_per_km: Some(350.0),
        };
        let recovery = Step {
            text: "Jog 1 min".to_string(),
            intensity: StepIntensity::Recovery,
            target_pace_s_per_km: None,
        };
        let laps = vec![
            Lap {
                index: 1,
                start_s: 600.0,
                start_distance_m: 2_000.0,
                duration_s: 180.0,
                distance_m: 620.0,
                avg_heart_rate_bpm: Some(145.0),
                step: Some(work.clone()),
            },
            Lap {
                index: 2,
                start_s: 780.0,
                start_distance_m: 2_620.0,
                duration_s: 60.0,
                distance_m: 180.0,
                avg_heart_rate_bpm: Some(130.0),
                step: Some(recovery.clone()),
            },
            Lap {
                index: 3,
                start_s: 840.0,
                start_distance_m: 2_800.0,
                duration_s: 180.0,
                distance_m: 600.0,
                avg_heart_rate_bpm: Some(163.0),
                step: Some(work),
            },
        ];
        let repetitions = repetitions_of(&laps);
        assert_eq!(repetitions.len(), 2);
        assert_eq!(repetitions[0].distance_m, 620.0);
        assert_eq!(repetitions[1].distance_m, 600.0);
        // The recovery that came before the second repetition.
        assert_eq!(repetitions[1].recovery_before_s, Some(60.0));
        assert!(repetitions[0].recovery_before_s.is_none());
    }

    #[test]
    fn a_run_without_steps_has_no_repetitions() {
        let laps = vec![Lap {
            index: 1,
            start_s: 0.0,
            start_distance_m: 0.0,
            duration_s: 600.0,
            distance_m: 2_000.0,
            avg_heart_rate_bpm: Some(140.0),
            step: None,
        }];
        assert!(repetitions_of(&laps).is_empty());
    }

    #[test]
    fn no_verdict_word_is_in_the_answer() {
        let planned = a_session(SessionKind::Easy, Some(8_000.0)).unwrap();
        let mut input = an_input(&planned);
        input.distance_m = Some(9_000.0);
        input.avg_heart_rate_bpm = Some(160.0);
        input.max_heart_rate = Some(197.0);
        input.week_planned_m = Some(45_000.0);
        input.week_actual_m = Some(38_400.0);
        input.week_bands = Some([7_200.0, 2_800.0, 100.0]);
        let repetitions = vec![
            Repetition {
                index: 1,
                duration_s: 180.0,
                distance_m: 620.0,
                avg_heart_rate_bpm: Some(145.0),
                recovery_before_s: None,
            },
            Repetition {
                index: 2,
                duration_s: 180.0,
                distance_m: 600.0,
                avg_heart_rate_bpm: Some(163.0),
                recovery_before_s: Some(61.0),
            },
        ];
        input.repetitions = &repetitions;
        let judgement = judge(&input);
        for check in &judgement.checks {
            for text in [&check.what, &check.range, &check.actual] {
                for word in ["good", "bad", "poor", "should", "must", "missed"] {
                    assert!(
                        !text.to_lowercase().contains(word),
                        "the answer carries the word {word}: {text}"
                    );
                }
            }
        }
        for line in &judgement.commentary {
            for word in ["good", "bad", "poor", "should", "must", "missed"] {
                assert!(
                    !line.sentence.to_lowercase().contains(word),
                    "the commentary carries the word {word}: {}",
                    line.sentence
                );
            }
        }
    }
}
