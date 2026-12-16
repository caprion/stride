//! The measure engine: one shape for every question about a window.
//!
//! The engine folds the window's runs into a **series**, a **comparison
//! series** and the **sample size** of every bucket. It carries no score
//! and no verdict, and it stores nothing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use stride_core::classify::RunKind;
use stride_core::date::Date;
use stride_core::measure::{
    measure, Aggregate, Comparison, Filter, Grouping, Measure, Metric, Observation, Span, Value,
    Window,
};

/// The day the answer is about.
fn today() -> Date {
    Date::parse("2026-05-12").expect("a date")
}

/// A day.
fn day(text: &str) -> Date {
    Date::parse(text).expect("a date")
}

/// One run's contribution: a steady stretch at a pace and a heart rate.
fn steady(on: &str, pace_s: f64, heart_rate_bpm: f64, kind: RunKind) -> Observation {
    Observation {
        date: day(on),
        kind: Some(kind),
        steady: true,
        value: Some(Value::Steady {
            pace_s_per_km: pace_s,
            heart_rate_bpm,
        }),
    }
}

/// One run's contribution: a number.
fn number(on: &str, value: f64, kind: RunKind) -> Observation {
    Observation {
        date: day(on),
        kind: Some(kind),
        steady: false,
        value: Some(Value::Number(value)),
    }
}

/// The steady measure, over a window, against the previous equal span.
fn steady_measure(window: Window, comparison: Comparison, grouping: Grouping) -> Measure {
    Measure {
        metric: Metric::Steady,
        filter: Filter::Steady,
        aggregate: Aggregate::Median,
        window,
        comparison,
        grouping,
    }
}

#[test]
fn the_window_of_weeks_is_a_span_of_days_ending_on_the_day() {
    let window = Window::LastWeeks(4);
    let span = window.span(today());
    assert_eq!(span.from.to_iso(), "2026-04-15");
    assert_eq!(span.to.to_iso(), "2026-05-12");
    assert_eq!(span.days(), 28);
    assert_eq!(window.label(), "Last 4 weeks");
}

#[test]
fn the_comparison_is_the_previous_equal_span_and_it_is_named() {
    let window = Window::LastWeeks(4);
    let span = window.span(today());
    let comparison = Comparison::PreviousSpan;
    let other = comparison.span(&span).expect("a comparison span");
    assert_eq!(other.from.to_iso(), "2026-03-18");
    assert_eq!(other.to.to_iso(), "2026-04-14");
    assert_eq!(other.days(), span.days());
    assert_eq!(comparison.label(&window, &other), "the 4 weeks before");
}

#[test]
fn the_same_period_last_year_is_the_other_comparison() {
    let window = Window::LastWeeks(4);
    let span = window.span(today());
    let comparison = Comparison::SamePeriodLastYear;
    let other = comparison.span(&span).expect("a comparison span");
    assert_eq!(other.from.to_iso(), "2025-04-15");
    assert_eq!(other.to.to_iso(), "2025-05-12");
    assert_eq!(
        comparison.label(&window, &other),
        "the same period last year"
    );
}

#[test]
fn a_measure_answers_with_a_series_a_comparison_series_and_a_sample_size() {
    let observations = vec![
        steady("2026-05-06", 300.0, 140.0, RunKind::Easy),
        steady("2026-05-09", 320.0, 142.0, RunKind::Easy),
        steady("2026-04-08", 360.0, 145.0, RunKind::Easy),
        steady("2026-04-11", 380.0, 147.0, RunKind::Easy),
    ];
    let answer = measure(
        &steady_measure(
            Window::LastWeeks(4),
            Comparison::PreviousSpan,
            Grouping::None,
        ),
        &observations,
        today(),
    );

    assert_eq!(answer.sample_size, 2);
    assert_eq!(answer.comparison_sample_size, 2);
    assert_eq!(answer.buckets.len(), 1);
    assert_eq!(answer.buckets[0].sample_size, 2);
    assert_eq!(answer.comparison_buckets.len(), 1);
    assert_eq!(answer.comparison_buckets[0].sample_size, 2);
    assert!(answer.unavailable.is_none());
}

