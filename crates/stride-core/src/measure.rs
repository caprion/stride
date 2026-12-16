//! The measure engine: one shape for every question about a window.
//!
//! ## The shape
//!
//! ```text
//! Measure {
//!     metric      : what is measured      — the steady pace and heart rate,
//!                   a run's average heart rate, its cadence, its pace, the
//!                   variation of its quarter paces, its load, its distance,
//!                   its elevation
//!     filter      : which runs count      — every run, the steady ones, the
//!                   runs of one kind
//!     aggregate   : how they are folded   — mean, median, p90, sum, count,
//!                   max, min, trend
//!     window      : which days            — the last N days, the last N
//!                   weeks, a calendar year, a range of days
//!     comparison  : what it is read against — the previous equal span, the
//!                   same period last year, nothing
//!     grouping    : the buckets           — the window itself, the week, the
//!                   month, the year, the kind
//! }
//! ```
//!
//! ## The answer
//!
//! A **series**, a **comparison series**, and the **sample size** of every
//! bucket. The sample size is not decoration: a median over two runs and a
//! median over ninety are not the same fact, and the rig's `pattern` string
//! type already exists to state what usually happened *with* its sample
//! size.
//!
//! ## The comparison is named
//!
//! The default is the **previous equal span** — the lab's precedent, and the
//! answer to "is this getting better lately?". The same period last year
//! answers a different question ("is this better than it was at this time of
//! year?"), and it is available. **The answer always names the comparison**,
//! so the reader always knows which span they are looking against.
//!
//! ## What it refuses
//!
//! * **No score, no grade, no verdict.** A measure is a number with a
//!   sample size.
//! * **Nothing is stored.** A measure is computed on read, inside the
//!   window being answered.
//! * **No pace-to-heart-rate conversion.** The pace is read where the pace
//!   was measured, and the heart rate where it was measured.
//! * **Every missing value stays missing.** A window that cannot be
//!   measured says so; it is never a zero.

use serde::{Deserialize, Serialize};

use crate::band;
use crate::classify::RunKind;
use crate::date::Date;
use crate::strings;
use crate::units;

/// What a measure measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    /// The steady stretch's pace and its heart rate, read together.
    ///
    /// The two are read where each was measured and are never converted
    /// into one another.
    Steady,
    /// A run's average heart rate.
    AvgHeartRate,
    /// A run's average cadence.
    Cadence,
    /// A run's pace.
    Pace,
    /// The variation of a run's quarter paces.
    SplitCv,
    /// A run's training load.
    Load,
    /// A run's distance.
    Distance,
    /// A run's elevation gain.
    Elevation,
}

impl Metric {
    /// The metric's key, as the answer names it.
    pub fn key(self) -> &'static str {
        match self {
            Self::Steady => "steady",
            Self::AvgHeartRate => "avg_heart_rate",
            Self::Cadence => "cadence",
            Self::Pace => "pace",
            Self::SplitCv => "split_cv",
            Self::Load => "load",
            Self::Distance => "distance",
            Self::Elevation => "elevation",
        }
    }

    /// The metric's name, in the core's own words.
    pub fn label(self) -> String {
        say(
            match self {
                Self::Steady => "measure.metric.steady",
                Self::AvgHeartRate => "measure.metric.avg_heart_rate",
                Self::Cadence => "measure.metric.cadence",
                Self::Pace => "measure.metric.pace",
                Self::SplitCv => "measure.metric.split_cv",
                Self::Load => "measure.metric.load",
                Self::Distance => "measure.metric.distance",
                Self::Elevation => "measure.metric.elevation",
            },
            &[],
        )
    }
}

/// Which runs count towards a measure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Filter {
    /// Every run of the window.
    All,
    /// The runs that hold a steady stretch.
    Steady,
    /// The runs of one kind.
    Kind(RunKind),
}

impl Filter {
    /// The filter's key, as the answer names it.
    pub fn key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Steady => "steady",
            Self::Kind(_) => "kind",
        }
    }
}

