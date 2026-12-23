# Fact-check warnings — docs/release-notes-v0.11.0.md

- Writer: pi / minimax/MiniMax-M4 (medium)
- Checker: pi / minimax/MiniMax-M3.1-Flash (medium)
- Words: 1011 → 1007
- Checker reported: unsupported 0, changed 2, dropped 0
- Kept after quote verification: unsupported 0, changed 2, dropped 0; rejected 0

## Unsupported
None.

## Changed
- **“as the frozen contract always required”** — source: “The frozen contract said "symmetric for over and under"; the code only ever rendered the overshoot, and the template for the other half sat unused in the catalogue.”. The source says the frozen contract stated the symmetry; the draft upgrades that into a requirement the contract always imposed, which is a stronger and unsupported certainty about the contract's history.
- **“it fetches the FIT files the old version never kept, and the app re-derives everything else from them”** — source: “`activity_stream`, `activity_lap`, `hr_zone`, `run_fingerprint`, `activity_fact` | **not carried** — these are all derived from the FIT, and the FIT is the source of truth. The app re-derives them.”. The source re-derives only the FIT-derived tables from the fetched files; the old plan and daily-physiology rows are carried across, not re-derived, so "everything else" overstates what is reconstructed from the FIT and could mislead a reader deciding whether their history will exist.

## Dropped
None.
