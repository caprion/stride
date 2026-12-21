//! The amendment: the future sessions of the block, changed, with the
//! method's rules read against the change.
//!
//! ## What an amendment is
//!
//! An amendment is **the athlete's decision** and **the future sessions it
//! changed**. The rig decides nothing: the decision is the athlete's own
//! words, and the rig writes what the decision says and reads it against
//! the methods' own rules.
//!
//! ## The rules
//!
//! The block is read against the rules in [`crate::method_rules`] — the
//! recovery week, the progression, the taper, the VO₂max workout and the
//! quality budget. The plan maker reads the same file, so the plan and the
//! app cannot disagree about what the book says.
//!
//! **A finding the block already carried is not the amendment's.** The
//! check reads the block before the change and the block after it, and the
//! findings that are **new** are the amendment's. A block that already
//! breaks a rule is reported as the block's own, and the athlete decides
//! what to do about it — the rig does not refuse an amendment for a finding
//! the plan already carried.
//!
//! **A rule that cannot be read is named, not assumed.** The book's
//! recovery week is the plan's **own** week: a block that does not say
//! which of its weeks is a recovery week cannot be read against that rule,
//! and the answer names the rule and says why it was not read.
//!
//! ## What an amendment may change
//!
//! **The future sessions of the block.** A day that has passed is a fact
//! and not a plan, so a change to a day before today is refused. The
//! sessions themselves carry their kind, their words, their target and
//! their shape; the day a session sits on is not moved by an amendment —
//! a session that moves to another day is a different session, and the
//! rig does not invent one.
//!
//! There is no clock here: the day is an argument, and the facts of the
//! block are the caller's.

use crate::date::Date;
use crate::method_rules::{self, Finding, PlannedSession, Week};
use crate::plan::{PlanSession, SessionKind, SessionShape};
use crate::strings;

/// The plan's own role for a **recovery** week.
pub const ROLE_RECOVER: &str = "recover";
/// The plan's own role for the week the plan **comes down** in.
pub const ROLE_TAPER: &str = "taper";
/// The plan's own role for the **race** week.
pub const ROLE_RACE: &str = "race";

/// One session of the block, with the plan's own role for its week.
///
/// The role is the plan's own word: the plan file says which of its weeks
/// is a recovery week, and the rig reads it. A block that carries none is
/// a block that does not say — see [`check`].
#[derive(Clone, Debug, PartialEq)]
pub struct Planned {
    /// The session itself.
    pub session: PlanSession,
    /// The plan's own role for the week the session sits in.
    ///
    /// `None` when the plan carried none.
    pub week_role: Option<String>,
}

impl Planned {
    /// A session with no role.
    pub fn new(session: PlanSession) -> Self {
        Self {
            session,
            week_role: None,
        }
    }

    /// The session, with the plan's own role for its week.
    pub fn with_role(session: PlanSession, week_role: Option<String>) -> Self {
        Self { session, week_role }
    }
}

/// One change to one session of the block.
///
/// **A field that is absent is a field that does not change.** The change
/// says what the session becomes; everything it does not name stays as it
/// was.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    /// The day the session falls on.
    pub date: Date,
    /// The session's new kind, when the change gives one.
    pub kind: Option<SessionKind>,
    /// The session's new title, when the change gives one.
    pub title: Option<String>,
    /// The session's new details, when the change gives one.
    pub details: Option<String>,
    /// The session's new target distance, in metres, when the change gives
    /// one.
    pub target_distance_m: Option<f64>,
    /// The session's new shape, when the change gives one.
    pub shape: Option<SessionShape>,
    /// The session's new training block, when the change gives one.
    ///
    /// The block is the gym work or the plyometric work the day carries,
    /// by the block's own id. A change that does not name one leaves the
    /// block as it was.
    pub training: Option<String>,
}

impl Change {
    /// A change to the session on a day.
    pub fn new(date: Date) -> Self {
        Self {
            date,
            kind: None,
            title: None,
            details: None,
            target_distance_m: None,
            shape: None,
            training: None,
        }
    }

