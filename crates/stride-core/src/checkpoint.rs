//! The checkpoint: the week that ended, against the plan, with the plan's
//! own rule.
//!
//! ## What a checkpoint is
//!
//! A checkpoint is **a week against the plan**, read at the moment it is
//! asked for: the week's sessions and what happened on them, the readings
//! the week carries, **the plan's own rule**, and **the athlete's own
//! decision**.
//!
//! It is **not** a report card. There is no score, no grade and no verdict
//! anywhere in it, and the app never says which branch of the plan's rule
//! the week falls in: the rig states the facts, the plan states its rule,
//! and the athlete decides.
//!
//! ## The rule is the plan's own
//!
//! The rule is **quoted**, not paraphrased and not applied. It lives in the
//! plan's own notes — the words the athlete wrote with the plan — and the
//! checkpoint carries them as they stand, line by line, with the place
//! they are printed. A plan that carries no words of its own has no rule
//! to quote, and the answer says so.
//!
//! ## The readings
//!
//! Each reading is a **number with its sample size**: the easy pace and
//! heart rate against the fortnight before, the week's time in each zone,
//! the week's load, the vitals. A reading that is not there is named with
//! its reason, and it is never a zero.
//!
//! ## What is not here
//!
//! * **The repetition decay** — the first repetition against the last —
//!   needs the workout steps in the run's own file, and no file the rig
//!   holds carries them. It is **named as missing** and never
//!   approximated.
//! * **Soreness, sleep quality and motivation** are the athlete's own. They
//!   are not a measurement the rig makes, and the rig does not invent one:
//!   they belong to the athlete's own decision, in the athlete's own words.

use crate::date::Date;
use crate::strings;

/// Where the checkpoint stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckpointState {
    /// No plan is in force.
    NoPlan,
    /// The week has not begun.
    NotStarted,
    /// The week is running: it has not ended yet.
    Running,
    /// The week that ended.
    Complete,
}

impl CheckpointState {
    /// The stable name of this state.
    pub fn as_str(self) -> &'static str {
        match self {
            CheckpointState::NoPlan => "no_plan",
            CheckpointState::NotStarted => "not_started",
            CheckpointState::Running => "running",
            CheckpointState::Complete => "complete",
        }
    }

    /// The state's own sentence.
    pub fn line(self) -> Option<String> {
        let id = match self {
            CheckpointState::NoPlan => "statement.checkpoint.state.no_plan",
            CheckpointState::NotStarted => "statement.checkpoint.state.not_started",
            CheckpointState::Running => "statement.checkpoint.state.running",
            CheckpointState::Complete => "statement.checkpoint.state.complete",
        };
        strings::render(id, &[])
    }
}

/// The week the checkpoint is about.
#[derive(Clone, Debug, PartialEq)]
pub struct Week {
    /// The first day of the week.
    pub start: Date,
    /// The last day of the week.
    pub end: Date,
    /// The week that ended, as the day it is named by.
    pub day: Date,
}

/// One reading the week carries.
///
/// **A number with its sample size.** The value is the reading, the
/// previous is what it is compared against, and the sample is how many
/// comparable days the reading was made from.
#[derive(Clone, Debug, PartialEq)]
pub struct Evidence {
    /// The lens the reading came from: `week`, `steady`, `stimulus`,
    /// `load`, `vitals` or `judgement`.
    pub lens: String,
    /// What was measured.
    pub what: String,
    /// The reading itself.
    pub value: Option<String>,
    /// What the reading is compared against.
    pub previous: Option<String>,
    /// How many comparable days the reading was made from.
    pub sample: Option<i64>,
    /// The reading's own reason, when it has one.
    ///
    /// A number read from one run is that run, and the measure says so:
    /// the reason rides with the reading and not in place of it.
    pub note: Option<String>,
    /// Where the lens is printed.
    pub cite: String,
}

/// The plan's own rule, as the plan wrote it.
///
/// **Quoted, never applied.** The lines are the plan's own words, in the
/// plan's own order, and the rig does not say which of them the week
/// falls in.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    /// Where the plan's own words are printed.
    pub cite: String,
    /// The plan's own words, line by line.
    pub lines: Vec<String>,
}

