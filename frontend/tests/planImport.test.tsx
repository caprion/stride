/**
 * The plan import: **the file is read before it is written**.
 *
 * The rules the test holds to:
 *
 *   - the app sends **the file's own text**, and the route reads the
 *     format from the file's name — the app holds no copy of the reader;
 *   - **the preview writes nothing** and shows what the reader found: the
 *     block's name, its days, the kinds the file holds and its first week;
 *   - the athlete **names the block** before it lands;
 *   - **a refusal shows the reason** — the reader's own sentence, not a
 *     generic failure.
 */

import { screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { api } from '../src/lib/api'
import { ApiError } from '../src/lib/transport'
import { renderApp } from './helpers'

afterEach(() => vi.restoreAllMocks())

/** A plan file, as the athlete picks it. */
function aPlanFile(name = 'plan_v3(2).csv'): File {
  return new File(
    ['date,type,distance\n2026-05-12,easy,10 km\n2026-05-13,long,20 km\n'],
    name,
    { type: 'text/csv' },
  )
}

describe('the plan import', () => {
  it('reads the file before it writes it', async () => {
    renderApp('/settings?section=files')

    const input = await screen.findByTestId('plan-file')
    await userEvent.upload(input, aPlanFile())

    // The preview: what the reader found.
    const preview = await screen.findByTestId('plan-import-preview')
    expect(preview.textContent).toContain('What the file holds')
    // The block's name, in the field the athlete can change.
    expect((screen.getByTestId('plan-import-name') as HTMLInputElement).value).toBe(
      'The imported plan',
    )
    expect(screen.getByTestId('plan-import-sessions').textContent).toContain('7')
    expect(screen.getByTestId('plan-import-kinds').textContent).toContain('easy')
    // And the first week, as the reader found it.
    expect(screen.getByTestId('plan-import-week').textContent).toContain('10 km')
  })

  it('sends the file as its own text, and the name the athlete chose', async () => {
    const send = vi.spyOn(api, 'planImport')
    renderApp('/settings?section=files')

    const input = await screen.findByTestId('plan-file')
    await userEvent.upload(input, aPlanFile('plan_v3(2).csv'))

    await screen.findByTestId('plan-import-preview')
    await userEvent.clear(screen.getByTestId('plan-import-name'))
    await userEvent.type(screen.getByTestId('plan-import-name'), 'A plan of my own')
    await userEvent.click(screen.getByTestId('plan-import-commit'))

    await waitFor(() => expect(send).toHaveBeenCalledTimes(2))
    // The first call is the preview: the file's text, its name, and no
    // name of its own.
    expect(send.mock.calls[0]?.[0]).toMatchObject({
      file_name: 'plan_v3(2).csv',
      preview: true,
    })
    expect(String(send.mock.calls[0]?.[0]?.content)).toContain('2026-05-12')
    // The second is the import, with the name the athlete chose.
    expect(send.mock.calls[1]?.[0]).toMatchObject({
      name: 'A plan of my own',
      file_name: 'plan_v3(2).csv',
    })
  })

  it('writes nothing until the athlete says so', async () => {
    const send = vi.spyOn(api, 'planImport')
    renderApp('/settings?section=files')

    const input = await screen.findByTestId('plan-file')
    await userEvent.upload(input, aPlanFile())

    await screen.findByTestId('plan-import-preview')
    // One call so far: the read.
    expect(send).toHaveBeenCalledTimes(1)

    // "Not now" puts it aside, and nothing was written.
    await userEvent.click(screen.getByTestId('plan-import-dismiss'))
    await waitFor(() => expect(screen.queryByTestId('plan-import-preview')).toBeNull())
    expect(send).toHaveBeenCalledTimes(1)
  })

  it('shows the reason a file was refused', async () => {
    vi.spyOn(api, 'planImport').mockRejectedValue(
      new ApiError(
        'bad_request',
        'the markdown plan could not be read: line 3 has no date',
        400,
      ),
    )
    renderApp('/settings?section=files')

    const input = await screen.findByTestId('plan-file')
    await userEvent.upload(input, aPlanFile())

    // The reader's own sentence, and not a generic failure.
    const refused = await screen.findByTestId('plan-import-refused')
    expect(refused.textContent).toContain('line 3 has no date')
  })
})
