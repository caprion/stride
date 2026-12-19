# The two books we hold — the Norwegian method, read for what it can judge

*19 December 2026. Two books are now on the machine:*

| book | what it is |
|---|---|
| **James Copeland**, *Norwegian Singles Method: Subthreshold Running Kept Simple* (Gosport, UK, 2025), ISBN 979-82-76477-05-3 | **the source** of the community guide at norwegiansingles.run that the rig has been reading since 12 December 2026 |
| **Brad Culp**, *Norwegian Method: The Culture, Science, and Humans Behind the Groundbreaking Approach to Elite Endurance Performance* (2024) | the **history and the principles** of the Norwegian method — Jakob Øvreberg's, Arild Tveiten's, Marius Bakken's |

**Marius Bakken's own book is not on the machine.** *LØPING!* (2026) and *The
Norwegian Method Applied* (2026) are known only through the publisher's
preview, the author's own published articles and two coaches' readings. So
every number that comes from Bakken in this repo is a **reading of a book we
do not hold**, and it is labelled as one. The two books above are different:
they are here, and what follows is read out of them.

**What this file is.** A reading of the two books, with the page each
principle is printed on, and the note of what the rig can *judge* with it.
It is the companion of `exploration/pfitzinger-spine.md` — the same job for
the same reason: a plan cannot be checked against a book nobody has read
cell by cell, and a rule without a cell is a rule nobody can check.

**What it is not.** The books stay out of the repo. They are the authors'
copyright, and the repo holds *readings* — short quotations with their
pages — the way it already holds the FRC spine's cells.

---

## 1 · Copeland — *Norwegian Singles Method* (2025)

The rig's `crates/stride-core/src/norwegian.rs` is written from the
community guide at norwegiansingles.run, and its rules are quoted from that
guide. This is what the guide was a summary of.

### The pace guide — Table 1.3, p. 77

| repetition | the book's pace | recovery |
|---|---|---|
| 3 minutes | 12–15 km race pace | 60 seconds |
| 6 minutes | 20 km race pace | 60–90 seconds |
| 10 minutes | 25–30 km race pace | 90–120 seconds |

The rig's `REP_TEMPLATES` are this table, cell for cell. The book adds the
reason the recoveries are there, which the guide does not carry: *"the key
point about rest intervals is their role in enabling us to run at higher
speed while maintaining lower lactate levels"* (p. 77), and the study
behind it — Seiler and Sjursen found 60–90-second rests let runners sustain
high-intensity efforts with manageable lactate (p. 77).

### The heart-rate guardrails — pp. 80–81

> *"Assuming you have accurate HR measurement, you should not regularly
> exceed your LTHR during these workouts."* (p. 80)

> *"If you consistently exceed LTHR, it's a strong indication that the paces
> are too fast."* (p. 80)

> *"As noted, if your HR is approximately 10–15 beats per minute below LTHR
> on the first rep, it's typically a good sign that you'll stay under LTHR
> by the final rep. This buffer accounts for cardiac drift, a natural
> phenomenon during workouts where HR gradually increases over time."*
> (p. 80)

> *"Starting 10–15 beats below LTHR by the end of the early repetitions
> helps ensure that you maintain your target intensity and your HR remains
> below LTHR despite the drift."* (p. 81)

**What the rig can judge with this.** The *pattern* is judgeable without
any threshold at all: the heart rate of the first repetition and the heart
rate of the last, and the gap between them. The *guardrail* is not: it needs
the **Friel LTHR**, and the rig has no LTHR — the athlete's own threshold
choice is a different rule (the watch's model, a race, a field test or a
typed number), and two rules are never merged. So the rig states the
pattern and names the missing LTHR.

### The first repetition — p. 80

> *"Typically, I aim for 1–2 % below target pace on the first rep of the
> day, particularly with shorter reps. On longer reps like 10 minutes, you
> are already warmed up by the final 5 minutes, so you can aim for
> appropriate pace by the second half of the first rep."*

> *"Remember, you don't gain extra fitness if you overcook your session and
> can't sustain the consistency."*

### The warm-up and the cool-down — p. 80

> *"The cool-down follows a similar approach: a 7–10-minute jog at whatever
> pace feels natural, which I'd describe as 'jogging it in.'"*

> *"I also find that keeping the warm-up low effort helps me avoid starting
> too aggressively … Typically, I aim for 1–2 % below target pace on the
> first rep of the day"*

### The easy-day cap — p. 119

> *"I've settled on 70 % as the upper limit for the average heart rate
> during an easy run."*

and the reason the low-intensity share matters, which the rig's own plan
maker cares about more than the number:

> *"The high proportion of this type of running allows elite runners to
> sustain high training volumes while minimizing fatigue. This is a
> principle often overlooked in recreational training plans."* (p. 119)

