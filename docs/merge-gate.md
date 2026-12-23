# What must pass before your change merges

Six gates, in this order. Each one catches what the one before it cannot.
Nothing merges without all six.

| # | gate | what it catches | who runs it |
|---|---|---|---|
| 1 | `bash scripts/gate.sh` | a broken build, a broken lint, a broken test, a broken corpus, a scanner that stopped working | CI, and every agent locally |
| 2 | `scripts/scan-pr.sh` | a credential, a coordinate, a Garmin profile value, a free-text note, an unexplained dependency or an unprovenanced file **in the change itself** | CI, on every pull request |
| 3 | the contract greps | a route that reintroduces pairing or a QR; string-built SQL; `unsafe` outside the FFI | CI (`scripts/check-contract-greps.sh`) |
| 3b | the history scan | a credential, a coordinate, a name or a note that a commit added and a later commit removed | CI (`scripts/scan-history.sh`) |
| 4 | an independent review | a **reachable** problem the tests do not cover — a wrong number, a wrong rounding, a missing guard, a false claim in a document | a second agent, on a clean clone, with the brief "report, do not fix" |
| 5 | the integrator's own read of the diff | the things a reviewer and a scanner both miss: a design that does not match the plan, an API shape that drifted, a sentence that breaks the voice | the integrator, every time, before approving the merge |
| 6 | the plan | a change that ought to be a plan change | a plan edit travels in the same pull request, or it does not happen |

## Which ones you run, and which ones CI runs

**You run gate 1.** `bash scripts/gate.sh` — locally, before you open or update the pull request.

**CI runs gates 1, 2, 3 and 3b.** Gate 1 again, so a red build never reaches review; gate 2 on every pull request; the contract greps; the history scan.

**A second agent runs gate 4**, on a clean clone.

**The integrator runs gate 5**, every time, before approving the merge.

**Gate 6 is not a run at all.** It is a decision: if your change ought to be a plan change, the plan edit travels in the same pull request, or it does not happen.

## Does your change need more than a passing build?

A green build is necessary, not sufficient. Check each of these against your diff:

- **A frozen contract changes only with the plan.** `docs/contract/*` is frozen after Slice 0. A change to one travels with the matching edit to `PLAN.md` **and** `docs/plan.html`, in the same pull request, and the reason is written down.
- **Schema compatibility is explicit.** An incompatible change needs a documented migration/format decision and matching host tests. Shared database semantics do not make the desktop directory and Android passphrase ZIP interchangeable.
- **API shapes do not drift silently.** Deliberate additions travel with the contract, typed frontend consumers and backend shape tests.
- **No new dependency** without a justification in the pull request description.
- **The voice is linted, not reviewed.** No imperatives, no verdicts, no score. The direction words are a closed set.

## How you get the independent review

The reviewer is given three things: the area, the contract that area must satisfy, and the instruction to report rather than fix.

It gets a **clean clone** — never the builder's worktree — so it reads what the pull request says, not what the builder intended.

A finding must be a real, reachable problem with the path that reaches it. "Could be improved" is not a finding. If an area is clean, the reviewer says so plainly.

## What the scanners look for in your data

Concretely, before a pull request is merged:

1. **Every added line** has been through `scan-pr.sh` — a credential, a coordinate in the plausible band, a Garmin profile value, an email, a phone number or a free-text note fails the build.
2. **Every binary in the corpus** has been decoded and its positions asserted to be within 1° of the synthetic anchor (`crates/stride-testkit`, run by `cargo test`).
3. **Every corpus file** has provenance: where it came from and what was changed, in `fixtures/README.md`. A corpus file changed without that log fails `scan-pr.sh`.
4. **The repository history** carries no personal data — checked on every ref, not just the tip, by `scripts/scan-history.sh`, which walks every commit on every ref and applies the same rules to the lines each commit added. A leak that was added and later removed is exactly what the tree scanners cannot see. This repository was born clean; a regression here is severe, because the previous implementation's public history carried the athlete's real coordinate pair, name and Garmin id.
5. **The build threads never saw the key.** Live development credentials are injected at runtime by a secret manager and not printed. Nothing in the tree, in a fixture, in a test or in a transcript contains it.

## Before you ask for the merge

1. Run `bash scripts/gate.sh` and get it green.
2. Read your own diff for a new dependency, a schema change, an API shape, a contract file — each needs its companion edit, described above.
3. If you touched the plan's intent, put the plan edit in the same pull request.
4. Ask for the independent review, on a clean clone, with the brief "report, do not fix".
5. Hand the pull request to the integrator for their own read of the diff.