    /// Whether the change says anything at all.
    pub fn is_empty(&self) -> bool {
        self.kind.is_none()
            && self.title.is_none()
            && self.details.is_none()
            && self.target_distance_m.is_none()
            && self.shape.is_none()
    }
}

/// What an amendment would refuse, and why.
///
/// Every refusal is the core's own reason: the app writes none of its own,
/// and the refusal says what is wrong with the request in the rig's words.
#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    /// No plan is in force.
    NoPlan,
    /// The plan in force is the baseline: it is inferred, and an inference
    /// is not a prescription.
    NotAPlan,
    /// The amendment carries no decision.
    NoDecision,
    /// The change says nothing to change.
    NoChange,
    /// The block holds no session on that day.
    UnknownSession {
        /// The day the change named.
        date: Date,
    },
    /// The day has passed: it is a fact, and not a plan.
    PassedDay {
        /// The day the change named.
        date: Date,
    },
    /// The amendment breaks a rule the block kept before.
    BreaksRule {
        /// The findings the amendment creates.
        findings: Vec<Finding>,
    },
}

impl Refusal {
    /// The stable name of the refusal.
    pub fn as_str(&self) -> &'static str {
        match self {
            Refusal::NoPlan => "no_plan",
            Refusal::NotAPlan => "not_a_plan",
            Refusal::NoDecision => "no_decision",
            Refusal::NoChange => "no_change",
            Refusal::UnknownSession { .. } => "unknown_session",
            Refusal::PassedDay { .. } => "passed_day",
            Refusal::BreaksRule { .. } => "breaks_rule",
        }
    }

    /// The refusal's reason, in the runner's words.
    pub fn reason(&self) -> Option<String> {
        match self {
            Refusal::NoPlan => strings::render("statement.checkpoint.refusal.no_plan", &[]),
            Refusal::NotAPlan => strings::render("statement.checkpoint.refusal.not_a_plan", &[]),
            Refusal::NoDecision => strings::render("statement.checkpoint.refusal.no_decision", &[]),
            Refusal::NoChange => strings::render("statement.checkpoint.refusal.no_change", &[]),
            Refusal::UnknownSession { date } => {
                let date = date.to_iso();
                strings::render(
                    "statement.checkpoint.refusal.unknown_session",
                    &[("date", &date)],
                )
            }
            Refusal::PassedDay { date } => {
                let date = date.to_iso();
                strings::render(
                    "statement.checkpoint.refusal.passed_day",
                    &[("date", &date)],
                )
            }
            Refusal::BreaksRule { findings } => {
                let lines = findings
                    .iter()
                    .map(|finding| finding.line.clone())
                    .collect::<Vec<_>>()
                    .join("; ");
                strings::render(
                    "statement.checkpoint.refusal.breaks_rule",
                    &[("findings", &lines)],
                )
            }
        }
    }
}

/// One week of the block, as the checker reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockWeek {
    /// The week's number, from one.
    pub number: usize,
    /// The first day of the week.
    pub start: Date,
    /// The last day of the week.
    pub end: Date,
    /// The volume the week asks for, in metres.
    pub volume_m: f64,
    /// The plan's own role for the week, when the plan carried one.
    pub role: Option<String>,
    /// The sessions of the week.
    pub sessions: Vec<PlannedSession>,
}

/// The block's weeks, oldest first.
///
/// **A week is the calendar week**: Monday through Sunday, the same week
/// the plan's own routes use. The week's number is its place in the block,
/// and its role is the plan's own word for it.
pub fn weeks_of(planned: &[Planned]) -> Vec<BlockWeek> {
    let mut weeks: Vec<BlockWeek> = Vec::new();
    for entry in planned.iter() {
        let start = crate::plan::week_start(entry.session.date);
        let end = start.add_days(6);
        let volume = entry.session.target_distance_m.unwrap_or(0.0);
        let role = entry.week_role.clone();
        match weeks.iter_mut().find(|week| week.start == start) {
            Some(week) => {
                week.volume_m += volume;
                week.sessions.push(PlannedSession::from(&entry.session));
                if week.role.is_none() {
                    week.role = role;
                }
            }
            None => weeks.push(BlockWeek {
                number: weeks.len() + 1,
                start,
                end,
                volume_m: volume,
                role,
                sessions: vec![PlannedSession::from(&entry.session)],
            }),
        }
    }
    for (index, week) in weeks.iter_mut().enumerate() {
        week.number = index + 1;
    }
    weeks
}

