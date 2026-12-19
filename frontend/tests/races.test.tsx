/**
 * The races: the list, and the form that adds one.
 *
 * A race is one of the four things only the athlete can give it, and the
 * app had no door for it — the rig's own page carried the form, and the
 * rig's own page is the *host's* face, which is not on the phone.
 *
 * The rules the test holds to:
 *
 *   - **the closed list of labels comes with the answer**, so the app
 *     offers the labels the rig accepts and holds no second copy;
 *   - **the time is the athlete's own writing** — `43:10` — and the app
 *     sends seconds;
 *   - a race the athlete has not typed says so, and shows nothing.
 */

import { screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { api } from '../src/lib/api'
import { racesFixtureAnswer } from '../src/fixtures'
import { renderApp } from './helpers'

afterEach(() => vi.restoreAllMocks())

/** The races card, in the training section of the settings. */
async function racesScreen() {
  renderApp('/settings?section=training')
  return screen.findByTestId('races-card')
}

describe('the races card', () => {
  it('offers the closed list of labels the answer carries', async () => {
    await racesScreen()

    const select = (await screen.findByTestId('races-label')) as HTMLSelectElement
    const options = Array.from(select.options).map((option) => option.value)
    // The list comes from the answer, and the answer carries the six
    // labels the rig knows.
    expect(options).toContain('')
    expect(options.slice(1)).toEqual(racesFixtureAnswer.labels)
    expect(options).toContain('10K')
    expect(options).toContain('marathon')
  })

  it('shows the races the athlete typed, with their day', async () => {
    await racesScreen()

    const list = await screen.findByTestId('races-list')
    expect(list.textContent).toContain('10K')
    // The day the race was run.
    expect(list.textContent).toMatch(/2026/)
  })

  it('says when no race has been entered', async () => {
    vi.spyOn(api, 'athleteRaces').mockResolvedValue({
      ...racesFixtureAnswer,
      races: [],
    })
    renderApp('/settings?section=training')

    expect(await screen.findByTestId('races-empty')).toBeTruthy()
  })

  it('writes the race the athlete typed', async () => {
    const write = vi.spyOn(api, 'writeRace').mockResolvedValue({
      race: racesFixtureAnswer.races[0]!,
      generated_at: '2026-05-13T06:30:00Z',
    })
    await racesScreen()

    await userEvent.selectOptions(await screen.findByTestId('races-label'), '10K')
    await userEvent.type(screen.getByTestId('races-time'), '43:10')
    await userEvent.type(screen.getByTestId('races-date'), '2026-05-13')
    await userEvent.click(screen.getByTestId('races-add'))

    await waitFor(() => expect(write).toHaveBeenCalled())
    // The time the athlete wrote, read as seconds.
    expect(write.mock.calls[0]?.[0]).toMatchObject({
      label: '10K',
      time_s: 2590,
      date: '2026-05-13',
    })
  })

  it('writes nothing when the race has no time', async () => {
    const write = vi.spyOn(api, 'writeRace')
    await racesScreen()

    await userEvent.selectOptions(await screen.findByTestId('races-label'), '10K')
    await userEvent.type(screen.getByTestId('races-time'), 'forty three')
    await userEvent.type(screen.getByTestId('races-date'), '2026-05-13')
    await userEvent.click(screen.getByTestId('races-add'))

    await waitFor(() => expect(screen.getByTestId('races-notice')).toBeTruthy())
    expect(write).not.toHaveBeenCalled()
  })
})
