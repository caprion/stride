# Run judgement against the plan: the route, the marker and the sentences

> The design behind `GET /activities/{id}/judgement`: what the rig says when
> a session happens, how it says it, and what it is not allowed to say.
>
> Every claim below is a claim about what the code does. The code is in
> `crates/stride-core/src/judgement.rs` and
> `crates/stride-api/src/routes/judgement.rs`.

This document is written for whoever implements, extends or reviews run
judgement against the plan. Read §1–§3 before you touch anything: they are
the route contract, the marker rule and the provenance of every sentence.
§4–§6 say what exists today and what does not, what the answer may never
say, and what you must hold when you change this route.

---

## 1. The route contract

### The route

`GET /activities/{id}/judgement` — one run, read at request time.

### The fields

| field | what it is |
|---|---|
| `activity_id`, `local_date`, `generated_at` | the run the answer is about |
| `state` | `judged`, `no_plan` or `no_session` |
| `session` | the plan's session for the run's day: `date`, `kind`, `target`, `shape` |
| `marker` | the one check the answer leads with, in the check's own shape |
| `checks` | every check the lenses produced, in the order they were read |
| `commentary` | one line per lens: `lens`, `sentence`, `cite` |
| `missing` | the values that are not there, each with its reason |

### The states

* `judged` — the run has a plan session for its day, and the answer carries
  the checks.
* `no_plan` — there is no plan to judge against.
* `no_session` — the plan says nothing about this run's day.

A value that is not there is named in `missing` with its reason, and is
never a zero.

### The checks

| check | what | range | when |
|---|---|---|
| the session's distance | what was run | the plan's target | always |
| the session's pace | what was run | the plan's band | a session with a pace and no repetitions |
| the first / the last repetition's pace | the repetition | the guide's band for the plan's repetition length | the watch recorded the steps |
| the recovery between the repetitions | the gap | the guide's own recovery for that row | the watch recorded the steps |
| the easy-day cap | the run's average heart rate | 70 % of the athlete's own maximum | an easy day |
| the week's distance | the week | the plan's week | always |

### The shape of a check

A check is the classifier's own shape: `what`, `range`, `actual`,
`position`, `note`, `cite`. It is the rig's home for "a measured value
beside the band it was read against", and it already carries a source.

### The sentences

Every user-facing sentence is in the core's catalogue, typed and linted
against the voice contract. The api writes none of its own.

---

## 2. The marker rule

**A marker is one named check — a fact with a source — and never a grade.**

### Which check leads

The marker is the check that answers **the session's own question**, in a
fixed order:

1. **the session's own pace** — when the plan gave the session a pace band
   and the session is not a set of repetitions (a repetition's band is
   read against the repetitions, never against the session's average);
2. **the first repetition's pace** — the guide's band for the plan's
   repetition length, against the first repetition the watch recorded;
3. **the easy-day cap** — the guide's own 70 % of the athlete's maximum,
   on the days the method calls easy;
4. **the session's distance** — the plan's own target against what was run.

**The week's check is never the marker.** It is about the week, not about
this session, and a marker that could be the week would answer a question
nobody asked.

The order is stated, fixed and tested: it is a rule about *which question
the session asked*, never about how good the answer looks. A run whose
first repetition was quick and whose last was slow gets the same marker as
one whose repetitions held: the marker is the check, and the checks beside
it carry the rest.

### What the marker is not

It is not a score, not a percentage, not a traffic light, not a
"readiness" number, and it is not a comparison with the athlete's own
history. It is a fact with a source, and the source is printed beside it.

### Why not a grade, and why not a score

The rig has no score and no verdict anywhere (voice contract, §0). A
marker that graded the run would be the first one, and the last one to go.

### Why not the closed direction set

`better than usual · about usual · could be better` is a **vital's**
vocabulary: it is defined against a vital's own band (median of the last
30 nights ± 1.5 × MAD). A run is not a vital, and a session against the
plan's target has no "usual" to be measured against — the usual of a
*session* is the plan's target, and the word "usual" would smuggle in a
population average.

