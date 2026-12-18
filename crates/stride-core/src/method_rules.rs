//! The methods' own rules — the week and the session, as the books state them.
//!
//! The rules are **data**, not code: they live in `method_rules.json`, which
//! is compiled into the crate, and the core reads them when they are first
//! needed. The plan maker reads the same file, so the plan and the app
//! cannot disagree about what the book says.
//!
//! ## What the rules are for
//!
//! A plan is not free-form. The book says how a week grows, what a
//! recovery week may not hold, how long a taper is, how many quality
//! minutes a week carries. Those are the rules a plan is **measured
//! against** — and they were prose in `exploration/pfitzinger-spine.md`,
//! which no plan could be checked against.
//!
//! ## What every rule carries
//!
//! * **its id** — the stable name the rule is read by;
//! * **its citation** — the chapter it is printed in;
//! * **its own wording** — what the rule is about, in the book's terms.
//!
//! A rule without a citation is a rule the rig does not print: the numbers
//! here are the book's, and the app says where they are from.
//!
//! ## What the checker answers
//!
//! [`check_week`] reads a planned week against the rules and says what it
//! finds. **A finding is a fact about the plan, not a verdict on the
//! athlete**: it names the rule, the chapter and the numbers.

use std::sync::OnceLock;

use crate::date::Date;
use crate::plan::{PlanSession, SessionKind, SessionShape};
use crate::plan_bases::json::Value;

/// The canonical copy of the rules, inside the crate.
const RULES_JSON: &str = include_str!("method_rules.json");

/// One rule: its id, where it is printed, and what it is about.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    /// The stable name the rule is read by.
    pub id: String,
    /// Where the rule is printed: the chapter, and the section.
    pub citation: String,
    /// What the rule is about, in the book's own terms.
    pub about: String,
}

/// The hard/easy pattern: the shape of a week of hard and easy days.
#[derive(Clone, Debug, PartialEq)]
pub struct HardEasy {
    /// The citation.
    pub citation: String,
    /// The week's own shape, day by day: "hard", "easy" or a day off.
    pub pattern: Vec<String>,
}

/// The recovery week: what it may not hold.
#[derive(Clone, Debug, PartialEq)]
pub struct RecoveryWeek {
    /// The citation.
    pub citation: String,
    /// The share of the normal volume a recovery week may hold.
    pub volume_share_max: f64,
    /// The share of the normal long run a recovery week may hold.
    pub long_run_share_max: f64,
    /// Whether a recovery week may hold a VO₂max session.
    pub vo2max: bool,
    /// Whether a recovery week may hold a tempo.
    pub tempo: bool,
}

/// The mileage progression: how fast a plan may grow.
#[derive(Clone, Debug, PartialEq)]
pub struct Progression {
    /// The citation.
    pub citation: String,
    /// The share a week may grow by.
    pub weekly_growth_max: f64,
    /// The weeks of increase a plan may hold in a row.
    pub consecutive_increases_max: usize,
}

/// The long run: where a long run starts and where a medium-long run sits.
#[derive(Clone, Debug, PartialEq)]
pub struct LongRun {
    /// The citation.
    pub citation: String,
    /// The distance a run is a long run from, in metres.
    pub long_run_min_m: f64,
    /// The short end of the medium-long run, in metres.
    pub medium_long_min_m: f64,
    /// The long end of the medium-long run, in metres.
    pub medium_long_max_m: f64,
}

/// The VO₂max session: its repetitions and its recovery.
#[derive(Clone, Debug, PartialEq)]
pub struct Vo2maxSession {
    /// The citation.
    pub citation: String,
    /// The short end of a repetition's distance, in metres.
    pub rep_distance_min_m: f64,
    /// The long end of a repetition's distance, in metres.
    pub rep_distance_max_m: f64,
    /// The longest a repetition may be, in metres.
    pub rep_longest_m: f64,
    /// The short end of a repetition's length, in seconds.
    pub rep_duration_min_s: f64,
    /// The long end of a repetition's length, in seconds.
    pub rep_duration_max_s: f64,
    /// The short end of the session's distance, in metres.
    pub total_distance_min_m: f64,
    /// The long end of the session's distance, in metres.
    pub total_distance_max_m: f64,
    /// The short end of the recovery, as a share of the interval time.
    pub recovery_share_min: f64,
    /// The long end of the recovery, as a share of the interval time.
    pub recovery_share_max: f64,
}

