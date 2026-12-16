/**
 * What kind of run this was.
 *
 * The classifier's answer, as the app shows it: the role in the core's
 * own words, the evidence that says why, and the checks — the measured
 * value beside the band it was read against.
 *
 * **The app adds no words of its own here.** The role, the evidence and
 * the bands are the core's, rendered by the core; the app draws them and
 * gives the reading a place to sit. A role the vocabulary grows later
 * travels under its own name, and the app shows that name when it has no
 * words for it yet.
 *
 * A run with no answer yet says nothing: the section is absent rather
 * than empty.
 */

import { t } from '../i18n'
import type { RunClassification } from '../lib/types'

/**
 * Where a check's measurement sits against its band.
 *
 * The position is a fact, so it is coloured by what it is: inside the band
 * or outside it. Nothing here says whether the band is right.
 */
const POSITION_CLASS: Record<string, string> = {
  inside: 'text-better',
  above: 'text-accent-700',
  below: 'text-accent-700',
  faster: 'text-accent-700',
  slower: 'text-accent-700',
}

export function RunClassificationCard({
  classification,
}: {
  classification: RunClassification | null | undefined
}) {
  if (!classification) return null
  const role = classification.role_label ?? classification.role
  return (
    <section className="card mt-3 py-3" data-testid="activity-classification">
      <h2 className="caps">{t('activity.classification.heading')}</h2>

      <p className="mt-1 text-[19px] font-semibold leading-tight text-ink" data-testid="activity-classification-role">
        {role}
        {classification.sublabel ? (
          <span className="ml-2 text-[13px] font-medium text-ink-muted">{classification.sublabel}</span>
        ) : null}
      </p>

      {classification.evidence.length ? (
        <ul className="mt-1.5 text-[13px] text-ink-muted" data-testid="activity-classification-evidence">
          {classification.evidence.map((line, index) => (
            <li key={index}>{line}</li>
          ))}
        </ul>
      ) : null}

      {classification.checks.length ? (
        <>
          <h3 className="mt-3 caps">{t('activity.classification.checks')}</h3>
          <dl className="mt-1 text-[13px]">
            {classification.checks.map((check, index) => (
              <div
                key={index}
                className="flex items-baseline justify-between gap-3 border-b border-edge py-1 last:border-b-0"
                data-testid="activity-classification-check"
              >
                <dt className="min-w-0">
                  <span className="font-medium text-ink-soft">{check.what}</span>
                  <span className="ml-1.5 text-[12px] text-ink-faint">{check.range}</span>
                  {check.note ? (
                    <span className="ml-1.5 text-[12px] text-ink-faint">{check.note}</span>
                  ) : null}
                </dt>
                <dd className="shrink-0 text-right">
                  <span className="tabular-nums text-ink">{check.actual}</span>
                  <span className={`ml-1.5 text-[12px] ${POSITION_CLASS[check.position] ?? 'text-ink-muted'}`}>
                    {check.position}
                  </span>
                  <span className="ml-1.5 text-[11px] text-ink-faint">{check.cite}</span>
                </dd>
              </div>
            ))}
          </dl>
        </>
      ) : null}

      <p className="mt-2 text-[12px] text-ink-faint" data-testid="activity-classification-week">
        {classification.week.line}
      </p>
      {classification.source ? (
        <p className="mt-0.5 text-[12px] text-ink-faint">{classification.source}</p>
      ) : null}
      {classification.missing.length ? (
        <p className="mt-0.5 text-[12px] text-ink-faint">
          {classification.missing.join(' · ')}
        </p>
      ) : null}
    </section>
  )
}