#[test]
fn the_steady_measure_says_the_lab_s_own_sentence() {
    let observations = vec![
        steady("2026-05-06", 430.0, 150.0, RunKind::Easy),
        steady("2026-05-09", 430.0, 150.0, RunKind::Easy),
        steady("2026-04-08", 444.0, 152.0, RunKind::Easy),
        steady("2026-04-11", 444.0, 152.0, RunKind::Easy),
    ];
    let answer = measure(
        &steady_measure(
            Window::LastWeeks(4),
            Comparison::PreviousSpan,
            Grouping::None,
        ),
        &observations,
        today(),
    );
    assert_eq!(
        answer.headline.as_deref(),
        Some("Last 4 weeks: median 7:10 /km at 150 bpm (14 s/km faster vs. the 4 weeks before: 7:24 /km at 152 bpm)")
    );
}

#[test]
fn a_window_with_too_few_runs_says_so_and_is_never_a_zero() {
    let observations = vec![steady("2026-05-06", 430.0, 150.0, RunKind::Easy)];
    let answer = measure(
        &steady_measure(
            Window::LastWeeks(4),
            Comparison::PreviousSpan,
            Grouping::None,
        ),
        &observations,
        today(),
    );
    assert_eq!(answer.sample_size, 1);
    assert!(answer.headline.is_none());
    assert_eq!(
        answer.unavailable.as_deref(),
        Some("Not enough qualifying runs in this window.")
    );
}

#[test]
fn a_run_with_no_value_does_not_count_towards_the_measure() {
    let observations = vec![
        Observation {
            date: day("2026-05-06"),
            kind: Some(RunKind::Easy),
            steady: false,
            value: None,
        },
        steady("2026-05-09", 430.0, 150.0, RunKind::Easy),
    ];
    let answer = measure(
        &steady_measure(
            Window::LastWeeks(4),
            Comparison::PreviousSpan,
            Grouping::None,
        ),
        &observations,
        today(),
    );
    assert_eq!(answer.sample_size, 1);
}

#[test]
fn the_filter_chooses_which_runs_count() {
    let observations = vec![
        steady("2026-05-06", 430.0, 150.0, RunKind::Easy),
        number("2026-05-07", 10_000.0, RunKind::Race),
        number("2026-05-08", 12_000.0, RunKind::LongRun),
    ];
    let mut spec = steady_measure(Window::LastWeeks(4), Comparison::None, Grouping::None);
    // Every run of the window.
    spec.filter = Filter::All;
    spec.aggregate = Aggregate::Count;
    let answer = measure(&spec, &observations, today());
    assert_eq!(answer.sample_size, 3);

    // The steady ones only.
    spec.filter = Filter::Steady;
    let answer = measure(&spec, &observations, today());
    assert_eq!(answer.sample_size, 1);

    // The runs of one kind.
    spec.filter = Filter::Kind(RunKind::LongRun);
    let answer = measure(&spec, &observations, today());
    assert_eq!(answer.sample_size, 1);
}

