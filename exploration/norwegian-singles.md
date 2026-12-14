# Norwegian Singles — the view, and what it is allowed to say

*14 December 2026. A research and design note, and the record of the engine
that computes the method's numbers. Read with: `exploration/method-lens.md`
(the lens rules the view obeys), `exploration/real-athlete.md` (the athlete
every number here belongs to), `exploration/methods-and-products.md` §2.6
(the research on this method), `docs/contract/voice.md` (the frozen voice),
and `crates/stride-core/src/norwegian.rs` (the engine this note describes).*

---

## 0. What this note decides, and what it does not

It decides four things:

1. **What the method says** — the guide's own rules, quoted and cited
   (§1), so that every number in the view has a source that is not this
   repository.
2. **What the core computes from it** — the chain, the three bands for the
   athlete who owns this history, and the second model beside the first
   (§2). The engine is in the tree and prints its own output.
3. **What it cannot compute** — and therefore what the view must say is
   absent, in the app's own way (§3).
4. **The athlete's own history under the method's numbers** — the negative
   space, which is the thing the app exists to say (§4).

It does **not** decide that the method is adopted, that the view ships, or
that any session in the app changes. §8 says what shipping it would take,
and §9 says what is still open.

**The one rule that governs the view:** it is a **lens**, and it obeys the
lens rules (`exploration/method-lens.md` §1). The method's published rule
stands in one block; the athlete's own facts stand in another; there is **no
arrow, no verdict, no colour judgement, and no comparison**. The app never
tells the athlete what to do, so the view states what the guide publishes
and what the athlete's own weeks contain, and stops there.

---

## 1. The method, as its guide states it

**The source.** *Norwegian Singles: An Approach To Running* — a community
guide at <https://norwegiansingles.run>, read from its own complete text,
<https://norwegiansingles.run/llms-full.txt>, on **14 December 2026**. The
site states it was **updated 15 November 2026**. The guide says of itself
that it "summarizes practical principles in its own words", and that it
summarises James Copeland's *Norwegian Singles Method: Subthreshold Running
Kept Simple* (2025). So: **a community summary of a book, not the book.**
Every quote below is the guide's, and every number in the view comes from
one of them or from the athlete's own history — never from a paraphrase of
a paraphrase.

### 1.1 What the method is

> "The aim is to improve the speed you can sustain at a manageable effort.
> Quality sessions target an intensity below the second lactate threshold
> (LT2), with short recoveries between repetitions. Most weekly training
> remains easy, below the first threshold (LT1); roughly 20-25% of training
> time is sub-threshold work."

— §1.1

The introduction also names the audience: the method is "suitable for
runners seeking sustainable improvement and performance over the long term,
**particularly those training 5-9 hours per week**." (§Introduction)

### 1.2 The rep table — the whole of the method's pacing

> | Repetition | Starting pace guide | Recovery |
> |---|---|---|
> | About 3 minutes | 12-15k race pace | 60 seconds |
> | About 6 minutes | Around 20k / half-marathon pace | 60-90 seconds |
> | About 10 minutes | 25-30k race pace | 90-120 seconds |

— §2.2

And the two sentences that decide how the table is read:

> "Use equivalent race paces from current fitness and start at the slower
> end."

> "These are estimates, not proof that you are below LT2."

— §2.2

Also from §2.2, on recovery: *"Break the work into repetitions, with
standing, walking or very slow jogging between them."* And on the band
itself: *"The appropriate pace depends on repetition duration and
recovery"* (§1.2).

### 1.3 A complete session

> "Allow about 10 minutes of easy warm-up, run the first repetition
> slightly conservatively, complete the planned repetitions and recoveries,
> then jog easily for 7-10 minutes. Eight 3-minute repetitions with seven
> 1-minute recoveries therefore take about 48-51 minutes in total."

— §2.2

And on how much of the week is quality work:

> "Around 20-25% of weekly training time is a useful starting range for
> sub-threshold work once established. **Count only the repetitions as
> quality minutes.** Include warm-ups, recoveries and cool-downs when
> budgeting the full session and weekly time."

— §2.2

### 1.4 The week