/// The taper: how a plan comes down.
#[derive(Clone, Debug, PartialEq)]
pub struct Taper {
    /// The citation.
    pub citation: String,
    /// The weeks the taper runs for.
    pub weeks: usize,
    /// The short end of the mileage cut, as a share.
    pub volume_cut_min: f64,
    /// The long end of the mileage cut, as a share.
    pub volume_cut_max: f64,
}

/// The quality budget: the quality minutes of a week, as a share of it.
#[derive(Clone, Debug, PartialEq)]
pub struct QualityBudget {
    /// The citation.
    pub citation: String,
    /// The short end of the share.
    pub share_min: f64,
    /// The long end of the share.
    pub share_max: f64,
}

/// The rules, as the file carries them.
#[derive(Clone, Debug, PartialEq)]
pub struct MethodRules {
    /// Every rule, in the file's own order.
    pub rules: Vec<Rule>,
    /// The hard/easy pattern.
    pub hard_easy: HardEasy,
    /// The recovery week.
    pub recovery: RecoveryWeek,
    /// The mileage progression.
    pub progression: Progression,
    /// The long run.
    pub long_run: LongRun,
    /// The VO₂max session.
    pub vo2max: Vo2maxSession,
    /// The taper.
    pub taper: Taper,
    /// The quality budget.
    pub quality_budget: QualityBudget,
}

impl MethodRules {
    /// The rule with this id, when the file has one.
    pub fn rule(&self, id: &str) -> Option<&Rule> {
        self.rules.iter().find(|rule| rule.id == id)
    }
}

/// The rules, read from the file the crate carries.
///
/// The file is read once, when the rules are first needed: the phone pays
/// nothing for it at startup, and the data cannot go missing from the
/// binary.
pub fn rules() -> &'static MethodRules {
    static RULES: OnceLock<MethodRules> = OnceLock::new();
    RULES.get_or_init(|| read_rules(RULES_JSON))
}