/// The athlete's own decision, as the athlete wrote it.
#[derive(Clone, Debug, PartialEq)]
pub struct Decision {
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
}

impl Decision {
    /// Where the decision is printed.
    pub fn cite(&self) -> Option<String> {
        strings::render("statement.checkpoint.decision.cite", &[])
    }
}

/// A value the checkpoint does not have, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct Missing {
    /// What is not there.
    pub what: String,
    /// Why it is not there.
    pub why: String,
}

/// The checkpoint: the week against the plan, with the plan's own rule.
#[derive(Clone, Debug, PartialEq)]
pub struct Checkpoint {
    /// Where the checkpoint stands.
    pub state: CheckpointState,
    /// The state's own sentence.
    pub state_line: Option<String>,
    /// The week the checkpoint is about.
    pub week: Option<Week>,
    /// The plan's own rule.
    pub rule: Option<Rule>,
    /// The readings the week carries.
    pub evidence: Vec<Evidence>,
    /// The athlete's own decision.
    pub decision: Option<Decision>,
    /// The values the checkpoint does not have.
    pub missing: Vec<Missing>,
}

/// The checkpoint, assembled from the parts the reader has.
///
/// The rule is the plan's own words: they are quoted as they stand, and
/// the rig says nothing about them.
pub fn checkpoint(
    state: CheckpointState,
    week: Option<Week>,
    plan_words: Option<&str>,
    evidence: Vec<Evidence>,
    decision: Option<Decision>,
    missing: Vec<Missing>,
) -> Checkpoint {
    Checkpoint {
        state,
        state_line: state.line(),
        week,
        rule: rule_of(plan_words),
        evidence,
        decision,
        missing,
    }
}

/// The plan's own rule, quoted.
///
/// **The plan's own notes, line by line.** A blank line is not a line, and
/// a plan that carries no words has no rule to quote.
pub fn rule_of(words: Option<&str>) -> Option<Rule> {
    let text = words?;
    let lines: Vec<String> = text
        .lines()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        return None;
    }
    Some(Rule {
        cite: strings::render("statement.checkpoint.rule.cite", &[]).unwrap_or_default(),
        lines,
    })
}

/// The repetition decay, named as missing.
///
/// The first repetition against the last is the watch's own: it comes from
/// the workout steps in the run's own file, and no file the rig holds
/// carries them. **It is never approximated.**
pub fn rep_decay_missing() -> Missing {
    Missing {
        what: strings::render("statement.checkpoint.missing.rep_decay", &[]).unwrap_or_default(),
        why: strings::render("statement.checkpoint.missing.rep_decay.why", &[]).unwrap_or_default(),
    }
}

/// The plan's own words are not there.
///
/// A plan that carries no notes of its own has no rule for the athlete to
/// read, and the answer says so rather than printing one of the app's.
pub fn rule_missing() -> Missing {
    Missing {
        what: strings::render("statement.checkpoint.missing.rule", &[]).unwrap_or_default(),
        why: strings::render("statement.checkpoint.missing.rule.why", &[]).unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn the_rule_is_the_plans_own_words_line_by_line() {
        let rule = rule_of(Some(
            "all green: progress as written\n\none amber: hold the volume",
        ))
        .expect("a rule");
        assert_eq!(rule.lines.len(), 2);
        assert_eq!(rule.lines[0], "all green: progress as written");
        assert!(!rule.cite.is_empty());
    }

    #[test]
    fn a_plan_with_no_words_of_its_own_has_no_rule() {
        assert!(rule_of(None).is_none());
        assert!(rule_of(Some("   \n  ")).is_none());
    }

    #[test]
    fn the_states_have_their_own_sentences() {
        for state in [
            CheckpointState::NoPlan,
            CheckpointState::NotStarted,
            CheckpointState::Running,
            CheckpointState::Complete,
        ] {
            let line = state.line().expect("a line");
            assert!(!line.is_empty());
        }
    }
}