#[test]
fn the_aggregates_fold_the_bucket_their_own_way() {
    let observations = vec![
        number("2026-05-04", 100.0, RunKind::Easy),
        number("2026-05-05", 200.0, RunKind::Easy),
        number("2026-05-06", 300.0, RunKind::Easy),
        number("2026-05-07", 400.0, RunKind::Easy),
    ];
    let mut spec = steady_measure(Window::LastWeeks(4), Comparison::None, Grouping::None);
    spec.metric = Metric::Distance;
    spec.filter = Filter::All;

    let mut value_of = |aggregate: Aggregate| {
        spec.aggregate = aggregate;
        let answer = measure(&spec, &observations, today());
        answer.buckets[0].value.expect("a value")
    };

    assert_eq!(value_of(Aggregate::Mean), Value::Number(250.0));
    assert_eq!(value_of(Aggregate::Median), Value::Number(250.0));
    assert_eq!(value_of(Aggregate::Sum), Value::Number(1_000.0));
    assert_eq!(value_of(Aggregate::Count), Value::Number(4.0));
    assert_eq!(value_of(Aggregate::Max), Value::Number(400.0));
    assert_eq!(value_of(Aggregate::Min), Value::Number(100.0));
    // The trend is the change across the bucket: the last value against the
    // first.
    assert_eq!(value_of(Aggregate::Trend), Value::Number(300.0));
    // The ninetieth percentile, by the nearest rank.
    assert_eq!(value_of(Aggregate::P90), Value::Number(400.0));
}

#[test]
fn the_grouping_folds_the_window_into_buckets() {
    let observations = vec![
        number("2026-05-04", 100.0, RunKind::Easy),
        number("2026-05-06", 200.0, RunKind::Easy),
        number("2026-05-11", 300.0, RunKind::Easy),
        number("2026-05-07", 400.0, RunKind::Race),
    ];
    let mut spec = steady_measure(Window::LastWeeks(4), Comparison::None, Grouping::None);
    spec.metric = Metric::Distance;
    spec.filter = Filter::All;
    spec.aggregate = Aggregate::Sum;

    // By the calendar week.
    spec.grouping = Grouping::Week;
    let answer = measure(&spec, &observations, today());
    let keys: Vec<&str> = answer
        .buckets
        .iter()
        .map(|bucket| bucket.key.as_str())
        .collect();
    assert_eq!(keys, vec!["2026-05-04", "2026-05-11"]);
    assert_eq!(answer.buckets[0].sample_size, 3);
    assert_eq!(answer.buckets[0].value, Some(Value::Number(700.0)));
    assert_eq!(answer.buckets[1].sample_size, 1);

    // By the calendar month.
    spec.grouping = Grouping::Month;
    let answer = measure(&spec, &observations, today());
    let keys: Vec<&str> = answer
        .buckets
        .iter()
        .map(|bucket| bucket.key.as_str())
        .collect();
    assert_eq!(keys, vec!["2026-05"]);

    // By the kind: the vocabulary's own order, not the alphabet's.
    spec.grouping = Grouping::Kind;
    let answer = measure(&spec, &observations, today());
    let keys: Vec<&str> = answer
        .buckets
        .iter()
        .map(|bucket| bucket.key.as_str())
        .collect();
    assert_eq!(keys, vec!["race", "easy"]);
}

#[test]
fn the_named_measure_is_the_steady_one() {
    let named = stride_core::measure::named("steady").expect("the steady measure");
    assert_eq!(named.metric, Metric::Steady);
    assert_eq!(named.filter, Filter::Steady);
    assert_eq!(named.aggregate, Aggregate::Median);
    assert_eq!(named.label, "Steady pace and heart rate");
    assert!(stride_core::measure::named("nonsense").is_none());
}

#[test]
fn a_calendar_year_window_covers_that_year() {
    let window = Window::CalendarYear(2025);
    let span = window.span(today());
    assert_eq!(span.from.to_iso(), "2025-01-01");
    assert_eq!(span.to.to_iso(), "2025-12-31");
    assert_eq!(window.label(), "The year 2025");
}

#[test]
fn the_span_holds_both_of_the_spans_it_is_given() {
    let first = Span {
        from: day("2026-04-15"),
        to: day("2026-05-12"),
    };
    let second = Span {
        from: day("2026-03-18"),
        to: day("2026-04-14"),
    };
    let both = first.union(&second);
    assert_eq!(both.from.to_iso(), "2026-03-18");
    assert_eq!(both.to.to_iso(), "2026-05-12");
}