> | Day | Session |
> |---|---|
> | Monday | Easy |
> | Tuesday | Longer sub-threshold repetitions |
> | Wednesday | Easy |
> | Thursday | Medium sub-threshold repetitions |
> | Friday | Easy |
> | Saturday | Shorter sub-threshold repetitions |
> | Sunday | Longer easy run |

— §2.1

The guide's own cautions on that week: *"These are session slots, not an
instruction to immediately run seven days. Preserve existing rest days when
starting… If new to structured intensity, begin with two quality sessions,
making the third slot easy or rest."* (§2.1)

### 1.5 The heart-rate guardrail

> "One field estimate is the average HR during the final 20 minutes of a
> well-paced, solo 30-minute maximum effort after warming up."

> "Copeland describes early repetitions finishing about 10-15 beats below
> LTHR, with later ones approaching it from below. This is a useful
> pattern, not a target to chase: HR lags and drifts, and repeatedly
> exceeding LTHR suggests the pace needs reducing."

— §1.2

### 1.6 The easy days

> "Copeland uses an average of no more than about 70% of measured maximum
> HR as a conservative cap, often running below it. **This is a ceiling, not
> a goal.**"

— §1.3

### 1.7 The adjustment rules

* **Conditions.** "Heat, humidity, hills, wind and softer surfaces can all
  require slower paces. Set realistic targets before starting, then adjust
  to the effort you actually experience." (§4.2)
* **Racing.** "A 5k race or time trial replaces one quality session… Do not
  make up the omitted quality work." (§4.3, §4.6)
* **Progression.** "Start from recent training. Keep total weekly time near
  what you already sustain, replacing existing hard sessions rather than
  adding quality on top." and "Reassess using races or time trials, often
  every 4-8 weeks." (§2.3)
* **Fatigue.** "On a tired day, try the slower pace intended for longer
  repetitions, reduce the repetition count, or replace the session with easy
  running or rest." (§4.4)
* **The long run.** "Keep this an extension of easy running. Copeland
  suggests approximately 1.7 times the duration of an ordinary easy run as
  a starting point." (§4.5)

---

## 2. What the core computes from it

### 2.1 The chain

The guide's rule is **not one pace**. It is a pace **per repetition
duration**, and the durations are not interchangeable: three rep lengths,
three different race-pace anchors. So the chain the core runs is the same
chain the ladder runs, with the guide's rows at the end of it:

```
the athlete's own race          (the "current fitness" the guide asks for)
  → the equivalent race times   (Riegel's form from that race)
    → the guide's anchor races  (12k/15k · 20k/HM · 25k/30k)
      → the band                 (the two anchor paces, faster and slower)
```

The engine is `crates/stride-core/src/norwegian.rs`, and it prints its own
output:

```
cargo test -p stride-core --test norwegian -- --nocapture
```

**Two things are deliberately absent.** There is **no single pace for the
method** — the guide publishes none, and a midpoint across the three rows
would be a number nobody wrote. And there is **no margin wider than the
guide's**: *"start at the slower end"* is a sentence about where a session
begins inside the band, not a second band. §5 says more about this, because
it matters.

### 2.2 The three bands, for the athlete who owns this history

The anchor is the athlete's **own typed race** — a 10K in **55:30** on
**29 November 2026** — because the guide says "set targets from current
race fitness, **not a past personal best or goal time**" (§1.2, §4.1).

| the repetition | the guide's anchor | the band for this athlete | the recovery |
|---|---|---|---|
| **3 min** | 12-15k race pace | **5:37–5:41 /km** | 60 s |
| **6 min** | 20k / half-marathon race pace | **5:47–5:48 /km** | 60–90 s |
| **10 min** | 25-30k race pace | **5:52–5:56 /km** | 90–120 s |

Two things in that table are worth reading carefully.

* **The six-minute band is one second wide.** The guide's row names two
  anchor races — a 20K and a half marathon — and for this athlete their
  paces nearly coincide (5:47 and 5:48 /km). The band is the two anchor
  paces themselves, so it is narrow here and it would be wider for a
  different athlete. It is not a mistake, and it is not a band the app may
  widen to look like the others.
* **The bands widen as the repetitions lengthen**, which is the guide's own
  shape: 12-15k pace for three minutes, 20k/half-marathon pace for six,
  25-30k pace for ten.

### 2.3 The second model, beside the first

