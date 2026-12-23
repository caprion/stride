# The Sunday checkpoint

> The design behind `/checkpoint` and `/checkpoint/amendment`: the week that
> ended, against the plan, with the plan's rule — and the plan amended.

`/checkpoint` reads the week that ended against the plan. `/checkpoint/amendment`
changes the future sessions of the active block. In both, the rig states the
facts, the plan states its rule, and the athlete decides. Read this before you
change a route, a model type or a rule check.

Every claim below is a claim about what the code does:
`crates/stride-core/src/checkpoint.rs`, `crates/stride-core/src/amendment.rs`
and `crates/stride-api/src/routes/checkpoint.rs`.

## What the checkpoint answers — and what it never says

A checkpoint is a week against the plan. It holds the week's sessions and what
happened on them, the readings the week carries, the plan's rule, and the
athlete's decision.

It is not a report card, and the difference is not a matter of tone:

- **No verdict.** The voice contract bans `good` and every other verdict.
- **No score, no percentage.** The counts are `done`, `planned` and `not_done`.
  "3 of 5 sessions done, so 60 %" never appears.
- **No `missed`.** The status is `not_done`, and that is a fact. "You missed
  Thursday" never appears.
- **No advice.** "So hold the volume and drop one repetition" never appears.
  The app does not draw the conclusion; the athlete maps the facts onto the
  rule.

The app never says which branch of the rule the week falls in.

What the answer does carry:

- totals like for like — "38.4 km against the plan's 42 km", the days that have
  passed on both sides;
- readings with their sample size — "the easy days ran 6 s/km faster than the
  fortnight before";
- the plan's notes, quoted line by line — "all green: progress as written".

The absences: no grade — a check says where a number sits, and the
checkpoint says what is there. The steady reading and the load sit beside
the rule.

## The rule is the plan's, so the checkpoint quotes it

The decision rule is the athlete's, not the app's:

- all green → progress;
- one amber → hold the volume and drop a repetition;
- two ambers or any red → swap the next hard session and cut the following week
  by 20–25 %;
- illness or sharp pain → stop.

So it is not in the string catalogue and not in a rule engine. It lives in the
plan's notes — the words the athlete wrote with the plan — and the checkpoint
quotes them.

The notes are the same words that carry the weekly checklist. The athlete's
answers to the checklist (soreness, sleep quality, motivation) are not a new
input: they belong to the decision, in the athlete's words. The rig invents no
measurement for them and stores no schema for them.

A plan that carries no notes has no rule to quote. The answer says so in
`missing`, and it does not fall back on a rule of the app's.

## The readings, each with its sample size

The checkpoint carries five readings: `week`, `steady`, `load`, `vitals` and
`stimulus`. Each is a number with its sample; the table is in *The five readings*, below.

The repetition decay is named in `missing` with its reason, and the rig never
approximates it. The full reason is in *Why the repetition decay is in
`missing`*, below.

## What an amendment writes, and what it refuses

The write path changes the future sessions of the active block in place: their
kind, their words, their target and their shape.

Two refusals:

- **A change to a day that has passed.** The day is a fact, and the plan does
  not rewrite facts.
- **A session moving to another day.** A session that moves is a different
  session, and the rig does not invent one.

The alternative still works: a re-import of a regenerated file archives the
block it replaces. The in-place write does not archive.

## How an amendment is held to the book's rules

The rules come from `crates/stride-core/src/method_rules.json`: the recovery
week, the progression, the taper, the VO₂max workout and the quality budget.
The plan maker reads the same file, so the plan and the app cannot disagree
about what the book says.

The check is a difference of two readings of the block, before the change and
after it. The findings are compared week by week:

- a rule broken where it was not broken before is the amendment's doing, and
  it stops the write;
- a rule the block already broke is the block's, and it is reported beside
  them.

The week after matters too. Cutting a week can leave the following week growing
by more than the book allows. That finding is the amendment's: the change made
it.

A rule that cannot be read is named in `unread` rather than guessed. Two of the
book's rules are about the plan's weeks: which one is a recovery week, and
which one the plan comes down in. The plan file carries that as the week's role
— a `Week phase` column, or a session's `week_phase` — and the schema moves to
version 10 to hold it. A block that carries no roles is a block that does not
say.

The progression's base and the fallback for a block with no roles are in *How
the progression's base is chosen*, below.

## The record of the decision, and the files

The decision is recorded in the notes table under a new kind, `amendment`. It
holds the athlete's words, the days the decision touched, the number of
sessions it changed, and the moment it was made. That is the record of who
decided what, and when: the rig has one writer, the athlete. No model writes
any of it.

The file map is in *The files*, below.

## Reference: the five readings

| lens | what it reads | the sample |
|---|---|---|
| `week` | the week's distance against the plan's | the week's sessions |
| `steady` | the median easy pace and heart rate over the fortnight up to the day, against the fortnight before | the comparable days it was read from, and the measure's reason when it has one |
| `load` | the week's training load | the days the load was read from |
| `vitals` | the week's sleep, HRV and resting heart rate | the nights they were read from |
| `stimulus` | the watch's minutes in each of its five zones | the runs they came from |

## Reference: why the repetition decay is in `missing`

The first repetition against the last is the watch's. It comes from the workout
steps in the run's file, and no file the rig holds carries them. It becomes
computable when the watch records structured workouts.

## Reference: how the progression's base is chosen

The progression's base is the last week before it that was neither a recovery
week nor a week the plan came down in. The book counts a cycle of harder weeks
and a recovery week. A week that follows a recovery week is measured against
the last week that was not one.

A block that names no roles is read by the **cut** instead: a week whose volume
fell by more than the book's growth threshold.

## Reference: the files

| file | what it holds |
|---|---|
| `crates/stride-core/src/checkpoint.rs` | the checkpoint's model: the state, the week, the rule, the evidence, the decision and the missing |
| `crates/stride-core/src/amendment.rs` | the change, the block's weeks, the rule check and the refusals |
| `crates/stride-core/src/plan_week.rs` | `totals_of_block` — the block's week against what happened, like for like |
| `crates/stride-store/src/schema.rs` | version 10: `plan_sessions.week_phase` |
| `crates/stride-store/src/repos/notes.rs` | the `amendment` kind |
| `crates/stride-store/src/repos/plan.rs` | `amend_plan_session` — the write, in place |
| `crates/stride-api/src/routes/checkpoint.rs` | the two routes |
| `crates/stride-api/src/planfile.rs` | the plan file's notes and its week roles |
| `crates/stride-api/src/routes/plan.rs` | the import writes them |
