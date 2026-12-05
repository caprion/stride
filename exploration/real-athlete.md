# The real athlete — the record of the re-anchor

*Written by the thread that re-anchored the canonical athlete, 5 December
2026. The brief: `exploration/brief-real-athlete.md`.*

## 1 · What changed, and why

`exploration/athlete.js` described a runner who does not exist: a 10K in
**41:36**, a maximum heart rate of **183 bpm**, a half marathon as the goal.
Every pace in the prototypes — the ladder, the cost curve, the equivalents,
the LT band — was computed from that race, so **the prototypes showed a much
faster athlete than the athlete who owns the data**.

The athlete is real and their history is in two places: the rig
(`/home/sumit/stride-rig-data/stride.db`, behind the running app on this
host) and the MVP (`/home/sumit/stride-mvp/data/stride.db`). The anchors
below are the athlete's own; the derived numbers are the **core's own
output**, printed by a test that now lives in the tree:

```
cargo test -p stride-core --test real_athlete -- --nocapture
```

That test (`crates/stride-core/tests/real_athlete.rs`) is where every
derived number in `athlete.js` comes from. It is a proper test: it asserts
the numbers, and it prints them.

## 2 · The athlete's numbers, and where each one comes from

| the fact | the value | where it comes from |
|---|---|---|
| the anchor race | **10 000 m in 3 330 s — 55:30 — on 29 Nov 2026** | the MVP's own typed race (`settings.race_override`, source `typed`, written 29 Nov 2026) |
| the recorded race of that day | 10 073 m in 3 336 s — 55:36 — average 164 bpm | the MVP's database, the run of 29 Nov 2026 (`Bengaluru Running`) |
| the goal distance | **a 10K** | the MVP's own focus setting (`settings.goal` = `"10K"`, lens `"pfitzinger"`) |
| the maximum heart rate | **197 bpm** | the rig's own answer: `/api/v1/athlete/heart-rates` — the watch's zone model, `HR_MAX`, read **25 Nov 2026** |
| the watch's own floors | **99 / 118 / 138 / 158 / 177 bpm** | the same rig answer, `watch.floors` |
| the resting heart rate | **59 bpm** | the MVP's database: the median of the athlete's own daily readings — **285 days** with a resting rate between 8 Jan and 25 Nov 2026 (48–72 bpm); 295 days to 5 Dec, the same median. Those readings are the watch's own daily records, seeded into the MVP from the rig's export (`settings.seed_source`) |
| the fastest ~10K | 10 014 m in 3 314.9 s — **55:15**, 5:31 /km — on 1 Mar 2026 | the rig's own answer for that run |
| the longest runs | 21.55 km (147 min, 29 Nov 2025), 21.29 km, 21.13 km, 21.11 km, 21.10 km | the MVP's database, by distance |
| the median average heart rate | **157 bpm** across the 180 runs that carry one | the MVP's database |
| the plan's threshold | **177 bpm** — the start of the watch's fifth zone | the core's own convention (`threshold::RULE_WATCH`), read from the watch on 25 Nov 2026 |

Two things worth stating plainly, because they are facts and not
interpretations:

* the typed anchor (**55:30**) is **six seconds faster** than the run the
  watch recorded that day (**55:36**). The MVP anchors on the typed number;
  both surfaces now agree on 55:30, and the run's own 55:36 is the record.
* the watch's floors **99 / 118 / 138 / 158 / 177** are Garmin's published
  five-zone ladder applied to 197 bpm. The core computes the same five
  numbers from the same maximum (`heart_rates::derive` on a maximum alone),
  and the test asserts that they agree.

## 3 · The fiction that was replaced

