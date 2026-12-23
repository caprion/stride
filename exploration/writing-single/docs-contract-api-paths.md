# Fact-check warnings — docs/contract/api-paths.md

- Writer: pi / minimax/MiniMax-M4 (medium)
- Checker: pi / minimax/MiniMax-M3.1-Flash (medium)
- Words: 12206 → 13062
- Checker reported: unsupported 1, changed 1, dropped 0
- Kept after quote verification: unsupported 1, changed 1, dropped 0; rejected 0

## Unsupported
- **“The table above is reproduced as the frozen file records it; the `window`, `comparison`, `distance`, `duration`, `sessions`, `zones.*`, `distances`, `profile`, `weekday[]`, `daytime[]` and `months[]` · `years[]` rows are the window-shaped fields the rolling view also carries.”** — The source does not record the heatmap's field rows in that arrangement: it records the `window`…`months[]` · `years[]` rows under "The heatmap", but records `runs`, `more_runs`, `cell_size`, `cells`, `extent` and `unavailable` as a separate block stranded after "The streaks" section, and the draft moves and reorders them into one table while asserting the table is "reproduced as the frozen file records it". The provenance claim is not what the source shows, and it hides that these two blocks were recorded apart from each other.

## Changed
- **“Where a route does carry a band, it is a **band the athlete's own model or the method's own rule printed**, stated beside the measured value, never a judgement of the athlete.”** — source: “The band of the ratio is named as a **range** — `0.8 to 1.3` — and the scenario says what it assumes: a complete rest day, the Banister coefficient, the zone model the maximum heart rate came from and the day it was read, and the two windows.”. The draft narrows the kinds of band to two, but the sources carry bands that are neither the athlete's own model nor a method's rule: the training load's scenario band is the ratio band derived from the load's own arithmetic, and `/physiology/vitals` carries a `band` per vital that the core renders as the vitals' own direction. The draft's own bullet list of routes with bands is therefore incomplete, and the claim that every band comes from one of those two sources changes what the reader expects a band to be.

## Dropped
None.
