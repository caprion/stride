# Stride — the Android phone shell

This directory is the phone's half of Stride: a **Capacitor 8** WebView that hosts the web app, plus the **Kotlin** that owns everything the page must not touch — the credential, the database, the Garmin pull and the background work. Android is the primary release target.

Release channels and installation guidance are in the [main README](../README.md#status). The [short demo and screenshot gallery](../docs/media/README.md) show the shared rc.3 interface with fictional data, including HR, HRV and a street map. Compact browser captures do not establish physical-phone acceptance.

Work through the sections in order the first time: prerequisites, then a debug build, then release signing, then install and data, then backup and restore, then what is still unverified on a real phone. The reference sections after that explain the shell's rules, the first run, the bridge, the Rust seam, the layout and the tests.

---

## 1. What has to be on disk before Gradle will build anything

The Capacitor Android library is an **npm package**, not a Maven artifact, so it has to be on disk before Gradle can see it:

```bash
cd android
./fetch-capacitor.sh          # installs @capacitor/android into android/.capacitor
```

The web bundle is the frontend's build output, copied into the APK's assets:

```bash
./sync-web.sh ../frontend/dist
```

Two things about `gradlew` that surprise people:

- **There is no `gradle-wrapper.jar`.** The wrapper is normally a script plus a small binary jar, and the repository's own pull-request scanner (`scripts/scan-pr.sh`) fails a change that adds a binary file outside the corpus. So `gradlew` here is a shell script: it reads the distribution out of `gradle/wrapper/gradle-wrapper.properties`, finds it in the Gradle cache, downloads it if it is not there, and runs it. The version is pinned in exactly the same place as the wrapper pins it.
- **The Rust core is built by the Gradle build**, not fetched. `assembleDebug` cross-compiles it for `arm64-v8a` with `cargo-ndk`.

---

## 2. Build a debug APK and run the tests

From `android/`, after the two steps above:

```bash
./gradlew assembleDebug
./gradlew testDebugUnitTest
```

**Where the build writes.** The Rust cross-compile goes into **this checkout's** `target/` — cargo's own default. One target directory per checkout is the point: a shared one means one set of artefacts written by two owners, and the build fails in ways that look like a broken crate. `-PstrideTargetDir=…` (or `STRIDE_CARGO_TARGET_DIR=…`) moves it when there is a reason to.

**The tests are plain JVM tests and need no phone.** They cover the route table (including the query-string forms of the key routes), the redaction of an answer that carries the key, the key's four-character identifier, what forgetting the key removes and keeps, the bounded pull and its one-retry rule, the next-pull time, the worker's stop-after-retry decision, the setup screen's states and the Garmin key page's host. The native strings are also checked against the product's exported voice rules by the Gradle build.

**The bridge shim is tested by running it.** `StrideBridgeShimTest` evaluates the shipped `stride-bridge.js` on a JavaScript engine (Rhino, test-only) against a fake plugin, and asserts what the web app would see — the app's `{ method, path, body }` going to the plugin with the method in the body, the plugin's JSON string coming back, and a failure coming back as a failure.

**Caveat:** debug and unsigned release assembly are not production-signature acceptance.

---

## 3. Sign a release, and what will stop it being published

**The artefact.** A signed release APK, published on a `v*` tag as a release asset.

### Signing

The signing key lives in the repository's secrets and never in the repository. CI writes the keystore to the runner's temporary directory and hands the values to the build in the environment; **it writes no properties file**, because a tracked file that carries a credential-named field with a value is a credential as far as the repository's own scanner is concerned, and it cannot tell a secret reference from a secret.

A developer builds a release with `android/keystore.properties` instead — git-ignored, never scanned, and it still works:

```properties
storePath=/home/you/keys/stride.jks
storePassword=<the-keystore-password>
keyAlias=stride
keyPassword=<the-keystore-password>
```

### The published certificate

The published certificate is in [`assetlinks.json`](assetlinks.json): the fingerprint of a certificate is not a secret, and it is what says that an APK signed with that certificate is the app. **The release fails if the committed fingerprint does not match the key that signed the build**, and the build itself refuses to sign with anything else — an APK signed with anything is not the app, whatever is inside it.

`assetlinks.json` carries the fingerprint of the certificate the release APK is signed with — **the same key that signed v0.8.0**, so a v2 build installs over a v1 install on the phone instead of asking the athlete to uninstall and lose their data. A fingerprint is the public half of a key pair, and it is what the phone pins. The key itself is in the repository's `release` environment, and it never comes near the tree.

### Three checks stand between a build and a published artefact

1. **the staged core must be cargo's** — the copy task's output against the library cargo just built;
2. **the APK must carry the staged core** — the APK's `libuniffi_stride.so` against the staged copy;
3. **the signing block must match the published certificate.**

They are in `scripts/check_apk.py`, and they run in the release job and again in the publishing job, where the artefact that is about to be published is the one being checked.

### The pipeline proves itself before it is trusted

A release build signed with a *throwaway* key is checked against the throwaway's own certificate (which must pass) and against the published one (which must fail). The throwaway key is made in the job, used in the job and thrown away; it never signs a published artefact. `android/scripts/check-apk-selftest.sh` is the same idea without the build: it proves the checker catches a certificate that is not published, an empty published list and an unsigned APK.

### The core a release may carry

A release APK must carry the **real** Rust core. The seam's status says `"backend": "stride-api"` for the router and `"backend": "stub"` for the stub. The Gradle build reads the same fact from the packaged shared object and refuses a library without the real backend marker, so a mistaken Cargo feature cannot produce a release that looks real.

The normal release build refuses the stub before assembly. The pipeline's own signing test may ask for the stub explicitly (`-PstrideAllowStubCore=true`), but the APK checker still refuses that core as suspiciously small, so nothing carrying a stub can be published.

---

## 4. Will a new build install over the app already on the phone?

- **Yes, if it is signed with the published key.** The release certificate is the same key that signed v0.8.0, so a v2 build installs over a v1 install instead of asking the athlete to uninstall and lose their data.
- **v1.0.0 keeps the identity.** The stable v1.0.0 release promotes the rc.3 application with a new version name and higher Android version code, retaining its package and signing identity. The original rc.3 pre-release is retained.
- **Anything signed with another key is not the app.** The build refuses to sign with a key other than the published one, and the release fails if the committed fingerprint does not match the key that signed the build.
- **What happens to the data on the phone.** The database has its own Keystore-wrapped key and is never derived from the Garmin key, so an install-over keeps the runs, health history, plans and local database. **Forget the key** (the Settings action behind the frozen logout route) is the only thing that removes data-bearing state: the shell cancels scheduled pulls, removes the encrypted credential envelope and its Keystore protection, and clears the core's temporary copy, then says exactly what was removed and what stayed — the runs, health history, plans and local database stay on the phone.
- **After a restore**, returning to the app reloads its displayed history.

---

## 5. Backup, restore and readable exports

Settings opens **Backup, restore and export** on a native screen.

### What you need

- A screen lock on the phone, and the Stride gate open.
- A passphrase of at least 12 characters, supplied and confirmed by the user. Passphrases never enter the WebView, saved state or preferences.
- A destination chosen with the Android document picker, outside the sandbox.

### What an encrypted backup contains

The shared core's SQLCipher export and manifest, plus versioned recovery metadata. PBKDF2-HMAC-SHA256 with a fresh 32-byte salt, 210,000 iterations and a 256-bit result derives an independent recovery key.

### What can go wrong

- **Losing the passphrase makes the backup unrecoverable.** The original phone's Keystore cannot recover it.
- **Restore does not move the keys.** It does not replace the phone's database key or transfer the Garmin credential.
- **Restore and Garmin sync cannot own the core simultaneously.**
- **Failed or cancelled file operations never report success.** An interrupted operation asks the user to start again; restore passphrases and readable contents are not persisted.
- **Process death during preparation can leave encrypted staging behind.** On opening this screen, orphaned staging older than one day is removed; active stages and the saved pending archive are excluded. Pending encrypted backups can resume through activity recreation using only a confined staging-directory identifier.
- **Document-provider permissions, cancellation, process death, locking during transfer and restoration on a second physical phone are not verified on a device** (see §6).

### What restore does

Restore validates the archive's fixed entry names, size limits, manifest, digest and schema before merging through the existing core importer. Matching records may be updated; unmatched records remain. After a successful restore, returning to the app reloads its displayed history.

### Readable exports

Dated CSV and JSON exports contain recorded activity and health observations, with explicit units and missing values. These are **unencrypted readable files**, not recovery backups. They exclude names, coordinates, notes and credentials. This export scope does not hide available heart rate or routes in the app. Readable contents stay in native memory until the user chooses a destination.

---

## 6. What has not been checked on a real phone

Do not claim acceptance you do not have:

- **The archive and isolated cross-key restore tests are automated.** Document-provider permissions, cancellation, process death, locking during transfer and restoration on a second physical phone still require device acceptance.
- **Publishing v1.0.0 does not establish that those checks have passed.** The physical-phone checks remain unverified; the original rc.3 pre-release is retained.
- **Compact browser captures do not establish physical-phone acceptance** — the demo and gallery show the shared rc.3 interface with fictional data.
- **Debug and unsigned release assembly are not production-signature acceptance.**

---

## The rules this shell keeps

| rule | where it is kept |
|---|---|
| The Garmin key is typed into a **native** field and never enters the WebView | `setup/GarminSetupActivity.kt`, `bridge/PhoneRoutes.kt` |
| The key is wrapped by a **non-exportable** Keystore AES-GCM key and lives in `noBackupFilesDir` | `security/KeystoreKeys.kt`, `security/EnvelopeFile.kt` |
| The key's identifier is only its **last four characters**, on a native surface | `security/KeyIdentifier.kt`, `setup/GarminSetupActivity.kt` |
| API requests use `apiCall(path, body)` and the frozen routes only; `openData()` opens the guarded native file screen | `bridge/StrideApiPlugin.kt`, `bridge/PhoneRoutes.kt` |
| The Garmin-key routes are refused, **including the query-string forms** | `bridge/PhoneRoutes.kt` (and its test) |
| A locked screen gets no real data | `bridge/StrideApiPlugin.kt`, `security/AppLock.kt` |
| The 365-day history target arrives in bounded, resumable jobs | `sync/PullWindow.kt`, `sync/SyncScheduler.kt`, core-contract section 7 |
| A failed exchange gets **exactly one** shell-owned retry; the second attempt stops | `sync/SyncEngine.kt`, `sync/PullPolicy.kt` |
| "Synced 12 activities" is the notification, and it says nothing about the athlete | `sync/SyncNotifications.kt` |
| A failed pull says what stopped it and when the next pull is due | `sync/SyncSchedule.kt`, `sync/SyncNotifications.kt` |
| `FLAG_SECURE`, `allowBackup=false`, backup rules, minimal intent filters, nothing exported but the launcher | `MainActivity.kt`, `AndroidManifest.xml`, `res/xml/` |
| A release carries the **real** core, checked from the seam's own backend marker | `app/build.gradle`, `app/src/main/rust/stride-ffi/` |
| `unsafe` is allowed in the FFI seam and nowhere else | `app/src/main/rust/stride-ffi/` |

Foreground, setup and background pulls use one serialized `SyncEngine`. The separate `stride-garmin-history` worker continues stored date checkpoints rather than fetching recent wellness repeatedly. It requires enabled network/auto-sync, allows mobile data, waits for battery and unlock, and uses WorkManager backoff; the first-year import can span days. Rate limits defer without an immediate retry. Invalid credentials and permanent data failures stop automatic work.

The new `history_days` preference defaults to 365. The old `sync_days` preference described a single recent pull and is left intact, not repurposed as this target. The native bridge receives only successful core response DTOs; a partial failure is surfaced as a failure, even when some history landed.

The actual app and native setup/data screens default to Azure light. The native core receives the current phone offset before requests and sync, including daylight-saving or timezone changes, without reopening the store. Native tests cross local midnight and change offsets in the same open core.

---

## The first run and the key's life

The first launch opens the native Garmin screen behind the phone's own credential. It says **“Your data stays on this phone.”**, takes the key in a native field, and moves through **Checking… → Syncing… → Connected · N runs**. A rejected key says that Garmin refused it and that it may be for a different account; an unreachable Garmin and a rate limit have their own lines. No raw error or stack trace reaches the screen.

**Not now** is remembered. The app opens Today with no invented numbers; it says that no Garmin key is connected and where the key comes from. A connected key stays in the Keystore, so the next launch goes straight to Today.

**Forget the key** is the Settings action behind the frozen logout route. The native shell cancels scheduled pulls, removes the encrypted credential envelope and its Keystore protection, and clears the core's temporary copy. It then says exactly what was removed and what stayed: the runs, health history, plans, and local database stay on the phone. The database has its own Keystore-wrapped key and is never derived from the Garmin key.

---

## The bridge the web app talks to

The web app is the same app on both hosts: the desktop rig talks to the router over loopback HTTP, and the phone talks to the Rust core in the same process. The app does not know which — it calls one function, and the transport behind it differs.

**The shell installs the shim.** `app/src/main/assets/public/stride-bridge.js` is the phone's half of that seam:

```js
window.__stride_bridge__.apiCall({ method, path, body })  // → Promise<string>
```

Capacitor injects the file into the page it serves — after its own runtime, so the plugin proxy the shim calls already exists, and **before the app's own scripts**, so the app's first request finds the bridge. The native side asks for the injection in `StrideApiPlugin.load()`.

For API requests the shim moves the `method` into the body (the plugin's contract is `apiCall(path, body)`), and it hands the plugin's answer back. **It adds no capability**: the route table, the refusal of the Garmin-key routes, the lock check and the redaction are all in the plugin it calls.

`window.__stride_bridge__.openData()` opens the native file screen. It accepts no passphrase, file path or archive bytes and returns no account data.

The answer the app is handed is the **response body**, as a JSON string — the same bytes the desktop's router puts on the wire — so the two hosts cannot be told apart by the app. A failure is a rejection, not a body.

---

## The Rust seam

The core is `stride-api` in the workspace at the repository root, and the seam calls it **in this process**: the phone talks to no server, and the answer the app is handed is the router's own answer — the same bytes the desktop's HTTP layer puts on the wire.

A build without the `real-core` feature runs the **stub** instead, which answers every route with a sentence saying so — a stub can refuse, but it cannot be wrong. The release build refuses to be assembled against the stub.

The seam's current functions are defined in `app/src/main/rust/stride-ffi/src/stride.udl`. They include UTC-offset refresh, bounded history continuation and native file workflows, with a JSON envelope and panic boundary: a panic in the core becomes an error the app can show, never a process kill. The panic's *payload* is not logged — a payload is whatever the failing code was holding, and that might be the key.

The crate is a **member of the repository's workspace**, so the root gate sees it: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` all cover the seam.

**The retry rule has one owner: the shell.** The Garmin client performs one bounded sync attempt, which can include multiple endpoint requests, and answers the typed failure `needs_reconnect` when the token has expired. It does not add a hidden re-exchange/retry loop; the caller (`PullPolicy`) may make **one** more attempt, and then it stops. A network failure follows the same rule: one retry inside the pull, no second WorkManager retry, and the next scheduled pull carries on. See `docs/contract/core-contract.md` §7.

See `app/src/main/rust/stride-ffi/README.md` for what the core has to provide.

---

## The layout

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
