# Writing-loop results — Stride docs

Everything the MiniMax-pair loop produced, kept beside the source.
The loop was `.bb/workflows/writing-loop.js`: writer `pi` / `minimax/MiniMax-M4`
(medium); reviewer `pi` / `minimax/MiniMax-M3.1-Flash` (medium).

## How to read the pairs

- `pairs/<nn>-<slug>/A.md` and `B.md` are the original from git `HEAD` and
  the loop output, in an order fixed by a hash. The mapping is in
  `pairs/key.json` — read the pair first, then unblind.
- `reviews/<slug>.json` holds every reviewer stage for that document:
  reader answers, blocking issues, non-blocking issues, fact issues and
  lost content. For docs with revisions there is one entry per review.
- `audit/<slug>/` holds audit-mode results for docs that were not
  rewritten: the original, the brief where saved, and the reviewer
  findings. Audit docs have no pair.

## Rewrite docs (applied to the working tree)

| Doc | Words before → after | Review stages | Final verdict | Final blockers | Pair |
|---|---:|---|---|---:|---|
| `README.md` | 922 → 959 | review | pass | 0 | `pairs/1-README-md/` |
| `SUPPORT.md` | 458 → 416 | review | pass | 0 | `pairs/2-SUPPORT-md/` |
| `SECURITY.md` | 434 → 682 | review | pass | 0 | `pairs/3-SECURITY-md/` |
| `CONTRIBUTING.md` | 813 → 975 | review | pass | 0 | `pairs/4-CONTRIBUTING-md/` |
| `docs/media/README.md` | 316 → 298 | review | pass | 0 | `pairs/5-docs-media-README-md/` |
| `docs/merge-gate.md` | 402 → 428 | review | pass | 0 | `pairs/6-docs-merge-gate-md/` |
| `docs/release-notes-v2.0.0.md` | 1132 → 1052 | review, re-review, re-review2 | pass | 0 | `pairs/7-docs-release-notes-v2-0-0-md/` |
| `docs/checkpoint.md` | 934 → 966 | review, re-review | pass | 0 | `pairs/8-docs-checkpoint-md/` |
| `android/README.md` | 2050 → 1939 | review | pass | 0 | `pairs/9-android-README-md/` |
| `desktop/README.md` | 1329 → 1227 | review | pass | 0 | `pairs/10-desktop-README-md/` |
| `desktop/ASSET-BUNDLE.md` | 131 → 113 | review | pass | 0 | `pairs/11-desktop-ASSET-BUNDLE-md/` |
| `frontend/README.md` | 2983 → 2868 | review, re-review (429 failed), re-review-followup (revise, 2 blocking) | revise | 2 | `pairs/12-frontend-README-md/` |
| `fixtures/README.md` | 738 → 663 | review | pass | 0 | `pairs/13-fixtures-README-md/` |
| `android/app/src/main/rust/stride-ffi/README.md` | 633 → 646 | review | pass | 0 | `pairs/14-android-app-src-main-rust-stride-ffi-README-md/` |

## Audit docs (not rewritten)

| Doc | Words | Reviewer verdict | Blocking findings | Non-blocking | Folder |
|---|---:|---|---:|---:|---|
| `PLAN.md` | 37135 | revise | 7 | 8 | `audit/PLAN-md/` |
| `docs/classifiers-and-measures.md` | 5130 | revise | 8 | 7 | `audit/docs-classifiers-and-measures-md/` |
| `docs/contract/README.md` | 314 | revise | 3 | 6 | `audit/docs-contract-README-md/` |
| `docs/contract/api-paths.md` | 12206 | revise | 9 | 7 | `audit/docs-contract-api-paths-md/` |
| `docs/contract/voice.md` | 882 | revise | 9 | 8 | `audit/docs-contract-voice-md/` |
| `docs/garmin-api-capabilities.md` | 1015 | revise | 7 | 8 | `audit/docs-garmin-api-capabilities-md/` |
| `docs/judgement.md` | 1947 | revise | 7 | 6 | `audit/docs-judgement-md/` |
| `docs/product-brief.md` | 5276 | revise | 9 | 8 | `audit/docs-product-brief-md/` |
| `docs/release-notes-v0.11.0.md` | 1011 | revise | 12 | 11 | `audit/docs-release-notes-v0-11-0-md/` |
| `docs/release-notes-v0.12.0-rc.1.md` | 343 | revise | 8 | 8 | `audit/docs-release-notes-v0-12-0-rc-1-md/` |
| `docs/release-notes-v0.12.0-rc.2.md` | 543 | revise | 4 | 10 | `audit/docs-release-notes-v0-12-0-rc-2-md/` |
| `docs/release-notes-v0.12.0-rc.3.md` | 515 | revise | 9 | 10 | `audit/docs-release-notes-v0-12-0-rc-3-md/` |
| `docs/release-notes-v1.0.0.md` | 346 | revise | 1 | 9 | `audit/docs-release-notes-v1-0-0-md/` |
| `docs/release-notes-v1.1.0.md` | 1549 | revise | 8 | 4 | `audit/docs-release-notes-v1-1-0-md/` |
| `docs/contract/core-contract.md` | — | review incomplete | — | — | — |

## Excluded from the loop

- `exploration/*.md`: research archive, not product docs.
- `CODE_OF_CONDUCT.md`: standard Contributor Covenant text.
- Font `README.md` files: asset provenance notes, copies of one another.
- `PLAN.md` ran in audit mode only; it is the plan of record.
- Historical release notes ran in audit mode only; their files are
  the published record and were not rewritten.
