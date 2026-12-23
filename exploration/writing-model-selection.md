# Writing model selection — writer and reviewer pair

The pair used by `.bb/workflows/writing-loop.js`, with the screening
evidence. The method follows the `model-eval` skill: screen candidates on
the same input, measure against the rules, read the drafts, and choose a
pair that does not let one model mark its own homework.

## Constraint on this host (2026-12-23)

The accessible model family for this work is **MiniMax**, through the `pi`
provider. The other routes were not available:

- `claude-code` (Fable 5.2): `Not logged in · Please run /login`.
- DeepSeek routes through `pi`: `402 Insufficient Balance` during the first
  document run; not used further.
- `acp-grok`: not installed.

Reachable MiniMax models (all `pi`): `minimax/MiniMax-M2.7`,
`minimax/MiniMax-M2.7-highspeed`, `minimax/MiniMax-M3`,
`minimax/MiniMax-M3.1-Flash`, `minimax/MiniMax-M4`,
`minimax/MiniMax-M4-Highspeed`.

With one family available, the different-family rule cannot be met by
provider. The substitute is a **different model generation** reviewing the
draft, and an empirical check that the reviewer catches the writer's
defects. If another family becomes reachable, restore the cross-family
default.

## Writer screen

Input: `docs/release-notes-v2.0.0.md`, fixed reader brief, draft plus a
10–20% cut, staged only.

| candidate | words | mean sentence | max | result |
|---|---|---|---|---|
| `MiniMax-M3.1-Flash` (medium) | 984 | 10.4 | 28 | readable lift over the original, but kept the dense/internal phrasing ("compression reading", "steady measure", "Absence is still not zero"); 984 words, over the 650 budget |
| `MiniMax-M4` (high) | ~800 | ~11 | ~25 | clear "Before you install / Your data / What is new / Known limits / Details" structure; opening answers what this is and that it installs over 1.1.0; some internal vocabulary remained ("core", "screens", "shape"), which the loop's review stage blocks |
| `MiniMax-M3` (high) | — | — | — | did not return within the screen window after writing its draft; stopped and excluded |
| other families | — | — | — | unavailable or out of balance (above) |

## Reviewer evidence

`MiniMax-M3.1-Flash` reviewed the original release note against the same
brief. It returned `revise` and caught:

- banned terms: `the athlete` ×7, `own` ×17, `the core`, `the store`,
  `the surface`, `shape`, `lens`;
- long sentences: 13 over 25 words, max 42;
- slogan and internal bold leads (`Absence is still not zero`, `The
  compression reading`), the missing answer-first opening, and the missing
  detail destination.

It was verbose, and before the prompt was tightened it demanded content the
original never had (an export route, a download command, an APK filename).
The loop's review prompt now says explicitly that content the original
never had is non-blocking, and that a fact restated in reader language is
preserved. A dedicated MiniMax-M4 reviewer screen was not completed; the
M3.1-Flash reviewer is the measured candidate.

## Decision

**Writer: `pi` / `minimax/MiniMax-M4` / medium.**
The best-structured draft of the reachable models and faithful to the
original's facts. Medium reasoning keeps the three writer calls (brief,
draft, cut) fast enough for a document pipeline; the loop's cut and review
stages do the tightening.

**Reviewer: `pi` / `minimax/MiniMax-M3.1-Flash` / medium.**
A different MiniMax generation from the writer. It already demonstrated
that it catches the hard-rule failures on the original note, and the
prompt now bounds it to the original's facts. It is also the cheaper of
the two, which suits a reviewer that runs once per document (twice when
blocking).

**If the reviewer proves lenient in the document run**, swap the pair:
writer `MiniMax-M3.1-Flash`, reviewer `MiniMax-M4`. Both directions stay
within the accessible family.

## Pilot result (document run)

Pair for both runs: writer `pi` / `minimax/MiniMax-M4` (medium); reviewer
`pi` / `minimax/MiniMax-M3.1-Flash` (medium).

### Rewrite run: 14 documents

64 agent calls, no failed calls until the last re-review. Eleven of 14
documents passed the first review. Three were blocked and revised:

- `docs/release-notes-v2.0.0.md` — 3 blocking (internal jargon: "core",
  "shape", "lens") → revise → 1 blocking (lost the refusal clause) →
  revise → pass (0 blocking, 5 non-blocking).
- `docs/checkpoint.md` — 1 blocking (a duplicated reference table) →
  revise → pass.
