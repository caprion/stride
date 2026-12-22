# Stride 2.0.0

This is the Android release of the current build. The phone and the desktop
run **the same application, the same Rust core and the same router**: what
the rig shows on a wide screen and what the phone shows in the hand are two
widths of one product, not two products.

It keeps package `app.stride.running` and the signing certificate the earlier
releases were signed with, so it **installs over 1.1.0** and the athlete's
saved runs, health history, plans and notes stay where they are.

**Back up important history before upgrading.** Install over the existing app;
do not uninstall to work around an upgrade error, because uninstalling removes
local history. The [v1.1.0 notes](https://github.com/caprion/stride/blob/v2.0.0/docs/release-notes-v1.1.0.md)
describe what the earlier release carried.

## What is included

- **The run's own kind.** A classifier is ported into the core with the four
  roles — easy, long, quality and race — and eight rules read in order. A race
  is a race only when the athlete declared it; a faster run is a reading beside
  the easy or long role, never a fifth role. Every decision states its
  evidence and the checks it was read against.
- **The watch's workout steps.** The FIT decoder reads the workout steps
  (repetitions, intervals, tempo and the rest), so a session's warm-up, main
  set and cool-down can be read from the file itself rather than inferred from
  its average pace.
- **The plan as a file.** The plan reader takes the plan's own columns by
  shape, its kinds by a stated rule, its dates, its notes and its week roles.
  A plan session now carries its shape — repetitions, length, recovery, anchor
  and strength slots — beside its words.
- **The plan's weeks and the whole block.** `/plan/week` compares what kind of
  run happened with what the plan prescribed. Every week of the block is
  available in one answer, the plan's weeks have their own pages, and a day can
  be read directly in the address bar.
- **The method's own rules and lenses.** The methods' rules live as data the
  core reads (the recovery week, progression, taper, the VO₂max workout and
  the quality budget), the threshold band's arithmetic is corrected, and the
  Norwegian Singles lens and its rep table sit beside the pace page's two
  tables and the hard-session bands.
- **The compression reading.** Two of the athlete's own races are read side by
  side as a compression statement, saying "the same" when the two races read
  the same.
- **The steady measure.** The measure engine and its first measure — the
  continuous easy stretch inside a run — answer with the series, the
  comparison and the sample size.
- **The run against the plan's target.** A run is judged against the session
  the plan prescribed for its day: one named check leads, the commentary is
  deterministic and owned by the core, and no model writes it.
- **The Sunday checkpoint and the amendment.** `/checkpoint` reads the week
  that ended against the plan and quotes the plan's own rule word for word.
  `/checkpoint/amendment` writes future sessions of the active block and holds
  the change to the core's rules; the decision is recorded in the athlete's
  own words. A change to a day that has passed is refused, and a session is
  not moved to another day.
- **The training block a day carries.** The gym work and the plyometric work
  are the plan's own blocks (`training.json`), resolved to the athlete's own
  blocks by id. The plan file's Block column is stored on the session. The
  schedule the athlete stated — plyometrics on the Monday easy day, gym legs
  on the Tuesday threshold day, gym upper on the Thursday X day; none in a
  recovery week or the race week — is the plan's rule, not the app's.
- **Absence is still not zero.** A missing value is drawn as white space or
  named in the answer, and the surfaces never print `null`.

## Upgrade and privacy

**The schema moves to version 11, and the migration is in place.** The store
brings an existing database up to the current version the moment it is opened —
each step in its own transaction, and it is idempotent, so opening it twice
changes nothing. Version 9 adds the plan session's shape columns, version 10
adds the plan's own role for the week (`week_phase`), and version 11 adds the
training block the day carries (`training_block`).

**There is no reset and no lost history.** The runs, the health history, the
plans, the notes and the sync cursor that were there before the upgrade are
there after it. Nothing is re-downloaded because of the upgrade, and nothing is
deleted to make room for the new columns.

**The data stays on the device.** The database is the phone's own encrypted
file, the Garmin key is unwrapped from the phone's own key store for the length
of a pull and dropped again, and the app talks to no server. Nothing in this
release leaves the phone except what the athlete asks for: the readable exports
they choose to save, and the tile requests the optional Street map makes, which
carry their own disclosure.

**One thing is still the rig's.** A race — the anchor the race paces are worked
out from — is typed on the desktop rig's own page; the phone's app carries no
screen for it. The classifier's workout-step rules need a run whose watch
recorded structured steps, and a run without them says so rather than
approximating them.

## Known limits

- **A race is a desktop act.** The race is typed on the rig's own page, by
  decision, and the phone's app carries no screen for it.
- **The classifier needs the watch's steps.** Rules that read a structured
  workout only answer when the run's file carries them. An inferred race is
  never a race: a standard distance at race pace that was never declared falls
  through to the other rules and says so.
- **An amendment touches the future only.** It changes future sessions of the
  active block, never a day that has passed and never by moving a session to
  another day. The rules are checked against the block before and after, week
  by week.
- **A plan with no week roles leaves two rules unread.** The recovery-week and
  taper rules read the plan's own `week_phase`; a block that carries none says
  so in `unread` rather than guessing.
- **The 80/20 base is a specification, not yet a second programme.** The
  picker holds the four programmes and nothing else, and the app holds one
  base at a time.
- **The history import is bounded and resumable.** The twelve-month target is
  what the phone walks back towards, one dated window at a time, and it is not
  proof that every requested record has arrived. Missing wellness observations
  stay missing; the coverage the phone has checked is shown, and the check can
  be asked for again.
- **Browser checks and a signed APK do not establish physical-phone
  acceptance.** Upgrade/startup on a device, background work, locking, map
  gestures and cross-phone recovery still need device checks.
