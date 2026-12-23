# Stride 2.0.0 for Android

## Should you install this?

Yes, if you are on 1.1.0 and want the new reading, plan and checkpoint work. It is an upgrade, not a fresh install.

- **It installs over 1.1.0.** The package is still `app.stride.running` and it is signed with the same certificate as the earlier releases.
- **Your history stays.** Your saved runs, health history, plans, notes and sync cursor are there before the upgrade and there after it. Nothing is re-downloaded because of the upgrade, and nothing is deleted to make room for the new columns.
- **The database moves from your current version to version 11 on first open.** Each step runs in its own transaction and the migration is idempotent, so opening it twice changes nothing.
- **The phone still does not do everything.** A race is typed on the desktop rig, not in the phone app. Runs whose watch file carries no structured workout steps do not get the step-based readings. And this build has not been run on a physical phone — see [How this was checked](#how-this-was-checked).

## Before and during the upgrade

1. **Back up important history before you upgrade.**
2. **Install over the existing app.**
3. **Do not uninstall to work around an upgrade error.** Uninstalling removes local history.

The [v1.1.0 notes](https://github.com/caprion/stride/blob/v2.0.0/docs/release-notes-v1.1.0.md) describe what the earlier release carried.

## What your phone does after the update

The phone and the desktop run the same application, the same Rust core and the same router: what the rig shows on a wide screen and what the phone shows in the hand are two widths of one product, not two products.

- **The run's own kind.** A classifier now sits in the app with four roles — easy, long, quality and race — and eight rules read in order. A race is a race only when you declared it; a faster run is a reading beside the easy or long role, never a fifth role. Every decision states its evidence and the checks it was read against.
- **The watch's workout steps.** The FIT decoder reads the workout steps — repetitions, intervals, tempo and the rest — so a session's warm-up, main set and cool-down come from the file itself rather than being inferred from its average pace.
- **The plan as a file.** The plan reader takes the plan's own columns by shape, its kinds by a stated rule, its dates, its notes and its week roles. A plan session now carries its shape — repetitions, length, recovery, anchor and strength slots — beside its words.
- **The plan's weeks and the whole block.** `/plan/week` compares what kind of run happened with what the plan prescribed. Every week of the block is available in one answer, the plan's weeks have their own pages, and a day can be read directly in the address bar.
- **The method's own rules and lenses.** The methods' rules live as data the app reads — the recovery week, progression, taper, the VO₂max workout and the quality budget. The threshold band's arithmetic is corrected, and the Norwegian Singles lens and its rep table sit beside the pace page's two tables and the hard-session bands.
- **The compression reading.** Two of your own races are read side by side as a compression statement, saying "the same" when the two races read the same.
- **The steady measure.** The measure engine and its first measure — the continuous easy stretch inside a run — answer with the series, the comparison and the sample size.
- **The run against the plan's target.** A run is judged against the session the plan prescribed for its day: one named check leads, the commentary is deterministic and owned by the core, and no model writes it.
- **The Sunday checkpoint and the amendment.** `/checkpoint` reads the week that ended against the plan and quotes the plan's own rule word for word. `/checkpoint/amendment` writes future sessions of the active block and holds the change to the core's rules; the decision is recorded in your own words.
- **The training block a day carries.** The gym work and the plyometric work are the plan's own blocks (`training.json`), resolved to your own blocks by id, and the plan file's Block column is stored on the session. The schedule you stated — plyometrics on the Monday easy day, gym legs on the Tuesday threshold day, gym upper on the Thursday X day; none in a recovery week or the race week — is the plan's rule, not the app's.
- **Absence is still not zero.** A missing value is drawn as white space or named in the answer, and the screens never print `null`.

## Where your data lives, and what leaves the phone

- **The data stays on the device.** The database is the phone's own encrypted file, the Garmin key is unwrapped from the phone's own key store for the length of a pull and dropped again, and the app talks to no server.
- **Two things leave the phone, and only when you ask.** The readable exports you choose to save, and the tile requests the optional Street map makes, which carry their own disclosure.
- **The schema change is additive.** Version 9 adds the plan session's shape columns, version 10 adds the plan's own role for the week (`week_phase`), and version 11 adds the training block the day carries (`training_block`).

## What the phone still does not do

- **A race is a desktop act.** The race — the anchor the race paces are worked out from — is typed on the rig's own page, by decision. The phone's app carries no screen for it.
- **The classifier needs the watch's steps.** Rules that read a structured workout only answer when the run's file carries them, and a run without them says so rather than approximating. An inferred race is never a race: a standard distance at race pace that was never declared falls through to the other rules and says so.
- **An amendment touches the future only.** `/checkpoint/amendment` changes future sessions of the active block, never a day that has passed, and never by moving a session to another day. A change to a day that has passed is refused. The rules are checked against the block before and after, week by week.
- **A plan with no week roles leaves two rules unread.** The recovery-week and taper rules read the plan's own `week_phase`; a block that carries none says so in `unread` rather than guessing.
- **The 80/20 base is a specification, not yet a second programme.** The picker holds the four programmes and nothing else, and the app holds one base at a time.
- **The history import is bounded and resumable.** The twelve-month target is what the phone walks back towards, one dated window at a time, and it is not proof that every requested record has arrived. Missing wellness observations stay missing; the coverage the phone has checked is shown, and the check can be asked for again.

## How this was checked

Browser checks and a signed APK do not establish physical-phone acceptance. Upgrade and startup on a device, background work, locking, map gestures and cross-phone recovery still need device checks. If you are upgrading a phone you care about, treat those as open until you have run them yourself.

## Next steps

1. Back up your history, then install 2.0.0 over 1.1.0.
2. Open the app once and let the migration run to schema version 11.
3. Open `/plan/week` to see this week against the plan, and `/checkpoint` after the week ends.
4. Type any race you want paced on the desktop rig — the phone has no screen for it.