/// Read the rules from the file's own text.
///
/// A file that cannot be read is **no rules with a reason** — never a rule
/// that is not there, and never a panic.
fn read_rules(text: &str) -> MethodRules {
    let parsed = match crate::plan_bases::json::Reader::read(text) {
        Some(parsed) => parsed,
        None => return empty_rules(),
    };
    let list = match parsed.get("rules").and_then(Value::as_array) {
        Some(list) => list.to_vec(),
        None => return empty_rules(),
    };
    let mut rules = Vec::new();
    let mut hard_easy = None;
    let mut recovery = None;
    let mut progression = None;
    let mut long_run = None;
    let mut vo2max = None;
    let mut taper = None;
    let mut quality_budget = None;
    for value in &list {
        let id = value.get("id").and_then(Value::as_str).unwrap_or_default();
        let citation = value
            .get("citation")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let about = value
            .get("about")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        rules.push(Rule {
            id: id.to_string(),
            citation: citation.clone(),
            about: about.clone(),
        });
        match id {
            "book.hard_easy_pattern" => {
                hard_easy = Some(HardEasy {
                    citation,
                    pattern: value
                        .get("pattern")
                        .and_then(Value::as_array)
                        .map(|items| {
                            items
                                .iter()
                                .filter_map(Value::as_str)
                                .map(str::to_string)
                                .collect()
                        })
                        .unwrap_or_default(),
                })
            }
            "book.recovery_week" => {
                recovery = Some(RecoveryWeek {
                    citation,
                    volume_share_max: value
                        .get("volume_share_max")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.8),
                    long_run_share_max: value
                        .get("long_run_share_max")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.8),
                    vo2max: value
                        .get("vo2max")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    tempo: value.get("tempo").and_then(Value::as_bool).unwrap_or(false),
                })
            }
            "book.mileage_progression" => {
                progression = Some(Progression {
                    citation,
                    weekly_growth_max: value
                        .get("weekly_growth_max")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.10),
                    consecutive_increases_max: value
                        .get("consecutive_increases_max")
                        .and_then(Value::as_f64)
                        .unwrap_or(3.0) as usize,
                })
            }
            "book.long_run" => {
                long_run = Some(LongRun {
                    citation,
                    long_run_min_m: value
                        .get("long_run_min_m")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                    medium_long_min_m: value
                        .get("medium_long_min_m")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                    medium_long_max_m: value
                        .get("medium_long_max_m")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                })
            }
            "book.vo2max_workout" => {
                vo2max = Some(Vo2maxSession {
                    citation,
                    rep_distance_min_m: value
                        .get("rep_distance_min_m")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                    rep_distance_max_m: value
                        .get("rep_distance_max_m")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                    rep_longest_m: value
                        .get("rep_longest_m")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                    rep_duration_min_s: value
                        .get("rep_duration_min_s")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                    rep_duration_max_s: value
                        .get("rep_duration_max_s")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                    total_distance_min_m: value
                        .get("total_distance_min_m")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                    total_distance_max_m: value
                        .get("total_distance_max_m")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                    recovery_share_min: value
                        .get("recovery_share_min")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                    recovery_share_max: value
                        .get("recovery_share_max")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                })
            }
            "book.taper" => {
                taper = Some(Taper {
                    citation,
                    weeks: value.get("weeks").and_then(Value::as_f64).unwrap_or(2.0) as usize,
                    volume_cut_min: value
                        .get("volume_cut_min")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.20),
                    volume_cut_max: value
                        .get("volume_cut_max")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.60),
                })
            }
            "norwegian.quality_budget" => {
                quality_budget = Some(QualityBudget {
                    citation,
                    share_min: value
                        .get("share_min")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.20),
                    share_max: value
                        .get("share_max")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.25),
                })
            }
            _ => {}
        }
    }
    MethodRules {
        rules,
        hard_easy: hard_easy.unwrap_or_else(|| HardEasy {
            citation: String::new(),
            pattern: Vec::new(),
        }),
        recovery: recovery.unwrap_or_else(|| RecoveryWeek {
            citation: String::new(),
            volume_share_max: 0.80,
            long_run_share_max: 0.80,
            vo2max: false,
            tempo: false,
        }),
        progression: progression.unwrap_or_else(|| Progression {
            citation: String::new(),
            weekly_growth_max: 0.10,
            consecutive_increases_max: 3,
        }),
        long_run: long_run.unwrap_or_else(|| LongRun {
            citation: String::new(),
            long_run_min_m: 0.0,
            medium_long_min_m: 0.0,
            medium_long_max_m: 0.0,
        }),
        vo2max: vo2max.unwrap_or_else(|| Vo2maxSession {
            citation: String::new(),
            rep_distance_min_m: 0.0,
            rep_distance_max_m: 0.0,
            rep_longest_m: 0.0,
            rep_duration_min_s: 0.0,
            rep_duration_max_s: 0.0,
            total_distance_min_m: 0.0,
            total_distance_max_m: 0.0,
            recovery_share_min: 0.0,
            recovery_share_max: 0.0,
        }),
        taper: taper.unwrap_or_else(|| Taper {
            citation: String::new(),
            weeks: 2,
            volume_cut_min: 0.20,
            volume_cut_max: 0.60,
        }),
        quality_budget: quality_budget.unwrap_or_else(|| QualityBudget {
            citation: String::new(),
            share_min: 0.20,
            share_max: 0.25,
        }),
    }
}

/// The rules, when the file holds none.
fn empty_rules() -> MethodRules {
    read_rules("{\"rules\":[]}")
}

// ------------------------------------------------------- the plan's week

/// One planned session, as the checker reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct PlannedSession {
    /// What kind of session it is.
    pub kind: SessionKind,
    /// The distance the session asks for, in metres.
    pub distance_m: Option<f64>,
    /// The quality minutes the session carries.
    pub quality_minutes: Option<f64>,
    /// The length of one repetition, in minutes.
    pub rep_minutes: Option<f64>,
    /// The recovery between the repetitions, in minutes.
    pub recovery_minutes: Option<f64>,
}

impl PlannedSession {
    /// A session of a kind, with a distance.
    pub fn new(kind: SessionKind, distance_m: Option<f64>) -> Self {
        Self {
            kind,
            distance_m,
            quality_minutes: None,
            rep_minutes: None,
            recovery_minutes: None,
        }
    }
}

