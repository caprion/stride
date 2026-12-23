# Classifiers and measures — the rig's next platform layer

**Status: proposal, not approved.** The decisions this document leaves open
belong to the athlete; nothing here is permission to ship, migrate or sync
production data.

Verified against the tree at `5475642` (branch `feat/strava-connector`).
Every claim about what the rig holds today was read out of the code or the
schema, not assumed.

## Read this first: what is built and what is proposed

The page is a proposal, and four of its parts have already landed. The split
is this:

| Part | State | Where |
|---|---|---|
| The classifier vocabulary (four roles, eight rules, what a decision carries) | **Written and working in the lab**; the port into the rig is **not built** | `stride-mvp/src/core/classify.ts`; contract `stride-mvp/docs/classifier-semantics.md`; golden cases `stride-mvp/test/semantics.test.ts`; port target `crates/stride-core/src/classify.rs` |
| The measure engine and the steady rule | **Built (2026-12-16)** | `crates/stride-core/src/measure.rs`, `crates/stride-core/src/steady.rs`, route `/measures/{measure}` |
| The compression reading | **Built (2026-12-16)** — a **statement**, not a measure | `crates/stride-core/src/compression.rs`, route `/insights/compression` |
| The plan week reading the kind of run that happened against the kind prescribed | **Built** — a statement, not a mark | `plan_week.rs` reads the kind at the time of the question |
| Third-party plan import: column names matched by shape, kind read from prose by a stated rule, distance from the file's own column, the week's long run found, the block shifted onto the athlete's calendar | **Partly done (2026-12-16)** | the importer |
| Third-party plan import: the rep shape and strength slots as data, the anchor resolved for the athlete | **Built (2026-12-16)** | `plan::SessionShape`, `plan::StrengthSlot`; store **schema version 9** is this shape |
| The per-run facts cache | **Not built** — the real cost of this layer, and the thing that blocks every long-range measure | see "What has to be built" |
| `classify.rs`, the quarter split, the measure component and its surfaces, the measures table below | **Proposed** | see "The order" |

Two things follow. The vocabulary you would build on is not a sketch: it is a
working classifier in the lab with a written contract and one synthetic run
per rule, and the promotion rule is that a rule that stops moving is **ported,
not copied**. And the measure engine already answers one measure — the steady
one — so what remains is the vocabulary port, the facts cache, the route's
measures, and the surfaces.

## Why this document exists

A set of reference products — RunStrong's training analytics, a race-debrief
card, a "cadence by year" chart — look like ten features. They are one
feature with a parameter set, and the rig cannot express that parameter set
today. The rig has many hand-built surfaces (`rolling.rs`, `year.rs`,
`fingerprint.rs`, `pacing_curve.rs`, `load.rs`, `norwegian.rs`) and **no
vocabulary for what a run *is***.

The two missing pieces are:

1. a **classifier** — a named, testable vocabulary over stored runs
   (steady? a race? a long run? a faster run?), computed against a context
   window rather than in isolation; and
2. a **measure engine** — one function that takes a metric, a filter, an
   aggregation, a window and a comparison, and answers with a series, a
   comparison series and a sample size.

With those two, every screen in the reference set is a parameter set. Without
them, each one is a new core module, a new route, a new page and a new set
of typed strings — which is why the rig has thirty surfaces and not a
generalisation.

## What the classifier decides, and what a decision carries

Every classifier is a pure function of **one run plus a context** — the window
it is being judged in. That is not a detail; it is what makes "a faster run"
and "a long run" mean anything.

### Four roles, eight rules, first match wins

It has **four roles** — `easy`, `long`, `quality`, `race` — and **eight
rules** tried in order, the first that matches deciding:

| # | rule | what it decides |
|---|---|---|
| 1 | **marked** | you set the type yourself; nothing else is consulted |
| 2 | **race** | a standard race distance, and race pace or race effort |
| 3 | **workout-steps** | a hard step in the watch's own workout — hills, a time trial, a superset, tempo, intervals |
| 4 | **vo2** | three or more efforts at or inside the VO2max pace |
| 5 | **lt** | fifteen minutes or more at or inside the threshold pace |
| 6 | **long** | seventy-five minutes of moving time, or the longest run of its week |
| 7 | **strides** | short fast bursts inside an otherwise easy run |
| 8 | **easy** | everything else, with a recovery reading inside it |

