# Fact-check warnings — docs/classifiers-and-measures.md

- Writer: pi / minimax/MiniMax-M4 (medium)
- Checker: pi / minimax/MiniMax-M3.1-Flash (medium)
- Words: 5130 → 5127
- Checker reported: unsupported 0, changed 2, dropped 0
- Kept after quote verification: unsupported 0, changed 2, dropped 0; rejected 0

## Unsupported
None.

## Changed
- **“the thing that blocks every long-range measure”** — source: “Today, a long-range measure would decode every FIT file on every read, and the 64-run decode cache would never help.”. The draft turns a cost that applies to some measures into a universal limit. The source lists only two measures as needing the cache ("needs the per-run facts cache" for cadence by year and split evenness over time), and its own order says the flagship measure over a twelve-week window "fits the decode cache as it stands". A reader deciding what to build next would take the cache as a hard blocker on every long-range measure, which the sources do not say.
- **“the port into the rig is **not built**”** — source: “**That is built.** The plan's week reads the kind of the run that happened on each of its days and sets it against the kind the plan prescribed”. The draft asserts a certainty the sources never state, and asserts it next to its own claim that the plan week's kind comparison is built. The sources list `crates/stride-core/src/classify.rs` under "What has to be built" and as step 1 of "The order", yet also say the plan-week kind reading "is built" — which needs the vocabulary. The draft resolves the source's own tension into a flat "not built", so a reader evaluating the classifier port may conclude the product has no classifier at all, when the sources say the product already reads kinds for the plan week.

## Dropped
None.
