/**
 * The Norwegian Singles lens: the guide's rule, and the athlete's own
 * numbers under it.
 *
 * The rules the card follows:
 *
 *   - the guide's rule is quoted with the section it comes from, and it
 *     is never mixed with the athlete's own numbers;
 *   - a band that has no value says why, and prints no number;
 *   - the athlete's own weeks are counted under the guide's bands, with
 *     the sample size on the sentence;
 *   - what the view cannot check is named, in the app's own voice.
 */

import { screen } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { api } from '../src/lib/api'
import { pacesFixture } from '../src/fixtures'
import type { NorwegianRow, PacesInsight } from '../src/lib/types'
import { renderApp } from './helpers'

afterEach(() => {
  vi.restoreAllMocks()
  delete window.__stride_bridge__
})

/** The lens with the race's bands missing. */
const LENS_NO_RACE: NorwegianRow = {
  ...pacesFixture.norwegian,
  reps: pacesFixture.norwegian.reps.map((rep) => ({
    ...rep,
    pace: { value: null, fast_s_per_km: null, slow_s_per_km: null, missing: 'no race time entered' },
    inversion: {
      value: null,
      fast_s_per_km: null,
      slow_s_per_km: null,
      missing: 'no race time entered',
    },
  })),
  unavailable: 'no race time entered — the paces have no value yet',
}

describe('the Norwegian Singles card', () => {
  it('carries the guide’s rule with its citations', async () => {
    renderApp('/progress/pace')
    const card = await screen.findByTestId('norwegian-card')

    const rules = card.querySelector('[data-testid="norwegian-rules"]')
    expect(rules).toBeTruthy()
    // Every rule is quoted, and every citation names the guide.
    const lines = Array.from(rules?.querySelectorAll('li') ?? [])
    expect(lines.length).toBeGreaterThanOrEqual(5)
    for (const line of lines) {
      expect(line.textContent ?? '').toContain('Norwegian Singles')
    }
  })

  it('carries the three repetitions with their bands', async () => {
    renderApp('/progress/pace')
    const card = await screen.findByTestId('norwegian-card')

    const reps = card.querySelector('[data-testid="norwegian-reps"]')
    expect(reps).toBeTruthy()
    const rows = Array.from(reps?.querySelectorAll('li') ?? [])
    expect(rows.length).toBe(3)
    const first = rows[0]?.textContent ?? ''
    // The band is the guide's anchor, resolved for this athlete.
    expect(first).toContain('12-15k race pace')
    expect(first).toContain('/km')
    // The recovery is the guide's own.
    expect(first).toContain('60 s')
  })

  it('counts the athlete’s own weeks under the guide’s bands', async () => {
    renderApp('/progress/pace')
    const card = await screen.findByTestId('norwegian-card')

    const history = card.querySelector('[data-testid="norwegian-history"]')
    expect(history).toBeTruthy()
    // The sentence carries the sample size.
    const reps = card.querySelector('[data-testid="norwegian-reps"]')
    const inside = reps?.querySelector('li')?.textContent ?? ''
    expect(inside).toMatch(/\d+ of \d+ runs/)
    // The guide's share, on the athlete's own week.
    expect(history?.textContent ?? '').toContain('20-25%')
  })

  it('names what the view cannot check', async () => {
    renderApp('/progress/pace')
    const card = await screen.findByTestId('norwegian-card')

    const caveats = card.querySelector('[data-testid="norwegian-caveats"]')
    expect(caveats).toBeTruthy()
    const text = caveats?.textContent ?? ''
    expect(text).toContain('lactate')
    expect(text).toContain('workout steps')
  })

  it('says why a band has no value instead of printing a number', async () => {
    vi.spyOn(api, 'insightsPaces').mockResolvedValue({
      ...pacesFixture,
      norwegian: LENS_NO_RACE,
    } satisfies PacesInsight)
    renderApp('/progress/pace')

    const card = await screen.findByTestId('norwegian-card')
    const reps = card.querySelector('[data-testid="norwegian-reps"]')
    const text = reps?.textContent ?? ''
    // The reason is there, and no pace was invented.
    expect(text).toContain('no race time entered')
    expect(text).not.toContain('/km')
  })
})
