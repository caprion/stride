# Fact-check warnings — frontend/README.md

- Writer: pi / minimax/MiniMax-M4 (medium)
- Checker: pi / minimax/MiniMax-M3.1-Flash (medium)
- Words: 2983 → 3125
- Checker reported: unsupported 0, changed 1, dropped 0
- Kept after quote verification: unsupported 0, changed 1, dropped 0; rejected 0

## Unsupported
None.

## Changed
- **“If your change writes a domain sentence or a domain number in the app, stop: that is §8, and `tests/ownership.test.ts` will fail it.”** — source: “So `tests/ownership.test.ts` scans the app's own source for the shapes a second implementation of the domain would take: a formatter for a domain value, a rounding of one, a `format:` hint in the types, a port of the core's units under another name.”. The source assigns domain *sentences* to the voice lint (`npm --prefix frontend run lint:voice` fails on banned words, direction strings, patterns without a sample size, statements with a hole in them, options naming a vital, and inline banned words), and gives `tests/ownership.test.ts` the narrower job of catching a second implementation of the domain's number rendering (a domain formatter, a rounding, a `format:` hint, a port of the core's units). The draft says ownership.test.ts is the check that will fail a domain sentence, which changes which check this reader should expect to catch the mistake.

## Dropped
None.
