/**
 * The pace tables.
 *
 * The rules the tables follow:
 *
 *   - the ladder's paces are the method's own rules, each with the line
 *     it comes from, printed under the name;
 *   - the hard-session bands are the scale's own zones, with the share of
 *     threshold speed and the paces that share resolves to;
 *   - the two avoided zones are marked, not hidden;
 *   - a zone with no threshold to anchor on prints no pace, and says so.
 */

import { screen } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { api } from '../src/lib/api'
import { pacesFixture } from '../src/fixtures'
import type { PacesInsight } from '../src/lib/types'
import { renderApp } from './helpers'

afterEach(() => {
  vi.restoreAllMocks()
  delete window.__stride_bridge__
})

describe('the pace tables', () => {
  it('prints the ladder’s paces with the rule each comes from', async () => {
    renderApp('/progress/pace')

    const table = await screen.findByTestId('pace-ladder-table')
    // A rung's name, its pace, and the rule's line beside it.
    expect(table.textContent).toContain('Threshold')
    expect(table.textContent).toMatch(/\d:\d\d/)
    expect(table.textContent).toContain('ch.')
  })

  it('prints the hard-session bands with their shares', async () => {
    renderApp('/progress/pace')

    const table = await screen.findByTestId('pace-hard-session-table')
    expect(table.textContent).toContain('Z3')
    expect(table.textContent).toContain('Z5')
    // The share of threshold speed, and the paces it resolves to.
    expect(table.textContent).toContain('95-100')
    expect(table.textContent).toMatch(/\d:\d\d/)
  })

  it('marks the two zones the scale asks the runner to avoid', async () => {
    renderApp('/progress/pace')

    const x = await screen.findByTestId('pace-hard-session-x')
    expect(x.textContent).toContain('avoid zone')
    const z3 = screen.getByTestId('pace-hard-session-z3')
    expect(z3.textContent).not.toContain('avoid zone')
  })

  it('a zone with no threshold prints no pace', async () => {
    const without: PacesInsight = {
      ...pacesFixture,
      hard_session: {
        ...pacesFixture.hard_session,
        zones: pacesFixture.hard_session.zones.map((zone) => ({
          ...zone,
          pace: { value: null, fast_s_per_km: null, slow_s_per_km: null, missing: 'no threshold' },
        })),
      },
    }
    vi.spyOn(api, 'insightsPaces').mockResolvedValue(without)
    renderApp('/progress/pace')

    const table = await screen.findByTestId('pace-hard-session-table')
    expect(table.textContent).toContain('Z3')
    expect(table.textContent).not.toMatch(/\d:\d\d/)
  })
})