/// What the check found.
///
/// The findings are **facts about the plan**: they name the rule, the
/// chapter and the numbers. They never grade the athlete and never say
/// what to do.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Check {
    /// The findings of the weeks the amendment touches.
    ///
    /// **A finding in a week the athlete is changing is the amendment's
    /// business**: the plan maker reads the whole block and stops on any
    /// finding, and the rig does the same for the weeks the decision
    /// touches.
    pub findings: Vec<Finding>,
    /// The findings of the weeks the amendment does not touch.
    ///
    /// They are the block's own, and they are reported beside the
    /// amendment's.
    pub existing: Vec<Finding>,
    /// The rules that could not be read, and why.
    pub unread: Vec<Unread>,
}

impl Check {
    /// Whether the amendment breaks a rule the block kept before.
    pub fn breaks_a_rule(&self) -> bool {
        !self.findings.is_empty()
    }
}

/// A rule the check could not read, and the reason.
#[derive(Clone, Debug, PartialEq)]
pub struct Unread {
    /// The rule that was not read.
    pub rule_id: String,
    /// Why it was not read.
    pub why: String,
}

/// Read a block against the method's rules, before and after a change.
///
/// **A rule the amendment breaks is the amendment's, and a rule the block
/// already broke is the block's own.** The block is read twice — once as
/// it is, and once as the change leaves it — and the findings are
/// compared **week by week**: a rule that was already broken in that week
/// is the block's own, whatever the numbers say now, and a rule that is
/// broken where it was not broken before is the amendment's doing.
///
/// The week matters, and so does the week after: cutting a week by two
/// kilometres can leave the **following** week growing by more than the
/// book allows, and that finding is the amendment's — it is the change
/// that made it.
///
/// The rules that need the plan's own week roles — the book's recovery
/// week and its taper — are **not read** when the block does not carry
/// them, and the answer says so rather than assuming a week is a recovery
/// week.
pub fn check(before: &[Planned], after: &[Planned]) -> Check {
    let before_weeks = findings_of(before);
    let after_weeks = findings_of(after);
    let mut findings = Vec::new();
    let mut existing = Vec::new();
    for (index, week_findings) in after_weeks.iter().enumerate() {
        let was = before_weeks.get(index);
        for finding in week_findings.iter() {
            // **The week is the comparison.** A rule the block already
            // broke in that week is the block's own.
            let already = was
                .map(|was| was.iter().any(|was| was.rule_id == finding.rule_id))
                .unwrap_or(false);
            if already {
                existing.push(finding.clone());
            } else {
                findings.push(finding.clone());
            }
        }
    }
    // The findings of the weeks the amendment does not change are the
    // block's own, and they are reported beside the amendment's.
    for (index, week_findings) in before_weeks.iter().enumerate() {
        let still = after_weeks.get(index);
        for finding in week_findings.iter() {
            let kept = still
                .map(|still| still.iter().any(|still| still.rule_id == finding.rule_id))
                .unwrap_or(false);
            if !kept {
                existing.push(finding.clone());
            }
        }
    }
    Check {
        findings,
        existing,
        unread: unread_of(before),
    }
}

/// The rules that could not be read, and why.
///
/// The book's **recovery week** is the plan's own week: the plan says which
/// of its weeks is a recovery week, and a block that does not say cannot be
/// read against that rule.
fn unread_of(planned: &[Planned]) -> Vec<Unread> {
    let weeks = weeks_of(planned);
    if weeks.is_empty() {
        return Vec::new();
    }
    let without = weeks.iter().filter(|week| week.role.is_none()).count();
    if without == 0 {
        return Vec::new();
    }
    let recovery = if without == weeks.len() {
        strings::render("statement.checkpoint.unread.no_roles", &[])
    } else {
        let count = without.to_string();
        strings::render(
            "statement.checkpoint.unread.some_roles",
            &[("count", &count)],
        )
    }
    .unwrap_or_default();
    let taper = if without == weeks.len() {
        strings::render("statement.checkpoint.unread.no_taper", &[])
    } else {
        let count = without.to_string();
        strings::render(
            "statement.checkpoint.unread.some_roles",
            &[("count", &count)],
        )
    }
    .unwrap_or_default();
    vec![
        Unread {
            rule_id: "book.recovery_week".to_string(),
            why: recovery,
        },
        Unread {
            rule_id: "book.taper".to_string(),
            why: taper,
        },
    ]
}

