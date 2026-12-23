# Fact-check warnings — docs/checkpoint.md

- Writer: pi / minimax/MiniMax-M4 (medium)
- Checker: pi / minimax/MiniMax-M3.1-Flash (medium)
- Words: 934 → 1224
- Checker reported: unsupported 2, changed 1, dropped 0
- Kept after quote verification: unsupported 2, changed 1, dropped 0; rejected 0

## Unsupported
- **“When a reading cannot be computed, it is named with its reason in `missing`.”** — The source supports the named-with-reason behaviour only for one reading — the repetition decay ("It is in `missing` with the reason, and the rig never approximates it"). It never says that every reading which cannot be computed is reported in `missing`; the draft generalises one case into a rule for all readings.
- **“the checkpoint's model and the voice contract — `crates/stride-core/src/checkpoint.rs`”** — The source places only "the checkpoint's model: the state, the week, the rule, the evidence, the decision and the missing" in checkpoint.rs. The voice contract is mentioned in the source ("the voice contract bans `good` and every other verdict") but no file is ever named as its home, so the reader cannot be told to change it in checkpoint.rs.

## Changed
- **“The decision rule is not in code.”** — source: “it is not in the string catalogue and not in a rule engine: it lives in the **plan's own notes**”. The source is precise about two specific absences (the string catalogue and the rule engine) and points at the plan's notes. The draft's broader "not in code" is not the source's claim, and it reads as if no rule data lives in code — while the same source says the amendment is held to `crates/stride-core/src/method_rules.json`.

## Dropped
None.
