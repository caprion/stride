# Fact-check warnings — docs/garmin-api-capabilities.md

- Writer: pi / minimax/MiniMax-M4 (medium)
- Checker: pi / minimax/MiniMax-M3.1-Flash (medium)
- Words: 1015 → 1091
- Checker reported: unsupported 1, changed 1, dropped 0
- Kept after quote verification: unsupported 1, changed 1, dropped 0; rejected 0

## Unsupported
- **“No, Garmin cannot give you next week's scheduled workouts, a training plan or a readiness score.”** — The sources only state that the 26-route specification contains no scheduled-workout calendar, no future-plan endpoint and no standalone training-readiness or training-status endpoint — an absence of endpoints, not an inability to supply such things. The same sources state that Garmin's own body-battery and stress data (Garmin's recovery-context estimates, already pulled and stored) exist, and that Stride's `/plan/week` does produce a plan from its local plan engine (imported/prescribed, typed, or inferred baseline). The flat 'cannot' therefore overstates what the sources say.

## Changed
- **“**A partial scan can delete local history.**”** — source: “the activity listing loop can exit after spending its download budget, without setting `stopped`. The subsequent `stopped.is_none()` deletion guard can then treat unseen stored activities as absent upstream.”. The source states the mechanism (the guard can treat unseen stored activities as absent upstream) and adds the caveat that neither a partial scan nor a provider pagination cap proves deletion. The draft headline asserts deletion as the outcome, which is a stronger claim than the source's conditional wording; the body of the draft still carries the correct conditional, so the headline overstates it.

## Dropped
None.