/// How the runs of a bucket are folded into one number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Aggregate {
    /// The arithmetic mean.
    Mean,
    /// The median.
    Median,
    /// The ninetieth percentile.
    P90,
    /// The sum.
    Sum,
    /// How many runs the bucket holds.
    Count,
    /// The largest value.
    Max,
    /// The smallest value.
    Min,
    /// The change across the bucket: the last value against the first.
    Trend,
}

impl Aggregate {
    /// The aggregate's key, as the answer names it.
    pub fn key(self) -> &'static str {
        match self {
            Self::Mean => "mean",
            Self::Median => "median",
            Self::P90 => "p90",
            Self::Sum => "sum",
            Self::Count => "count",
            Self::Max => "max",
            Self::Min => "min",
            Self::Trend => "trend",
        }
    }
}

/// Which days a measure covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Window {
    /// The last N days, ending on the day the answer is about.
    LastDays(u32),
    /// The last N weeks — N spans of seven days — ending on that day.
    ///
    /// A week here is **seven days**, not a calendar week: the lab's four
    /// weeks are twenty-eight days, and the port reads the same span the
    /// lab reads.
    LastWeeks(u32),
    /// A calendar year.
    CalendarYear(i32),
    /// A range of days.
    Range {
        /// The first day.
        from: Date,
        /// The last day.
        to: Date,
    },
}

impl Window {
    /// The days the window covers, ending on the day the answer is about.
    pub fn span(&self, today: Date) -> Span {
        match self {
            Self::LastDays(days) => {
                let days = i64::from(*days).max(1);
                Span {
                    from: today.add_days(-(days - 1)),
                    to: today,
                }
            }
            Self::LastWeeks(weeks) => {
                let days = i64::from(*weeks).max(1) * 7;
                Span {
                    from: today.add_days(-(days - 1)),
                    to: today,
                }
            }
            Self::CalendarYear(year) => Span {
                from: Date::from_ymd(*year, 1, 1).unwrap_or(today),
                to: Date::from_ymd(*year, 12, 31).unwrap_or(today),
            },
            Self::Range { from, to } => Span {
                from: *from,
                to: *to,
            },
        }
    }

    /// The window's name, in the core's own words.
    pub fn label(&self) -> String {
        match self {
            Self::LastDays(days) => say("measure.window.days", &[("n", &days.to_string())]),
            Self::LastWeeks(weeks) => say("measure.window.weeks", &[("n", &weeks.to_string())]),
            Self::CalendarYear(year) => say("measure.window.year", &[("year", &year.to_string())]),
            Self::Range { .. } => say("measure.window.range", &[]),
        }
    }
}

/// What a measure is read against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Comparison {
    /// The span of the same length immediately before the window.
    PreviousSpan,
    /// The same days, a year earlier.
    SamePeriodLastYear,
    /// Nothing.
    None,
}

impl Comparison {
    /// The comparison's key, as the answer names it.
    pub fn key(self) -> &'static str {
        match self {
            Self::PreviousSpan => "previous_span",
            Self::SamePeriodLastYear => "same_period_last_year",
            Self::None => "none",
        }
    }

    /// The comparison's own span, when it has one.
    pub fn span(&self, window: &Span) -> Option<Span> {
        match self {
            Self::None => None,
            Self::PreviousSpan => {
                let days = window.days();
                Some(Span {
                    from: window.from.add_days(-days),
                    to: window.from.add_days(-1),
                })
            }
            Self::SamePeriodLastYear => Some(Span {
                from: year_before(window.from),
                to: year_before(window.to),
            }),
        }
    }

    /// The comparison's name, in the core's own words.
    ///
    /// The name says **which span**: "the 4 weeks before" is a span the
    /// reader can point at, and "the same period last year" is another one.
    pub fn label(&self, window: &Window, span: &Span) -> String {
        match self {
            Self::None => say("measure.comparison.none", &[]),
            Self::SamePeriodLastYear => say("measure.comparison.last_year", &[]),
            Self::PreviousSpan => match window {
                Window::LastWeeks(weeks) => say(
                    "measure.comparison.previous.weeks",
                    &[("n", &weeks.to_string())],
                ),
                Window::LastDays(days) => say(
                    "measure.comparison.previous.days",
                    &[("n", &days.to_string())],
                ),
                Window::CalendarYear(_) => say("measure.comparison.previous.year", &[]),
                Window::Range { .. } => say(
                    "measure.comparison.previous.days",
                    &[("n", &span.days().to_string())],
                ),
            },
        }
    }
}

