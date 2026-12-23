# Stride 0.12.0-rc.1 — what it is, and whether to put it on your phone

## The short answer

This is a **signed Android pre-release for phone testing**, not a production-accepted release. It keeps the existing app identity and signing certificate, so it installs as an upgrade over the app you already have.

It is not finished. The phone checks listed below have not been accepted, so this build stays on the pre-release track until they pass. **The previous stable release remains available** if you would rather not test.

## Before you install

**Do:**

- **Back up important history before testing an upgrade.**

**Do not:**

- **Do not uninstall the existing app to work around an installation error.** Uninstalling removes its local data.

## What you will see change when you open the app

- **Azure light is the default** across the app and across the native setup and data screens.
- **Today** shows recorded activity across the week.
- **Body** explores selected dates and **7/28/90/365-day** calendar windows. Charts **keep gaps rather than joining missing measurements**.
- **Absent signals stay in collapsed disclosure.** Available history, activity heart rate and routes remain visible.
- **Progress** includes a **52-week** window.
- The **native calendar follows your phone's current timezone offset.**

## What happens to your data

### Backup

Settings opens **native encrypted backup**, restore and readable-export controls.

- A backup uses a **user-chosen passphrase, independent of the original phone's Keystore**.
- **Stride does not save that passphrase, and cannot recover a backup without it.**
- The **Android document picker** chooses the destination.

### Restore

- **Restore merges:** matching records can update, and unmatched records remain.
- **Garmin credentials are not transferred.**

### Export

- **CSV/JSON exports are unencrypted numeric observations with explicit units.** They are **not recovery backups**.
- They **exclude names, coordinates and notes**.

### The first history sync

- Initial history targets **approximately twelve months**, through **bounded, resumable jobs**.
- **Activity and wellness checkpoints are independent.**
- **Partial failures remain visible**, and **incomplete scans do not authorize deletion**.
- **Mobile data is allowed.**
- **Older history can be requested without restarting completed work.**

## What has not been checked on a real phone yet

These are the checks still required. They are what you would be testing:

- **Physical-device upgrade**
- **Document-provider delivery**
- **Restore on a second phone**
- **Locking during transfer**
- **Process-death behaviour**

Behaviour around interrupted transfers:

- **Interrupted restore or readable export asks for a restart**, rather than saving passphrases or plaintext contents.
- **Pending encrypted archives can resume through activity recreation.**
- **Orphaned encrypted staging older than one day is cleaned when the data screen opens.** Active and pending transfers are preserved.

## Is anything you rely on gone?

**Retained:**

- Existing **run stories**
- **Split explanations**
- **Computed zones**
- **Compare**

**Not claimed:**

- **No Garmin future-plan access is claimed.** Typed or imported plans remain separate.
- **No live Garmin sync is performed as part of release verification.**

## Next step

If you install this build, back up first, do not uninstall to work around an error, and treat the phone checks above as the work still to be done. Keep this build on the pre-release track until those checks pass; the previous stable release remains available.
