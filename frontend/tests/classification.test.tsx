/**
 * What kind of run this was.
 *
 * The classifier's answer, as the app shows it: the role in the core's own
 * words, the evidence that says why, and the checks — the measured value
 * beside the band it was read against.
 *
 * The rules the test holds to:
 *
 *   - the role is the **core's** words, not the app's: "an easy run", not
 *     "easy";
 *   - the evidence is the core's sentences, shown as they arrive;
 *   - the check carries the band, the measurement and the citation, and
 *     the app adds no words of its own;
 *   - the week the decision was read in is stated, because a role read
 *     inside a week that is still running is provisional.
 */

import { waitFor } from '@testing-library/react'
import { describe, expect, it } from 'vitest'
import { renderApp } from './helpers'

describe("what kind of run this was", () => {
  it('leads with the role in the core’s own words', async () => {
    const { container } = renderApp('/runs/101')
    const role = await waitFor(() => {
      const node = container.querySelector('[data-testid="activity-classification-role"]')
      expect(node).not.toBeNull()
      return node as HTMLElement
    })
    expect(role.textContent).toContain('an easy run')
  })

  it('carries the evidence that says why', async () => {
    const { container } = renderApp('/runs/101')
    const evidence = await waitFor(() => {
      const node = container.querySelector('[data-testid="activity-classification-evidence"]')
      expect(node).not.toBeNull()
      return node as HTMLElement
    })
    expect(evidence.textContent).toContain('pace')
    expect(evidence.textContent).toContain('average HR')
  })

  it('shows the check with its band, its measurement and its citation', async () => {
    const { container } = renderApp('/runs/101')
    const check = await waitFor(() => {
      const node = container.querySelector('[data-testid="activity-classification-check"]')
      expect(node).not.toBeNull()
      return node as HTMLElement
    })
    expect(check.textContent).toContain('Easy average HR')
    expect(check.textContent).toContain('bpm')
    expect(check.textContent).toContain('ch.')
  })

  it('states the week the decision was read in', async () => {
    const { container } = renderApp('/runs/101')
    const week = await waitFor(() => {
      const node = container.querySelector('[data-testid="activity-classification-week"]')
      expect(node).not.toBeNull()
      return node as HTMLElement
    })
    expect(week.textContent).toContain('week')
  })
})