/// A span of days.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    /// The first day of the span.
    pub from: Date,
    /// The last day of the span.
    pub to: Date,
}

impl Span {
    /// How many days the span covers.
    pub fn days(&self) -> i64 {
        self.to.days_since(self.from) + 1
    }

    /// Whether a day is inside the span.
    pub fn contains(&self, day: Date) -> bool {
        day >= self.from && day <= self.to
    }

    /// The span that holds both: the first of the two days to the last.
    ///
    /// The reader of a measure reads the window **and** the span it is
    /// compared against, so it reads the two of them together.
    pub fn union(&self, other: &Span) -> Span {
        Span {
            from: if self.from <= other.from {
                self.from
            } else {
                other.from
            },
            to: if self.to >= other.to {
                self.to
            } else {
                other.to
            },
        }
    }
}

/// The buckets a series is folded into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Grouping {
    /// The window itself: one bucket.
    None,
    /// The calendar week.
    Week,
    /// The calendar month.
    Month,
    /// The calendar year.
    Year,
    /// The kind of the run.
    Kind,
}

impl Grouping {
    /// The grouping's key, as the answer names it.
    pub fn key(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Week => "week",
            Self::Month => "month",
            Self::Year => "year",
            Self::Kind => "kind",
        }
    }
}

/// One run's contribution to a measure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Observation {
    /// The day the run was run.
    pub date: Date,
    /// The kind of the run, when the measure groups by it.
    pub kind: Option<RunKind>,
    /// Whether the run holds a steady stretch.
    pub steady: bool,
    /// The value the run carries for the measure's metric.
    ///
    /// `None` when the run carries none: a run with no heart rate is not a
    /// run with a heart rate of zero, and a run that holds no steady
    /// stretch carries no steady pace. **A missing value stays missing**,
    /// and the run does not count towards the measure.
    pub value: Option<Value>,
}

/// The value a run carries.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    /// One number.
    Number(f64),
    /// The steady stretch's pace and its heart rate, read together.
    Steady {
        /// The stretch's pace, in seconds per kilometre.
        pace_s_per_km: f64,
        /// The stretch's average heart rate, in beats per minute.
        heart_rate_bpm: f64,
    },
}

impl Value {
    /// The value's own number, when it is one.
    pub fn number(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            Self::Steady { .. } => None,
        }
    }
}

/// One bucket of a series.
#[derive(Clone, Debug, PartialEq)]
pub struct Bucket {
    /// The bucket's key: a day, a month, a year or a kind.
    pub key: String,
    /// The value the aggregate produced.
    pub value: Option<Value>,
    /// How many runs the bucket holds.
    ///
    /// **The sample size is part of the fact.** A median over two runs and
    /// a median over ninety are not the same number.
    pub sample_size: usize,
}

/// A measure: the shape of one question.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure {
    /// What is measured.
    pub metric: Metric,
    /// Which runs count.
    pub filter: Filter,
    /// How they are folded.
    pub aggregate: Aggregate,
    /// Which days.
    pub window: Window,
    /// What the answer is read against.
    pub comparison: Comparison,
    /// The buckets.
    pub grouping: Grouping,
}

/// A named measure: the product's own measures.
///
/// **The ids are the product's**, so they live in the core's catalogue
/// beside the sentences the answers carry, and the route asks the core
/// which measure an id names.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedMeasure {
    /// The measure's id, as the route names it.
    pub id: &'static str,
    /// The measure's name, in the core's own words.
    pub label: String,
    /// What the measure measures.
    pub metric: Metric,
    /// Which runs count.
    pub filter: Filter,
    /// How they are folded.
    pub aggregate: Aggregate,
    /// The buckets.
    pub grouping: Grouping,
}

