/**
 * The training block a day carries: the gym work and the plyometric work.
 *
 * The rules the test holds to:
 *
 *   - **the block is drawn as the answer carries it** — the name, the
 *     kind, the length, the timing and the movements are the core's, and
 *     the app adds no words of its own;
 *   - **a day with no block draws nothing** — the section is absent, not
 *     empty;
 *   - **a block the rig does not hold says so**, in the rig's own words.
 */

import { screen } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { api } from '../src/lib/api'
import type { PlanBlock, PlanBlockWeek, PlanSession, PlanTraining } from '../src/lib/types'
import { renderApp } from './helpers'

afterEach(() => vi.restoreAllMocks())

/** The training block, as the api carries it. */
function training(over: Partial<PlanTraining> = {}): PlanTraining {
  return {
    id: 'legs',
    name: 'Legs',
    kind: 'gym',
    day: 'hard',
    minutes: 35,
    when: 'after the run',
    guidance: 'the hinge first and the calves last — five movements in about thirty-five minutes.',
    exercises: [
      { name: 'Deadlift', sets: 3, reps: '5', load: 'RPE 7', line: 'Deadlift — 3 × 5, RPE 7' },
      { name: 'Calf raise', sets: 3, reps: '15', load: 'RPE 8', line: 'Calf raise — 3 × 15, RPE 8' },
    ],
    placement: 'Legs is on a hard day, as the athlete’s own rule places it',
    missing: null,
    ...over,
  }
}

/** A session, as the api carries it. */
function session(over: Partial<PlanSession> & { date: string }): PlanSession {
  return {
    session_type: 'quality',
    title: 'Quality session',
    sentence: `${over.date} — 8 km · quality`,
    target: { text: '8 km', raw: 8000 },
    actual: null,
    run_kind: null,
    kind_comparison: null,
    status: 'planned',
    source: 'prescribed',
    shape: null,
    training: null,
    ...over,
  }
}

/** A week of the block, as the api carries it. */
function week(sessions: PlanSession[]): PlanBlockWeek {
  return {
    week: 1,
    week_start: '2026-05-11',
    week_end: '2026-05-17',
    state: 'current',
    phase: null,
    race: false,
    target: { text: '30 km', raw: 30_000 },
    counts: { done: 0, planned: sessions.length, not_done: 0 },
    sessions,
  }
}

/** The block: one week, one session. */
const BLOCK: PlanBlock = {
  block: {
    name: 'the 10K block',
    source: 'prescribed',
    start_date: '2026-05-11',
    end_date: '2026-05-17',
    goal: null,
    session_count: 1,
    is_baseline: false,
  },
  today: '2026-05-12',
  race: null,
  race_unavailable: 'no race of yours falls inside this block',
  generated_at: '2026-05-12T06:30:00Z',
  weeks: [week([session({ date: '2026-05-12', training: training() })])],
}

describe('the training block', () => {
  it('draws the block, its timing and its movements', async () => {
    vi.spyOn(api, 'planBlock').mockResolvedValue(BLOCK)
    renderApp('/plan/block')

    const section = await screen.findByTestId('plan-training')
    expect(section.textContent).toContain('Legs')
    expect(section.textContent).toContain('gym')
    expect(section.textContent).toContain('35 min')
    expect(section.textContent).toContain('after the run')
    expect(section.textContent).toContain('Deadlift — 3 × 5, RPE 7')
    expect(section.textContent).toContain('Calf raise — 3 × 15, RPE 8')
  })

  it('draws nothing on a day with no block', async () => {
    vi.spyOn(api, 'planBlock').mockResolvedValue({
      ...BLOCK,
      weeks: [week([session({ date: '2026-05-12', training: null })])],
    })
    const { container } = renderApp('/plan/block')

    await screen.findByTestId('plan-block-head')
    expect(container.querySelector('[data-testid="plan-training"]')).toBeNull()
  })

  it('says so when the rig holds no block by that name', async () => {
    vi.spyOn(api, 'planBlock').mockResolvedValue({
      ...BLOCK,
      weeks: [
        week([
          session({
            date: '2026-05-12',
            training: training({
              id: 'the-athlete-never-wrote-this',
              name: null,
              kind: null,
              day: null,
              minutes: null,
              when: null,
              guidance: null,
              exercises: [],
              placement: null,
              missing: 'the rig holds no block called the-athlete-never-wrote-this',
            }),
          }),
        ]),
      ],
    })
    renderApp('/plan/block')

    const section = await screen.findByTestId('plan-training')
    expect(section.textContent).toContain('the rig holds no block called')
    expect(section.textContent).not.toContain('Deadlift')
  })
})