| | before | after |
|---|---|---|
| the race | 10K in 41:36, 12 Oct 2026, entered 13 Oct 2026 | **10K in 55:30, 29 Nov 2026, entered 29 Nov 2026** |
| the fitness number | VDOT 49.6 | **VDOT 35.4** |
| the goal | a half marathon | **a 10K** |
| the zone model | HR_MAX, 183 bpm, read 3 Nov 2026 | **HR_MAX, 197 bpm, read 25 Nov 2026** |
| the watch's floors | 115 / 128 / 143 / 159 / 165 | **99 / 118 / 138 / 158 / 177** |
| the declared maximum | 186 bpm, from a test, 8 Nov 2026 | **197 bpm, from the watch, 25 Nov 2026** |
| the declared resting rate | 52 bpm, from a doctor or a lab, 12 Nov 2026 | **59 bpm, from the watch — the median of the athlete's own daily readings** |
| the threshold in force | 165 bpm, the watch's fifth-zone floor, 3 Nov 2026 | **177 bpm, the watch's fifth-zone floor, 25 Nov 2026** |
| the typed threshold candidate | 168 bpm · 4:06–4:12 /km, from a lab test | **no value with a reason** — the athlete has typed none |
| the field-test candidate | 166 bpm · 4:22 /km, a 45-minute trial on 3 Mar 2026 | **169 bpm · 6:19 /km** — the rule read over the last 30 minutes of the athlete's own 5 km time trial of 19 Aug 2025 |
| the threshold history | 3 Nov 2026 · 165 bpm · 3 Mar 2026 · 172 bpm | **one row: 25 Nov 2026 · 177 bpm** — the athlete has one declaration |
| the declared bands (reserve) | 119 / 132 / 146 / 159 / 173 | **128 / 142 / 156 / 169 / 183** |
| the difference, declared − watch | +4 / +4 / +3 / 0 / +8 | **+29 / +24 / +18 / +11 / +6** |

## 4 · The recomputed ladder, in full

For the anchor — a 10K in 55:30 — with the goal a 10K, the maximum 197 and
the resting rate 59. Every line is the core's own output
(`training_paces::ladder`).

| the rung | the pace | the rule | the heart-rate band (max) | on the reserve |
|---|---|---|---|---|
| Threshold (LT) | **5:49–5:57 /km** | the hour-pace band, on a 10K goal: the 10K pace + 10–15 s/mi (ch. 1, ch. 7) | 158–179 bpm | 162–180 bpm |
| The goal race | **5:33 /km** | a 10K — the typed race itself | no band | — |
| Marathon pace | **6:03 /km** | worked out from the race (Riegel) | no band | — |
| Long run | **7:23 → 6:39 /km** | the 10K pace × 1.20–1.33, then the 15K–half pace × 1.17–1.29 (ch. 1, ch. 7) | 146–165 bpm | 149–167 bpm |
| General aerobic | **no pace of its own** | the method states none (ch. 7, ch. 8) | 138–160 bpm | 145–162 bpm |
| Recovery | **6:56 /km** | +75 s/km off the 15K race pace (ch. 2, ch. 7) | below 150 bpm | below 156 bpm |

The equivalent race times, by **Riegel's form** and by the **inversion** of
the core's own relations (`vo2::equivalents`):

| distance | Riegel | the inversion | the gap |
|---|---|---|---|
| 5K | 26:37 | 26:43 | +6 s |
| 10K | 55:30 | 55:30 | 0 |
| 15K | 1:25:18 | 1:25:32 | +14 s |
| 10-mile | 1:31:54 | 1:32:12 | +18 s |
| half marathon | 2:02:27 | 2:03:03 | +35 s |
| marathon | 4:15:19 | 4:13:47 | −92 s |

The chain itself: the race's pace 5:33 /km costs **31.6156 ml/kg/min**,
the 55-minute effort holds **89.3 %** of the maximum, and the two give
**VDOT 35.4**.

The method's own sessions (`training_paces::method_sessions`): the
threshold session at 5:49–5:57 for 20–40 minutes; the recovery run at
6:56 /km for 33.5–55.8 minutes (three to five miles at that pace); the long
run at 6:39–7:29 /km.

