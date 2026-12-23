# Fact-check warnings — docs/merge-gate.md

- Writer: pi / minimax/MiniMax-M4 (medium)
- Checker: pi / minimax/MiniMax-M3.1-Flash (medium)
- Words: 402 → 590
- Checker reported: unsupported 1, changed 1, dropped 0
- Kept after quote verification: unsupported 1, changed 1, dropped 0; rejected 0

## Unsupported
- **“locally, before you open or update the pull request.”** — The source says only who runs gate 1 (CI and every agent locally); it gives no timing for the local run, so the 'before you open or update the pull request' condition is not supported by the sources.

## Changed
- **“**You run gate 1.**”** — source: “CI, and every agent locally”. The source assigns gate 1 to CI and to agents running it locally; it does not state that the reader (a contributor or agent about to merge) is the one who must run it, so the draft widens the obligation.

## Dropped
None.
