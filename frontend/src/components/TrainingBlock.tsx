/**
 * The training block a day carries: the gym work or the plyometric work.
 *
 * **The app adds no words of its own here.** The block's name, its kind,
 * its guidance and its movements are the athlete's own, resolved by the
 * core against the athlete's own blocks; the app draws them and gives
 * them a place to sit.
 *
 * A day with no block shows nothing: the section is absent rather than
 * empty. A block the rig does not hold says so, in the rig's own words.
 */

import type { PlanTraining } from '../lib/types'

export function TrainingBlock({ training }: { training: PlanTraining | null | undefined }) {
  if (!training) return null
  const missing = training.missing
  return (
    <div className="mt-1" data-testid="plan-training">
      {missing ? (
        <p className="text-[12px] text-ink-muted">{missing}</p>
      ) : (
        <>
          <p className="text-[12.5px] text-ink-soft">
            {training.name}
            {training.kind ? <span className="text-ink-faint"> · {training.kind}</span> : null}
            {training.minutes !== null ? (
              <span className="text-ink-faint"> · {training.minutes} min</span>
            ) : null}
            {training.when ? (
              <span className="text-ink-faint"> · {training.when}</span>
            ) : null}
          </p>
          {training.guidance ? (
            <p className="text-[12px] text-ink-muted">{training.guidance}</p>
          ) : null}
          {training.exercises.length > 0 ? (
            <ul className="mt-0.5 space-y-0.5">
              {training.exercises.map((exercise) => (
                <li key={exercise.line} className="text-[12px] text-ink-muted">
                  {exercise.line}
                </li>
              ))}
            </ul>
          ) : null}
          {training.placement ? (
            <p className="mt-0.5 text-[12px] text-ink-faint">{training.placement}</p>
          ) : null}
        </>
      )}
    </div>
  )
}
