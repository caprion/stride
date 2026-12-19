/**
 * The first run: **four things only the athlete can give it**.
 *
 * The card is the empty rig's state, not a prompt. The rules the test
 * holds to:
 *
 *   - **all four doors are there**, side by side and unranked, and each
 *     one may stay empty;
 *   - each door names **what is in force** — or says that there is
 *     nothing yet, which is a fact and not a verdict;
 *   - each door names **the place it is entered**;
 *   - **nothing is asked for**: no door carries a call to action, and no
 *     door is ranked above another.
 */

import { screen, waitFor } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { api } from '../src/lib/api'
import { FirstRunCard } from '../src/pages/firstRun'
import { racesFixtureAnswer, thresholdFixture, heartRatesFixture } from '../src/fixtures'
import { renderWith } from './helpers'

afterEach(() => vi.restoreAllMocks())

describe('the first run', () => {
  it('names the four doors, side by side and unranked', async () => {
    renderWith(<FirstRunCard />)

    await waitFor(() => expect(screen.getByTestId('today-first-run')).toBeTruthy())
    for (const door of ['race', 'threshold', 'heart-rates', 'programme']) {
      expect(screen.getByTestId(`today-first-run-${door}`)).toBeTruthy()
    }
    // Each door names the place it is entered.
    expect(screen.getByTestId('today-first-run-race').textContent).toContain('Settings')
    expect(screen.getByTestId('today-first-run-programme').textContent).toContain('Plan')
  })

  it('shows what is in force behind each door', async () => {
    renderWith(<FirstRunCard />)

    // The race the athlete typed, with its day.
    await waitFor(() =>
      expect(screen.getByTestId('today-first-run-race-state').textContent).toContain('10K'),
    )
    // The threshold in force, with the day the choice was made.
    expect(screen.getByTestId('today-first-run-threshold-state').textContent).toContain('168 bpm')
    // The two doors that are empty say so — a fact, not a verdict.
    expect(screen.getByTestId('today-first-run-heart-rates-state').textContent).toContain(
      'nothing yet',
    )
    expect(screen.getByTestId('today-first-run-programme-state').textContent).toContain(
      'nothing yet',
    )
  })

  it('asks for nothing, and ranks nothing', async () => {
    renderWith(<FirstRunCard />)

    await waitFor(() => expect(screen.getByTestId('today-first-run')).toBeTruthy())
    const card = screen.getByTestId('today-first-run')
    // No door is marked, ranked or recommended: the app states the four
    // and the athlete chooses.
    expect(card.textContent).not.toMatch(/recommended/i)
    expect(card.textContent).not.toMatch(/\bshould\b/i)
    expect(card.textContent).not.toMatch(/\bmust\b/i)
  })

  it('says that each door is empty when nothing is in force', async () => {
    vi.spyOn(api, 'athleteRaces').mockResolvedValue({
      ...racesFixtureAnswer,
      races: [],
    })
    vi.spyOn(api, 'insightsThreshold').mockResolvedValue({
      ...thresholdFixture,
      in_force: null,
    })
    vi.spyOn(api, 'athleteHeartRates').mockResolvedValue({
      ...heartRatesFixture,
      declaration: null,
    })
    renderWith(<FirstRunCard />)

    await waitFor(() =>
      expect(screen.getByTestId('today-first-run-race-state').textContent).toContain(
        'nothing yet',
      ),
    )
    for (const door of ['race', 'threshold', 'heart-rates', 'programme']) {
      expect(screen.getByTestId(`today-first-run-${door}-state`).textContent).toContain(
        'nothing yet',
      )
    }
  })
})
