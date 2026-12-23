# Stride — the Android phone shell

Android is the primary release target. This directory is a **Capacitor 8**
WebView that hosts the web app. The **Kotlin** here holds the credential,
the database, the Garmin pull and the background work. Your first command,
from `android/`:

```bash
./fetch-capacitor.sh && ./sync-web.sh ../frontend/dist && ./gradlew assembleDebug
```

Release channels and installation guidance are in the
[main README](../README.md#status). The
[demo and screenshot gallery](../docs/media/README.md) shows the rc.3
interface with fictional data, including HR, HRV and a street map.

## Build it

Three steps, all run from `android/`.

**1. Fetch the Capacitor library.** It is an npm package, not a Maven
artifact, so it has to be on disk before Gradle can see it:

```bash
./fetch-capacitor.sh          # installs @capacitor/android into android/.capacitor
```

**2. Copy the web bundle.** The frontend's build output, copied into the
APK's assets:

```bash
./sync-web.sh ../frontend/dist
```

**3. Assemble and test.**

```bash
./gradlew assembleDebug
./gradlew testDebugUnitTest
```

`assembleDebug` also cross-compiles the Rust core for `arm64-v8a` with
`cargo-ndk`, into **this checkout's** `target/`. One directory per checkout
is the point. A shared one means artefacts written by two owners, and the
build fails in ways that look like a broken crate.
`-PstrideTargetDir=…` (or `STRIDE_CARGO_TARGET_DIR=…`) moves it when
there is a reason to.

`gradlew` is a shell script, and there is no `gradle-wrapper.jar`, because
the repository's pull-request scanner fails a change that adds a binary
file outside the corpus. See
[Reference: the wrapper and the pipeline's self-test](#reference-the-wrapper-and-the-pipelines-self-test).

## Sign and publish a release

A `v*` tag publishes **a signed release APK** as a release asset. The
signing key lives in the repository's secrets and never in the tree.

**In CI**, the job writes the keystore to the runner's temporary directory
and hands the values to the build in the environment. It writes no
properties file. A tracked file that carries a credential-named field with
a value is a credential to the repository's scanner. The scanner cannot
tell a secret reference from a secret.

**On your machine**, you sign with `android/keystore.properties`. It is
git-ignored and never scanned:

```properties
storePath=/home/you/keys/stride.jks
storePassword=<the-keystore-password>
keyAlias=stride
keyPassword=<the-keystore-password>
```

The published certificate is in [`assetlinks.json`](assetlinks.json). A
fingerprint is the public half of a key pair, and it is what the phone
pins; it is not a secret. The key itself is in the repository's `release`
environment. **The release fails if the committed fingerprint does not
match the key that signed the build**, and the build refuses to sign with
anything else.

Three checks in `scripts/check_apk.py` stand between a build and
publication:

1. **the staged core must be cargo's** — the copy task's output against
   the library cargo just built;
2. **the APK must carry the staged core** — the APK's `libuniffi_stride.so`
   against the staged copy;
3. **the signing block must match the published certificate.**

They run in the release job, and again in the publishing job on the
artefact being published.

**A release must carry the real Rust core.** The Gradle build reads the
backend marker from the packaged shared object and refuses a library
without the real one. The markers and the one exception are in
[Reference: the Rust seam](#reference-sync-the-bridge-and-the-rust-seam).

## Install over an existing app, or restore a phone

The published certificate is **the same key that signed v0.8.0**. A v2
build therefore installs over a v1 install, instead of asking you to
uninstall and lose your data. The stable v1.0.0 release promotes the
rc.3 application with a new version name and a higher Android version code.
It keeps the same package and signing identity.

### Backing up

Settings opens **Backup, restore and export** on a native screen. The
phone needs a screen lock, and the Stride gate must be open. Passphrases
never enter the WebView, saved state or preferences.

- An encrypted backup holds `stride-api`'s SQLCipher export and manifest,
  plus versioned recovery metadata.
- PBKDF2-HMAC-SHA256 with a fresh 32-byte salt, 210,000 iterations and a
  256-bit result derives an independent recovery key.
- You supply and confirm a passphrase of at least 12 characters. Losing it
  makes the backup unrecoverable, and the original phone's Keystore cannot
  recover it.
- The Android document picker chooses the destination outside the sandbox.

### Restoring

Restore validates the archive's fixed entry names, size limits, manifest,
digest and schema before merging through the existing core importer.

- Restore does not replace the phone's database key, and it does not
  transfer the Garmin credential.
- Matching records may be updated; unmatched records remain.
- The runs, health history, plans and local database stay on the phone.
- Restore and Garmin sync cannot hold the Rust core at the same time.
- Failed or cancelled file operations never report success.
- After a successful restore, returning to the app reloads its displayed
  history.

### Readable exports

Dated CSV and JSON exports contain recorded activity and health
observations, with explicit units and missing values. They are
**unencrypted readable files**, not recovery backups. They exclude names,
coordinates, notes and credentials. This export scope does not hide
available heart rate or routes in the app. Readable contents stay in
native memory until you choose a destination.

### What can go wrong mid-transfer

- Pending encrypted backups can resume through activity recreation, using
  only a confined staging-directory identifier.
- Restore passphrases and readable contents are not persisted. An
  interrupted operation asks you to start again.
- Preparation interrupted by process death can leave encrypted staging
  behind. On opening this screen, orphaned staging older than one day is
  removed; active stages and the saved pending archive are excluded.

## What is not verified yet

The archive tests and the isolated cross-key restore tests are automated.
Everything below still requires device acceptance:

- document-provider permissions;
- cancellation;
- process death;
- locking during transfer;
- restoration on a second physical phone.

Publishing v1.0.0 does not establish that those checks have passed. The
original rc.3 pre-release is retained.

Debug and unsigned release assembly are not production-signature
acceptance. Compact browser captures do not establish physical-phone
acceptance either.

## Reference: what the shell keeps away from the page

| rule | where it is kept |
|---|---|
| The Garmin key is typed into a **native** field and never enters the WebView | `setup/GarminSetupActivity.kt`, `bridge/PhoneRoutes.kt` |
| The key is wrapped by a **non-exportable** Keystore AES-GCM key and lives in `noBackupFilesDir` | `security/KeystoreKeys.kt`, `security/EnvelopeFile.kt` |
| The key's identifier is only its **last four characters**, on a native surface | `security/KeyIdentifier.kt`, `setup/GarminSetupActivity.kt` |
| API requests use `apiCall(path, body)` and the frozen routes only; `openData()` opens the guarded native file screen | `bridge/StrideApiPlugin.kt`, `bridge/PhoneRoutes.kt` |
| The Garmin-key routes are refused, **including the query-string forms** | `bridge/PhoneRoutes.kt` (and its test) |
| A locked screen gets no real data | `bridge/StrideApiPlugin.kt`, `security/AppLock.kt` |
| The 365-day history target arrives in bounded, resumable jobs | `sync/PullWindow.kt`, `sync/SyncScheduler.kt`, core-contract section 7 |
| A failed exchange gets **exactly one** retry the shell owns; the second attempt stops | `sync/SyncEngine.kt`, `sync/PullPolicy.kt` |
| "Synced 12 activities" is the notification, and it says nothing about you | `sync/SyncNotifications.kt` |
| A failed pull says what stopped it and when the next pull is due | `sync/SyncSchedule.kt`, `sync/SyncNotifications.kt` |
| `FLAG_SECURE`, `allowBackup=false`, backup rules, minimal intent filters, nothing exported but the launcher | `MainActivity.kt`, `AndroidManifest.xml`, `res/xml/` |
| A release carries the **real** core, checked from the seam's backend marker | `app/build.gradle`, `app/src/main/rust/stride-ffi/` |
| `unsafe` is allowed in the FFI seam and nowhere else | `app/src/main/rust/stride-ffi/` |

### The first run

The first launch opens the native Garmin screen behind the phone's
credential. It says **“Your data stays on this phone.”**, takes the key in
a native field, and moves through **Checking… → Syncing… → Connected · N
runs**. A rejected key says that Garmin refused it and that it may be for
a different account. An unreachable Garmin and a rate limit each have a
separate line. No raw error or stack trace reaches the screen.

**Not now** is remembered. The app opens Today with no invented numbers,
and says that no Garmin key is connected and where the key comes from. A
connected key stays in the Keystore, so the next launch goes straight to
Today.

### Forget the key

**Forget the key** is the Settings action behind the frozen logout route.
The shell cancels scheduled pulls, removes the encrypted credential
envelope and its Keystore protection, and clears the Rust core's temporary
copy. It then says exactly what was removed and what stayed: the runs,
health history, plans and local database stay on the phone. The database
has its Keystore-wrapped key and is never derived from the Garmin key.

### What the screens look like

The app and the native setup and data screens default to Azure light. The
Rust core receives the current phone offset before requests and sync,
including daylight-saving or timezone changes, without reopening the
store. Native tests cross local midnight and change offsets in the same
open core.

## Reference: sync, the bridge and the Rust seam

### How pulls are scheduled

Foreground, setup and background pulls use one serialized `SyncEngine`.
The separate `stride-garmin-history` worker continues stored date
checkpoints rather than fetching recent wellness repeatedly. It requires
enabled network and auto-sync, allows mobile data, waits for battery and
unlock, and uses WorkManager backoff. The first-year import can span days.
Rate limits defer without an immediate retry. Invalid credentials and
permanent data failures stop automatic work.

The new `history_days` preference defaults to 365. The old `sync_days`
preference described a single recent pull and is left intact, not
repurposed as this target.

The native bridge receives only successful core response DTOs. A partial
failure is surfaced as a failure, even when some history landed.

### The bridge the web app talks to

The web app is the same app on both hosts. The desktop rig talks to the
router over loopback HTTP; the phone talks to the Rust core in the same
process. The app does not know which: it calls one function, and the
transport behind it differs.

`app/src/main/assets/public/stride-bridge.js` is the phone's half of that
seam:

```js
window.__stride_bridge__.apiCall({ method, path, body })  // → Promise<string>
```

Capacitor injects the file into the page it serves: after its runtime, and
**before the app's scripts**. So the plugin proxy the shim calls already
exists, and the app's first request finds the bridge. The native side asks
for the injection in `StrideApiPlugin.load()`.

For API requests the shim moves the `method` into the body, because the
plugin's contract is `apiCall(path, body)`. Then it hands the plugin's
answer back. **It adds no capability.** The route table, the refusal of the
Garmin-key routes, the lock check and the redaction are all in the plugin
it calls.

`window.__stride_bridge__.openData()` opens the native file screen. It
accepts no passphrase, file path or archive bytes, and returns no account
data.

The answer the app is handed is the **response body**, as a JSON string.
It is the same bytes the desktop's router puts on the wire. A failure is a
rejection, not a body.

### The Rust seam

The Rust core is `stride-api` in the workspace at the repository root,
and the seam calls it **in this process**. The phone talks to no server.

A build without the `real-core` feature runs the **stub** instead, which
answers every route with a sentence saying so. The seam's status says
`"backend": "stride-api"` for the router and `"backend": "stub"` for the
stub, so a mistaken Cargo feature
cannot produce a release that looks real. The release build refuses to be
assembled against the stub. The pipeline's signing test may ask for the
stub explicitly (`-PstrideAllowStubCore=true`), but the APK checker still
refuses that core as suspiciously small.

The seam's current functions are defined in
`app/src/main/rust/stride-ffi/src/stride.udl`. They include UTC-offset
refresh, bounded history continuation and native file workflows, with a
JSON envelope and panic boundary. A panic in `stride-api` becomes an error
the app can show, never a process kill. The panic's *payload* is not
logged: it is whatever the failing code was holding, and that might be the
key.

The crate is a **member of the repository's workspace**, so the root gate
sees it: `cargo fmt --all -- --check`, `cargo clippy --workspace
--all-targets -- -D warnings` and `cargo test --workspace` all cover it.

**The retry rule has one owner: the shell.** The Garmin client performs
one bounded sync attempt, which can include multiple endpoint requests,
and answers the typed failure `needs_reconnect` when the token has
expired. It does not add a hidden re-exchange/retry loop. The caller
(`PullPolicy`) may make **one** more attempt, and then it stops. A network
failure follows the same rule: one retry inside the pull, no second
WorkManager retry, and the next scheduled pull carries on. See
`docs/contract/core-contract.md` §7.

See `app/src/main/rust/stride-ffi/README.md` for what `stride-api` has to
provide.

## Reference: what the tests cover

The unit tests are plain JVM tests and need no phone:

```bash
./gradlew testDebugUnitTest
```

They cover:

- the route table, including the query-string forms of the key routes;
- the redaction of an answer that carries the key;
- the key's four-character identifier;
- what forgetting the key removes and keeps;
- the bounded pull and its one-retry rule;
- the next-pull time;
- the worker's stop-after-retry decision;
- the setup screen's states;
- the Garmin key page's host.

The native strings are also checked against the product's exported voice
rules by the Gradle build.

**The bridge shim is tested by running it.** `StrideBridgeShimTest`
evaluates the shipped `stride-bridge.js` on a JavaScript engine (Rhino,
test-only) against a fake plugin. It asserts what the web app would see:

- the app's `{ method, path, body }` going to the plugin, with the method
  in the body;
- the plugin's JSON string coming back;
- a failure coming back as a failure.

## Reference: the wrapper and the pipeline's self-test

**Why there is no `gradle-wrapper.jar`.** The wrapper is normally a script
plus a small binary jar. The repository's pull-request scanner
(`scripts/scan-pr.sh`) fails a change that adds a binary file outside the
corpus, so `gradlew` here is a shell script. It reads the distribution out
of `gradle/wrapper/gradle-wrapper.properties`, finds it in the Gradle
cache, downloads it if it is not there, and runs it. The version is
pinned in that same file.

**The pipeline proves itself before it is trusted.** A release build
signed with a *throwaway* key is checked against the throwaway's
certificate (which must pass) and against the published one (which must
fail). The throwaway key is made in the job and thrown away; it never
signs a published artefact.
`android/scripts/check-apk-selftest.sh` is the same idea without the
build: it proves the checker catches a certificate that is not published,
an empty published list and an unsigned APK.

## Reference: the layout

```
android/
├── app/
│   ├── build.gradle              the app, the Rust build, the release rule
│   └── src/
│       ├── main/
│       │   ├── AndroidManifest.xml
│       │   ├── java/app/stride/running/
│       │   │   ├── MainActivity.kt      the WebView, the gate, the setup entry
│       │   │   ├── bridge/              the one method, the route table, the redaction
│       │   │   ├── core/                the Rust core, in this process
│       │   │   ├── security/            the Keystore, the envelopes, the gate
│       │   │   ├── settings/            the phone's settings
│       │   │   ├── setup/               the native Garmin screen
│       │   │   └── sync/                the worker, the scheduler, the notifications
│       │   ├── res/                     the screen, the strings, the icons, the backup rules
│       │   └── rust/
│       │       ├── stride-ffi/           the UniFFI seam and the panic boundary
│       │       └── stride-bindgen/       the Kotlin binding generator
│       └── test/                        the unit tests
├── fetch-capacitor.sh            put the Capacitor Android library where Gradle finds it
├── sync-web.sh                   copy the web bundle into the APK's assets
├── scripts/
│   └── check-apk-selftest.sh     prove the APK checker catches what it must
├── assetlinks.json               the published certificate
└── gradlew                       Gradle, without a binary jar in the tree
```
