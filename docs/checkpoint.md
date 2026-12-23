# The Sunday checkpoint

> The design behind `/checkpoint` and `/checkpoint/amendment`: the week that
> ended, against the plan, with the plan's own rule — and the plan amended.

This document is written for the rig: every claim below is a claim about
what the code does, and the code is in `crates/stride-core/src/checkpoint.rs`,
`crates/stride-core/src/amendment.rs` and `crates/stride-api/src/routes/checkpoint.rs`.

---

## What you need to know first

**`/checkpoint` answers one question: what was the week that ended, against the plan.** It returns the week's sessions and what happened on them, the readings the week carries, the plan's own rule quoted from the plan's notes, and room for the athlete's own decision.

**It never says what the week means.** The rig states the facts, the plan states its rule, and the athlete decides. The app never says which branch of the rule the week falls in — that is the whole point of the shape.

**`POST /checkpoint/amendment` writes the future sessions of the active block**, checked against the method's own rules. A change to a day that has passed is refused.

**The decision rule is not in code.** It lives in the plan's own notes; the checkpoint quotes it. A plan with no notes has no rule to quote, and the answer says so in `missing`.

---

## 1. What a checkpoint is

**A week against the plan.** The week's sessions and what happened on them,
the readings the week carries, **the plan's own rule**, and **the athlete's
own decision**.

It is **not** a report card, and the difference is not a matter of tone:

| the move | in the checkpoint | why |
|---|---|---|
| "the week was a good week" | **never** | a verdict: the voice contract bans `good` and every other verdict |
| "3 of 5 sessions done, so 60 %" | **never** | a score: the counts are `done`, `planned` and `not_done`, and no percentage |
| "you missed Thursday" | **never** | `missed` is banned, and the status is `not_done` — a fact |
| "38.4 km against the plan's 42 km" | **yes** | the totals, like for like: the days that have passed on both sides |
| "the easy days ran 6 s/km faster than the fortnight before" | **yes** | a reading, with its sample size |
| "all green: progress as written" | **quoted** | the plan's own words, in the plan's own notes, line by line |
| "so hold the volume and drop one repetition" | **never** | the app does not draw the conclusion: the athlete maps the facts onto the rule |

The app **never says which branch of the rule the week falls in**. That is
the whole point of the shape: the rig states the facts, the plan states
its rule, and the athlete decides.

## 2. The rule is the plan's own

The plan's decision rule — *all green → progress; one amber → hold the
volume and drop a repetition; two ambers or any red → swap the next hard
session and cut the following week by 20–25 %; illness or sharp pain →
stop* — is **the athlete's**, not the app's. So it is not in the string
catalogue and not in a rule engine: it lives in the **plan's own notes**,
the words the athlete wrote with the plan, and the checkpoint **quotes**
them.

The notes are the same words that carry the weekly checklist, and the
athlete's answers to the checklist (soreness, sleep quality, motivation)
are **not a new input**: they belong to the **decision**, in the athlete's
own words. The rig invents no measurement for them and stores no schema for
them.

A plan that carries no notes has no rule to quote, and the answer says so
in `missing` — it does not fall back on a rule of the app's.

## 3. The readings

Each reading is **a number with its sample size**:

| lens | what it reads | the sample |
|---|---|---|
| `week` | the week's distance against the plan's | the week's sessions |
| `steady` | the median easy pace and heart rate over the fortnight up to the day, against the fortnight before | the comparable days it was read from, and the measure's own reason when it has one |
| `load` | the week's training load | the days the load was read from |
| `vitals` | the week's sleep, HRV and resting heart rate | the nights they were read from |
| `stimulus` | the **watch's own** minutes in each of its five zones | the runs they came from |

**When a reading cannot be computed, it is named with its reason in `missing`.** The repetition decay is named, not approximated: the first repetition against the last is the watch's own, it comes from the workout steps in the run's own file, and no file the rig holds carries them. It is in `missing` with the reason, and the rig never approximates it. It becomes computable when the watch records structured workouts.

## 4. The amendment

The write path is a **write that changes the future sessions of the active
block**, with the methods' own rules read against the change. The
alternative — a re-import of a regenerated file — keeps working, and it
archives the block it replaces; the in-place write does not.

**The rules the amendment is held to** are the core's own
(`crates/stride-core/src/method_rules.json`): the recovery week, the
progression, the taper, the VO₂max workout and the quality budget. The plan
maker reads the same file, so the plan and the app cannot disagree about
what the book says.