The run update's own five words (`faster · slower · higher · lower ·
held`) are a *drift* vocabulary: they say which way a number moved between
two halves of a run. They say nothing about a value against a target.

So the marker is neither set. It is the classifier's own **check** shape,
with a rule for choosing.

---

## 3. Where every sentence comes from

**From the core, deterministically.** Every line of the commentary is the
core's own sentence, out of the core's catalogue, with the lens it came
from and where that lens is printed:

| lens | the line | the source |
|---|---|---|
| the plan | "12.8 km against the plan's 12 km target" | the plan's week |
| the guide | "the guide's table for 3 min: 12-15k race pace — 5:37-5:41 /km" | Norwegian Singles §2.2 |
| the guide | "the 5 repetitions ran 5:48 to 5:57, 9 /km apart" | Norwegian Singles §2.2 |
| the guide | "the repetitions ran from 145 bpm to 163 bpm, 18 bpm apart" | *Norwegian Singles Method*, ch. 2 (pp. 80–81) |
| the method | "The guide's easy-day cap, at 70 % of your own maximum heart rate: below 128 bpm." | Norwegian Singles §1.3 |
| the method | "the Norwegian model's own split: roughly 70 % in zone 1, almost 30 % in zone 2, 1-2 % in zone 3" | *Norwegian Method*, ch. 6 (p. 61) |
| the week | "38.4 km against the plan's 42 km" | the plan's week |
| the week | "the week's running time: 71.3 % in Z1–Z2 low, 27.7 % in Z3 moderate, 1.0 % in Z4–Z5 high" | the zone model in force on the run's day |

**The lenses never merge.** Each line is one model's own reading. When two
of them disagree — and the method's own tables do disagree, which is why
the guide anchors ten minutes at the 25–30k race pace while the plan
anchors the same ten minutes at the half marathon — the rig prints both
and never averages them.

### Why the model's run update is not in this route

The run update is the one place a model writes the words, and it has its
own register (`faster · slower · higher · lower · held`) and its own
mechanical checks (groundedness, direction, register, shape). It answers a
different question: *what this run was*, from the run's own mechanics.

A judgement answers a different question again: *this run against the
plan's target for its day*. The update's register has no word for "against
a target" — a model asked for one would either invent a verdict ("a solid
session") or restate the core's sentence worse than the core states it.
So the judgement is **not** written by a model, and the rig does not need a
second reader to agree with the first.

**If a model is ever added to this surface**, the rules are already
waiting for it:

* the checks become **payload facts**, so the groundedness check covers
  every number in the answer;
* the `position` word travels as a payload string, so a draft that
  reverses it fails the direction check;
* the update may not use the closed direction set — that set is a vital's
  vocabulary, and a run is not a vital;
* the marker is never the model's to write: it is a core-computed fact.

Until then, the two surfaces coexist because they are **separate routes,
separate registers and separate checks**, and neither one can contradict
the other: the judgement carries no prose a model wrote, and the update's
payload carries no plan.

---

## 4. The sources a sentence may cite

The rig's sentences come from sources, and every source is named beside
the line it produced. Three of them matter here:

| source | what it is | what the rig takes from it |
|---|---|---|
| **Norwegian Singles** (the community guide at norwegiansingles.run) | a **summary** of the method, read by the rig on 12 December 2026 | the **wording** of the six rules the rig quotes |
| **James Copeland**, *Norwegian Singles Method: Subthreshold Running Kept Simple* (2025) | the **book the summary is of** — on the machine since 19 December 2026 | the **substance**: the pace table (Table 1.3, p. 77), the heart-rate guardrail (pp. 80–81), the first-repetition rule (p. 80), the easy-day cap (p. 119) |
| **Brad Culp**, *Norwegian Method* (2024) | the **history and the principles** of the method | the Norwegian model's own **zone split** — roughly 70 % easy, almost 30 % moderate, 1–2 % hard (ch. 6, p. 61) — and the gray-zone observation (pp. 62–63) |

**Marius Bakken's own book is not on the machine.** *LØPING!* and *The
Norwegian Method Applied* are known only through the publisher's preview,
the author's published articles and two coaches' readings, so every number
that comes from Bakken in this repo is a **reading of a book we do not
hold** — and it is labelled as one. The rule the rig follows is simple: a
**quotation cites the book it came from**, and a rule the rig cannot quote
is either read from a source we hold or not stated at all.

The readings themselves are in
[`exploration/norwegian-method-books.md`](../exploration/norwegian-method-books.md).

### A rule with no number: the lactate threshold heart rate

**Copeland's heart-rate guardrail** (ch. 2, pp. 80–81) is the sharpest
thing either book gives for the session the sample was about:

> *"you should not regularly exceed your LTHR during these workouts"* (p. 80)
>
> *"if your HR is approximately 10–15 beats per minute below LTHR on the
> first rep, it's typically a good sign that you'll stay under LTHR by the
> final rep"* (p. 80)

The **pattern** is judgeable without any threshold: the first repetition's
heart rate, the last one's, and the gap between them. The **guardrail** is
not: it is a rule about the *lactate threshold heart rate*, and the rig has
no LTHR — the athlete's own threshold choice (the watch's model, a race, a
field test or a typed number) is a different rule, and the rig never merges
two rules. So the rig states the pattern and **names the missing number**:
*"no lactate threshold heart rate — the heart-rate guardrail has no number
to read against"*.

### Two models side by side: the zone split

**Culp's zone split** (ch. 6, p. 61) is the sharpest thing either book
gives for a *training* rather than a session:

> *"A Norwegian model is roughly 70 percent in zone 1, almost 30 percent in
> zone 2, and only 1–2 percent in zone 3."*

The rig already measures the athlete's own time in three bands over a
week. So the judgement prints the athlete's own split **beside** the
model's own split — and the two are **never merged**: the athlete's bands
are *heart-rate* bands, measured against the model in force on the day;
the model's are *lactate* zones. Two models side by side, the gap between
them a fact about two models, which is the pattern the rig already follows
with its two pace models.

---

## 5. What the rig computes today, and what it needs

### Today

| fact | from | notes |
|---|---|---|
| the session's distance against the plan's target | the store's plan row and the run's own totals | the plan's target, or nothing |
| the session's own pace against the plan's band | the store's plan row's pace band | only for a session with no repetitions |
| the easy-day cap | the athlete's own watch model (HR_MAX) | on the days the method calls easy |
| the week's distance against the plan's week | the plan's sessions and the stored runs | like for like: the days that have gone on both sides |
| the kind the run was, against the kind the plan prescribed | the classifier and the plan | the core's own reading, one reader for both surfaces |
| the guide's row for the plan's repetition length | the plan's shape and the athlete's own race | the row is the guide's, and it is printed whether or not the run carries the repetitions |
| the repetitions' heart rate, first to last | the watch's own steps and the run's own samples | the pattern Copeland's guardrail is read by — and the missing LTHR beside it |
| the athlete's own split of the week's running time | the runs' own samples, against the zone model in force on each day | in the athlete's own bands, beside the model's own split |

### What the repetition-level facts need

The repetitions are the **watch's own**: the workout steps in the run's own
file. Two things have to be true for them to be there:

1. the watch recorded the session as a **workout**, so the file holds the
   steps; and
2. the steps are attached to the run's **laps**, so the laps can be
   grouped into repetitions — consecutive laps carrying the same step are
   one repetition, and the gap between two repetitions is the recovery that
   came between them.

The rig already decodes the steps (the classifier's own "structured
workout" rule reads them), so the second half is in place. The **Garmin
push** is not what carries the repetitions: it carries the *plan* — the
workout definition the athlete was given — and the imported plan file
already reads that into the session's shape (the repetitions, the length of
each, the recovery). **What the push changes is the plan side, not the run
side.**

### What changes when the push lands

* the repetition checks appear: the first and the last repetition's pace
  against the guide's band for the plan's repetition length, and the
  recovery between the repetitions against the guide's own recovery for
  that row;
* for a session with repetitions, the **repetition's pace becomes the
  marker** — it is the session's own question, and it is the question the
  method's table answers;
* the guide's line stops being the only line from that lens: the rig can
  print the row **and** what the run did against it.

### What will still not be there

* the **lactate number** and the **talk test** — the guide says itself
  that the bands are estimates, not proof, and no watch records either;
* the **lactate threshold heart rate** — Copeland's guardrail is a rule
  about it (the Friel test), and the rig has no LTHR: the athlete's own
  threshold choice is a different rule, and two rules are never merged.
  The pattern is stated and the number is named as missing;
* the **athlete's perceived effort** — the rig does not store it, so it
  cannot contradict it;
* a **population model** — every band is resolved from the athlete's own
  race.

---

## 6. What the answer is forbidden to say

The rig keeps the facts, drops the framing, and gains the one thing a
plain summary lacks: **a source beside every number**.

* **No verdict, no grade, no score, no readiness number.** "well-controlled"
  is a grade; the voice contract bans a verdict, a grade and the
  "readiness score" family. There is no verdict line anywhere in the rig's
  answers.
* **No advice.** The app never tells the athlete what to do.
* **No explanation.** The watch recorded the numbers; it recorded no
  reason. The rig states numbers and never explains them.
* **No judgement of a part of the run.** Naming a section the "weak spot"
  is the one thing the app is built not to do: the app reports, and the
  athlete reads the combination.
* **No prediction.** "probably" is banned outright.
* **No third-party models.** The rig's run is the watch's own file, byte
  for byte, and the rig's zones are the athlete's own watch model.
  Strava's zones are a **third model**, and the rig does not have them
  (`docs/contract/voice.md` §"One model at a time"). Nor does it merge its
  own load (`/insights/load`, Banister) or its own stimulus
  (`/insights/stimulus`) with a third party's.
* **No merged models.** The rig prints the guide's row **beside** what the
  session asked for, and never averages them.
* **No population model.** The rig's race is the athlete's own typed 10K,
  and every band in the answer resolves from *that* race. The population
  model is not the individual (Magness).
* **No contradiction of the athlete's own reading.** The rig stores no
  perceived effort, so it cannot contradict it.
* **No run-against-run comparison.** A run compared with another run is a
  different question from a run compared with the plan's target for its
  day. The rig answers the second one; the first belongs to the run
  update, whose register has its own words for it.
* **No invented phases.** The phases are the watch's own workout steps.
  The rig reads them when the run's file holds them, and does not invent
  them: the guide's own rule is that *a run's average pace is not a
  repetition* (Norwegian Singles §2.2). Without the steps the rig says why.
* **No invented value.** A value that is not there is named with its
  reason, and never a zero.

### Worked sample: the summary that opened the design

The summary that started this thread is a good starting point and a bad
template. It is mostly *facts*, and it is written in the athlete's
language — but three of its moves break the rig's own contract, and two of
them break it in a way no amount of rewording fixes.

| the claim | verdict | why |
|---|---|---|
| "I'll pull today's run from Strava" | **bad — the wrong source** | The rig's run is the watch's own file, byte for byte, and the rig's zones are the athlete's own watch model. Strava's zones are a **third model**, and the rig does not have them (`docs/contract/voice.md` §"One model at a time"). |
| "**Verdict:** this was a well-controlled threshold session" | **bad — a verdict line** | "well-controlled" is a grade. The voice contract bans a verdict, a grade and the "readiness score" family. There is no verdict line anywhere in the rig's answers. |
| "The weak spot was the last 4 km, which wasn't easy" | **bad — a judgement** | "weak spot" names a part of the run as the weak part. That is the one thing the app is built not to do: the app reports, and the athlete reads the combination. |
| "What you ran (12.8 km, 1:35 moving, 7:27/km average)" | **good** | Facts, from the run's own totals. The rig says the same, in its own rendering. |
| The split into warm-up / main set / cool-down, each with its pace and its heart rate | **good in shape, over-reaching in reach** | The phases are the **watch's own workout steps**. The rig reads them when the run's file holds them, and it does not invent them: the guide's own rule is that *a run's average pace is not a repetition* (Norwegian Singles §2.2). Without the steps the rig says why. |
| "Rep pace was 5:51, 5:57, 5:48, 5:54, 5:51/km, a spread of only 9 s" | **good, except "only"** | A measurement of the evenness of the repetitions, and it is exactly what the rig states when the steps are there. The word "only" is the verdict: the rig states the spread — "9 s/km apart" — and stops. |
| "The first two are low because HR lags at the start" | **bad — an explanation** | A cause the instrument does not carry. The watch recorded the numbers; it recorded no reason. The rig states numbers and never explains them. |
| "Reps 3–5 sit at the top of your zone 3 (157–171), below zone 4" | **bad — the wrong model** | Strava's zones, from Strava's 10K. The rig's zones come from the athlete's own watch model (its HR_MAX floors), and the two are never merged. |
| "Your Strava run zones come from a 55:00 10K, which puts 10K pace at about 5:30/km" | **bad — the wrong model** | The rig's race is the athlete's own typed 10K, and every band in the answer resolves from *that* race. A population default is never used: the population model is not the individual (Magness). |
| "That's zone 3 pace, close to half-marathon effort, which is the right target for sub-threshold work" | **bad — a verdict, and two models merged** | "the right target" grades the session, and it merges the guide's table with the plan's own anchor into one number. The rig prints the guide's row **beside** what the session asked for, and never averages them. |
| "You were also about 9 s/km slower than Thursday's 5:39–5:47" | **bad — the wrong question** | A run compared with another run is a different question from a run compared with the plan's target for its day. The rig answers the second one; the first belongs to the run update, whose register has its own words for it. |
| "With 94 % humidity and only 2 days since the last threshold session, that's a sensible adjustment" | **bad** | The weather is not in the rig, and "sensible" grades a choice the athlete made. |
| "The final 4 km ran at the same pace as the warm-up but at 159 bpm instead of 141, 18 bpm higher" | **good** | A measurement against the run's own earlier phase. This is the shape of a check: a value, a band, where it sits. |
| "Humidity and carry-over fatigue probably explain most of it" | **bad** | "probably" is a prediction, and the run update's register bans predictions outright. |
| "It also means the cool-down was well above your ≤150 easy ceiling" | **good in shape, wrong in model** | The ceiling is the **guide's own rule** — 70 % of the athlete's measured maximum (Norwegian Singles §1.3) — not a number the athlete typed. And "well above" is a verdict; the rig says "above". |
| "so you added stress without much benefit" | **bad** | The rig never says what is good for the athlete. That is the line between an observation and a judgement, and the rig stays on the first side of it. |
| "You logged the effort as 2/10, but the HR says it was harder than that" | **bad** | The rig stores no perceived effort, and it never contradicts the athlete's own reading of their own run. |
| "Next time, cut the cool-down short or slow it until HR settles under about 150, even if that means 8:15/km or slower" | **bad — advice** | The app never tells the athlete what to do. This is the ban list's whole point. |
| "I'm going on your plan for a long easy run on Saturday and a recovery run on Sunday. Today was a threshold session instead." | **good** | This is the plan's own week, and the rig says exactly this: the kind the run was, against the kind the plan prescribed (`/plan/week`'s kind comparison). |
| "plus a 109 Relative Effort today" | **bad — the wrong model** | Strava's Relative Effort. The rig has its own load (`/insights/load`, Banister) and its own stimulus (`/insights/stimulus`), and it does not merge them with a third party's. |
| "I'd keep Sunday short and strictly under 150 bpm, and walk the first few minutes if your legs feel heavy" | **bad — advice** | Again. |
| "I only looked at today's run. I didn't check the rest of this week's mileage against your 45–50 km target." | **good** | Honesty about the period. The rig's answer names its period too: the session, and the week beside it. |

**The shape of the good sample**, then: the facts are right, the phases
are right, the evenness is right, the flag on the cool-down is right. What
is wrong is the *framing*: a verdict line at the top, a third party's
models in the middle, an explanation of the numbers, and advice at the
bottom.

**The rig's own answer** keeps every good fact, drops the verdict, drops
the third-party models, drops the explanations and the advice, and gains
the one thing the sample lacked: **a source beside every number**.

---

## 7. What you must hold when you touch this route

### The contract

`docs/contract/api-paths.md` names the route and its shape, and the route
parity test holds the router to it. Change the route, the fields or the
states, and both are yours to update.

### The tests

* **the core**: the marker's order, the cap on an easy day only, the
  repetitions from the watch's steps, the week never being the marker, and
  a test that reads every word of an answer against the ban list;
* **the api**: the shape of the answer, the cap read on an easy day, the
  missing value for the steps, a day the plan says nothing about, a run
  that is not there, the week's distance, and the ban list over the whole
  answer;
* **the contract**: the route parity test above.

### The plan

`PLAN.md` gains an amendment: **the run against the plan's own target** —
the marker, the checks, the commentary, and the rule that the core owns
the sentences.

### The pull request

One branch, one gate, one pull request: `feat/run-judgement`.

### What must not move

* The marker order is fixed and tested; the week's check is never the
  marker.
* The api writes no sentence of its own; every user-facing sentence comes
  from the core's catalogue.
* The lenses never merge, and no third model enters the answer.
* The judgement is not written by a model; the marker is a core-computed
  fact even if a model is ever added to this surface.

---

## What this does not do

* **No screen.** The api carries the answer; the app draws it, when there
  is a place to draw it.
* **No model.** The judgement is deterministic; the run update is a
  separate surface with its own register.
* **No verdict, no grade, no score, no advice.** The ban list holds, and
  the tests read the answer against it.
* **No new model, and no merged one.** The rig's two pace models stay side
  by side, and the rig still does not have Strava's zones.
* **No invention.** A value that is not there is named with its reason,
  and never a zero.