- `frontend/README.md` — 3 blocking (fixture count 15 vs 17, duplicated
  token commands, a route table changed to add `/rig` and `/health`) →
  revised, and its re-review failed with `429 rate_limit`. The follow-up
  re-review after the limit reset returned revise with 2 blocking (two
  sentences duplicated between the main text and reference sections); the
  follow-up was not re-revised.

Words: 13,275 → 13,232 across the 14 docs (−0.3%). Eight shrank, six grew.
Biggest growth: `SECURITY.md` 434 → 682 (+57%), `CONTRIBUTING.md` 813 →
975 (+20%). Biggest cuts: `desktop/ASSET-BUNDLE.md` 131 → 113 (−14%),
`fixtures/README.md` 738 → 663 (−10%). The release note went 1,132 →
1,052 (−7%) against a 620-word brief.

Reviewer behaviour on the passed docs: 3–7 non-blocking findings each and
`lostContent` on 12 of 14. It flagged an added sentence in `SECURITY.md`
("Garmin sync sends your activity data to Garmin") as **non-blocking**;
we removed it by hand. It did verify concrete repo facts (fixture counts,
routes, the schema) and caught them when the writer got them wrong.

Rewrites were applied to the working tree with three manual fixes:
`SECURITY.md` (removed the added fact), `docs/release-notes-v2.0.0.md`
(removed an invented clause, "a day that has passed is a fact, not a
plan"), and `CONTRIBUTING.md` ("cross-family review" → "a review by a
different model").

### Audit run: 15 documents, findings only

`docs/judgement.md`, `docs/classifiers-and-measures.md`,
`docs/garmin-api-capabilities.md`, `docs/product-brief.md` and the four frozen
contracts ran in audit mode, as did `PLAN.md` and the six historical
release notes. Fourteen reviews returned; all said `revise`, with 1–12
blocking findings each (full list in
`exploration/writing-loop-results/audit/`). `docs/contract/core-contract.md`
did not return: its review hung twice in repo-verification loops and was
stopped. No audit document was rewritten.

### Where the evidence is

- `exploration/writing-loop-results/README.md` and `index.md` — the index.
- `exploration/writing-loop-results/pairs/` — blind original/loop pairs,
  key in `pairs/key.json`.
- `exploration/writing-loop-results/reviews/` — every reviewer stage JSON.
- `exploration/writing-loop-results/audit/` — audit originals, briefs and
  findings.

### Discarded run

The first document run on this host used the then-default DeepSeek writer
and GPT reviewer; it is discarded: the DeepSeek route ran out of balance
mid-run (10 `Insufficient Balance` failures, 68 succeeded, 10 finals) and
the pair is outside the accessible family.

## Update: single-draft harness (2026-12-23)

Sumit's blind review (in `~/readerloop-handoff/experiments/2026-12-23-office-full-vs-thin.md`) found the
single draft beat the multi-pass loop in 10 of 12 pairs (office 7 of 8, Stride 3 of 4). Counting every
pair where a layer was added on top of one draft, the plain draft won 13 of 17, tied 2, lost 2.
`.bb/workflows/writing-loop.js` was rebuilt to
match readerloop: one draft from a 2–3 sentence reader contract, the reader's questions and the full source
(writer `pi` / `minimax/MiniMax-M4`, medium); a fact check by `pi` / `minimax/MiniMax-M3.1-Flash`
(medium) given sources and draft inline with no repo tools; quotes verified by code against both; optional
repair off by default and limited to verified unsupported or changed facts. No brief, cut or restructure
stages.

Run on the 14 Stride docs: 4 workflow batches, 28 model calls, 0 failed. All 14 drafts written to the
working tree; warnings in `exploration/writing-single/<slug>.md`; the old loop's SECURITY version kept at
`exploration/writing-single/SECURITY.loop.md`.

- Words: 13,275 → 15,365 (+15.7%); all 14 drafts grew.
- Warnings after quote verification: 10 unsupported, 6 changed, 0 dropped. Code rejected 3 checker
  findings (1 changed, 2 dropped) whose quote did not verify or was already in the draft. Repairs were off.
- Blind results before the rebuild: loop beat the originals 3/4; a single draft (gpt-5.3-codex) beat the
  loop 3/4; across office and Stride, the single draft beat the multi-pass loop in 10 of 12 pairs
  (office 7 of 8, Stride 3 of 4); across every layer added on top of one draft, the plain draft won
  13 of 17, tied 2, lost 2.