And a decision carries five things: the **role**, the **sublabel** (the
finer reading inside the role), the **confidence**, the **evidence** ("1:38:41
moving (>= 75 min); pace 7:33 /km; average HR 152 bpm (77% of max)"), and
the **checks** — the measured value beside the band it is read against, with
the citation for the band.

Two properties of that design are the ones the product needs, and both hold
already:

- **A classifier is a function of a run *and a context*.** The long-run
  rule reads the calendar week — its distance, its longest run, how many
  runs it held — so a run's role can change when the week changes. So a role
  is computed at read time and **never stored**: a stored role would be a
  value *as of a week*, and the reader would not know which week.
- **Every decision says why.** The evidence is the sentence, the check is
  the measurement, the citation is the source of the band. A reader who
  disagrees with a role can see exactly which number produced it.

### Two decisions the athlete has made

Both were carried into the lab first and then ported here, and the measure
engine reads them.

#### 1. A faster run — a reading, not a fifth role

The reference has a kind the lab's roles do not carry: **a faster run** — a
run at least **45 s/km quicker than the window's median steady pace**. Before
the race rule changed, that was **three runs** on the athlete's own history,
and they were labelled `easy` or `long run`.

**The decision: the role does not change, and the decision carries the
reading beside it.** "Faster than the usual steady pace" — a fact, with the
numbers in the evidence ("49 s/km quicker than the median steady pace
7:10 /km"). A faster run is still an easy run or a long run; the reading says
what it was in the window it is judged in.

The median steady pace is a **window** statistic, so it is not the
classifier's to derive: the classifier's context gains it, the way it gains
the week's facts, and the caller passes it in. It is therefore never stored
— a reading belongs to the window it was answered in.

Only the runs the steady measure measures carry the reading: the steady
measure leaves out races and quality sessions, so neither is read against
the usual steady pace.

#### 2. A race is a race when it was declared

The reference is explicit: *"A race is recognised only when it was marked as
one. Many older runs were never marked, so a race among them is counted as a
steady run."*

**The decision: the same.** The race rule reads the athlete's **declared**
race — its distance and its day — and a run is that race when it is the same
distance, within three per cent, on the declared day. The rig already holds
the declaration (`race_observations`), so the classifier's context gains the
declared race the run is judged against.

An **inferred** race — a standard distance at race pace or race effort that
was never declared — is **not** a race. It falls through to the rules below
(a 10K at race pace is usually a threshold session; a slow one is an easy
run), and the decision says so in its evidence: "looked like a 10K at 5:31
/km, and no race was declared for that day".

**The blind spot stays visible.** The decision carries it, so the app can
say how many runs looked like a race and were never declared — the promise
this document already made. On the athlete's own history the race rule used
to decide six runs and one of them was the declaration: **five looked like a
race and were never declared**.

### `steady` — the measure's definition, not a role

"Steady" is **not** a role. It is a rule about a *stretch inside* a run, and
it is what the first measure is computed over — and it already exists, in
the lab's `efficiency.ts`:

> A run qualifies when it holds **one continuous stretch of at least twelve
> minutes inside the easy heart-rate band**, after the warm-up. The measure
> uses the **longest** such stretch, so every run is measured the same way.
> Excluded: races, quality sessions, long runs that carry a tempo or
> progression block, runs under twenty minutes, and runs with no heart rate.

This is a better rule than the one this document first proposed (a
variation-of-pace threshold): it is measured against the athlete's own
heart-rate band rather than against an invented tolerance, it is a
*stretch* rather than a whole run, and it produces the reference product's
own headline — *"Last 4 weeks: median 7:10 /km at 150 bpm, 14 s/km faster vs.
the 4 weeks before: 7:24 /km at 152 bpm"* — from the athlete's own history.

It is deliberately *not* a zone claim. The rig has no lactate, never
converts pace↔HR, and its bands are the athlete's own (`zones.rs`). "Steady"
here is a statement about a stretch of one run.

### `split` — how was the run divided?

The reference reads quarters: "Q1 4:38, Q2 4:36, Q3 4:44 +6 s, Q4 4:35 −4 s",
with the variation of the quarter paces as the evenness line, and the
elevation change per quarter. (Those are the reference's own published
splits; the rig's fixtures use their own.)

The rig has laps, not quarters, and a lap is whatever the watch chose. So a
**quarter split by distance** is a derived read: cut the run at 25 %, 50 %
and 75 % of its distance, and report each quarter's distance, time, pace,
elevation change and average heart rate. The evenness of the quarters is the
coefficient of variation of their paces — the same arithmetic the fingerprint
already owns, applied to a division the athlete did not choose.

### `evenness` — already there

`fingerprint.rs` computes the coefficient of variation over a run's laps.
Nothing to build; it is a per-run fact that the measure engine can aggregate
over a window.

### The kinds a measure groups by

"Cadence by year, split by kind" needs a **kind**, and the kinds are
**exclusive**: a run is one kind, and the order they are decided in is
written down where the measure engine reads it —
`stride_core::classify::KIND_ORDER`:

> **race → long run → quality → faster run → easy**

- a **race** is a race, whatever else it is;
- a **long run** is a long run — a long run that is also faster than the
  usual steady pace is a long run, and it still carries the reading;
- a **quality** session is the hard work: it is neither an easy run nor a
  faster easy run;
- a **faster run** is an easy run that carried the reading;
- the **rest are easy**.

The rig's own `quality` role sits between the long run and the faster run
because a hard session must not be counted as an easy run; the reference's
kinds are exclusive too, and it has no quality role of its own. The kinds
are computed at read time with the role, from the same decision — never
stored.

## Where the vocabulary lives, and how it gets into the rig

The classifier is **not** written here first. It is written in the lab
(`~/stride-mvp`, a small TypeScript app that holds the athlete's history and
answers questions about it), and it is ported here when a rule stops moving.

| | |
|---|---|
| the lab | `~/stride-mvp` — the reference implementation, on version control, with CI |
| the contract | `stride-mvp/docs/classifier-semantics.md` — the rules in words, and the promotion rule |
| the golden cases | `stride-mvp/test/semantics.test.ts` — one synthetic run per rule |
| the product | `crates/stride-core/src/classify.rs` — the port, with those cases as its fixtures |

The promotion rule: **a rule that stops moving is ported, not copied.** The
port carries the golden cases, and the lab's copy is then frozen — it may
still show the number, but it does not re-derive the rule.

The lab earns this because a rule can be tried against a real history in an
afternoon there, while a change here costs a day: the gate, the frozen
contract, the voice lint and the corpus all run on every change.

**And the product needs the vocabulary for a reason the lab cannot serve.**
`plan_week.rs` marks a session **done if any run happened on that day** — the
kind is never consulted. Prescribe a long run, run an easy five kilometres,
and the rig says done. With the roles it can say what kind of run actually
happened against what was prescribed, which is the rig's own Progress
surface and the one place where the vocabulary pays for itself immediately.

**That is built.** The plan's week reads the kind of the run that happened
on each of its days and sets it against the kind the plan prescribed: the
comparison sits beside the distance comparison, it is a **statement and not
a mark** — the adherence stays a count — and the kind is read at the time of
the question and never stored, because a role is a function of the run and
of the week it sits in.

## What a measure answers, and what it may not say

### The engine

**Built (2026-12-16).** `crates/stride-core/src/measure.rs` is the engine and
`crates/stride-core/src/steady.rs` is the steady rule — the lab's own, ported.
The route is `/measures/{measure}`, and the first measure it serves is the
steady one: the median pace and the median heart rate of the steady
stretches, against the previous equal span.

One shape, five parts:

```
Measure {
    metric      : what is measured      — avg HR, cadence, pace, split CV, load, distance, elevation
    filter      : which runs count      — kind is X, steady, marked as a race, in this window
    aggregate   : how they are folded   — mean, median, p90, sum, count, max, min, trend
    window      : which days            — the last N days, a calendar year, a custom range
    comparison  : what it is read against — the previous span, the same period last year, none
    grouping    : optional buckets      — week, month, year, kind
}
```

The answer is a **series** (one value per bucket), the **comparison series**,
and the **sample size** for every bucket. The sample size is not decoration:
the rig's `pattern` string type exists to state what usually happened *with
its sample size*, and a mean over two runs and a mean over ninety are not the
same fact.

### The default comparison, and why

The reference compares "these dates" against the previous equal span — the
grey bars behind the coloured ones. The rig has the other comparison
already: the year film diffs 2026 against 2025, and `rolling.rs` diffs
windows.

They answer different questions:

| comparison | the question it answers |
|---|---|
| previous equal span | "is this getting better lately?" |
| same period last year | "is this better than it was at this time of year?" |

**The lab has already answered this, by precedent**: its steady measure
compares the last four weeks against the four weeks before, and reports
"14 s/km faster vs. the 4 weeks before". Seasonality makes the same-period
comparison the wrong default for a running metric — training volume in
December is not comparable with July — so **the previous equal span is the
default**, and the other is available. The comparison is always named in the
answer, so the reader always knows which span they are looking against.

### What the engine must refuse

The voice contract (`docs/contract/voice.md`) is the boundary, and it is
already machine-checked:

- **No scores.** "Racecraft 94", "quality 54/100" and "on track" are grades.
  The rig has no grades; a measure is a number with a sample size, and the
  direction word comes from the closed set (`better than usual`, `about
  usual`, `could be better`) or is absent.
- **No verdicts about the athlete.** "Your aerobic base is weak" is a
  judgement. "Median steady pace 5:12/km, 3 s/km quicker than the previous
  twelve months, over 41 runs" is a fact.
- **No zone claims from a measure.** A measure may count minutes in the
  athlete's own bands (`zones.rs`), and may not infer a band.
- **No physiological labels.** "Zone compression", "LT2", "vVO₂max" are
  claims the rig cannot support: there is no lactate, and no age anywhere in
  the load arithmetic. What *can* be said is the arithmetic itself — the
  seconds, the s/km, the percentage of maximum each race held, the VDOT drop
  — and the sub-thread's own verdict stands: ship the drop, not the band.
- **Every missing value stays missing.** A run with no heart-rate reading is
  not a run with a heart rate of zero; it is a run that does not count
  towards that measure, and the answer says how many runs that was.

### The measures worth building, and what each needs

Every entry below is an instance of the engine, not a new module. The
"needs" column is the honest part: what has to exist before the measure can
answer.

| measure | metric · filter · aggregate | needs | status |
|---|---|---|---|
| **HR at your usual pace** | avg HR · steady runs within a tolerance of the window's median steady pace · mean | the `steady` classifier, the median-steady-pace statistic, a window-relative pace tolerance | the flagship; the one in the reference |
| **Cadence by year, split by kind** | cadence · `kind` · mean, grouped by year and by kind | per-run cadence **from the FIT** (not in the `activities` row), the `kind` classifier | needs the per-run facts cache |
| **Split evenness over time** | quarter-pace CV · runs with four quarters · mean, grouped by month | the quarter split, the CV arithmetic (the fingerprint already has the CV) | needs the per-run facts cache |
| **Long run progression** | distance · the week's longest run · max, grouped by week | nothing new — `challenges.rs` already measures the week's longest run | **ready** |
| **Fitness and form** | zone-weighted load · all runs · exponential, 42 d and 7 d | nothing new — `load.rs` owns acute, chronic, form and the ratio | **ready** |
| **Pace at your usual heart rate** | pace · runs whose average HR is within a tolerance of the window's median HR at that pace · mean | the (HR, pace) pairs per run — **the rig never converts pace↔HR today**, so this needs an explicit decision | open question |
| **Race debrief** | finish, pace, evenness, quarters, HR, elevation · one run · — | assembling from the fingerprint, the pacing curve and the row | mostly ready; no score |
| **The compression reading** | the VDOT drop and the per-race cost · typed races · — | `vo2.rs` and `training_paces.rs`, already the engine the sub-thread verified | **built** (2026-12-16) — `/insights/compression`: a **statement**, not a measure |

## What the rig holds today

Measured, not assumed. The `activities` row carries: `source`, `external_id`,
`name`, `sport_type`, `start_time`, `local_date`, `distance_m`,
`moving_time_s`, `elapsed_time_s`, `elevation_gain_m`, `avg_hr`, `max_hr`,
`fit_blob` (the source of truth, byte for byte) and `fit_sha256`.

Per run, **inside the FIT** and readable on demand: laps (index, distance,
duration, average and maximum speed, average and maximum heart rate, average
and maximum cadence, elevation gain and loss), samples (index, elapsed
seconds, **kind** — run, walk or stand — cumulative distance, speed, stored
and corrected cadence, heart rate, altitude), session-level `avg_cadence`,
`max_cadence`, `calories` and `avg_speed`.

Beside the runs: `wellness_daily` (sleep and its stages, `hrv_ms`,
`resting_hr`, `stress_avg`) and `wellness_observations` (one row per day,
source, field and item, with the day it was read and the day it was about).
`activity_observations` holds the source's own facts about a run — the watch's
zone minutes among them — one row per activity, source, field and item.
Typed races live in `race_observations` with the athlete's race settings.
The plan has its own vocabulary already: `plan_sessions.session_type` is
`easy | tempo | long | interval | race | rest | strength | unclassified`,
with a target distance and a pace band.

Two costs shape everything below:

- **The derived series are recomputed on read, never stored.** That is a
  stated architectural rule, and `activity_samples` is the sanctioned
  exception: a *cache* of what the FIT derives, prunable at any time, with
  the file always able to re-derive it.
- **The decode cache holds 64 runs** (`decode_cache_capacity`). A twelve-week
  window is about sixty runs, so the existing windows fit. A ten-year chart
  over two thousand runs does not: it would decode every file on every read
  and the cache would never help.

## The surfaces

The rig's information architecture is fixed: **Today · Runs · Progress · Body**,
at every width, and a screen that cannot exist on the phone does not exist.
So a measure is a **contextual** surface — reached from Progress, from a run,
or from the cockpit — and never a fifth tab.

The reference set has one surface that does not fit and should not be
rebuilt: the **race calendar** with a countdown per race and a "tune-up" tag.
The rig has races and has a rule about them (`the Norwegian lens resolves
there`), and a countdown is a fact about a date. A calendar of upcoming races
with the days remaining is a legitimate reading of what the rig holds — but it
belongs on the cockpit or in the run's own context, not on a new tab.

The one domain in the reference set the rig has **nothing** for is the fuel
log and its "quality" score. Nutrition is a new domain (a new input, a new
storage, a new set of questions about the athlete's relationship with food),
and its headline is a score. It is out of scope for this layer, and the
decision to keep it out should be written down rather than left implied.

## The plan side: reading a plan that is not the rig's own

The measures read what happened. A **plan** says what was meant to happen,
and the rig's plan engine reads the rig's own programmes. A third-party
plan — a file the athlete exported from another product — is a different
thing, and the rig's importer reads it now (2026-12-16).

### What the importer does, measured

A plan file is read by the **shape** of its columns, not by their spelling:
the name is put in lower case, its underscores and hyphens become spaces,
and a unit in brackets is taken out of the name and kept as the unit. So
`Distance (km)` is a distance column measured in kilometres, and
`Workout Type` is a kind column. A column the file does not have is still
absent: the shape matching never invents one.

The kind is read from the words the file carries — the kind column when the
file has one and it names a kind, and otherwise the session's own words —
by a rule that is written down beside the reader, in the reader's own
module. The **distance** comes from the file's own column and never from the
number in the prose, because the prose rounds: "Run 8 km" is a session the
file measures at 8.3 km.

Read against two real exports (a run block and a strength block, both from
another product), the importer used to make of them:

| | the file carries | the importer made of it |
|---|---|---|
| run block, 56 sessions | date, description, distance | 56 `unclassified`, **no distance**, no title; the description kept as the details |
| strength block, 84 sessions | date, day, workout type, description | 84 `unclassified`, no distance; the description kept as the details |

**Not one of the 140 sessions was classified, and not one carried its
distance.** Three separate causes, each small:

1. the run block has **no kind column** — its kind is written as prose
   ("Run 5 km easy"), and the importer never looks at prose for a kind;
2. the distance column is named `Distance (km)`, and the importer's names are
   matched exactly, so it found **no distance column at all** — and the
   distance in the prose is the *rounded* one ("Run 8 km" for a session the
   file measures at 8.3 km), so the fallback would have been the worse
   number;
3. the strength block's kind column is named `Workout Type`, which is not in
   the importer's names either.

The house rule is right and stays: **a workout the vocabulary does not know
is unclassified.** The fix is not to guess — it is to grow the vocabulary
deliberately and to match column names by their shape rather than by their
spelling.

### The shift: a plan file carries the dates it was written for

A block written for January and imported in December carries January's
dates, and it must not sit in the past or in the future: the rig already
shifts a plan so its **race week lands on the day the athlete races**
(`plan_bases::race_week_shift`), and the importer now reads the same way.
The block's race falls on the day of the athlete's declared race of the same
distance, and the whole block moves with it — the plan's weeks, its days of
rest and its race stay where the file put them. A block with no declared
race, or with no race of its own, starts on the day it was imported.

### What a third-party plan has to carry

The rig's own catalogue already answers this, because the rig's own
programmes are read cell by cell from a book. A session in the catalogue
carries:

- a **kind** from the catalogue's vocabulary — `ga`, `ga_speed`, `endurance`,
  `lt`, `vo2max`, `race_pace`, `goal_race`, `rest_cross` — each with the
  method's own name beside it and the method's own pace rule;
- a **distance**;
- a **detail** in prose for the structure ("3 × 8 min, jog 3").

So the shape a third-party plan needs is the shape the rig already has. Two
of the three things are now read, and the third is the next slice:

1. **a kind from prose, by a stated rule.** The rule has to be explicit and
   stated, because a guess in a plan is a plan that says something false:
   "easy" and "very easy" are easy; "very easy with strides" is an easy run
   with strides; a session with repetitions and a pace or a recovery is a
   **quality** session; "race day" is a race; "strength" is strength; "rest"
   is rest. Anything the rules do not name stays `unclassified`, and it
   keeps the athlete's own words.
2. **the structure, read as data rather than kept as prose.** A session that
   says "2 × 10 min at subthreshold pace with 2 min recovery" has a shape:
   repetitions, a duration, a recovery and an anchor. The rig's own core
   already has those types — the rep table and the resolved band — so an
   imported session can carry the same fields its own sessions carry, and
   the plan engine can then *pace* the plan instead of only counting its
   distance. **Built (2026-12-16):** the session carries the shape as data
   (`plan::SessionShape`), the anchor is read as a **distance** and resolved
   through the rig's own chain, and the guide's own row sits beside what the
   session asked for.
3. **the distance from the file's own column**, never from the number in the
   prose, because the prose rounds.

### The long run is the interesting one

A third-party plan often writes its long run as an easy run — "Run 8 km
easy" on the day that is the week's longest. The rig's own vocabulary calls
that day `endurance`, and the rig's long-run machinery (the challenge, the
Norwegian lens) reads that kind. So the importer cannot get it from the
file's words.

It can get it from the **week**: the longest of the week's easy runs is the
week's long run, and the importer reads that day `long`. A day the file
called something else keeps what the file said — the file knows more about
that day than the week's distance does — and a race is never a long run.
**Fourteen kilometres** is the rig's own floor for a long run: a week whose
longest run reaches it has that day read `long`, and a block that holds no
run of fourteen kilometres is a **short block**, whose weeks' longest days
are its long days. **One classifier, two consumers:** the measure layer
classifies the runs that happened, the importer classifies the days that
were planned.

### The dates a plan file carries, and the shift that makes it usable

A plan file carries the days it was written for. The RunStrong block runs
from **17 January 2027 to 13 March 2027** — written months before it is
imported, and imported months before it starts.

**So the shift is the whole job of an imported plan.** The rig already has
the machinery: a plan's race week is moved to the day the athlete races
(`PlanShift`, and the app already carries it). The block's race is a 10K on
13 March; if the athlete declares that race, the block shifts so its race
week lands on it, and the eight weeks that lead to it move with it.

Two facts follow, and both are the athlete's to give, not the app's:

- **the race has to be declared** — the rig holds the races the athlete
  typed, and a plan file cannot supply a time. The rig's own race form asks
  for a distance, a time and the day it was run; without a declared race
  there is nothing for the race week to land on, and the plan would sit
  where the file put it, in the future.
- **a run's pace is not a declaration.** The rig never decides that a run
  was a race because it looked like one; that is the same rule the
  classifier's race reading follows.

### The strength block: slots, and the slice that carries them

The strength block's sessions carry a **shape** — "Primer (1 exercises),
Main Hip Hinge (3 exercises), Upper Pull (1 exercises), Accessory (Quad)
(1 exercises), Calf Isometrics (1 exercises)" — and the shape is what makes
a strength session a plan rather than a note.

Reading the shape as data is its own slice (the session's repetitions, its
duration, its recovery and its anchor), because the rig's own method already
answers in those terms: the Norwegian rep table gives a repetition's length,
its anchor race and its recovery, and the plan's quality sessions are paced
by exactly that. **Built (2026-12-16):** the slots are read as data —
`plan::StrengthSlot`, the name and the exercise count — and stored with the
session; the athlete's own words stay exactly as the file wrote them, and
the guide's table has nothing to say about a strength session, so it says
nothing.

### The plan is measured against the athlete's own mileage, never against a rule

The rig's catalogue states a programme's entry requirement **beside** the
athlete's own mileage and never compares them ("this level asks for 40.2 to
56.3 km a week", with the athlete's own last four weeks beside it). A
third-party plan gets the same treatment: the rig states what the plan asks
for, and the athlete's own weeks beside it, and stops there. Whether a plan
fits is the athlete's call — the rig does not score the fit, and a plan the
athlete chose is not a prescription the rig invented.

## What has to be built

### Core (pure, no I/O)

- `crates/stride-core/src/classify.rs` — **the port of the lab's
  classifier**, not a new one. The contract is
  `stride-mvp/docs/classifier-semantics.md`; the fixtures are
  `stride-mvp/test/semantics.test.ts`, one synthetic run per rule. The
  eight rules, the things a decision carries (role, sublabel, reading,
  confidence, evidence, checks) and the week the long-run rule reads are
  ported as they are. The rig adds what the lab does not have: the
  **quarter split**. The **faster run** is not a fifth role: it is the
  reading beside the role, and the **kinds** are the exclusive order the
  measure engine groups by.
- `crates/stride-core/src/measure.rs` — the engine: metric, filter,
  aggregate, window, comparison, grouping, and the answer's shape (series,
  comparison series, sample size).

### Store (schema version 9 — taken by the plan session's shape)

**Version 9 is the plan session's shape** (2026-12-16): the five columns
`plan_sessions` gains — the repetitions, the length of each, the recovery,
the anchor and the strength slots — and the migration that adds them. The
per-run facts cache below was going to be version 9 as well: **whoever lands
second moves to version 10**, and the version is the store's own.

The **per-run facts cache**, which is the real cost of this layer:

- Today, a long-range measure would decode every FIT file on every read,
  and the 64-run decode cache would never help. The sanctioned pattern for
  that is the one `activity_samples` already uses: a **cache**, prunable at
  any time, always re-derivable from the file, never a second source of
  truth.
- The facts it would hold are the ones no stored column carries and every
  long-range measure needs: the run's average cadence, the coefficient of
  variation of its quarter paces, its quarter paces, its median steady pace,
  and whether it was steady under the tolerance in force.
- **A caveat that must be answered before it is built**: a cached "steady"
  verdict depends on a tolerance and on the window it was judged in, so it
  does not belong in a per-run cache at all. The cache should hold the
  *facts* — cadence, quarter paces, quarter CV, median steady pace — and the
  *classification* should be computed at read time from them. That keeps the
  cache window-independent and re-derivable.

### API

- One route for a named measure: `/measures/{measure}` with the window and
  the comparison as parameters, plus the contract entry
  (`docs/contract/api-paths.md` is frozen and route parity is enforced).
- The measure ids and their parameters are the product's, so they belong in
  the core's string catalogue alongside the sentences, and the frontend
  catalogue with them.

### Frontend

- One measure component that renders a series with an optional comparison
  series, a sample size, and the vocabulary the core exports. Every measure
  screen is that component with different parameters.
- New typed strings for every sentence the measures produce, in
  `crates/stride-core/strings.json` and `frontend/src/i18n/catalogue.ts`,
  passing the voice lint.

## The order

1. **`classify.rs`** — the port of the lab's cascade, with the lab's
   golden cases as the rig's fixtures. Nothing else can be right until the
   vocabulary is, and the vocabulary is already written.
2. **`measure.rs`** and one route — the engine and the first measure
   (HR at your usual pace) over a twelve-week window, which fits the decode
   cache as it stands.
3. **The per-run facts cache** (schema v9) — so a long-range measure does not
   decode the world. With it, "cadence by year" and "evenness over time"
   become possible.
4. **The surfaces** — the measure component, and the contextual entries
   (Progress, the run detail, the cockpit).
5. **The compression reading** — the sub-thread's honest form, as a
   *statement* about typed races, reusing `vo2.rs`. **Built** (2026-12-16):
   `crates/stride-core/src/compression.rs` and the route
   `/insights/compression`. It is the **drop** and the two races, and no
   band — a band describes the set of races entered, not the athlete.
6. **A third-party plan, read** — the importer's vocabulary, the rep shape
   as data, and the long run inferred by the classifier (see "The plan
   side"); it rides on STR-1 and STR-2 rather than replacing them.
   **Partly done (2026-12-16):** the columns are matched by their shape,
   the kind is read from the prose by a stated rule, the distance comes
   from the file's own column, the week's long run is found, and the block
   is shifted onto the athlete's own calendar. **The rep shape as data is
   built (2026-12-16):** the session carries the repetitions, the length of
   each, the recovery, the anchor and the strength slots; the anchor is read
   as a distance and resolved for the athlete; and the guide's own row sits
   beside what the session asked for, with no verdict on either.

## Open decisions

These belong to the athlete, and each one changes what gets built:

1. ~~**The comparison default**~~ — **answered by the lab's precedent**:
   the previous equal span, with the comparison always named.
2. ~~**The steady tolerance**~~ — **no longer needed**: the steady rule is
   the lab's, and it is measured against the athlete's own heart-rate band
   rather than against an invented tolerance.
3. ~~**The faster run**~~ — **answered**: the role does not change, and the
   decision carries the reading "Faster than the usual steady pace" beside
   it. The window's median steady pace is passed into the classifier's
   context, the way the week's facts are. The kinds are exclusive and
   ordered: race → long run → quality → faster run → easy.
4. ~~**What counts as a race**~~ — **answered**: a race is a race when it was
   declared. The race rule reads the athlete's declared race — its distance
   and its day — and an inferred race is not a race: it falls through to the
   rules below and says so in its evidence. The blind spot rides on the
   decision, so the app can say how many runs looked like a race and were
   never declared.
5. **Pace at your usual heart rate** — the reference's companion measure. It
   needs the (HR, pace) pair per run, and the rig has a standing rule never
   to convert pace↔HR. Is a measure over *observed pairs* a conversion? (The
   rig's rule, as written, is about zone conversion; this measure does not
   convert anything. It still deserves an explicit answer.)
6. **The fuel log** — in or out. The recommendation is out: a new domain, and
   its headline is a score.

## What is deliberately not here

- **Strava.** The rig's Garmin path is complete, and Strava's activity data
  is a copy of what the FIT already holds. The connector work that exists
  (branch `feat/strava-connector`) is a client, a session and a command, and
  it stays out of the store, out of the model path and out of this layer.
- **Sleep, HRV, resting heart rate, stress.** The watch reports them and the
  rig keeps them; no measure here needs anything Strava could add.
- **Weather.** The race debrief shows a temperature. The rig has no weather
  source, and inventing one is a separate question.
- **Scores of any kind.** Not the Racecraft number, not a readiness score,
  not a quality score. The lint already bans the words; this layer does not
  add a way around them.
