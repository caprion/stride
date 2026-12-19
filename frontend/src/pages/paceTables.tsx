/**
 * The paces, as tables.
 *
 * **Two tables and two sources, never merged.** The first is the ladder's
 * own: each rung, the pace the method's rule gives it, and the rule in
 * the core's words. The second is the polarised scale's own: each zone, its
 * share of threshold speed, and the paces that share resolves to.
 *
 * The tables are a **picture of what the rig knows**, not a reading of the
 * athlete: nothing here is coloured as a problem, nothing is ranked, and no
 * row says where the athlete should be. The source line under each table
 * says where the numbers came from.
 */

import { t } from '../i18n'
import type { HardSessionRow, PacesInsight, RungRow } from '../lib/types'

/**
 * One table of paces: a name, a pace, and the rule it comes from.
 */
function PaceTable({
  rows,
  testId,
}: {
  /** The rows: a name, the pace, and the rule's line. */
  rows: { label: string; pace: string; rule: string | null }[]
  /** The test id. */
  testId: string
}) {
  if (!rows.length) return null
  return (
    <table className="w-full border-collapse text-[13px]" data-testid={testId}>
      <thead>
        <tr className="border-b border-edge text-left">
          <th className="py-1.5 pr-3 text-[11px] font-semibold uppercase tracking-wide text-ink-faint">
            {t('progress.pace.table.zone')}
          </th>
          <th className="py-1.5 pr-3 text-right text-[11px] font-semibold uppercase tracking-wide text-ink-faint">
            {t('progress.pace.table.pace')}
          </th>
        </tr>
      </thead>
      <tbody>
        {rows.map((row) => (
          <tr key={row.label} className="border-b border-surface-sunken last:border-b-0">
            <td className="py-2 pr-3 align-top">
              <span className="font-semibold text-ink">{row.label}</span>
              {row.rule ? (
                <span className="block text-[11.5px] leading-snug text-ink-muted">
                  {row.rule}
                </span>
              ) : null}
            </td>
            <td className="py-2 pl-3 text-right align-top tabular-nums font-semibold text-ink">
              {row.pace}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  )
}

/**
 * The ladder's own paces, as a table.
 *
 * **The rung's rule is printed under the rung's name**, so the number and
 * the rule it came from are read together.
 */
export function LadderTable({ rungs }: { rungs: RungRow[] | undefined }) {
  rungs = rungs ?? []
  const rows = rungs
    .map((rung) => ({
      label: rung.label,
      pace: rung.pace.value ?? '',
      rule: rung.rule.line,
    }))
    .filter((row) => row.pace !== '')
  return (
    <section className="card py-3" data-testid="pace-ladder-table">
      <h3 className="text-[13px] font-semibold text-ink">
        {t('progress.pace.table.ladder.heading')}
      </h3>
      <p className="mt-0.5 text-[11.5px] text-ink-muted">
        {t('progress.pace.table.ladder.source')}
      </p>
      <div className="mt-2">
        <PaceTable rows={rows} testId="pace-ladder-rows" />
      </div>
    </section>
  )
}

/**
 * The hard-session bands: the polarised scale, as paces.
 *
 * **The avoided zones are marked as the scale marks them**, and they are
 * not hidden: the reader sees where the scale says to live and where it
 * says not to.
 */
export function HardSessionTable({ scale }: { scale: HardSessionRow }) {
  const rows = scale.zones.map((zone) => ({
    key: zone.key,
    label: zone.label,
    share: zone.share,
    pace: zone.pace?.value ?? '',
    avoided: zone.avoided,
  }))
  if (!rows.length) return null
  return (
    <section className="card py-3" data-testid="pace-hard-session-table">
      <h3 className="text-[13px] font-semibold text-ink">
        {t('progress.pace.table.hard.heading')}
      </h3>
      <p className="mt-0.5 text-[11.5px] text-ink-muted">{scale.source}</p>
      <div className="mt-2">
        <table className="w-full border-collapse text-[13px]" data-testid="pace-hard-session-rows">
          <thead>
            <tr className="border-b border-edge text-left">
              <th className="py-1.5 pr-3 text-[11px] font-semibold uppercase tracking-wide text-ink-faint">
                {t('progress.pace.table.zone')}
              </th>
              <th className="py-1.5 pr-3 text-right text-[11px] font-semibold uppercase tracking-wide text-ink-faint">
                {t('progress.pace.table.share')}
              </th>
              <th className="py-1.5 pl-3 text-right text-[11px] font-semibold uppercase tracking-wide text-ink-faint">
                {t('progress.pace.table.pace')}
              </th>
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => (
              <tr
                key={row.key}
                className="border-b border-surface-sunken last:border-b-0"
                data-testid={`pace-hard-session-${row.key}`}
              >
                <td className="py-2 pr-3 align-top">
                  <span className="font-semibold text-ink">{row.label}</span>
                  {row.avoided ? (
                    <span className="block text-[11.5px] leading-snug text-ink-muted">
                      {t('progress.pace.table.avoided')}
                    </span>
                  ) : null}
                </td>
                <td className="py-2 pr-3 text-right align-top tabular-nums text-ink-soft">
                  {row.share}
                </td>
                <td className="py-2 pl-3 text-right align-top tabular-nums font-semibold text-ink">
                  {row.pace}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  )
}

/**
 * Both tables, in the panel.
 */
export function PaceTables({ paces }: { paces: PacesInsight | undefined }) {
  if (!paces) return null
  return (
    <>
      <LadderTable rungs={paces.rungs} />
      <HardSessionTable scale={paces.hard_session} />
    </>
  )
}
