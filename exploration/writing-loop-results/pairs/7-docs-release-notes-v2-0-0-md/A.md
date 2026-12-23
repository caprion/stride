# Stride 2.0.0

## Install 2.0.0 over 1.1.0 — your runs, plans and notes stay where they are

This is the Android release of the current build. It keeps package
`app.stride.running` and the signing certificate the earlier releases were
signed with, so it installs over 1.1.0. Your saved runs, health history,
plans and notes stay where they are.

**Back up important history before upgrading.** Install over the existing
app. Do not uninstall to work around an upgrade error, because uninstalling
removes local history. The
[v1.1.0 notes](https://github.com/caprion/stride/blob/v2.0.0/docs/release-notes-v1.1.0.md)
describe what the earlier release carried.

The phone and the desktop run the same app. What the desktop shows on a wide
screen and what the phone shows in the hand are two widths of one product, not
two products.

## What changes on your phone

- **A run is judged against the day's planned session.** One named check
  leads. The commentary is deterministic and written by the app, not by a
  model.
- **The app reads your watch's workout steps from the run's file.** The
  warm-up, main set and cool-down come from the file, not from average pace.
- **`/plan/week` sets what kind of run happened beside what the plan
  prescribed.**
- **`/checkpoint` reads the week that ended against the plan.** It quotes
  the plan's rule word for word.
- **`/checkpoint/amendment` writes the future sessions of the active block.**
  It holds the change to the app's rules and records your decision in your
  words.
- **A day can carry its gym and plyometric block.**
- **A missing value is drawn as white space or named in the answer.** No
  screen prints `null`.

## What happens to your data when you open the app

**The schema moves to version 11, and the migration is in place.** The app
runs it the moment the database is opened. Each step runs in a separate
transaction. The migration is safe to re-run: opening it twice changes
nothing.

**There is no reset and no lost history.** The runs, the health history, the
plans, the notes and the sync cursor are there after the upgrade. Nothing is
re-downloaded because of the upgrade. Nothing is deleted to make room for the
new columns.

## What stays on your phone

The database is the phone's encrypted file. The Garmin key is unwrapped from
the phone's key store for the length of a pull and dropped again. The app
talks to no server.

Nothing in this release leaves the phone except what you ask for. That is the
readable exports you choose to save. It is also the tile requests the optional
Street map makes, which come with a disclosure.

## What the phone still cannot do

- **A race is a desktop act.** You type the race — the anchor the race paces
  are worked out from — on the desktop rig's page. The phone's app carries no
  screen for it.
- **Some rules need your watch's steps.** Rules that read a structured
  workout only answer when the run's file carries the steps. A run without
  them says so rather than approximating them.
- **An inferred race is never a race.** A standard distance at race pace
  that you never declared falls through to the other rules and says so.
- **An amendment touches the future only.** The app refuses a change to a day
  that has passed, and tells you why: a day that has passed is a fact, not a
  plan. It never moves a session to another day. The rules are checked
  against the block before and after, week by week.
- **A plan with no week roles leaves two rules unread.** The recovery-week
  and taper rules read the plan's `week_phase`. A block that carries none
  says so in `unread` rather than guessing.
- **The 80/20 base is a specification, not yet a second programme.** The
  picker holds the four programmes and nothing else. The app holds one base
  at a time.
- **The history import is bounded and resumable.** The phone walks back
  towards the twelve-month target one dated window at a time. That is not
  proof that every requested record has arrived. Missing wellness observations
  stay missing. The coverage checked so far is shown, and the check can be
  asked for again.

## What has not been checked on a physical phone

Browser checks and a signed APK do not establish physical-phone acceptance.
Upgrade and startup on a device, background work, locking, map gestures and
cross-phone recovery still need device checks.

## How the app reads your runs and your plan

The detail behind the changes above, one step away.

- **How the app decides what kind of run you did.** The classifier is ported
  into the app with four roles — easy, long, quality and race — and eight
  rules read in order. A race is a race only when you declared it. A faster
  run is a reading beside the easy or long role, never a fifth role. Every
  decision states its evidence and the checks it was read against.
- **How the watch's steps are read.** The FIT decoder reads repetitions,
  intervals, tempo and the rest.
- **How your plan is read.** The plan reader takes the plan's columns as the
  file lays them out, its kinds by a stated rule, its dates, its notes and
  its week roles. A plan session carries the parts of the session —
  repetitions, length, recovery, anchor and strength slots — beside its
  words.
- **The plan's weeks and the whole block.** Every week of the block is
  available in one answer. Each week of the plan has a page. A day can be read
  directly in the address bar.
- **The method's rules, read as data.** The methods' rules live as data the
  app reads: the recovery week, progression, taper, the VO₂max workout and
  the quality budget. The threshold band's arithmetic is corrected. The
  Norwegian Singles method and its rep table sit beside the pace page's two
  tables and the hard-session bands.
- **Compare two of your races.** They are read side by side as a compression
  statement, saying "the same" when the two races read the same.
- **Find a steady stretch.** The measure engine's first measure — the
  continuous easy stretch inside a run — answers with the series, the
  comparison and the sample size.
- **The training block a day carries.** The gym work and the plyometric work
  are the plan's blocks in `training.json`, resolved to your blocks by id.
  The plan file's Block column is stored on the session. The schedule is the
  plan's rule, not the app's. Plyometrics fall on the Monday easy day, gym
  legs on the Tuesday threshold day, gym upper on the Thursday X day. A
  recovery week and the race week carry none.
- **What the schema versions add.** Version 9 adds the columns for the parts
  of a plan session. Version 10 adds the plan's role for the week
  (`week_phase`). Version 11 adds the training block the day carries
  (`training_block`).