## 5 · The recomputed curve, in full

The curve is the engine's own relation — the share of the maximum a
duration holds — so the *shape* does not change; the athlete's marks move
along it.

| minutes | share of the maximum | the pace it costs |
|---|---|---|
| 10 | 101 % | 5:02 /km |
| 20 | 95 % | 5:16 /km |
| 30 | 93 % | 5:22 /km |
| 45 | 91 % | 5:29 /km |
| 60 | 89 % | 5:35 /km |
| 90 | 86 % | 5:43 /km |
| 120 | 84 % | 5:49 /km |
| 140 | 83 % | 5:52 /km |

The marks on it, all of them the athlete's own:

* **the anchor** — the 10K in 55:30 on 29 Nov 2026, at 55.5 minutes, at
  89.3 %;
* **the fastest race** — the 10K in 55:15 on 1 Mar 2026, at 55.2 minutes,
  at 5:31 /km;
* **the method's sessions** — the threshold session at 20–40 minutes, the
  long run at 126–147 minutes (the durations of the athlete's own five
  longest runs: 126, 130.7, 136.6, 145.7, 147 minutes), the recovery run
  at 33.5–55.8 minutes;
* **the field test** — the book's 45-minute marker.

## 6 · The threshold candidates, and the declared bands

| the candidate | the value | where it comes from |
|---|---|---|
| your watch's zones | **177 bpm** | the start of the watch's fifth zone, read 25 Nov 2026 |
| from your 10K | **5:41–5:43 /km** | the 15K-to-10-mile race pace, the book's rule on the typed race |
| from a field test | **169 bpm · 6:19 /km** | the rule read over the last 30 minutes of the 5 km time trial of 19 Aug 2025 |
| entered by you | **no number entered** | the athlete has typed none |

The two candidates that disagree: **177 bpm and 169 bpm** — both are shown.

The declared bands, from the athlete's own pair (maximum 197, resting 59),
on the heart-rate reserve: **128 / 142 / 156 / 169 / 183 bpm**. The watch's
own floors beside them: **99 / 118 / 138 / 158 / 177 bpm**. The
difference, boundary by boundary: **+29 / +24 / +18 / +11 / +6**.

### The difference is large, and it is not a defect

The two sets are not two answers to one question. The watch's floors are
**Garmin's ladder on the maximum** — what the watch was configured with on
25 November 2026 — and the declared bands are **the same ladder on the
heart-rate reserve**, which is what the athlete's own pair (197 and 59)
supports. The watch's Z1 opens at **99 bpm**, half the maximum; the app's
Z1 opens at **128 bpm**. The watch's Z4 opens at **158 bpm**; the app's at
**169 bpm**.

What that means, in the athlete's own numbers:

* **the watch counts much less as easy.** On its own record, the watch put
  **6.36 %** of the window's running time in Z1–Z2 and **54.96 %** in
  Z4–Z5. The athlete's median average heart rate is 157 bpm — so most of
  their running sits just under the watch's fourth zone, and the watch
  counts it as hard.
* **the app's bands would count the same running the other way**: more of
  it as easy, less of it as hard, because the app's Z1–Z2 opens 29 bpm
  higher and the app's Z4 opens 11 bpm higher.
* **the difference is a fact about the athlete's configuration, not about
  their fitness.** Nothing is wrong with either set. The watch is wide
  because the athlete set it that way; the app's set is the ladder on a
  reserve that their own readings support.

**The app must never prefer one silently.** The two sets are shown beside
each other, boundary by boundary, and the athlete chooses — which is exactly
the difference the setup screen exists to let them see.

The field test's estimate is the one number the committed test cannot
recompute: the rule reads the athlete's own samples, and those samples are
their data and stay out of this tree. It was computed with the core's own
`threshold::field_test_estimate` over the rig's own answer for that run
(`/api/v1/activities/141/film`), and it is pinned in the test with the run
it came from.

