# Fact-check warnings — SECURITY.md

- Writer: pi / minimax/MiniMax-M4 (medium)
- Checker: pi / minimax/MiniMax-M3.1-Flash (medium)
- Words: 434 → 660
- Checker reported: unsupported 1, changed 0, dropped 0
- Kept after quote verification: unsupported 1, changed 0, dropped 0; rejected 0

## Unsupported
- **“Nothing in the app reads them back to you or to a caller.”** — The sources only guarantee that the Garmin key and the database key are never returned by an endpoint or API and are never logged ("It never enters the WebView, never enters the database, and is never returned by an endpoint"; "Neither key is returned by an API or logged"). They say nothing about whether app code can read the keys at all — the app necessarily uses the Garmin key to authenticate against Garmin — so this sentence states a guarantee the sources do not support and is stronger than "not returned by an endpoint".

## Changed
None.

## Dropped
None.