/// The findings of a block, week by week.
fn findings_of(planned: &[Planned]) -> Vec<Vec<Finding>> {
    let weeks = weeks_of(planned);
    let rules = method_rules::rules();
    let mut findings = Vec::with_capacity(weeks.len());
    for (index, week) in weeks.iter().enumerate() {
        let base = base_of(&weeks, index, rules);
        let previous_long = previous_long_run_of(&weeks, index);
        let built = Week {
            number: week.number,
            recovery: is_recovery(week),
            taper: is_taper(&weeks, index),
            volume_m: week.volume_m,
            compare_volume_m: base.map(|week| week.volume_m),
            peak_volume_m: peak_of(&weeks, index),
            previous_long_run_m: previous_long,
            sessions: week.sessions.clone(),
        };
        findings.push(method_rules::check_week(&built));
    }
    findings
}

/// The week a week's growth is measured against.
///
/// **The last week before it that was not a recovery week.** The book
/// counts a cycle of harder weeks and a recovery week, and a week that
/// follows a recovery week is measured against the last week that was not
/// one.
///
/// A block that does not say which of its weeks is a recovery week is read
/// by the **cut** instead: a week whose volume fell by more than the
/// book's own growth threshold is a week the plan came down in, and the
/// week after it is measured against the week before that.
fn base_of<'a>(
    weeks: &'a [BlockWeek],
    index: usize,
    rules: &method_rules::MethodRules,
) -> Option<&'a BlockWeek> {
    let mut cursor = index;
    while cursor > 0 {
        cursor -= 1;
        let week = &weeks[cursor];
        if is_recovery(week) || is_cut(weeks, cursor, rules) {
            continue;
        }
        return Some(week);
    }
    None
}

/// Whether a week is one the plan came down in.
///
/// **The volume fell by more than the book's own growth threshold.** The
/// threshold is the book's: a week that grew by less than it is a cut.
fn is_cut(weeks: &[BlockWeek], index: usize, rules: &method_rules::MethodRules) -> bool {
    let Some(previous) = index.checked_sub(1).map(|before| &weeks[before]) else {
        return false;
    };
    if previous.volume_m <= 0.0 {
        return false;
    }
    weeks[index].volume_m < previous.volume_m * (1.0 - rules.progression.weekly_growth_max)
}

/// Whether a week is the book's recovery week.
///
/// **The plan's own word for it.** A week the plan calls a recovery week is
/// one, and a week the plan does not name is not.
fn is_recovery(week: &BlockWeek) -> bool {
    week.role
        .as_deref()
        .map(|role| role.trim().eq_ignore_ascii_case(ROLE_RECOVER))
        .unwrap_or(false)
}

/// Whether a week is one the plan comes down in.
///
/// **The plan's own words name it**: the taper week and the race week are
/// the plan's own, and a block that carries no words does not say which
/// of its weeks it comes down in. The book's taper rule is then **not
/// read**, and the answer says so.
fn is_taper(weeks: &[BlockWeek], index: usize) -> bool {
    weeks[index]
        .role
        .as_deref()
        .map(|role| {
            let role = role.trim();
            role.eq_ignore_ascii_case(ROLE_TAPER) || role.eq_ignore_ascii_case(ROLE_RACE)
        })
        .unwrap_or(false)
}

/// The peak the taper is measured against.
///
/// **The largest volume up to and including this week** — the plan's own
/// peak, and not a number from anywhere else.
fn peak_of(weeks: &[BlockWeek], index: usize) -> Option<f64> {
    let peak = weeks[..=index]
        .iter()
        .map(|week| week.volume_m)
        .fold(0.0_f64, f64::max);
    if peak > 0.0 {
        Some(peak)
    } else {
        None
    }
}