## 7 · A finding, recorded and not built: the athlete names their runs by kind

**74 of the 181 runs in the MVP's database carry the kind of the session in
the name the athlete gave it.** The names are the athlete's own words:

* "Bengaluru - Tempo Run" (2 runs), "Bengaluru - Supersets" (2),
  "Bengaluru - Easy Run" (5), "Bengaluru - Steady State Run" (4),
  "Bengaluru - Hill Repeats" (4), "Bengaluru - Goal Pace Repeats" (4),
  "Bengaluru - Speed Repeats" (3), "Bengaluru - Base" (3),
  "Bengaluru - Benchmark Run" (2);
* and, from the weeks of the Pfitzinger plan itself, names that carry the
  structure as well as the kind — "Bengaluru - Week 3: Tempo 4km @ 5:55",
  "Bengaluru - Week 7: Tempo 6km @ 5:45", "Bengaluru - Week 6: 5x1km @
  5:40", "Bengaluru - Week 9: Long Run 18km w/ 4km @ 5", "Bengaluru - W8
  Tue Intervals - 800m into 400", "Bengaluru - W5 Tue Time Trial - 5km Time
  Trial".

The other 107 runs are named by place alone ("Bengaluru Running",
"Chennai Running", "Redmond Running") and carry no kind.

**What this could be.** A second witness, beside the watch's own workout
steps, that the athlete already labels a session's kind. Where the two
agree, the label is cheap confirmation; where they disagree, the two
records differ in kind, and that difference is worth seeing.

**What it cannot be.** A name is a **label the athlete chose**; a workout
step is **the watch's own structure**. They are not the same kind of
fact. A name can be stale, abbreviated, wrong, or missing (107 of the 181
runs have none); a workout step is written by the watch and belongs to the
session it was recorded against. The naming therefore cannot settle what a
run was — it can only be read against the watch's steps, and never
substituted for them. Nothing is built from this finding, and nothing
should be until the product decides whether the athlete's own words are a
fact the app may hold.

## 8 · What the rig holds, and what the MVP holds

| | the rig | the MVP |
|---|---|---|
| runs | **175**, 23 Mar 2025 – 26 Nov 2026 | **181**, 23 Mar 2025 – 5 Dec 2026 |
| the anchor race | not held — the rig's newest run is 26 Nov 2026 | held as a run (55:36) **and** as the typed anchor (55:30) |
| wellness days | 514 rows, of which **79** carry a resting heart rate | 304 rows, of which **295** carry a resting heart rate |
| the zone model | one read: **25 Nov 2026**, HR_MAX, 197 bpm | the same maximum, recorded 1 Dec 2026 |
| typed races | none | one: the 10K in 55:30 |
| the goal | a weekly distance: 40 km a week | a focus: a 10K, lens pfitzinger |

The rig is walking its history back towards 2024-12-05, so it will pass the
MVP's 181 runs, and the counts above move as it does — they are the rig's
numbers as they stood on **5 December 2026**. **For the athlete's identity
the MVP remains the reference** — the 55:30 anchor, the maximum of 197, the
resting rate of 59 — and the rig holds the newest runs.

## 9 · What is real now, and what is still fiction

**Every prototype now carries the real athlete's own numbers**, read from
the rig's own answers (`/api/v1/insights/stimulus`, `/api/v1/activities`,
`/api/v1/fitness/zones`, `/api/v1/compare`, `/api/v1/plan/current`,
`/api/v1/physiology/*`), all read-only:

