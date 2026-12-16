//! The compression reading: what a short race predicts at a long distance,
//! against what the long race did.
//!
//! ## What it reads
//!
//! * the **athlete's own declared races** — the races they typed. A race
//!   the athlete has not typed is not a race: a run's pace is not a
//!   declaration, and nothing is detected from the training;
//! * the **goal distance** — the distance of the race the athlete pointed
//!   at, which is the distance the reading is about.
//!
//! The arithmetic is the core's: the chain in `stride_core::vo2`, the
//! reading itself in `stride_core::compression`. This route reads, renders
//! and passes on. **It writes no sentence of its own.**
//!
//! ## What it refuses
//!
//! * **No band and no label.** The reading is the drop and the two races
//!   it was read from; a band calibrated on one set of races describes
//!   that set, not the athlete.
//! * **No physiological label.** No threshold, no zone, no name for the
//!   maximum: the rig has no lactate and never converts pace into a heart
//!   rate.
//! * **No other athlete's races, and no stored result.** The races are
//!   the ones in this store, read now.
//! * **No zero for a missing value.** A race with no time, a pair too far
//!   apart, a pair the chain cannot relate: each says so in the core's own
//!   words.

use serde_json::Value;
use stride_core::compression::{self, Compression, CompressionRace};
use stride_core::date::Date;
use stride_core::training_paces::Race;

use crate::dto::{
    CompressionGapRow, CompressionInsight, CompressionPredictionRow, CompressionRaceRow,
    RenderedValue, SourceLine,
};
use crate::error::ApiResult;
use crate::render;
use crate::router::Request;
use crate::state::Api;

use super::ok;

/// The compression reading, over the athlete's own races.
pub fn compression(api: &Api, _request: &Request) -> ApiResult<Value> {
    let today = super::today(api)?;
    let facts = crate::athlete::Facts::read(api, today)?;

    // The athlete's own races: the ones they typed. A race the store holds
    // is an observation, not a verdict, and the reading reads no other
    // athlete's races and no stored result.
    let stored = api
        .store()
        .races()
        .map_err(|error| api.store_error("the races could not be read", &error))?;
    let races: Vec<Race> = stored
        .iter()
        .filter_map(|race| {
            let date = Date::parse(&race.race_date)?;
            Some(Race {
                distance_m: race.distance_m,
                time_s: race.time_s,
                date,
                name: race.name.clone(),
            })
        })
        .collect();

    // The goal distance: the athlete's own — the distance of the race they
    // pointed at. It is the distance the reading is about, and the distance
    // the long race is read at.
    let reading = compression::reading(&races, facts.goal_distance_m);

    // The two races the reading was read from, as the source lines behind
    // a click.
    let mut sources: Vec<SourceLine> = Vec::new();
    if let Some(long) = reading.long {
        sources.push(source_of(&long));
    }
    if let Some(short) = reading.short {
        sources.push(source_of(&short));
    }
    let source = sources.first().and_then(|line| line.line.clone());

    let answer = CompressionInsight {
        generated_at: api.generated_at(),
        date: today.to_iso(),
        source,
        sources,
        short: reading.short.as_ref().map(race_row),
        long: reading.long.as_ref().map(race_row),
        predicted: prediction_of(&reading),
        gap: gap_of(&reading),
        drop: reading.drop_text().map(|text| RenderedValue {
            text,
            raw: reading.drop_vdot,
        }),
        // The reading's own sentences: the core's words, and the only
        // words the app has for it.
        lines: reading.lines(),
        unavailable: reading.reason(),
    };
    ok(&answer)
}

/// One of the athlete's own races, as the answer carries it.
fn race_row(race: &CompressionRace) -> CompressionRaceRow {
    CompressionRaceRow {
        label: race.label().to_string(),
        time: RenderedValue {
            text: race.time_text(),
            raw: Some(race.time_s),
        },
        pace: render::pace(Some(race.pace_s_per_km)),
        percent_max: render::percent(Some(race.percent_max * 100.0)),
        date: race.date.to_iso(),
        date_label: super::day_label(race.date),
    }
}

/// What the short race predicts at the long distance.
fn prediction_of(reading: &Compression) -> Option<CompressionPredictionRow> {
    let time = reading.predicted_time_s?;
    let pace = reading.predicted_pace_s_per_km?;
    Some(CompressionPredictionRow {
        time: RenderedValue {
            text: stride_core::units::format_race_time(time),
            raw: Some(time),
        },
        pace: render::pace(Some(pace)),
    })
}

/// The difference between the prediction and what happened.
fn gap_of(reading: &Compression) -> Option<CompressionGapRow> {
    let seconds = reading.gap_s?;
    let s_per_km = reading.gap_s_per_km?;
    Some(CompressionGapRow {
        seconds: RenderedValue {
            text: reading.gap_seconds_text().unwrap_or_default(),
            raw: Some(seconds),
        },
        s_per_km: RenderedValue {
            text: reading.gap_pace_text().unwrap_or_default(),
            raw: Some(s_per_km),
        },
    })
}

/// The race's own line, as the core writes it.
fn source_of(race: &CompressionRace) -> SourceLine {
    let date = super::day_label(race.date);
    SourceLine {
        kind: "race".to_string(),
        line: Some(super::core_line_args(
            "pace.source.race",
            &[
                ("distance", race.label()),
                ("time", &race.time_text()),
                ("date", &date),
            ],
        )),
        date: Some(race.date.to_iso()),
        date_label: Some(date),
    }
}