/// The long run of the week before this one, in metres.
fn previous_long_run_of(weeks: &[BlockWeek], index: usize) -> Option<f64> {
    let previous = index.checked_sub(1)?;
    long_run_of(&weeks[previous])
}

/// The week's long run, in metres.
///
/// The longest run of the week, as the week holds it. A week with no run
/// has no long run, and it is not a zero.
fn long_run_of(week: &BlockWeek) -> Option<f64> {
    week.sessions
        .iter()
        .filter(|session| session.kind == SessionKind::Long)
        .filter_map(|session| session.distance_m)
        .max_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal))
}

/// The block after the changes, or the reason the change cannot be made.
///
/// **Only the future is changed.** A change to a day that has passed is
/// refused: the day is a fact, and the plan does not rewrite facts.
pub fn apply(
    planned: &[Planned],
    changes: &[Change],
    today: Date,
) -> Result<Vec<Planned>, Refusal> {
    let mut after: Vec<Planned> = planned.to_vec();
    for change in changes.iter() {
        if change.is_empty() {
            return Err(Refusal::NoChange);
        }
        if change.date < today {
            return Err(Refusal::PassedDay { date: change.date });
        }
        let found = after
            .iter_mut()
            .find(|entry| entry.session.date == change.date);
        let entry = match found {
            Some(entry) => entry,
            None => return Err(Refusal::UnknownSession { date: change.date }),
        };
        let planned = &mut entry.session;
        if let Some(kind) = change.kind.as_ref() {
            planned.kind = kind.clone();
            // The label is the core's own rendering of the session, and it
            // follows the session: a session that changed its kind has a
            // new label.
            planned.label = crate::plan::session_label(planned);
        }
        if change.target_distance_m.is_some() {
            planned.target_distance_m = change.target_distance_m;
            planned.label = crate::plan::session_label(planned);
        }
        if change.shape.is_some() {
            planned.shape = change.shape.clone();
        }
    }
    Ok(after)
}

