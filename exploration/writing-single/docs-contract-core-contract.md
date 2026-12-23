# Fact-check warnings — docs/contract/core-contract.md

- Writer: pi / minimax/MiniMax-M4 (medium)
- Checker: pi / minimax/MiniMax-M3.1-Flash (medium)
- Words: 2414 → 2737
- Checker reported: unsupported 0, changed 2, dropped 0
- Kept after quote verification: unsupported 0, changed 2, dropped 0; rejected 0

## Unsupported
None.

## Changed
- **“**Who owns the sentences and the rounding.** The core — `stride-core` renders, `units.rs` rounds (§8).”** — source: “## 8. One owner for the sentences and the rounding”. The draft renumbered sections (the ownership section moved from source §8 to draft §6), but this pointer still says §8, which in the draft is 'Expected differences vs the frozen corpus'. A reader following it lands on the corpus section, not on the ownership rules the sentence promises. It should point at §6.
- **“The dropped fields and the verdict vocabulary still in the frozen corpus (§6).”** — source: “## 6. Expected differences vs the frozen corpus”. Same renumbering error: the frozen-corpus expected differences are source §6 but draft §8. §6 in the draft is the ownership section, so the pointer sends the reader to the wrong section for the 'what is expected rather than a failure' question. It should point at §8.

## Dropped
None.
