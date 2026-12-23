# Stride 0.12.0-rc.2 — Android testing pre-release

## Install it, or don't

1. **Back up important history** before you test. Native passphrase-based backup, restore and readable export are in **Data & connection**.
2. **Install over your existing app.** This build keeps the existing app identity and signing certificate, so it can upgrade the previous installation.
3. **Do not uninstall the existing app to fix an upgrade error.** Uninstalling removes its local data.

If something goes wrong on a real phone, the fix is device acceptance, not a reinstall: see *What has not been checked yet*.

## What this build is

A signed Android testing pre-release. **Stable remains v0.11.0**, and this build does not replace it.

## What you will see when you open the app

The shared phone and desktop UI adopts a compact Azure/amber layout informed by the Stitch concepts. It is built from recorded observations, not from the prototype's invented readings or capability claims.

- **Body** shows the selected night's deep, REM, light and awake durations inline. History charts have dated axes, recorded-value tooltips and date selection. Today and run detail reuse the sleep breakdown, and a run uses its own date. Missing stages stay missing.
- **Runs** supports search, date filters and explicit two-run selection for Compare. Filters apply to loaded pages; **Load more** brings in older saved activities. Detail keeps splits, zones, notes and export, with a shared elapsed-time cursor for pace and heart rate. Elevation remains distance-based and separate.
- **Run detail** recovers full GPS geometry from stored FIT files, rather than only the first and last three positions, and offers an optional OpenStreetMap street map with pan and zoom.
- **Progress** leads with your saved activity history instead of the unconditional "not enough data yet" headline. It distinguishes the unfinished current week and retains gaps.
- **Data & connection** leads with local storage and Garmin's actual connection state. **Connect to Garmin** appears when disconnected, and an unavailable status check is not reported as disconnected. Refresh uses the existing host sync path; on Android it requests background work, not an immediate successful sync. Technical connection and coverage details are secondary.
- **Failures are visible.** Failed feed, detail, comparison and plan requests now have retry states instead of empty data or permanent loading. A failed settings save keeps the changes you entered and never announces success. An empty inferred plan no longer displays an active plan with meaningless zero-of-zero adherence.
- **Sync cursors.** Old numeric activity-sync cursors are accepted without losing their identity; malformed cursors remain explicit errors.

## Where your data lives, and who can see it

Storage, Garmin credentials and the Rust core stay on the phone. Nothing here introduces a cloud fitness-data store, a PWA migration, a new scoring model, or Garmin future-workout access. Your existing encrypted history and portable backup formats are unchanged, and no database reset or migration is required by these changes.

One exception to "nothing leaves the phone": **opening Street map reveals the viewed area to the tile provider.** The default local GPS outline makes no tile requests, and it stays available if street tiles fail.

## Numbers not to read as more than they are

- A **stage-composition bar** is not a chronological sleep timeline, a quality score, or a clinical assessment.
- **Weekly pace and heart-rate medians** do not establish a matched-effort fitness trend. Progress says so.
- The **sessions-per-week** figure is scoped explicitly to weeks containing recorded sessions.
- **No route-to-chart position matching** is claimed for the map.
- The cursor fix repairs a **reproduced desktop startup/status failure**. It is not a verified diagnosis of every phone startup issue.

## What has not been checked yet

Physical-phone startup after upgrade, background sync, map gestures, locking, document-provider delivery and cross-phone recovery all require device acceptance. The release checks do not substitute for those checks.

## What this build does not promise

- The initial twelve-month history import remains bounded and resumable. **Historical coverage is not guaranteed complete.**
- A **pending checkpoint does not mean work is actively running.**
- Android continuation still depends on its network, auto-sync, battery and unlock conditions.
- This remains a pre-release. It does not replace the stable release.