The ladder keeps Riegel's form and the inversion of the core's own
relations side by side, and never merges them. The Norwegian bands are
computed the same way:

| the repetition | by Riegel's form from the athlete's race | by the inversion of the core's own relations |
|---|---|---|
| 3 min | 5:37–5:41 /km | 5:37–5:42 /km |
| 6 min | 5:47–5:48 /km | 5:49–5:50 /km |
| 10 min | 5:52–5:56 /km | 5:53–5:57 /km |

The gap between the two models is a fact about two models, and the surface
may print it. What it may not do is average them into one band.

### 2.4 The session, the week and the easy ceiling

* **A session** is the guide's own arithmetic: the warm-up, the repetitions
  and their recoveries, and the cool-down. Eight three-minute repetitions
  with seven one-minute recoveries is the guide's worked example, at
  "about 48-51 minutes in total". Six by three is **40–43 min**; five by
  six is **51–54 min**; three by ten is **50–53 min**.
* **The quality budget** is the guide's share of the athlete's own weekly
  running time, counting only the repetitions. The athlete's window is
  **2 062 moving minutes across 12 weeks** — **2 h 52 m a week** — and at
  the guide's 20–25% that is **34–43 min of quality minutes a week**.
* **The easy-day ceiling** is 70% of the athlete's own maximum heart rate
  (197 bpm, the watch's own zone model read on 25 November 2026): **below
  138 bpm**.

---

## 3. What the view cannot compute, and therefore cannot claim

### 3.1 The band's own definition is not measurable here

The method defines sub-threshold work **by a lactate number** (below the
second lactate threshold, §1.1). No watch in Stride's record carries a
lactate reading, and the guide says so itself: *"Lactate testing can help
establish your own response, but a fixed reading of 2, 3 or 4 mmol/L does
not guarantee the right intensity"* (§1.2). So the band in §2.2 is an
**estimate of an intensity**, computed from race paces — and the view says
exactly that, in the guide's own words: *"These are estimates, not proof
that you are below LT2."*

### 3.2 Two of the method's three controls are not recorded at all

The guide's intensity control has three dials — **pace**, **heart rate** and
**perceived effort** (§1.2) — and adds the **talk test** to the effort dial.
Of those, the app records pace and heart rate. **Perceived effort and the
talk test are not recorded**, so the view cannot say whether a session was
run at the intensity the method names, and it must not imply that it can.

### 3.3 The heart-rate guardrail needs a test the athlete has not run

The guide's LTHR estimate is read over "the final 20 minutes of a well-paced,
solo 30-minute maximum effort after warming up" (§1.2).

**The core already holds a field-test estimate — and it is a different
rule.** The core's own field test reads the last **thirty** minutes of a
**forty-five**-minute trial (`threshold::FIELD_TEST_MINUTES`), and for this
athlete it gives **169 bpm**, from their own 5 km time trial of 19 August
2025. That number is **not** the guide's LTHR: it is another rule's
estimate, on another effort, over another window. The two are never merged,
and the view shows the guide's guardrail as **a no value with a reason** —
the athlete has no 30-minute maximal effort on record.

### 3.4 The sources disagree about which threshold the band sits at

The guide the athlete chose says **below the second lactate threshold
(LT2)** (§1.1). The third-party summary in this repository's own research —
`exploration/methods-and-products.md` §2.6, quoting
marathonhandbook.com — says the opposite: **LT1** ("~2 mmol/L", "RPE 5–6/10",
"you can still speak in full, but short, sentences"). The two disagree by a
full zone, which is the same disagreement the research records across the
whole method family.

It changes **nothing computable** — neither threshold is measurable without
a lactate meter, so the bands above are identical under either reading —
but it is a fact about the sources, and the view quotes the source the
athlete chose rather than silently picking one.

### 3.5 A repetition is not a run

The guide's bands are for **repetitions** of three, six and ten minutes
(§2.2), and it even warns against the confusion: *"Avoid copying a faster
runner's kilometre session and unintentionally extending every
repetition"* (§2.2). A run's **average pace** is not a repetition. The app
cannot see repetition structure in a run — the watch's own workout steps are
not decoded yet (`exploration/real-athlete.md` §7, and the ledger's
"repeated work" row, which is a no value for the same reason). So the view
can compare a run's average pace with the guide's bands and say that they
fall inside or outside them; it cannot say that a run *contained* a
repetition at that pace.

---

## 4. The athlete's own history under the method's numbers

This is the part the app exists for: not what the method says, but **what
the athlete's own recent weeks contain** under the method's own numbers.

### 4.1 No run in the window falls inside any of the three bands

Over the athlete's own window — **14 September to 5 December 2026, 34 runs,
288.9 km, 34 h 21 m**:

* **0 of 34 runs** averaged inside the three-minute band (5:37–5:41 /km).
* **0 of 34 runs** averaged inside the six-minute band (5:47–5:48 /km).
* **0 of 34 runs** averaged inside the ten-minute band (5:52–5:56 /km).
* **0 of 34 runs** averaged faster than **6:00 /km** at all.
* The **fastest** run of the window was **17 November 2026 — 8.8 km in
  56 min, 6:22 /km, 162 bpm** ("Bengaluru - Supersets") — **45 s/km** slower
  than the fast edge of the three-minute band.

That is the negative space, in the app's own words: **the last run inside
the guide's three-minute band was before the window opened.**

### 4.2 The week's own time, and the quality budget

The athlete's own window is **2 h 52 m a week**. At the guide's 20–25%,
that is **34–43 minutes of quality minutes a week** — the repetitions
only. For scale, the guide's own worked session (eight three-minute
repetitions) is 24 quality minutes inside a 48–51 minute session, and
two such sessions a week sit inside the budget.

