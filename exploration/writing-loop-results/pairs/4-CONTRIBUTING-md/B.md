# Contributing

Issues are welcome; features are the maintainer's call (see [SUPPORT.md](SUPPORT.md)). This page covers building the app, the checks on your pull request, and what must never go into the tree.

## What you can contribute, and what to read first

- **Read [PLAN.md](PLAN.md) before you start.** It is the plan of record: scope, architecture, the ten slices, and the design rules the code is measured against.
- Its approved amendments supersede the [original HTML wireframes](docs/plan.html).
- The [current screenshot gallery](docs/media/README.md) shows the implemented UI.
- A new screen or capability needs an explicit plan change.

## Two rules you cannot break

1. **One information architecture.** Today · Runs · Progress · Body, at every width. Compare and the Plan week are reached contextually. A screen that cannot exist on the phone does not exist at all.
2. **The voice.** The app informs; it never instructs or judges. Your strings must be typed, catalogued, and pass the lint. See [the voice rules](PLAN.md#0-the-voice--vitals-direction-options-no-verdicts).

## Build it and run it

**One target directory per worktree.** Give each worktree a separate `target/`, and delete it when you are done.

```bash
# core + desktop
cargo build --release
cargo run -p stride-desktop        # serves the app on loopback

# tests
cargo test --workspace
```

See [Building the phone app](#building-the-phone-app) for `android/` and `frontend/`. See [Why a shared target directory breaks your build](#why-a-shared-target-directory-breaks-your-build) for the target rule.

## What the checks run on your pull request

`bash scripts/gate.sh` is the authoritative gate list, locally and in CI. Run it before you open the pull request.

A pull request that turns a gate off will not be merged. If a gate is wrong, fix it with the code.

Every gate: [Every gate, and what it protects](#every-gate-and-what-it-protects). CI: [How CI treats your branch](#how-ci-treats-your-branch).

## What must never go into the tree

Use synthetic fixtures. A live provider check needs explicitly supplied credentials, never a key copied into source, `.env`, tests, shell commands, logs or an agent transcript.

Public screenshots, recordings and bug reports must use synthetic data, including invented HR, HRV and routes, rather than personal observations.

- **Do not add real data.** Never a real route, a real name, a real note, a real device name.
- **Do not edit an expectation to make a test pass.** If a number is wrong, the *code* is wrong. The exception is a deliberate contract change, which needs the plan updated in the same pull request.
- **Do not delete a fixture** because it is inconvenient. A fixture that no longer holds documents a behaviour nobody wants to lose.

The privacy scan fails the build if a tracked file contains anything that looks like real personal data.

To hand a key to a live check: [How to supply a credential for a live provider check](#how-to-supply-a-credential-for-a-live-provider-check). The corpus: [How the frozen corpus was made](#how-the-frozen-corpus-was-made).

## Open the pull request

- One slice or one coherent change per pull request. Do not mix a refactor with a behaviour change.
- Say what changed and why. Reference the slice or the screen spec.
- Say so explicitly if it changes a number, a string, a route shape or the schema. Those are the four frozen contracts.
- Keep the diff reviewable: no drive-by reformatting of a file you are not otherwise touching.

Code: [Code style](#code-style). Documents: [Writing docs that people read](#writing-docs-that-people-read).

---

# Details

## Why a shared target directory breaks your build

Cargo's fingerprint for a path package is keyed by the package id. Two worktrees of one crate therefore share one fingerprint slot in a shared `target/`. One build marks the other's artefact fresh, and the second build links the first's `.rlib`. So `cargo test --workspace` fails naming a function the current worktree does have.

A lock does not fix it: it serialises the builds, not the artefacts. We tried one shared tree to save 14 GB of disk. It cost more than it saved.

## Building the phone app

The phone app is `android/`; the UI is `frontend/`. Build steps:

```bash
sdkmanager "platforms;android-36" "build-tools;36.0.0" "ndk;27.2.12479018"
rustup target add aarch64-linux-android
npm --prefix frontend ci
npm --prefix frontend run build
(cd android && ./fetch-capacitor.sh && ./sync-web.sh ../frontend/dist && ./gradlew assembleDebug)
```

Android also needs a compatible JDK and `cargo-ndk`. Build and synchronize the frontend before assembling an APK. See [the Android build/release guide](android/README.md) for signing and native checks.

## Every gate, and what it protects

| gate | what it protects |
|---|---|
| `cargo test` + clippy | the maths, and the FIT decoder's sentinels |
| corpus integrity | every FIT file matches its frozen SHA-256, and the privacy gate decodes every FIT position |
| the secret scan | no credential, keystore or database in the tree |
| the privacy scan | no real coordinates, names, notes or device names |

Golden parity and the six-width responsive matrix are implemented gates. `bash scripts/gate.sh` also checks frontend types, voice, tests, scanner self-tests and repository history.

## How CI treats your branch

CI cancels superseded runs for the same branch or pull request. The diff scanner runs on pull requests only; pushes still run the full gate. The signed release workflow is separate and is not cancelled.

## How to supply a credential for a live provider check

Use the host's setup UI or a secret manager that injects credentials into the child process without printing them. The desktop recognizes `STRIDE_GARMIN_KEY` and `GARMIN_API_KEY`; site-specific vault launchers are not public prerequisites.

An injected key is process-scoped. A key accepted through desktop setup is deliberately stored in a private host file, so it does not live only in memory. Android uses Keystore-wrapped storage. See [the security model](SECURITY.md) for these persistence boundaries.

`scripts/scan-secrets.sh` is a backstop, not permission to handle a credential carelessly.

## How the frozen corpus was made

`fixtures/` holds the golden corpus: the FIT samples and the expected readings, extracted from the original implementation and **sanitised**. The dates were already synthetic, so no shift was needed. The coordinates were **replaced wholesale** with a synthetic anchor, not jittered. A fabricated name and a Garmin id were replaced with placeholders.

## Code style

- Format Rust with `cargo fmt`.
- The workspace denies `unwrap`, `expect` and `panic`. These are *clippy* lints, so a plain `cargo build` succeeds.
- CI's `-D warnings` enforces those lints.
- A crate may not override the workspace lint table. A check asserts it.
- Test code opts out with a module-level `#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]`. That is the one sanctioned place.
- `unsafe` is forbidden outside the implemented FFI crate. A check asserts it.
- `stride-core` is **pure**: no I/O, no clock, no randomness. Time is injected. That is what makes the corpus reproducible.
- Every query is parameterised. There is no string-built SQL anywhere.
- Comments explain *why*, not what the code says.

## Writing docs that people read

Long-form docs, release notes, READMEs and durable design notes follow [docs/writing.md](docs/writing.md). The reader skims for about thirty seconds. Your first fifty words must answer what this is, what changes for the reader, and what they must do. Detail lives one labelled step away, in the reader's words. Keep internal vocabulary out of user-facing text. Never change a fact, route, command, number or link to improve prose.

A new or heavily edited document goes through the writing loop (`.bb/workflows/writing-loop.js`): brief, draft, cut, cross-family review. The writer/reviewer pair and the evidence are in [exploration/writing-model-selection.md](exploration/writing-model-selection.md). The loop stages drafts in `/tmp/stride-writing-loop/` and never edits the tracked file.

For a small edit, run `python3 scripts/check_prose.py --strict --audience user <file>` and the checklist in `docs/writing.md`.