/// The measure the product has.
///
/// The steady measure is the lab's own: the median pace and the median
/// heart rate of the steady stretches, over a window, against the previous
/// equal span.
pub fn named(id: &str) -> Option<NamedMeasure> {
    match id {
        "steady" => Some(NamedMeasure {
            id: "steady",
            label: say("measure.steady.label", &[]),
            metric: Metric::Steady,
            filter: Filter::Steady,
            aggregate: Aggregate::Median,
            grouping: Grouping::None,
        }),
        _ => None,
    }
}

/// A measure's answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    /// The metric the answer is about.
    pub metric: Metric,
    /// The window the answer covers.
    pub window: Span,
    /// The window the answer is read against.
    pub comparison: Option<Span>,
    /// The series.
    pub buckets: Vec<Bucket>,
    /// The comparison series.
    pub comparison_buckets: Vec<Bucket>,
    /// How many runs the window holds.
    pub sample_size: usize,
    /// How many runs the comparison holds.
    pub comparison_sample_size: usize,
    /// The sentence that says the answer, in the core's own words.
    pub headline: Option<String>,
    /// Why there is no answer, when there is none.
    pub unavailable: Option<String>,
}

/// The fewest runs a window must hold for its number to be stated.
///
/// The median of one run is not a median: a number read from a single run
/// would be that run, and the reader would be told it was a usual.
pub const MIN_SAMPLE: usize = 2;

/// Answer a measure.
///
/// The observations are the window's own runs, already read: the engine
/// filters them, folds them into the buckets and says the answer. **Nothing
/// is stored**: the answer is computed on read, inside the window it is
/// about.
pub fn measure(spec: &Measure, observations: &[Observation], today: Date) -> Answer {
    let window = spec.window.span(today);
    let comparison = spec.comparison.span(&window);

    let current: Vec<Observation> = observations
        .iter()
        .copied()
        .filter(|observation| observation.value.is_some())
        .filter(|observation| window.contains(observation.date))
        .filter(|observation| passes(spec.filter, observation))
        .collect();
    let previous: Vec<Observation> = match comparison {
        None => Vec::new(),
        Some(span) => observations
            .iter()
            .copied()
            .filter(|observation| observation.value.is_some())
            .filter(|observation| span.contains(observation.date))
            .filter(|observation| passes(spec.filter, observation))
            .collect(),
    };

    let buckets = fold(&current, spec.grouping, spec.aggregate);
    let comparison_buckets = fold(&previous, spec.grouping, spec.aggregate);

    let sample_size = current.len();
    let comparison_sample_size = previous.len();
    let headline = headline(spec, &window, comparison.as_ref(), &current, &previous);
    let unavailable = if sample_size >= MIN_SAMPLE {
        None
    } else {
        Some(say("measure.not_enough_runs", &[]))
    };

    Answer {
        metric: spec.metric,
        window,
        comparison,
        buckets,
        comparison_buckets,
        sample_size,
        comparison_sample_size,
        headline,
        unavailable,
    }
}

/// Whether a run passes the measure's filter.
fn passes(filter: Filter, observation: &Observation) -> bool {
    match filter {
        Filter::All => true,
        Filter::Steady => observation.steady,
        Filter::Kind(kind) => observation.kind == Some(kind),
    }
}

/// Fold the runs of a window into the buckets of a series.
///
/// The buckets keep a **fixed order**: the calendar ones by their key, and
/// the kinds by the order the kinds are decided in — **race → long run →
/// quality → faster run → easy** — so a series that groups by kind reads
/// in the vocabulary's own order and not in the alphabet's.
fn fold(observations: &[Observation], grouping: Grouping, aggregate: Aggregate) -> Vec<Bucket> {
    let mut buckets: Vec<(String, Vec<Value>)> = Vec::new();
    for observation in observations {
        let Some(value) = observation.value else {
            continue;
        };
        let key = key_of(grouping, observation);
        match buckets.iter_mut().find(|(existing, _)| *existing == key) {
            Some((_, values)) => values.push(value),
            None => buckets.push((key, vec![value])),
        }
    }
    buckets.sort_by(|(left, _), (right, _)| order_of(grouping, left, right));
    buckets
        .into_iter()
        .map(|(key, values)| Bucket {
            key,
            value: aggregate_of(aggregate, &values),
            sample_size: values.len(),
        })
        .collect()
}

