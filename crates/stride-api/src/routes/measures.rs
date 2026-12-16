//! The measure route: one route for a named measure.
//!
//! **A measure is a number with a sample size.** The route answers with
//! the series, the comparison series and how many runs each bucket holds —
//! and with the sentence that says the answer, in the core's own words.
//!
//! ## What it reads
//!
//! * the **window's runs** — a query over the stored activities, and each
//!   run's own file through the router's one decode path
//!   ([`crate::routes::series::decoded`]);
//! * the **athlete's own band** — the general-aerobic rung of their
//!   ladder. The band is never a number typed in;
//! * the **week** each run sits in — the long-run rule reads it.
//!
//! ## What it refuses
//!
//! * **No score, no grade and no verdict.** A measure states a number and
//!   how many runs it was read from.
//! * **No pace-to-heart-rate conversion.** The pace is read where the pace
//!   was measured, and the heart rate where it was measured.
//! * **No zero for a missing value.** A window that cannot be measured
//!   says so.
//! * **Nothing is stored.** The measure is computed on read, inside the
//!   window it is about.

use serde_json::Value;
use stride_core::classify::RunKind;
use stride_core::date::Date;
use stride_core::measure::{
    self, Bucket, Comparison, Grouping, Measure, Metric, Value as CoreValue, Window,
};

use crate::dto::{
    MeasureAnswer, MeasureBucket, MeasureComparison, MeasureValue, MeasureWindow, RenderedValue,
};
use crate::error::{ApiError, ApiResult};
use crate::router::Request;
use crate::state::Api;

use super::ok;

/// The most days a measure's window may cover.
///
/// A window that holds more runs than the decode cache holds is still
/// answered — the cache is a cache, never a bound on the answer — but a
/// window of a decade is a different question, and it is answered by the
/// per-run facts cache rather than by decoding the world on every read.
pub const MAX_MEASURE_DAYS: i64 = 728;

/// The most weeks a measure's window may cover.
pub const MAX_MEASURE_WEEKS: i64 = 104;

/// The window a measure covers when the caller does not say: the lab's own
/// four weeks.
pub const DEFAULT_MEASURE_WEEKS: u32 = 4;

/// A named measure, over a window, against a comparison.
pub fn measure(api: &Api, request: &Request) -> ApiResult<Value> {
    let id = request.param("measure").unwrap_or_default();
    let named = measure::named(id)
        .ok_or_else(|| ApiError::not_found(format!("there is no measure called {id}")))?;

    let window = window_of(request)?;
    let comparison = comparison_of(request)?;

    let today = super::today(api)?;
    let spec = Measure {
        metric: named.metric,
        filter: named.filter,
        aggregate: named.aggregate,
        window,
        comparison,
        grouping: named.grouping,
    };

    // The athlete's own facts: the band the steady rule reads is the
    // general-aerobic rung of their own ladder.
    let facts = crate::athlete::Facts::read(api, today)?;
    let ladder = facts.ladder();
    let band = crate::measure::easy_band(&ladder);

    let span = window.span(today);
    // The comparison's own span: the reader of a measure reads the window
    // **and** the span it is compared against, so the two of them are read
    // together.
    let comparison_span = comparison.span(&span);
    let read_span = match comparison_span {
        Some(other) => span.union(&other),
        None => span,
    };
    // The window's median steady pace: the statistic the faster-run reading
    // is read against. It is the lab's own window, so every reader of the
    // reading reads the same number.
    let median = crate::measure::median_steady_pace(api, today)?;
    let observations = match band {
        Some(_) => crate::measure::observations(api, read_span, median)?,
        None => Vec::new(),
    };
    let answer = measure::measure(&spec, &observations, today);

    let window_label = window.label();
    let comparison_label = comparison.label(&window, comparison_span.as_ref().unwrap_or(&span));
    let (source, sources) = super::source_lines(&facts, &ladder);

    let answer = MeasureAnswer {
        measure: named.id.to_string(),
        label: named.label,
        metric: named.metric.key().to_string(),
        filter: named.filter.key().to_string(),
        aggregate: named.aggregate.key().to_string(),
        grouping: named.grouping.key().to_string(),
        window: window_row(span, window_label.clone()),
        comparison: MeasureComparison {
            kind: comparison.key().to_string(),
            label: comparison_label.clone(),
            window: comparison_span.map(|span| window_row(span, comparison_label.clone())),
        },
        buckets: buckets_of(named.metric, named.grouping, &answer.buckets, &window_label),
        comparison_buckets: buckets_of(
            named.metric,
            named.grouping,
            &answer.comparison_buckets,
            &window_label,
        ),
        sample_size: answer.sample_size as i64,
        comparison_sample_size: answer.comparison_sample_size as i64,
        headline: answer.headline,
        // A window with no band cannot be measured at all, and the reason
        // is the band's: the measure never falls back on a number typed in.
        unavailable: match band {
            None => super::core_line("measure.no_band"),
            Some(_) => answer.unavailable,
        },
        source,
        sources,
        generated_at: api.generated_at(),
    };
    ok(&answer)
}