### 4.3 The guide names its own audience, and the athlete's volume is below it

The guide says the method suits runners "**particularly those training 5-9
hours per week**" (§Introduction). The athlete's own recent weeks are
**2 h 52 m a week**. The two stand side by side, unranked — the guide's
sentence and the athlete's own number — exactly as the entry requirement
stands beside the athlete's mileage on the plan's own card
(`frontend/src/pages/planBases.tsx`). The app does not compare them and
does not say which one fits.

---

## 5. Two numbers in circulation that are **not** the guide's rule

Both came out of the same conversation that asked for this view, and both
need to be written down so they do not drift into the app as if the guide
had published them.

### 5.1 The widened "practical ranges"

The first pass of that conversation computed the three bands **exactly as
the engine does** — 5:37–5:41, 5:47–5:49, 5:52–5:56 — and a second message
then widened each band by about six to eight seconds per kilometre at the
slow end, on the reading that the guide's *"start at the slower end"* asks
for a margin.

**It does not.** "Start at the slower end" says where a session **begins**
inside the band the guide prints; the band itself is the two anchor paces.
A margin of six seconds per kilometre is a sensible thing for a runner to
want, and it is **not** a number Copeland published — so if the athlete
wants it, it enters the app the way every other athlete-entered number
enters: as **the athlete's own value, dated and named as theirs**, never as
the method's rule.

### 5.2 The drifting "6x3" band

The same conversation noted that a plan document in circulation carries a
six-by-three band of **5:45–6:05 /km**, which is **slower** than the
guide's own three-minute anchor (5:37–5:41 /km) for this athlete — by 4 to
24 seconds per kilometre, and outside it at the fast end.

That is a real inconsistency and it should be reconciled. The reconciliation
is not a matter of taste: the guide's anchor for a three-minute repetition
is **12-15k race pace**, and for the athlete whose current fitness is a
10K in 55:30 that resolves to **5:37–5:41 /km**. Any band outside it
carries either a different anchor or the athlete's own margin, and has to
say which.

### 5.3 The anchor, and why the personal best is not it

The guide is explicit: "Set targets from current race fitness, **not a past
personal best or goal time**" (§1.2). The athlete's fastest 10K is
**55:15** (1 March 2026) — fifteen seconds faster than the typed 55:30 —
and anchoring on it moves every band about one to two seconds per
kilometre faster:

| the repetition | from the typed race (55:30, 29 Nov 2026) | from the fastest 10K (55:15, 1 Mar 2026) |
|---|---|---|
| 3 min | 5:37–5:41 /km | 5:35–5:40 /km |
| 6 min | 5:47–5:48 /km | 5:46–5:47 /km |
| 10 min | 5:52–5:56 /km | 5:50–5:54 /km |

The app anchors on the typed race. That is the guide's instruction and the
app's existing chain, and the table is here so the difference is visible
rather than assumed.

