//! The measure route: a number, a series and a sample size.
//!
//! The route answers with the **steady measure** — the median pace and the
//! median heart rate of the steady stretches over a window, against the
//! previous equal span — and it says so in the core's own words.
//!
//! **Nothing is stored**: the measure is computed on read, inside the
//! window it is about, and the runs' own files are read through the
//! router's one decode path.

// The tests are allowed to panic and to expect: they are a separate crate,
// not a `#[cfg(test)]` module, so the lint configuration does not reach them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

/// A run with a file of its own: a steady stretch at one heart rate.
///
/// The file is written here, at run time, and read with the rig's own
/// decoder: the corpus carries no file that holds a stretch of twelve
/// minutes, and the measure's own fixture is the file that does.
fn steady_run(
    external_id: &str,
    local_date: &str,
    distance_m: u32,
    duration_s: u32,
    heart_rate_bpm: u8,
) -> stride_store::NewActivity {
    let mut activity = common::run(
        external_id,
        local_date,
        f64::from(distance_m),
        f64::from(duration_s),
    );
    activity.avg_hr = Some(f64::from(heart_rate_bpm));
    activity.fit_blob =
        stride_testkit::fit_workout::write_steady(distance_m, duration_s, heart_rate_bpm);
    activity
}

/// The athlete's own facts: the race the paces come from and the zone model
/// the bands come from.
fn seed(harness: &common::Harness) {
    harness.write_race(common::race());
    harness.write_zone_model(common::zone_model());
}

#[test]
fn the_steady_measure_answers_with_the_median_pace_and_the_median_heart_rate() {
    let harness = common::Harness::empty("measure-steady");
    seed(&harness);
    // Two runs in the last four weeks, at 5:00 /km.
    harness.write_run(steady_run("a-steady-run", "2026-05-06", 6_000, 1_800, 140));
    harness.write_run(steady_run(
        "another-steady-run",
        "2026-05-09",
        6_000,
        1_800,
        140,
    ));
    // Two runs in the four weeks before, at 6:15 /km.
    harness.write_run(steady_run("a-slower-run", "2026-04-08", 4_800, 1_800, 140));
    harness.write_run(steady_run(
        "another-slower-run",
        "2026-04-11",
        4_800,
        1_800,
        140,
    ));

    let body = harness.ok_get("/measures/steady");

    // The measure's own shape: what it measures, what counted, how it was
    // folded, and the window it covers.
    assert_eq!(body["measure"].as_str(), Some("steady"));
    assert_eq!(body["metric"].as_str(), Some("steady"));
    assert_eq!(body["filter"].as_str(), Some("steady"));
    assert_eq!(body["aggregate"].as_str(), Some("median"));
    assert_eq!(body["window"]["from"].as_str(), Some("2026-04-15"));
    assert_eq!(body["window"]["to"].as_str(), Some("2026-05-12"));
    assert_eq!(body["window"]["days"].as_u64(), Some(28));
    assert_eq!(body["window"]["label"].as_str(), Some("Last 4 weeks"));

    // The comparison is always named.
    assert_eq!(body["comparison"]["kind"].as_str(), Some("previous_span"));
    assert_eq!(
        body["comparison"]["label"].as_str(),
        Some("the 4 weeks before")
    );
    assert_eq!(
        body["comparison"]["window"]["from"].as_str(),
        Some("2026-03-18")
    );
    assert_eq!(
        body["comparison"]["window"]["to"].as_str(),
        Some("2026-04-14")
    );

    // The sample size is part of the fact.
    assert_eq!(body["sample_size"].as_u64(), Some(2));
    assert_eq!(body["comparison_sample_size"].as_u64(), Some(2));
    assert_eq!(body["buckets"].as_array().expect("the buckets").len(), 1);
    let bucket = &body["buckets"][0];
    assert_eq!(bucket["sample_size"].as_u64(), Some(2));
    let values = bucket["values"].as_array().expect("the values");
    assert_eq!(values.len(), 2);
    assert_eq!(values[0]["label"].as_str(), Some("Pace"));
    assert_eq!(values[0]["value"]["text"].as_str(), Some("5:00 /km"));
    assert_eq!(values[1]["label"].as_str(), Some("Heart rate"));
    assert_eq!(values[1]["value"]["text"].as_str(), Some("140 bpm"));

    // The sentence: the lab's own answer.
    let headline = body["headline"].as_str().unwrap_or_default();
    assert_eq!(
        headline,
        "Last 4 weeks: median 5:00 /km at 140 bpm (75 s/km faster vs. the 4 weeks before: 6:15 /km at 140 bpm)"
    );
    assert!(body["unavailable"].is_null());
}