impl From<&PlanSession> for PlannedSession {
    fn from(session: &PlanSession) -> Self {
        let mut planned = PlannedSession::new(session.kind.clone(), session.target_distance_m);
        if let Some(SessionShape::Reps(shape)) = &session.shape {
            planned.rep_minutes = Some(shape.duration_s as f64 / 60.0);
            planned.recovery_minutes = shape.recovery_s.map(|seconds| seconds as f64 / 60.0);
            planned.quality_minutes = Some(shape.reps as f64 * shape.duration_s as f64 / 60.0);
        }
        planned
    }
}

/// A planned week, as the checker reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Week {
    /// The week's number.
    pub number: usize,
    /// Whether the week is a recovery week.
    pub recovery: bool,
    /// Whether the week is a taper week.
    pub taper: bool,
    /// The volume the week asks for, in metres.
    ///
    /// **The caller's own number**: the sum of the sessions' targets is the
    /// plan's volume, and the caller is the one that knows it.
    pub volume_m: f64,
    /// The volume the week's growth is measured against, in metres.
    ///
    /// `None` when there is nothing to measure it against — the first week
    /// of a block.
    pub compare_volume_m: Option<f64>,
    /// The peak the taper is measured against, in metres.
    pub peak_volume_m: Option<f64>,
    /// The long run of the previous week, in metres.
    pub previous_long_run_m: Option<f64>,
    /// The sessions of the week.
    pub sessions: Vec<PlannedSession>,
}

impl Week {
    /// A week of a number, with its sessions.
    pub fn new(number: usize, sessions: Vec<PlannedSession>) -> Self {
        let volume_m = sessions
            .iter()
            .filter_map(|session| session.distance_m)
            .sum();
        Self {
            number,
            recovery: false,
            taper: false,
            volume_m,
            compare_volume_m: None,
            peak_volume_m: None,
            previous_long_run_m: None,
            sessions,
        }
    }

    /// The week's long run, in metres.
    pub fn long_run_m(&self) -> Option<f64> {
        self.sessions
            .iter()
            .filter(|session| session.kind == SessionKind::Long)
            .filter_map(|session| session.distance_m)
            .max_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal))
    }

    /// The week's quality minutes.
    pub fn quality_minutes(&self) -> f64 {
        self.sessions
            .iter()
            .filter_map(|session| session.quality_minutes)
            .sum()
    }
}

/// A finding: the rule, where it is printed, and what the plan does.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    /// The rule the finding is about.
    pub rule_id: String,
    /// Where the rule is printed.
    pub citation: String,
    /// What the plan does, in plain numbers.
    pub line: String,
}

