/**
 * The whole plan: every week of the block in force, on one surface.
 *
 * The rules the test holds to:
 *
 *   - **this week first**, then the weeks of the block in the block's own
 *     order, so the race week is at the end of the list;
 *   - **the plan is the intent, the week is the fact** — a session is
 *     done, planned or not done, and nothing else;
 *   - **the core owns every word and every number** — the session's
 *     sentence, the target, the actual and the kind comparison are drawn
 *     as they arrive;
 *   - **a missing value is named, with its reason** — the block with no
 *     race says why.
 */

import { screen } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { api } from '../src/lib/api'
import type { PlanBlock, PlanBlockWeek, PlanSession } from '../src/lib/types'
import { renderApp } from './helpers'

afterEach(() => vi.restoreAllMocks())

/** A day of a week, as the api carries it. */
function session(over: Partial<PlanSession> & { date: string }): PlanSession {
  return {
    session_type: 'easy',
    title: 'Easy run',
    sentence: `${over.date} — 8 km · easy`,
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
function week(over: Partial<PlanBlockWeek> & { week_start: string; week_end: string }): PlanBlockWeek {
  return {
    week: 1,
    state: 'future',
    phase: null,
    target: { text: '46 km', raw: 46_000 },
    counts: { done: 0, planned: 7, not_done: 0 },
    race: false,
    sessions: [],
    ...over,
  }
}

/** The block: a week that is over, the week the athlete is in, and two to come. */
const BLOCK: PlanBlock = {
  block: {
    name: 'the 10K block',
    source: 'prescribed',
    start_date: '2026-05-04',
    end_date: '2026-05-24',
    goal: null,
    session_count: 21,
    is_baseline: false,
  },
  today: '2026-05-12',
  race: { date: '2026-05-24', label: '10K', distance: { text: '10 km', raw: 10_000 } },
  race_unavailable: null,
  generated_at: '2026-05-12T06:30:00Z',
  weeks: [
    week({
      week: 1,
      week_start: '2026-05-04',
      week_end: '2026-05-10',
      state: 'past',
      target: { text: '24 km', raw: 24_000 },
      counts: { done: 1, planned: 0, not_done: 2 },
      sessions: [
        session({
          date: '2026-05-04',
          status: 'done',
          actual: { text: '7.5 km', raw: 7500 },
          run_kind: 'a long run',
          kind_comparison: 'a long run — a different kind from the planned session',
        }),
        session({ date: '2026-05-06', status: 'not_done' }),
      ],
    }),
    week({
      week: 2,
      week_start: '2026-05-11',
      week_end: '2026-05-17',
      state: 'current',
      target: { text: '39 km', raw: 39_000 },
      counts: { done: 0, planned: 2, not_done: 0 },
      sessions: [session({ date: '2026-05-12', sentence: 'Today — 10 km · easy' })],
    }),
    week({
      week: 3,
      week_start: '2026-05-18',
      week_end: '2026-05-24',
      state: 'future',
      target: { text: '36 km', raw: 36_000 },
      counts: { done: 0, planned: 7, not_done: 0 },
      race: true,
      sessions: [session({ date: '2026-05-24', session_type: 'race', sentence: '24 May 2026 — 10 km · race' })],
    }),
  ],
}

describe('the whole plan', () => {
  it('draws the week the athlete is in first', async () => {
    vi.spyOn(api, 'planBlock').mockResolvedValue(BLOCK)
    const { container } = renderApp('/plan/block')

    await screen.findByTestId('plan-block-head')

    const weeks = container.querySelectorAll('[data-testid^="plan-block-week-"]')
    expect(weeks.length).toBe(3)
    // The running week comes first, and the race week is at the end.
    expect(weeks[0]?.getAttribute('data-testid')).toBe('plan-block-week-2026-05-11')
    expect(weeks[2]?.getAttribute('data-testid')).toBe('plan-block-week-2026-05-18')
  })

  it('draws the block’s own name and its span', async () => {
    vi.spyOn(api, 'planBlock').mockResolvedValue(BLOCK)
    renderApp('/plan/block')

    const head = await screen.findByTestId('plan-block-head')
    expect(head.textContent).toContain('the 10K block')
    expect(head.textContent).toContain('Your imported plan')
  })

  it('names the race the block ends on', async () => {
    vi.spyOn(api, 'planBlock').mockResolvedValue(BLOCK)
    const { container } = renderApp('/plan/block')

    const race = await screen.findByTestId('plan-block-race')
    expect(race.textContent).toContain('the race is on')
    expect(race.textContent).toContain('24 May 2026')
    expect(race.textContent).toContain('10K')

    // And the week that holds it says so.
    const week = container.querySelector('[data-testid="plan-block-race-week"]')
    expect(week?.textContent).toContain('10K')
    expect(week?.textContent).toContain('24 May 2026')
  })

  it('carries what happened in a week that is over', async () => {
    vi.spyOn(api, 'planBlock').mockResolvedValue(BLOCK)
    const { container } = renderApp('/plan/block')

    await screen.findByTestId('plan-block-head')
    const past = container.querySelector('[data-testid="plan-block-week-2026-05-04"]')
    expect(past?.textContent).toContain('done')
    expect(past?.textContent).toContain('7.5 km run')
    // The kind comparison is a statement, and it is the core's own.
    expect(past?.textContent).toContain('a different kind from the planned session')
  })

  it('draws the counts of the week, and never a percentage', async () => {
    vi.spyOn(api, 'planBlock').mockResolvedValue(BLOCK)
    const { container } = renderApp('/plan/block')

    await screen.findByTestId('plan-block-head')
    const past = container.querySelector('[data-testid="plan-block-week-2026-05-04"]')
    expect(past?.textContent).toContain('1 done')
    expect(past?.textContent).toContain('2 not done')
    expect(past?.textContent).not.toContain('%')
  })

  it('draws the week’s target, as the core rendered it', async () => {
    vi.spyOn(api, 'planBlock').mockResolvedValue(BLOCK)
    const { container } = renderApp('/plan/block')

    await screen.findByTestId('plan-block-head')
    const future = container.querySelector('[data-testid="plan-block-week-2026-05-18"]')
    expect(future?.textContent).toContain('36 km')
  })

  it('prints the guide’s own row for a repetition, and no pace of its own', async () => {
    vi.spyOn(api, 'planBlock').mockResolvedValue({
      ...BLOCK,
      weeks: [
        {
          ...BLOCK.weeks[2]!,
          sessions: [
            session({
              date: '2026-05-19',
              session_type: 'quality',
              sentence: '19 May 2026 — 9 km · quality',
              shape: {
                reps: '4 x 6 min',
                recovery: '1 min recovery',
                anchor: null,
                slots: null,
                table: 'the guide\'s table for 6 min: 20k / half-marathon race pace — 5:47–5:48 /km',
                asked: null,
              },
            }),
          ],
        },
      ],
    })
    renderApp('/plan/block')

    const shape = await screen.findByTestId('plan-block-shape')
    expect(shape.textContent).toContain('the guide\'s table for 6 min')
    expect(shape.textContent).toContain('5:47–5:48 /km')
  })

  it('says why the block holds no race, when it holds none', async () => {
    vi.spyOn(api, 'planBlock').mockResolvedValue({
      ...BLOCK,
      race: null,
      race_unavailable: 'no race of yours falls inside this block',
    })
    renderApp('/plan/block')

    const none = await screen.findByTestId('plan-block-no-race')
    expect(none.textContent).toContain('no race of yours falls inside this block')
  })

  it('says so when there is no plan at all', async () => {
    vi.spyOn(api, 'planBlock').mockResolvedValue({
      ...BLOCK,
      weeks: [],
    })
    renderApp('/plan/block')

    await screen.findByTestId('plan-block-none')
    expect(screen.getByTestId('plan-block-none').textContent).toContain('No plan is active')
  })
})