### What the book does **not** say

The guide's *wording* — "use equivalent race paces from current fitness and
start at the slower end", "around 20-25 % of weekly training time", "these
are estimates, not proof that you are below LT2" — is the guide's own, and
those sentences are not in the book. The rig quotes the guide, so the rig
cites the guide. **What the book adds is the substance**: the table, the
guardrail, the first-repetition rule and the cap — and the three of them
that the rig's numbers rest on are the same.

---

## 2 · Culp — *Norwegian Method* (2024)

### The three zone models and their shares — ch. 6, pp. 60–61

> *"A pyramidal model typically entails close to 75 percent of training in
> zone 1, 20 percent in zone 2, and the remaining 5 percent or so in zone
> 3."*

> *"A polarized model also entails close to 80 percent in zone 1, 5–10
> percent in zone 2, and the remaining 10–15 percent in zone 3."*

> *"A Norwegian model is roughly 70 percent in zone 1, almost 30 percent in
> zone 2, and only 1–2 percent in zone 3."* (p. 61)

**This is the book's own numbers, and they are the sharpest thing in
either book for judging a training.** The rig already measures the
athlete's own time in the three polarised bands (Z1–Z2 low, Z3 moderate,
Z4–Z5 high) over a week, and it can print that split **beside** the
model's own split. Two models, side by side, never merged: the rig's bands
are the athlete's *heart-rate* bands, the book's are *lactate* zones, and
the gap between them is a fact about two models.

### The three-zone model — ch. 6, p. 60

> *"The forefathers of the Norwegian method worked within a three-zone
> system that is essentially easy (zone 1), moderate (zone 2), and hard
> (zone 3). Ideally, the Norwegian method determines and monitors these
> zones via lactate."*

### The five-zone model, for the runners who use it — ch. 6, pp. 61–62

> *"Zone 1: Very easy. This is often called recovery work."*

> *"Zone 2: Steady easy. … The top end of this zone is LT1."*

> *"Zone 3: Tempo. This is not quite race pace for most marathoners or
> long-distance runners."*

> *"Zone 4: Threshold. The top end of this zone is LT2 … This intensity is
> only sustainable for 20–40 minutes."*

> *"Zone 5: VO2 max. … For most athletes, this level of intensity is
> sustainable for less than two minutes."*

### The gray zone — ch. 6, pp. 62–63

> *"A 2021 study of recreational triathletes training for an Olympic-distance
> triathlon … showed that athletes tend to drift into the so-called gray
> zone—what is commonly considered to be somewhere in the lower reaches of
> zone 3 on the five-zone scale—for a large part of their overall volume.
> That doesn't keep them from achieving their goal of finishing an
> Olympic-distance tri, but if the goal is to increase performance over a
> long period of time, spending too much time in the gray zone will
> probably limit how much both volume and intensity the athletes can put
> out."*

**The gray zone is stated in the five-zone scale** — the scale the watch
uses — so the athlete's own time in Z3 is the number this observation is
about, and the rig already holds it.

### The sweet spot — ch. 6, p. 64

> *"If there is magic to be found in the Norwegian method of endurance, it
> lies in that sweet spot where you can get aerobic benefits from hard
> efforts with little or no cost to future sessions."*

> *"… regular lactate testing works as a precision-guided missile to locate
> that sweet spot."*

### The double-threshold day — ch. 6, p. 57, and ch. 16

> *"The element that has garnered the most attention over the last few
> Olympic cycles has been the use of double-threshold days, which means
> doing two lactate-controlled threshold workouts on the same day."*

The book is the history of it — Tveiten's and Bakken's — and the rig's
plan does not schedule a double-threshold day: a 10K block has one quality
session a week. So this is a reading, not a rule the rig checks.

---

## 3 · What the rig does with this

| the principle | what the rig can say | where it lives |
|---|---|---|
| the pace guide (Table 1.3, p. 77) | the band for a repetition's length, resolved from the athlete's own race | `norwegian.rs` — the rep table, the bands |
| the heart-rate guardrail (pp. 80–81) | the first repetition's heart rate, the last one's, and the gap between them; **and** the missing LTHR | `judgement.rs` — the repetitions' reading |
| the easy-day cap (p. 119) | the run's average heart rate against 70 % of the athlete's own maximum | `judgement.rs` — the easy-day cap |
| the zone split (ch. 6, p. 61) | the athlete's own split of the week's running time, **beside** the model's own split | `judgement.rs` — the week's split |
| the gray zone (ch. 6, pp. 62–63) | the athlete's own time in Z3 | the ledger's own row |

**And what it cannot.** The lactate number, the talk test, the LTHR, and
the double-threshold day: no watch records them, the athlete's own
threshold choice is a different rule, and the plan does not schedule one.
Those are named as missing, with their reason.
