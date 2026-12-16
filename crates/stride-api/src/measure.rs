//! The seam to the core's measure engine.
//!
//! ## What it reads
//!
//! * the **window's runs** — a query over the stored activities;
//! * each run's **own file** — through the router's one decode path
//!   ([`crate::routes::series::decoded`]), because the file is the source
//!   of truth and a run whose file cannot be read carries no samples;
//! * the **week** each run sits in — the long-run rule reads it;
//! * the **athlete's own band** — the general-aerobic rung of their
//!   ladder, which is the band the steady rule reads.
//!
//! ## What it computes
//!
//! The **observations**: one per run, carrying the day, the kind, whether
//! the run holds a steady stretch, and the value the measure folds.
//!
//! **Nothing is stored.** Every measure is computed on read, inside the
//! window being answered, and the decode cache is a cache: a window may
//! hold more runs than it holds, and the answer still covers the whole
//! window.
//!
//! ## The reading's window
//!
//! The faster-run reading is read against the **median steady pace of the
//! last four weeks** — the lab's own window. It is the same window
//! wherever the reading is read, so the classification route and the
//! measure route cannot disagree about it.

use std::collections::BTreeMap;

use stride_core::classify::{ClassifyContext, DeclaredRace, RunFacts, RunKind};
use stride_core::date::Date;
use stride_core::measure::{Observation, Span, Value};
use stride_core::steady::{self, SteadyStretch};
use stride_core::training_paces::{HeartRateBand, Ladder, RungKind};

use crate::error::ApiResult;
use crate::state::Api;

/// The window the faster-run reading is read against: the lab's four weeks.
pub const READING_WINDOW_DAYS: i64 = 28;

/// One run, as the measure reads it.
struct Read {
    /// The day the run was run.
    date: Date,
    /// The run's own facts: the row's, and the file's.
    facts: RunFacts,
    /// The context the run is judged in, without the reading.
    context: ClassifyContext,
    /// The steady stretch the run holds, when it holds one.
    stretch: Option<SteadyStretch>,
}

/// The observations of a window: the runs, and what they carry.
///
/// The **kind** of a run is read with the window's median steady pace, so
/// the reading beside the role is the one the window answers — the lab
/// decides the history twice for the same reason: once to find the
/// statistic, and once with it. The roles do not change between the two
/// passes: a reading sits beside a role, it does not decide one.
pub fn observations(
    api: &Api,
    window: Span,
    median_steady_pace_s: Option<f64>,
) -> ApiResult<Vec<Observation>> {
    let reads = reads_of(api, window)?;
    Ok(reads
        .iter()
        .map(|read| observation_of(read, median_steady_pace_s))
        .collect())
}

/// The window's median steady pace: the statistic the faster-run reading is
/// read against.
///
/// **The median of one run is not a median**, so a window that holds fewer
/// than two qualifying runs has no statistic, and the reading is not read
/// against anything.
pub fn median_steady_pace(api: &Api, today: Date) -> ApiResult<Option<f64>> {
    let window = reading_window(today);
    let reads = reads_of(api, window)?;
    let paces: Vec<f64> = reads
        .iter()
        .filter_map(|read| read.stretch.map(|stretch| stretch.pace_s_per_km))
        .collect();
    if paces.len() < 2 {
        return Ok(None);
    }
    Ok(stride_core::band::median(&paces))
}

/// The window the reading is read in: the lab's four weeks.
pub fn reading_window(today: Date) -> Span {
    Span {
        from: today.add_days(-(READING_WINDOW_DAYS - 1)),
        to: today,
    }
}

/// The runs of a window, read once each.
fn reads_of(api: &Api, window: Span) -> ApiResult<Vec<Read>> {
    let facts = crate::athlete::Facts::read(api, window.to)?;
    let ladder = facts.ladder();
    let max_heart_rate = facts.max_heart_rate();
    let declared_race = facts.race.as_ref().map(|race| DeclaredRace {
        distance_m: race.distance_m,
        date: race.date,
    });
    let band = easy_band(&ladder);
    let runs = api
        .store()
        .activities_between(&window.from.to_iso(), &window.to.to_iso())
        .map_err(|error| api.store_error("the runs could not be read", &error))?;

    // The week each run sits in, read once per week and not once per run.
    let mut weeks: BTreeMap<String, crate::classify::Week> = BTreeMap::new();
    let mut reads: Vec<Read> = Vec::new();
    for run in &runs {
        let Some(date) = Date::parse(&run.local_date) else {
            continue;
        };
        // The weeks are keyed by the Monday they start on, so a week is
        // read once however many runs sit in it.
        let week_key = crate::routes::week_start(date).to_iso();
        let week = match weeks.get(&week_key) {
            Some(week) => *week,
            None => {
                let week = crate::classify::week_of(api, date)?;
                weeks.insert(week_key, week);
                week
            }
        };
        let facts = crate::classify::run_facts(api, run);
        // The first pass: the roles, without the reading. The reading is
        // read against a window's statistic, so it cannot be read in the
        // pass that finds it.
        let context = week.context(&ladder, max_heart_rate, declared_race, None);
        let classification = stride_core::classify::classify(&facts, &context);
        let stretch = match &band {
            Some(band) => steady::stretch(&facts, &classification, band),
            None => None,
        };
        reads.push(Read {
            date,
            facts,
            context,
            stretch,
        });
    }
    Ok(reads)
}

/// One read, as an observation.
fn observation_of(read: &Read, median_steady_pace_s: Option<f64>) -> Observation {
    let mut context = read.context.clone();
    context.median_steady_pace_s = median_steady_pace_s;
    let classification = stride_core::classify::classify(&read.facts, &context);
    let value = read.stretch.map(|stretch| Value::Steady {
        pace_s_per_km: stretch.pace_s_per_km,
        heart_rate_bpm: stretch.heart_rate_bpm,
    });
    Observation {
        date: read.date,
        kind: Some(RunKind::of(&classification)),
        steady: read.stretch.is_some(),
        value,
    }
}

/// The athlete's own easy band: the general-aerobic rung of their ladder.
///
/// **The band is the athlete's own**, read from their own facts: a store
/// with no maximum heart rate holds no band, and the measure says so
/// rather than falling back on a number typed in.
pub fn easy_band(ladder: &Ladder) -> Option<HeartRateBand> {
    ladder
        .rung(RungKind::GeneralAerobic)
        .and_then(|rung| rung.heart_rate.band())
}
