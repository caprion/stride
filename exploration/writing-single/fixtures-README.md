# Fact-check warnings — fixtures/README.md

- Writer: pi / minimax/MiniMax-M4 (medium)
- Checker: pi / minimax/MiniMax-M3.1-Flash (medium)
- Words: 738 → 1002
- Checker reported: unsupported 1, changed 0, dropped 0
- Kept after quote verification: unsupported 1, changed 0, dropped 0; rejected 0

## Unsupported
- **“Name a new case so it does not sort first, or accept that `stride-api/api_golden.json` must be re-recorded deliberately.”** — The sources never offer re-recording `stride-api/api_golden.json` as an action a contributor can take: the old repo's recording tooling (`record_*.py`) was explicitly not copied, only a maintainer with the private parity oracle can repeat the historical re-extraction, and the sources say the API golden's recorded rows are numbered in seed order and that accepted goldens must never be overwritten to make tests pass. The draft offers the reader a path the sources do not support.

## Changed
None.

## Dropped
None.
