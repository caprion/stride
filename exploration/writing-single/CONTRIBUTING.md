# Fact-check warnings — CONTRIBUTING.md

- Writer: pi / minimax/MiniMax-M4 (medium)
- Checker: pi / minimax/MiniMax-M3.1-Flash (medium)
- Words: 813 → 918
- Checker reported: unsupported 0, changed 1, dropped 0
- Kept after quote verification: unsupported 0, changed 1, dropped 0; rejected 0

## Unsupported
None.

## Changed
- **“Run it before you open or update the pull request — it is the same list CI runs, so a failure you see there is the failure CI will report.”** — source: “`bash scripts/gate.sh` is the authoritative local/CI list; it also checks frontend types, voice, tests, scanner self-tests and repository history.”. The source says gate.sh is the authoritative local/CI list, but it does not claim that a local failure and the CI-reported failure are always the same; the draft states that equivalence as certainty, which changes how the reader should read a local failure (a local-only failure is still possible, e.g. environment-dependent steps).

## Dropped
None.
