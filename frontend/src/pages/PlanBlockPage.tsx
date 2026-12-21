/**
 * The whole plan.
 *
 * The Plan page shows one week and a row of links to the others. This page
 * is the other answer: **the whole block in force, week by week**, from
 * the week the athlete is in to the race.
 *
 * The rules the page follows:
 *
 *   - **the plan is the intent, the week is the fact.** A session is
 *     done, planned or not done, and nothing else: no grade, no
 *     percentage, and the word "missed" is not in the app;
 *   - **the core owns every word and every number.** The session's
 *     sentence, the target, the actual and the kind comparison arrive
 *     already rendered, and the page draws them as they stand;
 *   - **a missing value is named, with its reason** — never a zero;
 *   - **this week first**, then the weeks of the block in the block's
 *     own order, so the race week is at the end of the list.
 */

import { useQuery } from '@tanstack/react-query'
import { Link } from 'react-router-dom'
import { api } from '../lib/api'
import { ApiError } from '../lib/transport'
import { formatDateMedium, formatDateShort, renderedText } from '../lib/format'
import type { PlanBlock, PlanBlockWeek, PlanSession } from '../lib/types'
import { t } from '../i18n'
import { PageHeader } from '../ui/layout/PageHeader'
import { QueryError } from '../components/QueryError'
import { TrainingBlock } from '../components/TrainingBlock'

/** The source banner's wording. */
function sourceText(source: PlanBlock['block']['source']): string {
  switch (source) {
    case 'baseline':
      return t('plan.source.baseline')
    case 'prescribed':
      return t('plan.source.prescribed')
    default:
      return t('plan.source.typed')
  }
}

/** The plain status of a session. */
function statusText(status: PlanSession['status']): string {
  switch (status) {
    case 'done':
      return t('plan.status.done')
    case 'not_done':
      return t('plan.status.notDone')
    default:
      return t('plan.status.planned')
  }
}

/** The dot of a session's status. */
const DOT: Record<PlanSession['status'], string> = {
  done: 'bg-brand-500',
  planned: 'bg-accent-400',
  not_done: 'bg-ink-faint',
}

/** One day of a week: the session, and what happened on it. */
function Day({ planned }: { planned: PlanSession }) {
  return (
    <li className="flex items-start gap-2.5 border-t border-line py-2 first:border-t-0">
      <span
        className={`mt-[7px] h-2 w-2 shrink-0 rounded-full ${DOT[planned.status]}`}
        aria-hidden="true"
      />
      <div className="min-w-0 flex-1">
        {/*
          The session, as the core wrote it: the day and the session's own
          label. The app draws it and never re-labels it.
        */}
        <p className="text-[13.5px] text-ink">{planned.sentence}</p>
        {/*
          The plan's session carries its shape: the repetitions, and the
          guide's own row for the repetition's length with the band it
          resolves to for this athlete. **The view prints what the answer
          carries** — the band is the rig's, and the view carries no pace
          of its own.
        */}
        {planned.shape?.table ? (
          <p className="mt-0.5 text-[12px] text-ink-muted" data-testid="plan-block-shape">
            {planned.shape.table}
          </p>
        ) : null}
        {/*
          The training block the day carries: the gym work or the
          plyometric work. **The view prints what the answer carries.**
        */}
        <TrainingBlock training={planned.training} />
        {/*
          What kind of run the day actually held, and how that stands
          against the kind the plan prescribed. **A statement, not a mark.**
        */}
        {planned.run_kind ? (
          <p className="mt-0.5 text-[12px] text-ink-muted">
            {planned.run_kind}
            {planned.kind_comparison ? (
              <span className="ml-1.5">{planned.kind_comparison}</span>
            ) : null}
          </p>
        ) : null}
      </div>
      <div className="shrink-0 text-right">
        <p className="text-[12px] text-ink-muted">{statusText(planned.status)}</p>
        {planned.actual ? (
          <p className="text-[12px] text-ink-soft">
            {t('plan.days.actual', { distance: renderedText(planned.actual) })}
          </p>
        ) : null}
      </div>
    </li>
  )
}

