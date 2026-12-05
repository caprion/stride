# Brief — the canonical athlete is the real athlete

*Written by the parent thread, 24 November 2026. The prototypes' data file and
the design note beside it. **Prototypes and the data file only** — no code
under `crates/`, `frontend/`, `android/`, `desktop/`.*

## What was discovered

`/home/sumit/stride-mvp` is another application for **the same athlete**, and
it holds their **real** history: 179 runs from **2025-03-23 to 2026-12-01**,
plus 300 days of wellness, in `stride-mvp/data/stride.db`. It has its own
settings, and they are the athlete's own:

| setting | value |
|---|---|
| `goal` | "10K" |
| `lens` | "pfitzinger" |
| `race_override` | 10K in **55:30**, dated **2026-11-29**, source "typed" |
| `max_hr` | **197 bpm**, source "Garmin watch zone model" |

**So the canonical athlete in `exploration/athlete.js` — a 10K in 41:36 — is a
fiction.** The real athlete's fastest ~10K is **55:14 on 2026-03-01** and
their 29 November 10K was **55:35**; the MVP anchors on the typed 55:30.
Every pace in the prototypes — the ladder, the cost curve, the equivalents,
the LT band — was computed from a race the athlete did not run, so the
prototypes show a much faster athlete than the real one.

The **real** athlete's numbers, from their own data:

| | the real athlete |
|---|---|
| the anchor race | **10K in 55:30 on 2026-11-29** (the MVP's typed anchor, so both surfaces agree) |
| fastest ~10K | 10.01 km in **55:14** on 2026-03-01 (5:31 /km) |
| maximum heart rate | **197 bpm** (the watch's zone model — the rig read it on **25 Nov 2026**) |
| resting heart rate | **median 59 bpm** over **291 days** (48–72) |
| the longest runs | 21.55 km (147 min, 2025-11-29), 21.29 km, 21.13 km, 21.11 km, 21.10 km |
| median average heart rate across the runs | 157.5 bpm |

**One runner, two surfaces.** The MVP is not this repository's code and the
parent is not editing it; what must happen here is that the **prototypes stop
describing a different athlete**.

## What to do

1. **Re-anchor `exploration/athlete.js` on the real athlete**: the race
   (10K, 55:30, 2026-11-29), the zone model (max HR 197, read 25 Nov 2026,
   with **the real floors** — read them from the rig's own answers, not from
   the fiction), and the declared heart rates (max 197, resting 59, with the
   sources the athlete would give: the watch, and a resting rate measured
   over their own 291 days).

2. **Recompute every derived number with the core's own functions**, not by
   hand: the race-pace equivalents (Riegel and the VDOT inversion), the
   **LT band's two edges**, each **rung's pace and band**, the **cost curve's**
   marks, the **threshold candidates** (the watch's own floor; the race's band;
   the field test's estimate), and the **derived bands** from the declared
   pair (Garmin's ladder on 197 / 59). The core has all of it
   (`crates/stride-core/src/vo2.rs`, `training_paces.rs`, `threshold.rs`,
   `heart_rates.rs`); write a small test or example under the core's own
   tests that prints them, run it, and paste the numbers in. **If a number
   cannot be computed, say so — do not approximate.**

3. **Check the prototypes against the new anchor** and report which of them
   change shape: the ladder, the cost curve, the ledger, the threshold setup,
   the two bases, the end-to-end, the cards as pictures, the Beta. They read
   `athlete.js`, so they should follow — but verify, and say what moved.

4. **A finding to record, not to implement**: the athlete's runs are **named
   by kind** — "Bengaluru - Tempo Run", "Bengaluru - Supersets", "Bengaluru -
   Easy Run", and in the MVP "Bengaluru - Week 3: Tempo 4km @ 5:55" — so
   their own naming already carries the session kind. That is a **second
   witness** beside the watch's workout steps, and it is already in the
   athlete's data. Write it up in `exploration/real-athlete.md` with the
   names as evidence, say what it could and could not do (a name is a label
   the athlete chose; a workout step is the watch's own structure), and
   **do not build anything from it**.

5. **`exploration/real-athlete.md`** — the record: the real athlete's
   numbers, where each came from, the fiction that was replaced, the
   recomputed ladder and curve, the history the rig now holds versus the
   history the MVP holds, and the open question of **which surface is the
   product** (the MVP is a working app with the real data; this repository is
   the rewrite) — stated, not decided.

## Rules

* **Prototypes and the data file only.** No code under `crates/`,
  `frontend/`, `android/`, `desktop/`. You may add a **test** under the core
  that prints the computed numbers — that is how the numbers are derived —
  and it may stay if it is a proper test.
* **Never invent a number.** Every derived value comes from the core's own
  functions; every real value comes from the rig's answers or the MVP's
  database, and say which.
* The **canonical athlete** keeps its meaning: one athlete, one set of
  numbers, every surface reading them.
* No commit; the parent reviews and commits.

## Report back (last message, under ~400 words)

* the real athlete's numbers, and where each came from;
* the **recomputed ladder and curve**, in full, for the 55:30 anchor;
* which prototypes changed shape, and which did not;
* the naming finding, and what you recorded about it;
* what the rig now holds versus what the MVP holds;
* anything you could not compute, and why.
