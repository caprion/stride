//! The Norwegian Singles lens: the guide's rule, and the athlete's own
//! numbers under it.
//!
//! ## What it answers
//!
//! * **the guide's rules** — quoted, each with the section it comes from;
//! * **the three repetitions** — the guide's table resolved against the
//!   athlete's own current fitness, with the second model beside the first;
//! * **the guide's session shapes** — its own arithmetic;
//! * **the athlete's own weeks** — the runs of the window counted against
//!   the guide's bands, the guide's share of their own running time, and
//!   the guide's easy-day ceiling on their own maximum heart rate;
//! * **what the view cannot check** — the lactate number, the effort dials,
//!   the heart-rate guardrail and the repetition structure.
//!
//! ## What it never does
//!
//! It never issues a session, never compares the guide's numbers with the
//! athlete's, and never says whether the result is high or low. The
//! guide's rule and the athlete's own facts are two blocks that never
//! touch, and the reader draws the conclusion.

use stride_core::norwegian::{self, RunPace};
use stride_core::training_paces::{MissingInput, Race};

use crate::athlete::Facts;
use crate::dto::{InsightWindow, NorwegianRepRow, NorwegianRow, NorwegianSessionRow, RuleRow};
use crate::error::ApiResult;
use crate::state::Api;

use super::{core_line, day_label, pace_row};

/// The guide's own source line: the community guide, and the sections the
/// view quotes.
const GUIDE_SECTIONS: &str = "§1.1, §2.1, §2.2";

/// The lens, over the Progress window.
pub fn norwegian(api: &Api, facts: &Facts, window: &InsightWindow) -> ApiResult<NorwegianRow> {
    let bands = norwegian::rep_bands(facts.race.as_ref());

    // The guide's rules, in the guide's order.
    let rules: Vec<RuleRow> = norwegian::rules()
        .iter()
        .map(|rule| RuleRow {
            id: rule.id.to_string(),
            citation: rule.citation.to_string(),
            line: rule.line(),
        })
        .collect();

    // The window's own runs: the average pace of each, and nothing else.
    let activities = api
        .store()
        .activities_between(&window.from, &window.to)
        .map_err(|error| api.store_error("the runs could not be read", &error))?;
    let mut runs: Vec<RunPace> = Vec::new();
    let mut moving_seconds = 0.0;
    for activity in &activities {
        moving_seconds += activity.moving_time_s;
        let pace = super::pace_of(activity.distance_m, activity.moving_time_s);
        if let (Some(pace), Some(date)) = (pace, super::core_date(&activity.local_date).ok()) {
            runs.push(RunPace {
                date,
                pace_s_per_km: pace,
            });
        }
    }

    // What the window holds, under each band.
    let history = norwegian::band_history(&bands, &runs);
    let total_runs = runs.len();

    let reps: Vec<NorwegianRepRow> = bands
        .iter()
        .zip(history.iter())
        .map(|(band, history)| {
            let band_label = format!("{} minute", band.duration_minutes);
            let last_date = history.last_inside.map(|run| day_label(run.date));
            // A band with no value has no inside and no last: counting the
            // window's runs against a band that does not exist would be a
            // sentence about nothing.
            let counted = band.pace.band().is_some();
            NorwegianRepRow {
                duration_minutes: band.duration_minutes,
                anchor: band.anchor_label.to_string(),
                pace: pace_row(&band.pace),
                inversion: pace_row(&band.inversion_pace),
                recovery: band.render_recovery().unwrap_or_default(),
                inside: if counted {
                    norwegian::inside_sentence(history.inside, total_runs, &band_label)
                } else {
                    None
                },
                last: if counted {
                    norwegian::last_sentence(last_date.as_deref(), &window.from_label)
                } else {
                    None
                },
            }
        })
        .collect();

    // The guide's session shapes, in its own arithmetic.
    let sessions: Vec<NorwegianSessionRow> = norwegian::SESSION_SHAPES
        .iter()
        .filter_map(|(reps, duration)| {
            let template = norwegian::REP_TEMPLATES
                .iter()
                .find(|template| template.duration_minutes == *duration)?;
            let length = norwegian::session_minutes(*reps, template)?;
            let total = norwegian::render_session_minutes(Some(length))?;
            let quality = format!("{} min", reps * duration);
            Some(NorwegianSessionRow {
                reps: *reps,
                duration_minutes: *duration,
                line: norwegian::session_sentence(*reps, *duration, &total, &quality)?,
            })
        })
        .collect();

    // The guide's share of the athlete's own week.
    let weekly_minutes = if window.weeks > 0 {
        Some(moving_seconds / 60.0 / window.weeks as f64)
    } else {
        None
    };
    let budget = match (weekly_minutes, norwegian::quality_minutes(weekly_minutes)) {
        (Some(weekly), Some((short, long))) => {
            let weekly_label = stride_core::units::format_duration(weekly * 60.0);
            norwegian::render_quality_minutes(Some((short, long)))
                .and_then(|minutes_label| norwegian::budget_sentence(&weekly_label, &minutes_label))
        }
        _ => None,
    };

    // The guide's easy-day ceiling, on the athlete's own maximum.
    let ceiling = facts
        .model
        .as_ref()
        .and_then(|model| model.max_heart_rate)
        .and_then(|max_hr| norwegian::easy_ceiling_bpm(Some(max_hr)))
        .and_then(|ceiling| {
            norwegian::ceiling_sentence(
                &stride_core::units::render_heart_rate_ceiling(ceiling).unwrap_or_default(),
            )
        });

    // The window's fastest run.
    let fastest = norwegian::fastest_run(&runs).and_then(|run| {
        let pace = stride_core::units::render_pace(Some(run.pace_s_per_km))?;
        norwegian::fastest_sentence(&pace, &day_label(run.date))
    });

    // The inversion of the same relations, beside the first and never
    // merged with it. With no band there is nothing to put beside, and the
    // sentence stays away rather than carrying an empty value.
    let inversion = if bands
        .iter()
        .any(|band| band.inversion_pace.band().is_some())
    {
        norwegian::inversion_sentence(&inversion_bands(&bands))
    } else {
        None
    };

    // What the view cannot check.
    let mut caveats = vec![
        core_line("norwegian.missing.lactate"),
        core_line("norwegian.missing.lthr"),
        core_line("norwegian.missing.steps"),
    ];
    caveats.retain(|line| line.is_some());

    let unavailable = if bands.iter().all(|band| band.pace.band().is_none()) {
        MissingInput::NoRaceTime.reason()
    } else {
        None
    };

    Ok(NorwegianRow {
        source: facts.race.as_ref().map(race_source_line),
        rules,
        reps,
        sessions,
        budget,
        ceiling,
        fastest,
        inversion,
        caveats: caveats.into_iter().flatten().collect(),
        unavailable,
    })
}

/// The bands the second model gives, in one line.
fn inversion_bands(bands: &[norwegian::RepBand]) -> String {
    bands
        .iter()
        .filter_map(|band| band.inversion_pace.render())
        .collect::<Vec<String>>()
        .join(" · ")
}

/// The line that names the race the bands are read against.
fn race_source_line(race: &Race) -> String {
    let date = day_label(race.date);
    let label = stride_core::training_paces::race_label(race.distance_m);
    let time = stride_core::units::format_race_time(race.time_s);
    format!("from your {label} in {time} on {date}")
}

/// The guide's own source line, under the view.
pub fn guide_source_line(date_label: &str) -> Option<String> {
    norwegian::source_line(GUIDE_SECTIONS, date_label)
}