/// Read a planned week against the rules.
///
/// **The findings are facts about the plan.** They name the rule, the
/// chapter and the numbers; they never grade the athlete and never say what
/// to do about it.
pub fn check_week(week: &Week) -> Vec<Finding> {
    let rules = rules();
    let mut findings = Vec::new();

    // The recovery week: the volume, the long run, and what it may not hold.
    if week.recovery {
        if let Some(previous) = week.compare_volume_m.filter(|previous| *previous > 0.0) {
            let share = week.volume_m / previous;
            if share > rules.recovery.volume_share_max {
                findings.push(Finding {
                    rule_id: "book.recovery_week".to_string(),
                    citation: rules.recovery.citation.clone(),
                    line: format!(
                        "week {}: {:.0} km is {:.0} % of the {:.0} km before it, and a \
                         recovery week holds at most {:.0} %",
                        week.number,
                        week.volume_m / 1_000.0,
                        share * 100.0,
                        previous / 1_000.0,
                        rules.recovery.volume_share_max * 100.0
                    ),
                });
            }
        }
        if let (Some(previous), Some(current)) = (week.previous_long_run_m, week.long_run_m()) {
            if previous > 0.0 {
                let share = current / previous;
                if share > rules.recovery.long_run_share_max {
                    findings.push(Finding {
                        rule_id: "book.recovery_week".to_string(),
                        citation: rules.recovery.citation.clone(),
                        line: format!(
                            "week {}: the long run is {:.0} km, {:.0} % of the {:.0} km \
                             before it, and a recovery week holds at most {:.0} %",
                            week.number,
                            current / 1_000.0,
                            share * 100.0,
                            previous / 1_000.0,
                            rules.recovery.long_run_share_max * 100.0
                        ),
                    });
                }
            }
        }
        for session in &week.sessions {
            let held = match session.kind {
                SessionKind::Threshold if !rules.recovery.tempo => Some("a tempo"),
                SessionKind::Vo2Max if !rules.recovery.vo2max => Some("a VO₂max session"),
                _ => None,
            };
            if let Some(held) = held {
                findings.push(Finding {
                    rule_id: "book.recovery_week".to_string(),
                    citation: rules.recovery.citation.clone(),
                    line: format!("week {}: a recovery week holds {}", week.number, held),
                });
            }
        }
    }

    // The progression: how fast the week grew.
    if let Some(previous) = week.compare_volume_m.filter(|previous| *previous > 0.0) {
        if week.volume_m > previous {
            let growth = (week.volume_m - previous) / previous;
            if growth > rules.progression.weekly_growth_max {
                findings.push(Finding {
                    rule_id: "book.mileage_progression".to_string(),
                    citation: rules.progression.citation.clone(),
                    line: format!(
                        "week {}: {:.0} km to {:.0} km is {:.0} %, and the book grows a \
                         week by at most {:.0} %",
                        week.number,
                        previous / 1_000.0,
                        week.volume_m / 1_000.0,
                        growth * 100.0,
                        rules.progression.weekly_growth_max * 100.0
                    ),
                });
            }
        }
    }

    // The taper: how far the plan came down.
    if week.taper {
        if let Some(peak) = week.peak_volume_m.filter(|peak| *peak > 0.0) {
            let cut = (peak - week.volume_m) / peak;
            if cut < rules.taper.volume_cut_min || cut > rules.taper.volume_cut_max {
                findings.push(Finding {
                    rule_id: "book.taper".to_string(),
                    citation: rules.taper.citation.clone(),
                    line: format!(
                        "week {}: the cut from the {:.0} km peak is {:.0} %, and the taper \
                         takes off {:.0} to {:.0} %",
                        week.number,
                        peak / 1_000.0,
                        cut * 100.0,
                        rules.taper.volume_cut_min * 100.0,
                        rules.taper.volume_cut_max * 100.0
                    ),
                });
            }
        }
    }

    // The quality budget: the quality minutes of the week.
    if week.volume_m > 0.0 {
        let share = week.quality_minutes() / (week.volume_m / 1_000.0 * 7.0);
        if share > rules.quality_budget.share_max {
            findings.push(Finding {
                rule_id: "norwegian.quality_budget".to_string(),
                citation: rules.quality_budget.citation.clone(),
                line: format!(
                    "week {}: {:.0} quality minutes is {:.0} % of the week's running time, \
                     and the guide's budget is {:.0} to {:.0} %",
                    week.number,
                    week.quality_minutes(),
                    share * 100.0,
                    rules.quality_budget.share_min * 100.0,
                    rules.quality_budget.share_max * 100.0
                ),
            });
        }
    }

    // The VO₂max session: its repetitions and its recovery.
    for session in &week.sessions {
        if session.kind != SessionKind::Vo2Max {
            continue;
        }
        if let Some(rep) = session.rep_minutes {
            let seconds = rep * 60.0;
            if seconds < rules.vo2max.rep_duration_min_s
                || seconds > rules.vo2max.rep_duration_max_s
            {
                findings.push(Finding {
                    rule_id: "book.vo2max_workout".to_string(),
                    citation: rules.vo2max.citation.clone(),
                    line: format!(
                        "week {}: a repetition of {:.0} s, and the book's repetitions run \
                         from {:.0} to {:.0} s",
                        week.number,
                        seconds,
                        rules.vo2max.rep_duration_min_s,
                        rules.vo2max.rep_duration_max_s
                    ),
                });
            }
        }
        if let (Some(rep), Some(recovery)) = (session.rep_minutes, session.recovery_minutes) {
            if rep > 0.0 {
                let share = recovery / rep;
                if share < rules.vo2max.recovery_share_min
                    || share > rules.vo2max.recovery_share_max
                {
                    findings.push(Finding {
                        rule_id: "book.vo2max_workout".to_string(),
                        citation: rules.vo2max.citation.clone(),
                        line: format!(
                            "week {}: the recovery is {:.0} % of the interval time, and the \
                             book jogs for {:.0} to {:.0} % of it",
                            week.number,
                            share * 100.0,
                            rules.vo2max.recovery_share_min * 100.0,
                            rules.vo2max.recovery_share_max * 100.0
                        ),
                    });
                }
            }
        }
    }

    findings
}

