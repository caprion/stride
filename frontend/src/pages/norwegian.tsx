/**
 * The Norwegian Singles lens: the guide's rule, and the athlete's own
 * numbers under it.
 *
 * **Two blocks that never touch.** The guide's published rule is quoted
 * with the section it comes from; the athlete's own runs are counted under
 * the guide's bands. There is no arrow between the two, nothing is
 * coloured as a judgement, and the view never says whether the result is
 * high or low — the reader draws the conclusion.
 *
 * The wording is the app's chrome; every number and every sentence about
 * the data is the core's own rendering, carried in the paces answer.
 */

import { t } from '../i18n'
import type { PacesInsight } from '../lib/types'

/**
 * The guide's own rule, quoted.
 *
 * **A quotation is a statement about someone else's writing.** It is
 * printed with the section it came from, and it is never mixed with the
 * athlete's own numbers.
 */
function RuleBlock({ rules }: { rules: PacesInsight['norwegian']['rules'] }) {
  if (!rules.length) return null
  return (
    <ul className="mt-2 space-y-2" data-testid="norwegian-rules">
      {rules.map((rule) => (
        <li
          key={rule.id}
          className="rounded-lg border border-edge border-l-[3px] border-l-accent-400 px-3 py-2"
        >
          <p className="text-[12.5px] leading-snug text-ink">{rule.line}</p>
        </li>
      ))}
    </ul>
  )
}

/**
 * One repetition of the guide's table, and what the window holds under it.
 */
function RepRow({ rep }: { rep: PacesInsight['norwegian']['reps'][number] }) {
  return (
    <li className="border-b border-surface-sunken py-2 last:border-b-0">
      <div className="flex items-baseline justify-between gap-3 text-[13px]">
        <span className="text-ink-soft">
          {t('progress.norwegian.rep', { minutes: String(rep.duration_minutes) })}
          <span className="block text-[11px] text-ink-muted">{rep.anchor}</span>
        </span>
        <span className="tabular-nums font-semibold text-ink">
          {rep.pace.value ?? ''}
          {rep.pace.missing ? (
            <span className="font-normal text-ink-muted">{rep.pace.missing}</span>
          ) : null}
        </span>
      </div>
      <p className="mt-1 text-[11px] text-ink-muted">
        {t('progress.norwegian.recovery', { recovery: rep.recovery })}
      </p>
      {rep.inside ? <p className="mt-1 text-[12px] text-ink">{rep.inside}</p> : null}
      {rep.last ? <p className="text-[12px] text-ink-muted">{rep.last}</p> : null}
    </li>
  )
}

/**
 * The lens.
 *
 * **The card is the picture.** The guide's rule stands on its own, the
 * athlete's own numbers stand on their own, and the two blocks are drawn
 * apart.
 */
export function NorwegianCard({
  paces,
  error,
  bare = false,
}: {
  /** The paces answer, which carries the lens. */
  paces: PacesInsight | undefined
  /** Whether the answer could not be read. */
  error: boolean
  /** The card is the wall's, and the heading is already said. */
  bare?: boolean
}) {
  const body = error && !paces ? (
    <p className="text-[13px] text-ink-muted">{t('common.error')}</p>
  ) : !paces ? (
    <p className="text-[13px] text-ink-muted">{t('common.loading')}</p>
  ) : (
    <NorwegianBody paces={paces} />
  )

  if (bare) return <div data-testid="norwegian-card">{body}</div>

  return (
    <section className="card px-4 py-3" data-testid="norwegian-card">
      <h2 className="mb-1 caps">{t('progress.norwegian.heading')}</h2>
      <p className="mb-2 text-[11.5px] leading-snug text-ink-muted">
        {t('progress.norwegian.note')}
      </p>
      {body}
    </section>
  )
}

/** The lens's own body: the rule, the athlete's paces, the absences. */
function NorwegianBody({ paces }: { paces: PacesInsight }) {
  const lens = paces.norwegian
  return (
    <>
      <h3 className="caps mt-1 text-[10px] tracking-[0.07em] text-ink-faint">
        {t('progress.norwegian.rule.heading')}
      </h3>
      <RuleBlock rules={lens.rules} />

      <h3 className="caps mt-3 text-[10px] tracking-[0.07em] text-ink-faint">
        {t('progress.norwegian.paces.heading')}
      </h3>
      {lens.source ? (
        <p className="text-[11px] text-ink-muted" data-testid="norwegian-source">
          {lens.source}
        </p>
      ) : null}
      <ul className="mt-1" data-testid="norwegian-reps">
        {lens.reps.map((rep) => (
          <RepRow key={rep.duration_minutes} rep={rep} />
        ))}
      </ul>
      {lens.inversion ? (
        <p className="mt-1 text-[11px] leading-snug text-ink-faint" data-testid="norwegian-inversion">
          {lens.inversion}
        </p>
      ) : null}

      {lens.sessions.length ? (
        <>
          <h3 className="caps mt-3 text-[10px] tracking-[0.07em] text-ink-faint">
            {t('progress.norwegian.sessions.heading')}
          </h3>
          <ul className="mt-1" data-testid="norwegian-sessions">
            {lens.sessions.map((session) => (
              <li
                key={`${session.reps}x${session.duration_minutes}`}
                className="border-b border-surface-sunken py-1.5 text-[12px] text-ink last:border-b-0"
              >
                {session.line}
              </li>
            ))}
          </ul>
        </>
      ) : null}

      <h3 className="caps mt-3 text-[10px] tracking-[0.07em] text-ink-faint">
        {t('progress.norwegian.history.heading')}
      </h3>
      <ul className="mt-1" data-testid="norwegian-history">
        {lens.budget ? (
          <li className="border-b border-surface-sunken py-1.5 text-[12px] text-ink">
            {lens.budget}
          </li>
        ) : null}
        {lens.ceiling ? (
          <li className="border-b border-surface-sunken py-1.5 text-[12px] text-ink">
            {lens.ceiling}
          </li>
        ) : null}
        {lens.fastest ? (
          <li className="border-b border-surface-sunken py-1.5 text-[12px] text-ink">
            {lens.fastest}
          </li>
        ) : null}
        {lens.unavailable ? (
          <li className="py-1.5 text-[12px] text-ink-muted">{lens.unavailable}</li>
        ) : null}
      </ul>

      {lens.caveats.length ? (
        <>
          <h3 className="caps mt-3 text-[10px] tracking-[0.07em] text-ink-faint">
            {t('progress.norwegian.caveats.heading')}
          </h3>
          <ul className="mt-1 space-y-1" data-testid="norwegian-caveats">
            {lens.caveats.map((caveat) => (
              <li key={caveat} className="text-[11.5px] leading-snug text-ink-muted">
                {caveat}
              </li>
            ))}
          </ul>
        </>
      ) : null}

      <p className="mt-3 border-t border-surface-sunken pt-2 text-[10.5px] leading-snug text-ink-faint">
        {t('progress.norwegian.source')}
      </p>
    </>
  )
}