/** One week of the block: its dates, its target and its days. */
function Week({ week, race }: { week: PlanBlockWeek; race: PlanBlock['race'] }) {
  return (
    <section className="card mt-3 py-3" data-testid={`plan-block-week-${week.week_start}`}>
      <div className="flex items-baseline justify-between gap-3">
        <h2 className="text-[14px] font-semibold text-ink">
          {t('plan.block.week', { n: week.week })}
        </h2>
        {week.target ? (
          <p className="text-[13.5px] font-semibold text-ink" data-testid="plan-block-target">
            {renderedText(week.target)}
          </p>
        ) : null}
      </div>
      <p className="mt-0.5 text-[12.5px] text-ink-muted">
        {formatDateShort(week.week_start)} – {formatDateShort(week.week_end)}
        {/*
          The phase the plan names for the week, in the plan's own words.
          The rig names none itself: a phase is the plan's word.
        */}
        {week.phase ? <span className="ml-2 text-ink-soft">{week.phase}</span> : null}
        {/*
          The week that holds the race: the race's own label and the day
          it falls on, as the athlete declared them.
        */}
        {week.race && race ? (
          <span className="ml-2 text-ink-soft" data-testid="plan-block-race-week">
            {race.label} · {formatDateMedium(race.date)}
          </span>
        ) : null}
      </p>
      {/*
        The week's counts: three numbers and never a percentage. The api
        counts them, so the app never counts the plan's sessions itself.
      */}
      <p className="mt-1 flex flex-wrap items-baseline gap-x-3 text-[12.5px] text-ink-muted">
        <span data-testid="plan-block-count-done">
          {t('plan.counts.done', { n: week.counts.done })}
        </span>
        <span data-testid="plan-block-count-planned">
          {t('plan.counts.planned', { n: week.counts.planned })}
        </span>
        <span data-testid="plan-block-count-not-done">
          {t('plan.counts.notDone', { n: week.counts.not_done })}
        </span>
      </p>
      <ul className="mt-1">
        {week.sessions.map((planned) => (
          <Day key={planned.date} planned={planned} />
        ))}
      </ul>
    </section>
  )
}

export function PlanBlockPage() {
  const block = useQuery({ queryKey: ['plan-block'], queryFn: api.planBlock })
  const data = block.data

  // There is no plan: the page says so, in the app's voice.
  const failure = block.error instanceof ApiError ? block.error : null
  const noPlan =
    block.isError &&
    (failure?.kind === 'no_plan' || failure?.kind === 'not_found') &&
    !data

  if (noPlan || (data && data.weeks.length === 0)) {
    return (
      <div>
        <PageHeader title={t('plan.block.heading')} />
        <div className="card py-6 text-center" data-testid="plan-block-none">
          <p className="text-[15px] font-semibold text-ink">{t('plan.state.none')}</p>
          <p className="mt-1 text-[13px] text-ink-muted">{t('plan.state.noneBody')}</p>
          <Link
            to="/plan"
            className="tap-inline mt-3 inline-block text-[13px] font-semibold text-brand-700 underline"
            data-testid="plan-block-back"
          >
            {t('plan.heading')}
          </Link>
        </div>
      </div>
    )
  }

  if (block.isError) {
    return (
      <>
        <PageHeader title={t('plan.block.heading')} />
        <QueryError
          retry={() => {
            void block.refetch()
          }}
        />
      </>
    )
  }
  if (!data) {
    return (
      <div>
        <PageHeader title={t('plan.block.heading')} />
        <p className="text-[14px] text-ink-muted">{t('common.loading')}</p>
      </div>
    )
  }

  /**
   * This week first, then the weeks of the block in the block's own
   * order — so the week the race is in is at the end of the list.
   *
   * The week the athlete is in is the one the api marks `current`; the
   * app does not keep a clock of its own.
   */
  const weeks = data.weeks
  const running = weeks.find((week) => week.state === 'current')
  const ordered = running ? [running, ...weeks.filter((week) => week !== running)] : weeks

  return (
    <div>
      <PageHeader
        title={t('plan.block.heading')}
        meta={
          data.block.start_date && data.block.end_date
            ? `${formatDateMedium(data.block.start_date)} – ${formatDateMedium(data.block.end_date)}`
            : undefined
        }
      />

      {/* ------------------------------------------- the block's own facts */}
      <div className="card py-2.5" data-testid="plan-block-head">
        <p className="text-[13.5px] font-medium text-ink-soft">{data.block.name}</p>
        <p className="mt-0.5 text-[12.5px] text-ink-faint">{sourceText(data.block.source)}</p>
        {/*
          The race the block ends on: the athlete's own race, named with
          the day it falls on. A block with no race says why.
        */}
        {data.race ? (
          <p className="mt-1 text-[12.5px] text-ink-muted" data-testid="plan-block-race">
            {t('plan.block.race', { date: formatDateMedium(data.race.date) })}
            {data.race.label ? <span className="ml-1.5 text-ink-soft">{data.race.label}</span> : null}
          </p>
        ) : data.race_unavailable ? (
          <p className="mt-1 text-[12.5px] text-ink-muted" data-testid="plan-block-no-race">
            {data.race_unavailable}
          </p>
        ) : null}
      </div>

      {/* ------------------------------------------- the weeks of the block */}
      {ordered.map((week) => (
        <Week key={week.week_start} week={week} race={data.race} />
      ))}
    </div>
  )
}
