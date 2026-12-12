//! **Norwegian Singles** — the method's rep table, resolved for the real
//! athlete.
//!
//! The guide's table is a pace *per repetition duration*, read against the
//! athlete's **current fitness** — the race the athlete entered, not a past
//! personal best. This test resolves it with the core's own functions and
//! prints what it computes, so the record and the prototype can be written
//! from the engine's own output:
//!
//! ```text
//! cargo test -p stride-core --test norwegian -- --nocapture
//! ```
//!
//! | the fact | where it comes from |
//! |---|---|
//! | the anchor race — a 10K in 55:30 on 29 Nov 2026 | the athlete's own typed race |
//! | the maximum heart rate — 197 bpm | the watch's own zone model, read 25 Nov 2026 |
//! | the window's 2 062 moving minutes across 12 weeks | the athlete's own window, 14 Sep – 5 Dec 2026 |
//!
//! Nothing here is a number written down by hand: the bands are the guide's
//! anchors resolved through Riegel's form, the second band is the same
//! anchors through the inversion of the core's own relations, and the two
//! are printed apart — they are two models, never one average.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use stride_core::date::Date;
use stride_core::norwegian;
use stride_core::training_paces::{self, Race};

/// The anchor race: a 10K in 55:30, on 29 November 2026.
const ANCHOR_TIME_S: f64 = 3_330.0;
/// The anchor race's distance.
const ANCHOR_DISTANCE_M: f64 = 10_000.0;
/// The maximum heart rate: the watch's own zone model, read 25 Nov 2026.
const MAX_HR: f64 = 197.0;
/// The window's moving minutes across the twelve weeks.
const WINDOW_MINUTES: f64 = 2_062.0;
/// The weeks the window covers.
const WINDOW_WEEKS: f64 = 12.0;

fn anchor_race() -> Race {
    Race::new(
        ANCHOR_DISTANCE_M,
        ANCHOR_TIME_S,
        Date::from_ymd(2026, 11, 29).expect("a date"),
    )
}

#[test]
fn the_reps_resolve_for_the_real_athlete() {
    let race = anchor_race();
    let bands = norwegian::rep_bands(Some(&race));

    println!("\n  THE REPS — the guide's anchors, resolved for this athlete\n");

    for band in &bands {
        let riegel = band.render().expect("a band");
        let inversion = band.inversion_pace.render().expect("a band");
        let recovery = band.render_recovery().expect("a recovery");
        println!(
            "  {:>2} min   anchor {:<30}  {:<14}  recovery {:<8}  inversion {}",
            band.duration_minutes, band.anchor_label, riegel, recovery, inversion
        );
    }

    // The three-minute repetition: the 12k and 15k race paces.
    let three = bands[0].pace.band().expect("a band");
    assert!((three.fast_s_per_km - 336.7).abs() < 0.2);
    assert!((three.slow_s_per_km - 341.2).abs() < 0.2);

    // The six-minute repetition: the half-marathon and 20k race paces.
    let six = bands[1].pace.band().expect("a band");
    assert!((six.fast_s_per_km - 347.1).abs() < 0.2);
    assert!((six.slow_s_per_km - 348.3).abs() < 0.2);

    // The ten-minute repetition: the 25k and 30k race paces.
    let ten = bands[2].pace.band().expect("a band");
    assert!((ten.fast_s_per_km - 351.8).abs() < 0.2);
    assert!((ten.slow_s_per_km - 355.7).abs() < 0.2);

    // Every band's slow edge is slower than its fast edge.
    for band in &bands {
        let band = band.pace.band().expect("a band");
        assert!(band.fast_s_per_km <= band.slow_s_per_km);
    }

    println!("\n  THE SESSIONS — the guide's own arithmetic\n");

    for (reps, template) in [
        (8usize, &norwegian::REP_TEMPLATES[0]),
        (6, &norwegian::REP_TEMPLATES[0]),
        (5, &norwegian::REP_TEMPLATES[1]),
        (3, &norwegian::REP_TEMPLATES[2]),
    ] {
        let length = norwegian::session_minutes(reps as u32, template).expect("a length");
        let rendered = norwegian::render_session_minutes(Some(length)).expect("a length");
        let quality = reps as f64 * template.duration_minutes as f64;
        println!(
            "  {reps} x {} min   quality {quality:>2.0} min   session {rendered}",
            template.duration_minutes
        );
    }

    // Eight three-minute repetitions: the guide's own worked example,
    // "about 48-51 minutes in total".
    let example = norwegian::session_minutes(8, &norwegian::REP_TEMPLATES[0]).expect("a length");
    assert!((example.0 - 48.0).abs() < 0.001);
    assert!((example.1 - 51.0).abs() < 0.001);

    println!("\n  THE WEEK — the athlete's own time, and the guide's share\n");

    let weekly = WINDOW_MINUTES / WINDOW_WEEKS;
    let budget = norwegian::quality_minutes(Some(weekly)).expect("a budget");
    println!(
        "  the window: {:.0} min across {:.0} weeks — {:.0} min a week",
        WINDOW_MINUTES, WINDOW_WEEKS, weekly
    );
    println!(
        "  at 20-25%: {}",
        norwegian::render_quality_minutes(Some(budget)).expect("a budget")
    );
    assert!((budget.0 - 34.366).abs() < 0.01);
    assert!((budget.1 - 42.958).abs() < 0.01);

    let ceiling = norwegian::easy_ceiling_bpm(Some(MAX_HR)).expect("a ceiling");
    println!(
        "  the easy-day cap at 70% of {} bpm: {}",
        MAX_HR as u64,
        norwegian::render_easy_ceiling(Some(ceiling)).expect("a ceiling")
    );
    assert!((ceiling - 137.9).abs() < 0.001);

    // The pace the guide's own anchors are read against: the race itself.
    let race_pace = training_paces::Race::new(
        ANCHOR_DISTANCE_M,
        ANCHOR_TIME_S,
        Date::from_ymd(2026, 11, 29).expect("a date"),
    )
    .pace_s_per_km()
    .expect("a pace");
    println!(
        "  the anchor race's own pace: {}",
        stride_core::units::render_pace(Some(race_pace)).expect("a pace")
    );
}