/// The days of a week, from the Monday of that week.
///
/// A week is seven days from Monday, and the plan's own week is the one
/// the sessions sit in.
pub fn week_of(day: Date) -> (Date, Date) {
    let start = crate::plan::week_start(day);
    (start, start.add_days(6))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    /// The crate's own file.
    fn crate_file() -> &'static str {
        RULES_JSON
    }

    /// The exploration copy, read by the same reader.
    fn exploration_file() -> String {
        std::fs::read_to_string("../../exploration/method-rules.json")
            .expect("the exploration copy of the rules")
    }

    #[test]
    fn every_rule_carries_its_id_its_citation_and_its_wording() {
        let rules = rules();
        assert!(!rules.rules.is_empty());
        for rule in &rules.rules {
            assert!(!rule.id.is_empty());
            assert!(!rule.citation.is_empty(), "{} has no citation", rule.id);
            assert!(!rule.about.is_empty(), "{} has no wording", rule.id);
        }
    }

    #[test]
    fn the_rules_the_plan_is_measured_against_are_the_books_own() {
        let rules = rules();
        assert_eq!(rules.recovery.volume_share_max, 0.80);
        assert_eq!(rules.recovery.long_run_share_max, 0.80);
        assert!(!rules.recovery.vo2max);
        assert!(!rules.recovery.tempo);
        assert_eq!(rules.progression.weekly_growth_max, 0.10);
        assert_eq!(rules.progression.consecutive_increases_max, 3);
        assert_eq!(rules.vo2max.rep_duration_min_s, 120.0);
        assert_eq!(rules.vo2max.rep_duration_max_s, 360.0);
        assert_eq!(rules.vo2max.total_distance_min_m, 5_000.0);
        assert_eq!(rules.vo2max.total_distance_max_m, 8_000.0);
        assert_eq!(rules.taper.weeks, 2);
        assert_eq!(rules.taper.volume_cut_min, 0.20);
        assert_eq!(rules.taper.volume_cut_max, 0.60);
        assert_eq!(rules.quality_budget.share_max, 0.25);
        // The long run: 17 miles, and the medium-long run's own span.
        assert!((rules.long_run.long_run_min_m - 27_358.85).abs() < 0.01);
    }

    #[test]
    fn the_exploration_copy_and_the_crates_copy_are_the_same_rules() {
        let crate_copy = read_rules(crate_file());
        let exploration = read_rules(&exploration_file());
        assert_eq!(crate_copy, exploration);
    }

    #[test]
    fn a_recovery_week_that_holds_a_tempo_is_a_finding() {
        let mut week = Week::new(
            4,
            vec![PlannedSession::new(SessionKind::Threshold, Some(8_000.0))],
        );
        week.recovery = true;
        week.compare_volume_m = Some(52_000.0);
        let findings = check_week(&week);
        assert!(
            findings
                .iter()
                .any(|finding| finding.rule_id == "book.recovery_week"),
            "{:?}",
            findings
        );
    }

    #[test]
    fn a_week_that_grows_too_fast_is_a_finding() {
        let mut week = Week::new(
            2,
            vec![PlannedSession::new(SessionKind::Easy, Some(60_000.0))],
        );
        week.compare_volume_m = Some(44_000.0);
        let findings = check_week(&week);
        assert!(
            findings
                .iter()
                .any(|finding| finding.rule_id == "book.mileage_progression"),
            "{:?}",
            findings
        );
    }

    #[test]
    fn a_week_that_holds_the_rules_has_no_findings() {
        let mut week = Week::new(
            1,
            vec![
                PlannedSession::new(SessionKind::Easy, Some(6_000.0)),
                PlannedSession::new(SessionKind::Long, Some(13_000.0)),
            ],
        );
        week.compare_volume_m = Some(44_000.0);
        let findings = check_week(&week);
        assert!(findings.is_empty(), "{:?}", findings);
    }
}
