# Fact-check warnings — desktop/ASSET-BUNDLE.md

- Writer: pi / minimax/MiniMax-M4 (medium)
- Checker: pi / minimax/MiniMax-M3.1-Flash (medium)
- Words: 131 → 224
- Checker reported: unsupported 1, changed 0, dropped 0
- Kept after quote verification: unsupported 1, changed 0, dropped 0; rejected 0

## Unsupported
- **“confirm a checkout with `frontend/dist/` present is the one that was exercised”** — The sources say only that a developer checkout with `frontend/dist/` present uses that bundle instead, and that a clean checkout uses the committed files. They say nothing about which checkout was 'exercised' when reviewing a change, and they make the opposite point: a checkout with `frontend/dist/` present never exercises `desktop/assets/` at all, so this advice points the reader at the wrong tree. A review must be done against a clean checkout or against a fresh build of `frontend/` for the tree.

## Changed
None.

## Dropped
None.
