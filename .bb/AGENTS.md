# Instructions for agents working on this repository

This file is read by bb for every thread whose workspace is this
checkout. `CONTRIBUTING.md` is the authority; this is the part of it that
an agent working here most often gets wrong.

## Read first

`CONTRIBUTING.md` has the reasoning behind every rule below. Do not skip
it — most of the rules here exist because the obvious alternative was
tried and cost more than it saved.

## Writing

- Before writing or rewriting a user-facing document, release note,
  README or durable design note, read `docs/writing.md` (and
  `CONTRIBUTING.md`). The rule is selection plus recoverability, not
  brevity: the reader skims for about thirty seconds; detail goes one
  labelled step away in the reader's words.
- Long-form docs use the writing loop (`.bb/workflows/writing-loop.js`):
  one draft from a short reader contract and the reader's questions, then
  a different-model fact check whose verified warnings are a report, not
  an automatic rewrite. `docs/writing.md` has the rules; read it before
  writing or rewriting docs, release notes, READMEs or design notes.
- User-facing text uses "you" and the app's words. Do not write
  "the athlete", "the core", "the store", "the surface" or the tic "own".
  Internal design notes may use the repository's vocabulary; frozen
  contracts under `docs/contract/` are audited, never rewritten.
- Do not change a fact, route, command, number or link to improve prose.

## Building

- **The gate is one command, and it is the same command everywhere.**
  `bash scripts/gate.sh` is what a human runs and what CI runs
  (`ci.yml` calls the same script). If a check is added, it goes in that
  script and it runs in both places. Never add a check only to CI.
- **One target directory per checkout. Do not share it.** Cargo's
  fingerprint is keyed by package id, so two worktrees of the same crate
  in one `target/` make one worktree's build link the other's `.rlib`,
  and the failure names a function the current worktree does have. A
  lock does not fix it: the lock serialises the builds, not the
  artefacts.
- **Do not set `CARGO_TARGET_DIR` by hand.** The `~/bin/cargo` shim
  routes each checkout to its own target directory and takes one of the
  host's shared build slots for you. Setting the variable yourself
  overrides the shim and puts you back in the shared-tree failure.
- **Build and test only the crate you changed.** `cargo check -p
  stride-api` while working; `bash scripts/gate.sh` once, before you
  open or update a pull request. `cargo test --workspace` after every
  edit is not the gate, it is just slow.
- **The Android build reads `STRIDE_CARGO_TARGET_DIR`.** It must name
  the same directory cargo writes into, or the APK copies a shared
  object that is not there. The shim exports it, so the normal path
  needs nothing; a manual `-PstrideTargetDir=…` must match it.

## The bundle the rig carries

`desktop/assets/` is the bundle the rig embeds, and it must be the build
of `frontend/` in this tree. A bundle one commit behind is a rig serving
an app that is not the one in the source.

```bash
./scripts/sync-desktop-bundle.sh      # write what frontend/ builds
bash scripts/check-desktop-bundle.sh  # prove they agree
```

`scripts/gate.sh` runs the check. If it fails, the fix is to rebuild and
commit the bundle — never to edit `desktop/assets/` by hand.

## Delivering

- **Stage only what you changed.** Never `git add -A` and never
  `git add .`. A worktree's build cache is made in the working tree
  with a relative path, and a blanket add sweeps ten thousand build
  files into the repository. The name pattern is ignored so it cannot
  happen again.
- **Write the reason, not just the change.** The subject line says what
  changed; the body says why, and what was decided. A future reader
  needs to know why, or they will undo it.
- **Never write a secret, a personal datum, or a real person's name into
  the tree.** A live provider check needs explicitly supplied
  credentials — never a key copied into source, `.env`, tests, shell
  commands, logs or an agent transcript. The pull-request scanner also
  fails a change that adds a binary blob outside the corpus; `gradlew` is
  a shell script for that reason.

## Tests

- **Do not edit an expectation to make a test pass.** If a number is
  wrong, the *code* is wrong — unless the change is a deliberate
  contract change, which needs the plan updated in the same pull
  request.
- **Do not delete a fixture** because it is inconvenient. A fixture that
  no longer holds is a fixture that documents a behaviour nobody wants
  to lose.
- **Do not add real data.** `fixtures/` holds the golden corpus, and it
  is synthetic on purpose: the dates, the coordinates and the names are
  all placeholders. Never a real route, a real name, a real note, a real
  device name. The privacy scan fails the build if a tracked file holds
  anything that looks like real personal data.
- Use small synthetic fixtures in tests. A copy of the live dataset is
  an explicit integration check, not a prerequisite for each agent.

## Where this checkout is on the host

`~/stride-v2` is the **production checkout**. It is the working tree the
rig is built from and the tree the release pipeline reads.

Other checkouts of this repository exist as git worktrees, and the
production checkout is not the only one — so two agents in two
checkouts are two owners of two trees, and that is fine. Two agents in
*this* tree are two owners of one tree, and that is not fine. If you are
working in parallel with another agent, use a worktree.