#[test]
fn a_window_that_cannot_be_measured_says_so_and_never_answers_zero() {
    let harness = common::Harness::empty("measure-empty");
    seed(&harness);
    // One run is not a median: the measure says it has too few runs.
    harness.write_run(steady_run(
        "one-steady-run",
        "2026-05-06",
        6_000,
        1_800,
        140,
    ));

    let body = harness.ok_get("/measures/steady");
    assert_eq!(body["sample_size"].as_u64(), Some(1));
    assert!(
        body["headline"].is_null(),
        "a window with one run has no median: {}",
        body["headline"]
    );
    assert_eq!(
        body["unavailable"].as_str(),
        Some("Not enough qualifying runs in this window.")
    );
}

#[test]
fn a_measure_that_has_no_band_says_why_and_never_guesses_one() {
    let harness = common::Harness::empty("measure-no-band");
    // No zone model: the athlete's own band is not known.
    harness.write_race(common::race());
    harness.write_run(steady_run("a-steady-run", "2026-05-06", 6_000, 1_800, 140));
    harness.write_run(steady_run(
        "another-steady-run",
        "2026-05-09",
        6_000,
        1_800,
        140,
    ));

    let body = harness.ok_get("/measures/steady");
    assert_eq!(body["sample_size"].as_u64(), Some(0));
    assert!(
        body["headline"].is_null(),
        "there is no measure without the athlete's own band"
    );
    assert_eq!(
        body["unavailable"].as_str(),
        Some("The easy heart-rate band has not been read from the athlete's own facts.")
    );
}

#[test]
fn the_window_and_the_comparison_are_parameters() {
    let harness = common::Harness::empty("measure-parameters");
    seed(&harness);
    harness.write_run(steady_run("a-steady-run", "2026-05-06", 6_000, 1_800, 140));
    harness.write_run(steady_run(
        "another-steady-run",
        "2026-05-09",
        6_000,
        1_800,
        140,
    ));

    // The days win over the weeks, as they do on the rolling route.
    let body = harness.ok_get("/measures/steady?days=7&weeks=12");
    assert_eq!(body["window"]["days"].as_u64(), Some(7));
    assert_eq!(body["window"]["from"].as_str(), Some("2026-05-06"));
    assert_eq!(body["window"]["label"].as_str(), Some("Last 7 days"));

    // The comparison can be the same period last year, or nothing.
    let body = harness.ok_get("/measures/steady?comparison=last_year");
    assert_eq!(
        body["comparison"]["kind"].as_str(),
        Some("same_period_last_year")
    );
    assert_eq!(
        body["comparison"]["label"].as_str(),
        Some("the same period last year")
    );

    let body = harness.ok_get("/measures/steady?comparison=none");
    assert_eq!(body["comparison"]["kind"].as_str(), Some("none"));
    assert!(body["comparison"]["window"].is_null());
    assert_eq!(body["comparison_sample_size"].as_u64(), Some(0));
}

#[test]
fn a_measure_that_does_not_exist_is_not_answered() {
    let harness = common::Harness::empty("measure-unknown");
    let answer = harness.router.call("GET", "/measures/nonsense", None);
    assert_eq!(answer.status, 404);
    assert_eq!(answer.body["code"], "not_found");
    assert!(
        answer.body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("there is no measure called"),
        "the answer names the measure it could not find: {}",
        answer.body
    );
}

#[test]
fn a_run_that_is_quicker_than_the_usual_steady_pace_carries_the_reading() {
    let harness = common::Harness::empty("measure-reading");
    seed(&harness);
    // The window's usual steady pace: 5:00 /km.
    harness.write_run(steady_run("a-steady-run", "2026-05-06", 6_000, 1_800, 140));
    harness.write_run(steady_run(
        "another-steady-run",
        "2026-05-09",
        6_000,
        1_800,
        140,
    ));
    // A long run that is quicker than that: 4:00 /km, 60 s/km quicker.
    let quick = harness.write_run(steady_run("a-quick-run", "2026-05-10", 22_500, 5_400, 140));

    let body = harness.ok_get(&format!("/activities/{quick}/classification"));
    // The reading rides beside the role: the run is still a long run.
    assert_eq!(body["role"].as_str(), Some("long"));
    let evidence = body["evidence"].as_array().expect("the evidence");
    assert!(
        evidence.iter().any(|line| line
            .as_str()
            .unwrap_or_default()
            .contains("quicker than the median steady pace")),
        "the evidence says why the run carries the reading: {evidence:?}"
    );
    assert!(
        evidence
            .iter()
            .any(|line| line.as_str().unwrap_or_default().contains("5:00 /km")),
        "the evidence names the pace the run was read against: {evidence:?}"
    );
}