---

## 6. The states

| the state | what the view says |
|---|---|
| **the athlete's race entered** | the three bands, resolved; the second model beside them |
| **no race entered** | the three bands are **a no value with a reason** — the core's own: *"no race time entered — the paces have no value yet"* — and no number appears |
| **no LTHR** | the heart-rate guardrail is a no value with a reason: the guide's estimate reads the final 20 minutes of a 30-minute maximal effort, and there is no such effort on record |
| **no weekly time in the window** | the quality budget is a no value with a reason |
| **no heart rate on a run** | the run carries no heart rate, and the view says so rather than printing a zero |
| **the lens off** | the athlete's own facts only, with no rule text on the screen |

---

## 7. The voice — the sentences this view would render

Every sentence below carries its values inline (no template holes), names
its source, and survives the ban list in `crates/stride-core/src/strings.rs`.

**The rule block** — a fact about someone else's writing:

> "Quality sessions target an intensity below the second lactate threshold
> (LT2), with short recoveries between repetitions."
> — Norwegian Singles §1.1

> "Use equivalent race paces from current fitness and start at the slower
> end."
> — Norwegian Singles §2.2

> "These are estimates, not proof that you are below LT2."
> — Norwegian Singles §2.2

**The athlete's own block** — a fact about their own history:

> "0 of your 34 runs in the last 12 weeks averaged inside the three-minute
> band of 5:37–5:41 /km. The last one was before 14 September 2026."

> "Your last 12 weeks: 2 h 52 m a week. At the guide's 20–25%, that is
> 34–43 min of quality minutes a week."

> "Your own 10K on 29 November 2026 — 55:30 — is the current fitness these
> paces are read against."

**What the view cannot check:**

> "No watch records the lactate number the method's band is defined by."

> "Your watch's workout steps are not in the app, so a run's average pace
> is not a repetition."

**The source line under every card** — the house format:

> "Norwegian Singles — a community guide · norwegiansingles.run · §2.2 ·
> read 14 Dec 2026"

---

## 8. What shipping this view would take

The engine is done and in the tree. The rest is a decision, not an
estimate, and it touches the frozen parts of the contract:

1. **A route.** The route table is frozen (`docs/contract/api-paths.md`),
   and a new route is a contract change with a parity test
   (`crates/stride-api/tests/route_parity.rs`).
2. **A panel.** The Norwegian view belongs beside the ladder and the curve
   on Progress (`frontend/src/pages/progressPanels.tsx`), or as its own
   panel opened from Progress's index — the choice belongs to the product.
3. **The strings.** Every sentence in §7 becomes a catalogue entry in the
   core (`crates/stride-core/src/strings.rs`) and in the frontend's
   catalogue (`frontend/src/i18n/catalogue.ts`), with the lint reading both.
4. **The history under the lens.** The "0 of 34 runs" reading needs the
   window's runs with their paces — `rolling::*` and `pace::*` already hold
   what it needs; a run's repetition structure is not available and stays a
   no value.
5. **A decision about the method's status.** One base at a time is the
   standing rule (`exploration/decisions.md` D13, D14), and the Norwegian
   family is named there as "a future base" — not yet one. This view is a
   **lens**, not a base: it states the rule and the athlete's facts and
   asserts nothing about what the athlete does.

---

## 9. The open questions

1. **Where does the view live** — a panel on Progress, or its own panel
   opened from the index? The lens work already has a pending decision on
   this (`exploration/method-lens.md` §0).
2. **Is the lens opt-in** — a control the athlete turns on, as the lens
   rules require, or a view the athlete opens? The lens rules say opt-in and
   never on by default; a view reached deliberately is opt-in by another
   route, and the product should say which.
3. **Does the athlete want a margin** on the bands (§5.1)? If yes, it enters
   as the athlete's own dated number, beside the guide's band and not
   instead of it.
4. **Which threshold** — LT2 as the guide says, or LT1 as the third-party
   summary says (§3.4)? Nothing computable turns on it; the source line
   does.
5. **Is the guide a citable source** for the app at all, or is the method
   carried as a rule the app computes and the guide stays a reading? The
   house rule — "every number names its source" — is easier to keep when
   the method's rule is in the core and the guide is named beside it.
