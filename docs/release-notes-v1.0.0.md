# Stride 1.0.0

## What this release is

Stride 1.0.0 is the stable release of the application published as v0.12.0-rc.3. It starts the v1.0 release line **without new features or changes to stored data**.

If you already run v0.12.0-rc.3, this is the same app you have, with a new version number. The APK is rebuilt with version name `1.0.0` and a higher Android version code — not just renamed.

## Upgrading safely

It installs over the app you have now. The package `app.stride.running` and the original signing certificate are retained, so 1.0.0 can upgrade existing stable and rc.3 installations.

1. **Back up important history before upgrading.**
2. **Install over the existing app.**
3. If you hit an upgrade error, **do not uninstall to work around it** — uninstalling removes local history.

## Your data, your Garmin connection, your privacy

- **No new database reset, storage migration or Garmin credential change** relative to rc.3.
- Saved data stays local. Garmin sync needs network access.
- Selecting the Street map option reveals the viewed area to the tile provider.
- If your history is in older tables, the [v0.11.0 migration notes](https://github.com/caprion/stride/blob/v1.0.0/docs/release-notes-v0.11.0.md) still describe the one-time importer and its limits.

## What the app can do in this release

- **Interface:** the compact Azure/amber interface shared by Android and desktop, with Today, Runs, run detail, Body, Progress, Compare, Plan and Settings.
- **History and comparison:** linked dates and history windows, a monthly run calendar, inclusive stored-history filters, selected-period totals and paired run comparisons.
- **Routes and effort:** local FIT route outlines, pace/heart-rate exploration, splits and elevation. The explicit Street map option loads OpenStreetMap tiles with attribution; outlines remain available offline without tile requests.
- **Garmin:** bounded, resumable activity and wellness history import, the legacy numeric activity-cursor compatibility fix, and explicit missing-data states.
- **Backups and storage:** native passphrase-encrypted portable recovery backups, separate readable exports, and local encrypted storage.

## What has not been verified on a real phone

Stable publication does not establish physical-phone acceptance. Still unverified on physical devices:

- upgrade/startup on the affected phone
- background sync
- locking
- map gestures
- document-provider delivery
- cross-phone recovery

Back up before installing.

Two limits to expect from history import:

- History import is bounded and resumable. Its **365-day target is not proof that every requested record has arrived**.
- Missing wellness observations remain missing. No new readiness score or matched-effort fitness claim is introduced.

## What this release is not

It is the Android APK with the existing local desktop host. It does not publish an installable PWA or deploy a hosted connector.

## Where to find more

- **Development history:** the [rc.1](https://github.com/caprion/stride/blob/v1.0.0/docs/release-notes-v0.12.0-rc.1.md), [rc.2](https://github.com/caprion/stride/blob/v1.0.0/docs/release-notes-v0.12.0-rc.2.md) and [rc.3](https://github.com/caprion/stride/blob/v1.0.0/docs/release-notes-v0.12.0-rc.3.md) notes retain it.
- **Older-table import:** the [v0.11.0 migration notes](https://github.com/caprion/stride/blob/v1.0.0/docs/release-notes-v0.11.0.md).
- **Screenshots and demo:** the [52-second desktop demo and screenshots](https://github.com/caprion/stride/blob/v1.0.0/docs/media/README.md) show this UI using entirely invented HR, HRV, sleep and GPS observations.