/// The order two buckets are read in.
fn order_of(grouping: Grouping, left: &str, right: &str) -> std::cmp::Ordering {
    match grouping {
        Grouping::Kind => {
            let rank = |key: &str| {
                crate::classify::KIND_ORDER
                    .iter()
                    .position(|kind| kind.key() == key)
                    .unwrap_or(usize::MAX)
            };
            rank(left).cmp(&rank(right))
        }
        _ => left.cmp(right),
    }
}

/// The bucket a run belongs to.
fn key_of(grouping: Grouping, observation: &Observation) -> String {
    match grouping {
        Grouping::None => "all".to_string(),
        Grouping::Week => crate::plan::week_start(observation.date).to_iso(),
        Grouping::Month => format!(
            "{:04}-{:02}",
            observation.date.year(),
            observation.date.month()
        ),
        Grouping::Year => format!("{:04}", observation.date.year()),
        Grouping::Kind => observation
            .kind
            .map(|kind| kind.key().to_string())
            .unwrap_or_default(),
    }
}

/// Fold a bucket's values into the metric's value.
///
/// A pair is folded **component by component**: the median of the paces and
/// the median of the heart rates, each on its own. They are read where each
/// was measured, and neither is turned into the other.
fn aggregate_of(aggregate: Aggregate, values: &[Value]) -> Option<Value> {
    if values.is_empty() {
        return None;
    }
    if aggregate == Aggregate::Count {
        return Some(Value::Number(values.len() as f64));
    }
    match values.first() {
        None => None,
        Some(Value::Number(_)) => {
            let numbers: Vec<f64> = values.iter().filter_map(Value::number).collect();
            fold_numbers(aggregate, &numbers).map(Value::Number)
        }
        Some(Value::Steady { .. }) => {
            let paces: Vec<f64> = values
                .iter()
                .filter_map(|value| match value {
                    Value::Steady { pace_s_per_km, .. } => Some(*pace_s_per_km),
                    Value::Number(_) => None,
                })
                .collect();
            let heart_rates: Vec<f64> = values
                .iter()
                .filter_map(|value| match value {
                    Value::Steady { heart_rate_bpm, .. } => Some(*heart_rate_bpm),
                    Value::Number(_) => None,
                })
                .collect();
            Some(Value::Steady {
                pace_s_per_km: fold_numbers(aggregate, &paces)?,
                heart_rate_bpm: fold_numbers(aggregate, &heart_rates)?,
            })
        }
    }
}

/// Fold a list of numbers into one.
///
/// The trend is the **change across the bucket**: the last value against the
/// first, in the order the runs happened.
fn fold_numbers(aggregate: Aggregate, values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    match aggregate {
        Aggregate::Mean => {
            let sum: f64 = values.iter().sum();
            Some(sum / values.len() as f64)
        }
        Aggregate::Median => band::median(values),
        Aggregate::P90 => percentile(values, 0.9),
        Aggregate::Sum => Some(values.iter().sum()),
        Aggregate::Count => Some(values.len() as f64),
        Aggregate::Max => Some(values.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
        Aggregate::Min => Some(values.iter().copied().fold(f64::INFINITY, f64::min)),
        Aggregate::Trend => {
            let first = values.first().copied()?;
            let last = values.last().copied()?;
            Some(last - first)
        }
    }
}

/// The ninetieth percentile of a sample, by the nearest-rank method.
fn percentile(values: &[f64], share: f64) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    let rank = (share * sorted.len() as f64).ceil() as usize;
    let index = rank.saturating_sub(1).min(sorted.len() - 1);
    sorted.get(index).copied()
}