| prototype | what it now holds |
|---|---|
| **the ledger** (`stimulus-ledger.html`) | the rig's own window — **14 Sep – 5 Dec 2026, 34 runs, 288.9 km, 34 h 21 m** — both bases, the absence (**the last run in Z4–Z5 was on 26 Nov 2026, 9 days before the end**), the longest run (**21.3 km on 27 Sep 2026**), and the repeated work as a **no value** |
| **the cards as pictures** (`cards-as-pictures.html`) | the same 34 runs, the watch's own zone minutes week by week, the real zone split, the real months, the rig's own challenge (**40 km in the week**) and its **baseline** week |
| **the two bases** (`two-bases.html`) | the same window: the app's own zone time for the **1 of 34 runs** with a model in force, the watch's own record for **34 of 34**, and the overlap — the run of 26 Nov 2026, 22 s apart |
| **the canonical athlete** (`athlete.js`) | the **real run table** — the rig's own 34 runs, with their dates, distances, times, average heart rates and **the athlete's own names** — and the window, the ledger, the plan, the featured run, the compare and the body that go with them |
| **the end-to-end** and **the Beta** | they read `athlete.js`, so they show the real athlete's shape: the real window and its 34 runs, the real week, the real longest run, the real compare, the real baseline plan, and the watch's own distribution with its basis named |

### The distribution looks hard, and it is the watch's reading

The **watch's own** bands put **54.96 %** of the window's running time in
Z4–Z5 and **6.36 %** in Z1–Z2. That looks like a hard-training athlete.
It is not a statement about the training: the watch's zones are **wide** —
its first zone opens at 99 bpm, half the maximum — so the watch counts the
athlete's steady running as Z4. The athlete's median average heart rate is
157 bpm, just under the watch's fourth zone.

**Every surface that draws that distribution says which basis it is on** —
"the watch's own zones — the watch's own record of each run" — and the
Z4–Z5 row carries the difference in full: the app's own bands (128 / 142 /
156 / 169 / 183, on the heart-rate reserve) would read the same running
the other way, more of it as easy and less of it as hard. Nothing in the
prototypes calls the training hard, and the app never prefers one set of
bands silently.

### What is still not in the tree

* **The per-run zone minutes.** The watch's own zone minutes exist for
  every run (the store keeps `hrTimeInZone_1..5` per run), but the API
  aggregates them by week, so the surfaces hold the watch's record **week
  by week** and the app's own zone time **for the one run** that has a
  model in force. Nothing was apportioned and nothing was estimated.
* **The run's own coordinates.** The featured run's route is not in the
  tree — the run's coordinates stay on the rig — so the route card says so
  instead of drawing a shape that is not the run's.
* **The night's own minute by minute.** The watch sends the sleep totals,
  not the blocks; the body's night is drawn from the totals and the blocks
  are absent.
* **The year card's "what changed" figures** and the body's pattern
  sentences: the rig does not expose them in the shape the prototypes
  read.

## 10 · The open question: which surface is the product

Stated, not decided.

* The **MVP** is a working application, and it holds the athlete's real
  history: 181 runs, 295 days of resting heart rate, their typed race,
  their goal, their lens, their own week built from their own runs.
* **This repository** is the rewrite: the core, the store, the rig, and the
  prototypes that describe what the app should say.

Both now describe the same athlete, and for the first time they can be
checked against each other. But the question is not settled by that: is the
product the rewrite, with the MVP's history as its data and the MVP
retired? Or is the MVP the product, and this repository the place where
the rules are worked out before they are carried across? The answer decides
what happens to the run table, to the zone model's history, and to every
screen that the two surfaces do not yet share.

## 11 · What could not be computed, and why

* **The field test's estimate inside the committed test.** The rule reads
  the athlete's own samples; those samples are their personal data and
  this repository does not hold them. It was computed with the core's own
  function over the rig's own answer and is pinned as a number with its
  run named.
* **The zone minutes of the real athlete's runs.** The rig's own answer is
  that the watch's zones "were not read for these runs" — the watch's own
  zone minutes are the only zone time there is, and they are not exposed.
  The app's own zone time for those runs would have to be computed from
  the samples, which is the run table's job, not the anchor's.
* **A typed threshold candidate.** The athlete has typed none, so the
  candidate is a no value with the core's own reason ("no number
  entered"), and nothing was invented in its place.