**What an amendment may change**: the future sessions of the active block —
their kind, their words, their target and their shape. A change to a day
that has passed is refused: the day is a fact, and the plan does not
rewrite facts. A session does not move to another day: a session that
moves is a different session, and the rig does not invent one.

**The rule check is a difference of two readings of the block** — the block
before the change and the block after it — and the findings are compared
**week by week**: a rule broken where it was not broken before is the
amendment's doing and stops it, and a rule the block already broke is the
block's own and is reported beside them. The week *after* matters too:
cutting a week can leave the following week growing by more than the book
allows, and that finding is the amendment's — it is the change that made
it.

**A rule that cannot be read is named.** Two of the book's rules are about
the **plan's own** weeks: the recovery week (which of the plan's weeks is a
recovery week) and the taper (which of them it comes down in). The plan
file carries that as the week's own role — a `Week phase` column, or a
session's `week_phase` — and the schema moves to version 10 to hold it. A
block that carries no roles is a block that does not say, and the answer
says so in `unread` rather than guessing.

**The progression's base** is the last week before it that was neither a
recovery week nor a week the plan came down in: the book counts a cycle of
harder weeks and a recovery week, and a week that follows a recovery week
is measured against the last week that was not one. A block that names no
roles is read by the **cut** instead — a week whose volume fell by more
than the book's own growth threshold.

## 5. The record of the decision

The decision is recorded in the notes table, under a new kind,
`amendment`: the athlete's own words, the days the decision touched, the
number of sessions it changed, and the moment it was made. That is the
record of **who decided what, and when** — the rig has one writer, the
athlete, and the note says what they decided and which days it was about.

The rig is the athlete's own: the decision is the athlete's words, and the
note is their own record of it. No model writes any of it.

## 6. What is not here

* **No score, no grade, no verdict.** A check says where a number sits; the
  checkpoint says what is there.
* **No advice.** The app never tells the athlete what to do. The plan's
  rule is quoted, and the athlete applies it.
* **No conclusion from the readings.** The steady reading and the load sit
  beside the rule; the rig does not say which branch they select.
* **No invented input.** Soreness, sleep quality and motivation are the
  athlete's own words in their own decision.

## 7. The files

| file | what it holds |
|---|---|
| `crates/stride-core/src/checkpoint.rs` | the checkpoint's model: the state, the week, the rule, the evidence, the decision and the missing |
| `crates/stride-core/src/amendment.rs` | the change, the block's weeks, the rule check and the refusals |
| `crates/stride-core/src/plan_week.rs` | `totals_of_block` — the block's week against what happened, like for like |
| `crates/stride-store/src/schema.rs` | version 10: `plan_sessions.week_phase` |
| `crates/stride-store/src/repos/notes.rs` | the `amendment` kind |
| `crates/stride-store/src/repos/plan.rs` | `amend_plan_session` — the write, in place |
| `crates/stride-api/src/routes/checkpoint.rs` | the two routes |
| `crates/stride-api/src/planfile.rs` | the plan file's own notes and its own week roles |
| `crates/stride-api/src/routes/plan.rs` | the import writes them |

## 8. Where to change what

- **What the answer may and may not say** (verdict, score, percentage, `missed`, advice): the checkpoint's model and the voice contract — `crates/stride-core/src/checkpoint.rs`.
- **The rule being quoted rather than computed**: the plan's notes are read in `crates/stride-api/src/planfile.rs` and written by the import in `crates/stride-api/src/routes/plan.rs`; the checkpoint's `missing` for a plan without notes is in `crates/stride-core/src/checkpoint.rs`.
- **A reading, its sample, or its `missing` reason**: `crates/stride-core/src/checkpoint.rs`, with the like-for-like week totals in `crates/stride-core/src/plan_week.rs`.
- **What an amendment may write, and what it refuses**: `crates/stride-core/src/amendment.rs`; the in-place write itself is `amend_plan_session` in `crates/stride-store/src/repos/plan.rs`.
- **The book's rules the amendment is held to**: `crates/stride-core/src/method_rules.json`, which the plan maker also reads.
- **A rule the block cannot be read for** (`unread`, and the cut fallback for the progression's base): the week's own role — `Week phase` in the plan file, `week_phase` on a session, held by schema version 10 in `crates/stride-store/src/schema.rs`.
- **The record of the decision**: the `amendment` kind in `crates/stride-store/src/repos/notes.rs`.
- **The two routes themselves**: `crates/stride-api/src/routes/checkpoint.rs`.