/// The sentence that says the answer.
///
/// The steady measure's sentence is the lab's own: the window, the median
/// pace and heart rate, and the difference against the comparison — with
/// the comparison named, so the reader always knows which span they are
/// looking against.
///
/// **The other metrics have no sentence yet.** A sentence is written when
/// the measure it belongs to is written, and a measure with no sentence
/// says nothing rather than something half-made.
fn headline(
    spec: &Measure,
    window: &Span,
    comparison: Option<&Span>,
    current: &[Observation],
    previous: &[Observation],
) -> Option<String> {
    if current.len() < MIN_SAMPLE {
        return None;
    }
    match spec.metric {
        Metric::Steady => steady_headline(spec, window, comparison, current, previous),
        _ => None,
    }
}

/// The steady measure's sentence.
fn steady_headline(
    spec: &Measure,
    window: &Span,
    comparison: Option<&Span>,
    current: &[Observation],
    previous: &[Observation],
) -> Option<String> {
    let values: Vec<Value> = current
        .iter()
        .filter_map(|observation| observation.value)
        .collect();
    let Some(Value::Steady {
        pace_s_per_km,
        heart_rate_bpm,
    }) = aggregate_of(spec.aggregate, &values)
    else {
        return None;
    };
    let window_label = spec.window.label();
    let comparison_label = spec
        .comparison
        .label(&spec.window, comparison.unwrap_or(window));
    let pace = units::render_pace(Some(pace_s_per_km)).unwrap_or_default();
    let heart_rate = units::render_heart_rate(Some(heart_rate_bpm)).unwrap_or_default();

    // The comparison is only stated when it can be: a span with too few
    // runs has no median, and a difference against nothing is not a
    // difference.
    let comparison_value = match comparison {
        None => None,
        Some(_) => {
            if previous.len() < MIN_SAMPLE {
                None
            } else {
                let values: Vec<Value> = previous
                    .iter()
                    .filter_map(|observation| observation.value)
                    .collect();
                aggregate_of(spec.aggregate, &values)
            }
        }
    };
    let difference = match comparison_value {
        None => None,
        Some(Value::Steady {
            pace_s_per_km: comparison_pace,
            heart_rate_bpm,
        }) => {
            let pace_value = units::render_pace(Some(comparison_pace)).unwrap_or_default();
            let heart_rate_value =
                units::render_heart_rate(Some(heart_rate_bpm)).unwrap_or_default();
            // The difference is the window's own pace against the
            // comparison's: a negative number is quicker.
            let delta = pace_s_per_km - comparison_pace;
            let id = if delta.abs() < 3.0 {
                "measure.steady.same"
            } else if delta < 0.0 {
                "measure.steady.faster"
            } else {
                "measure.steady.slower"
            };
            Some(say(
                id,
                &[
                    ("delta", &units::format_decimal(delta.abs(), 0)),
                    ("comparison", &comparison_label),
                    ("pace", &pace_value),
                    ("hr", &heart_rate_value),
                ],
            ))
        }
        Some(Value::Number(_)) => None,
    };

    Some(match difference {
        Some(difference) => say(
            "measure.steady",
            &[
                ("window", &window_label),
                ("pace", &pace),
                ("hr", &heart_rate),
                ("difference", &difference),
            ],
        ),
        None => say(
            "measure.steady.alone",
            &[
                ("window", &window_label),
                ("pace", &pace),
                ("hr", &heart_rate),
            ],
        ),
    })
}

/// The day before the same day a year earlier.
///
/// The 29th of February has no day a year earlier, so it falls back to the
/// 28th — the day the span actually covers.
fn year_before(day: Date) -> Date {
    let year = day.year() - 1;
    Date::from_ymd(year, day.month(), day.day())
        .unwrap_or_else(|| Date::from_ymd(year, day.month(), 28).unwrap_or(day))
}

/// A sentence from the catalogue.
///
/// A sentence that is not in the catalogue renders as nothing: the
/// catalogue is the contract, and a hole in it is a hole in the answer.
fn say(id: &str, args: &[(&str, &str)]) -> String {
    strings::render(id, args).unwrap_or_default()
}
