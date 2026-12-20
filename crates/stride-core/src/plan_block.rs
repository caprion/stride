//! The block in force, week by week.
//!
//! **The whole block is one domain thing.** A block is a set of weeks, and
//! each week is a set of days the plan named. This module reads that shape
//! out of the plan engine's own results — the statuses the engine computed
//! and the targets it holds — and says which week is over, which week is
//! running and which weeks are still to come.
//!
//! ## What it holds and what it does not
//!
//! It holds the **numbers**: the week's dates, its target in metres, its
//! three counts and the days the plan named. It computes them from the
//! engine's results, so the block's weeks and the plan's week cannot
//! disagree about a session.
//!
//! It writes **no sentence about the athlete**. It does not grade a week,
//! it does not call one a recovery week and it does not say that a week
//! should have gone better: the statuses it counts are the engine's own
//! — *done*, *planned*, *not done* — and nothing more.
//!
//! ## The week is the session's business
//!
//! A week is a **calendar week**, Monday through Sunday: the same week the
//! plan's week route and the athlete's own history use. A day the plan did
//! not name is not a rest day — it is a day the plan said nothing about,
//! and it is not in the week.

use crate::date::Date;
use crate::plan::{week_start, SessionResult, SessionStatus};

/// Where a week stands against the athlete's day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeekState {
    /// The week is over: its last day is before the athlete's day.
    Past,
    /// The week is running: the athlete's day falls inside it.
    Current,
    /// The week is to come: its first day is after the athlete's day.
    Future,
}

impl WeekState {
    /// The stable name of this state.
    ///
    /// It is a name, not a sentence: the screen reads it and writes its
    /// own words, and the core writes no verdict in it.
    pub fn as_str(self) -> &'static str {
        match self {
            WeekState::Past => "past",
            WeekState::Current => "current",
            WeekState::Future => "future",
        }
    }
}

/// The race a block ends on.
///
/// The athlete's own race: the one they declared, on the day they race.
/// The block holds no race of its own — a race is a fact about the
/// athlete, and the plan only says where it falls.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockRace {
    /// The day of the race.
    pub date: Date,
    /// The distance of the race, in metres.
    pub distance_m: f64,
    /// The athlete's own label for the race: "10K".
    pub label: String,
}

/// One week of the block.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockWeek {
    /// The Monday the week starts on.
    pub start: Date,
    /// The Sunday the week ends on.
    pub end: Date,
    /// The week's number in the block, counted from one.
    pub number: usize,
    /// Where the week stands against the athlete's day.
    pub state: WeekState,
    /// The distance the week asks for, in metres.
    ///
    /// The sum of the targets of the days the plan named. A week with no
    /// target asks for nothing, and that is zero metres — a fact about
    /// the week, not a missing measurement.
    pub target_m: f64,
    /// How many of the week's sessions were run.
    pub done: usize,
    /// How many of the week's sessions are still to come.
    pub planned: usize,
    /// How many of the week's sessions had their day and no run.
    pub not_done: usize,
    /// The days the plan named, oldest first, with what happened on them.
    ///
    /// The engine's own result for each day: the intent, the status and
    /// the distance that was run. A day the plan said nothing about is not
    /// here.
    pub results: Vec<SessionResult>,
}

impl BlockWeek {
    /// Where the week stands against a day.
    fn state_at(&self, today: Date) -> WeekState {
        if today < self.start {
            WeekState::Future
        } else if today > self.end {
            WeekState::Past
        } else {
            WeekState::Current
        }
    }
}

/// The block in force, week by week.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// The first day of the block.
    ///
    /// `None` when the block holds no day at all: a block with no session
    /// has no span, and a span of nothing is not a day.
    pub start: Option<Date>,
    /// The last day of the block.
    pub end: Option<Date>,
    /// The weeks of the block, in the block's own order.
    pub weeks: Vec<BlockWeek>,
}

/// The block, from the engine's own results.
///
/// The results are the engine's: the status of every session and the
/// distance that was run on its day. The weeks are **calendar weeks**,
/// and the days are the days the plan named — a day the plan said nothing
/// about is not in the block.
///
/// The **race** the block ends on is chosen by [`race_of`], from the
/// athlete's own races.
pub fn block_of(results: &[SessionResult], today: Date) -> Block {
    // The weeks, in the order the days fall.
    let mut weeks: Vec<BlockWeek> = Vec::new();
    for result in results.iter() {
        let day = result.session.date;
        let start = week_start(day);
        // A week that is not the last one starts a new week.
        if weeks.last().map(|week| week.start) != Some(start) {
            let number = weeks.len() + 1;
            weeks.push(BlockWeek {
                start,
                end: start.add_days(6),
                number,
                state: WeekState::Future,
                target_m: 0.0,
                done: 0,
                planned: 0,
                not_done: 0,
                results: Vec::new(),
            });
        }
        let week = match weeks.last_mut() {
            Some(week) => week,
            None => continue,
        };
        // The week's target: the sum of the days the plan named.
        if let Some(distance) = result.session.target_distance_m {
            if distance.is_finite() && distance >= 0.0 {
                week.target_m += distance;
            }
        }
        // The counts: the engine's own statuses, counted by hand.
        match result.status {
            SessionStatus::Done => week.done += 1,
            SessionStatus::Planned => week.planned += 1,
            SessionStatus::NotDone => week.not_done += 1,
        }
        week.results.push(result.clone());
    }
    for week in weeks.iter_mut() {
        week.state = week.state_at(today);
    }

    // The block's span: the first day and the last day the plan named.
    let start = results.first().map(|result| result.session.date);
    let end = results.last().map(|result| result.session.date);
    Block { start, end, weeks }
}

/// The race the block ends on.
///
/// The **last** of the athlete's declared races that falls inside the
/// block: the race the block was built around is the one at its end. A
/// race before the block, or after it, is not this block's race.
pub fn race_of<'a>(races: &'a [BlockRace], block: &Block) -> Option<&'a BlockRace> {
    let start = block.start?;
    let end = block.end?;
    races
        .iter()
        .filter(|race| race.date >= start && race.date <= end)
        .max_by_key(|race| race.date)
}

/// Whether a week holds the race.
///
/// The race falls on one day, and the week that day falls in is the race
/// week. A race on a day the plan said nothing about still falls in its
/// week: the week is a calendar week, not a list of sessions.
pub fn week_holds_race(week: &BlockWeek, race: &BlockRace) -> bool {
    race.date >= week.start && race.date <= week.end
}