/// The sessions the changes touch, oldest first.
///
/// The days the amendment named, whether or not the change was refused:
/// the answer says which days the decision was about.
pub fn days_of(changes: &[Change]) -> Vec<Date> {
    let mut days: Vec<Date> = changes.iter().map(|change| change.date).collect();
    days.sort();
    days.dedup();
    days
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn date(text: &str) -> Date {
        Date::parse(text).expect("a date")
    }

    fn easy(day: &str, metres: f64) -> Planned {
        Planned::new(PlanSession::new(date(day), SessionKind::Easy, Some(metres)))
    }

    fn quality(day: &str, metres: f64, role: Option<&str>) -> Planned {
        Planned::with_role(
            PlanSession::new(date(day), SessionKind::Quality, Some(metres)),
            role.map(|role| role.to_string()),
        )
    }

    #[test]
    fn the_weeks_are_the_calendar_weeks() {
        let planned = vec![
            easy("2027-01-04", 5_000.0),
            easy("2027-01-10", 13_000.0),
            easy("2027-01-11", 6_000.0),
        ];
        let weeks = weeks_of(&planned);
        assert_eq!(weeks.len(), 2);
        assert_eq!(weeks[0].start, date("2027-01-04"));
        assert_eq!(weeks[0].end, date("2027-01-10"));
        assert_eq!(weeks[0].volume_m, 18_000.0);
        assert_eq!(weeks[1].start, date("2027-01-11"));
    }

    #[test]
    fn a_change_to_a_day_that_has_passed_is_refused() {
        let planned = vec![easy("2027-01-04", 5_000.0)];
        let mut change = Change::new(date("2027-01-04"));
        change.target_distance_m = Some(4_000.0);
        let refused = apply(&planned, &[change], date("2027-01-05"));
        assert_eq!(
            refused,
            Err(Refusal::PassedDay {
                date: date("2027-01-04")
            })
        );
    }

    #[test]
    fn a_change_to_a_day_the_block_does_not_hold_is_refused() {
        let planned = vec![easy("2027-01-04", 5_000.0)];
        let mut change = Change::new(date("2027-01-06"));
        change.target_distance_m = Some(4_000.0);
        let refused = apply(&planned, &[change], date("2027-01-05"));
        assert_eq!(
            refused,
            Err(Refusal::UnknownSession {
                date: date("2027-01-06")
            })
        );
    }

    #[test]
    fn a_change_that_says_nothing_is_refused() {
        let planned = vec![easy("2027-01-04", 5_000.0)];
        let refused = apply(
            &planned,
            &[Change::new(date("2027-01-04"))],
            date("2027-01-04"),
        );
        assert_eq!(refused, Err(Refusal::NoChange));
    }

    #[test]
    fn the_change_is_the_sessions_own_words() {
        let planned = vec![easy("2027-01-04", 5_000.0)];
        let mut change = Change::new(date("2027-01-04"));
        change.target_distance_m = Some(4_000.0);
        change.title = Some("Easy run".to_string());
        let after = apply(&planned, &[change], date("2027-01-04")).expect("the change");
        assert_eq!(after[0].session.target_distance_m, Some(4_000.0));
        assert_eq!(after.len(), 1);
    }

    #[test]
    fn a_week_that_grows_too_fast_is_a_finding_the_block_carried() {
        let planned = vec![easy("2027-01-04", 44_000.0), easy("2027-01-11", 60_000.0)];
        let check = check(&planned, &planned);
        assert!(
            check
                .existing
                .iter()
                .any(|finding| finding.rule_id == "book.mileage_progression"),
            "{:?}",
            check.existing
        );
    }

    #[test]
    fn a_finding_the_block_already_carried_is_not_the_amendments() {
        let before = vec![easy("2027-01-04", 44_000.0), easy("2027-01-11", 60_000.0)];
        let mut after = before.clone();
        after[1].session.target_distance_m = Some(61_000.0);
        // The rule the block already broke in that week is the block's own,
        // whatever the numbers say now.
        let check = check(&before, &after);
        assert!(
            !check.breaks_a_rule(),
            "the block's own finding is not the amendment's: {:?}",
            check.findings
        );
        assert!(
            check
                .existing
                .iter()
                .any(|finding| finding.rule_id == "book.mileage_progression"),
            "{:?}",
            check.existing
        );
    }

    #[test]
    fn a_change_that_breaks_a_rule_in_the_next_week_is_the_amendments() {
        // The first week is cut by two kilometres, and the second week now
        // grows by more than the book allows: **the change made the
        // finding**, even though it is in the week after.
        let before = vec![easy("2027-01-04", 46_000.0), easy("2027-01-11", 50_000.0)];
        let mut after = before.clone();
        after[0].session.target_distance_m = Some(44_000.0);
        let check = check(&before, &after);
        assert!(check.breaks_a_rule(), "{:?}", check);
        assert!(
            check
                .findings
                .iter()
                .any(|finding| finding.rule_id == "book.mileage_progression"),
            "{:?}",
            check.findings
        );
    }

    #[test]
    fn a_change_that_breaks_a_rule_is_the_amendments() {
        let before = vec![easy("2027-01-04", 44_000.0), easy("2027-01-11", 46_000.0)];
        let mut after = before.clone();
        after[1].session.target_distance_m = Some(60_000.0);
        let check = check(&before, &after);
        assert!(check.breaks_a_rule(), "{:?}", check);
    }

    #[test]
    fn the_recovery_week_is_read_from_the_plans_own_word() {
        let planned = vec![
            quality("2027-01-04", 10_000.0, Some("build")),
            quality("2027-01-11", 4_000.0, Some("recover")),
        ];
        let check = check(&planned, &planned);
        assert!(check.unread.is_empty(), "{:?}", check.unread);
    }

    #[test]
    fn a_block_with_no_week_roles_says_the_rules_were_not_read() {
        let planned = vec![easy("2027-01-04", 10_000.0)];
        let check = check(&planned, &planned);
        let rules: Vec<&str> = check
            .unread
            .iter()
            .map(|unread| unread.rule_id.as_str())
            .collect();
        assert_eq!(rules, vec!["book.recovery_week", "book.taper"]);
        for unread in check.unread.iter() {
            assert!(!unread.why.is_empty());
        }
    }
}