/// The window the caller asked for.
///
/// The window is a **span of days**: the last N days, or the last N weeks —
/// N spans of seven days, which is the lab's own four weeks. **The days
/// win when both are given**, as they do on the rolling route.
fn window_of(request: &Request) -> ApiResult<Window> {
    let days = request.query.integer("days")?;
    let weeks = request.query.integer("weeks")?;
    match (days, weeks) {
        (Some(days), _) => {
            if !(1..=MAX_MEASURE_DAYS).contains(&days) {
                return Err(ApiError::bad_request(format!(
                    "the days is not between 1 and {MAX_MEASURE_DAYS}"
                )));
            }
            Ok(Window::LastDays(days as u32))
        }
        (None, Some(weeks)) => {
            if !(1..=MAX_MEASURE_WEEKS).contains(&weeks) {
                return Err(ApiError::bad_request(format!(
                    "the weeks is not between 1 and {MAX_MEASURE_WEEKS}"
                )));
            }
            Ok(Window::LastWeeks(weeks as u32))
        }
        (None, None) => Ok(Window::LastWeeks(DEFAULT_MEASURE_WEEKS)),
    }
}

/// The comparison the caller asked for.
///
/// The default is the **previous equal span** — the lab's precedent, and the
/// answer to "is this getting better lately?".
fn comparison_of(request: &Request) -> ApiResult<Comparison> {
    match request.query.get("comparison").map(str::trim) {
        None | Some("") | Some("previous") => Ok(Comparison::PreviousSpan),
        Some("last_year") => Ok(Comparison::SamePeriodLastYear),
        Some("none") => Ok(Comparison::None),
        Some(other) => Err(ApiError::bad_request(format!(
            "the comparison {other} is not one of previous, last_year or none"
        ))),
    }
}

/// The window, as the answer carries it.
fn window_row(span: stride_core::measure::Span, label: String) -> MeasureWindow {
    MeasureWindow {
        from: span.from.to_iso(),
        to: span.to.to_iso(),
        label,
        days: span.days(),
    }
}

/// The series, as the answer carries it.
fn buckets_of(
    metric: Metric,
    grouping: Grouping,
    buckets: &[Bucket],
    window_label: &str,
) -> Vec<MeasureBucket> {
    buckets
        .iter()
        .map(|bucket| MeasureBucket {
            key: bucket.key.clone(),
            label: label_of(grouping, &bucket.key, window_label),
            values: values_of(metric, bucket.value),
            sample_size: bucket.sample_size as i64,
        })
        .collect()
}

/// The bucket's name, in the core's own words.
fn label_of(grouping: Grouping, key: &str, window_label: &str) -> String {
    match grouping {
        Grouping::None => window_label.to_string(),
        Grouping::Week => {
            let day = Date::parse(key).map(super::day_label).unwrap_or_default();
            super::core_line_args("measure.bucket.week", &[("day", &day)])
        }
        Grouping::Month => {
            let month = Date::parse(&format!("{key}-01"))
                .map(super::month_label)
                .unwrap_or_default();
            super::core_line_args("measure.bucket.month", &[("month", &month)])
        }
        Grouping::Year => super::core_line_args("measure.bucket.year", &[("year", key)]),
        Grouping::Kind => RunKind::from_key(key)
            .map(|kind| kind.label().to_string())
            .unwrap_or_else(|| key.to_string()),
    }
}

/// The numbers a bucket carries.
fn values_of(metric: Metric, value: Option<CoreValue>) -> Vec<MeasureValue> {
    match value {
        None => Vec::new(),
        Some(CoreValue::Steady {
            pace_s_per_km,
            heart_rate_bpm,
        }) => vec![
            MeasureValue {
                label: super::core_line("measure.value.pace").unwrap_or_default(),
                value: crate::render::pace(Some(pace_s_per_km)),
            },
            MeasureValue {
                label: super::core_line("measure.value.heart_rate").unwrap_or_default(),
                value: crate::render::heart_rate(Some(heart_rate_bpm)),
            },
        ],
        Some(CoreValue::Number(number)) => vec![MeasureValue {
            label: metric.label(),
            value: Some(RenderedValue {
                text: stride_core::units::format_decimal(number, 1),
                raw: Some(number),
            }),
        }],
    }
}
