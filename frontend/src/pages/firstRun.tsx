/**
 * The first run: **four things only the athlete can give it**.
 *
 * The rig's own page has carried this list since it was written; the app
 * did not have it, and the rig's own page is the *host's* face — it is not
 * on the phone. So a second athlete on a phone met an empty Today with a
 * connect button and no door.
 *
 * ## What the card is
 *
 * **Four doors, side by side, unranked, each one optional.** A race, a
 * threshold, the heart rates, a programme. Each with what is in force and
 * the place it is entered.
 *
 * ## What the card is not
 *
 * It is not a checklist, and it does not ask for anything. **No answer is
 * refused for being empty** — the rig's rule is a *no value with a reason*,
 * and the reasons already existed: `pace.missing.race`,
 * `threshold.missing.*`, `statement.plan.adoption.none`. A card that gated
 * the app would have to decide what an athlete may see before they have
 * given the app anything, which is a judgement the app makes nowhere else.
 *
 * **It does not nag.** The card is the empty rig's state, not a prompt:
 * once the log holds anything, the card is gone.
 */

import { useQuery } from '@tanstack/react-query'
import { Link } from 'react-router-dom'
import { api } from '../lib/api'
import { formatDateMedium, renderedText } from '../lib/format'
import { t } from '../i18n'

/**
 * One door: the name, the fact in force (or that there is none), and the
 * place it is entered.
 */
function Door({
  name,
  where,
  state,
  to,
  testId,
}: {
  /** The door's own name. */
  name: string
  /** Where the choice is made. */
  where: string
  /** What is in force, or the line that says there is nothing. */
  state: string
  /** Where the door leads. */
  to: string
  /** The test hook. */
  testId: string
}) {
  return (
    <li className="rounded-md border border-edge px-3 py-2" data-testid={testId}>
      <p className="text-[13.5px] font-semibold text-ink">{name}</p>
      <p className="mt-0.5 text-[12.5px] text-ink-muted" data-testid={`${testId}-state`}>
        {state}
      </p>
      <p className="mt-0.5 text-[12px] text-ink-faint">{where}</p>
      <Link to={to} className="tap-inline mt-1 text-[12px] text-brand-700 underline">
        {t('today.firstRun.open')}
      </Link>
    </li>
  )
}

/**
 * The four doors, and what is in force behind each.
 */
export function FirstRunCard() {
  const races = useQuery({ queryKey: ['athlete-races'], queryFn: () => api.athleteRaces() })
  const threshold = useQuery({
    queryKey: ['insights-threshold'],
    queryFn: () => api.insightsThreshold(),
  })
  const heartRates = useQuery({
    queryKey: ['athlete-heart-rates'],
    queryFn: () => api.athleteHeartRates(),
  })
  const plan = useQuery({ queryKey: ['plan-week'], queryFn: () => api.planWeek() })

  const nothing = t('today.firstRun.none')

  // The race in force: the athlete's own latest, with its day.
  const race = races.data?.races[0] ?? null
  const raceState = race
    ? `${race.label} · ${formatDateMedium(race.date)}`
    : nothing

  // The threshold in force: the value, and the day the choice was made.
  const choice = threshold.data?.in_force ?? null
  const thresholdState = choice
    ? [choice.value, formatDateMedium(choice.entered_on)].filter(Boolean).join(' · ')
    : nothing

  // The heart rates in force: the declaration, in the core's own words.
  const declaration = heartRates.data?.declaration ?? null
  const heartRatesState = declaration
    ? [declaration.max?.value, declaration.resting?.value]
        .map((value) => (value ? renderedText(value) : ''))
        .filter((value) => value !== '')
        .join(' · ')
    : nothing

  // The plan in force: the plan's own source line.
  const planState =
    plan.data && plan.data.against.state !== 'none'
      ? (plan.data.against.source_line ?? nothing)
      : nothing

  return (
    <section className="mt-4 text-left" data-testid="today-first-run">
      <h2 className="caps">{t('today.firstRun.heading')}</h2>
      <p className="mt-1 text-[13px] text-ink-muted">{t('today.firstRun.note')}</p>
      <ul className="mt-2 grid gap-2 sm:grid-cols-2">
        <Door
          name={t('today.firstRun.race')}
          where={t('today.firstRun.raceWhere')}
          state={raceState}
          to="/settings?section=training"
          testId="today-first-run-race"
        />
        <Door
          name={t('today.firstRun.threshold')}
          where={t('today.firstRun.thresholdWhere')}
          state={thresholdState}
          to="/settings?section=training"
          testId="today-first-run-threshold"
        />
        <Door
          name={t('today.firstRun.heartRates')}
          where={t('today.firstRun.heartRatesWhere')}
          state={heartRatesState}
          to="/settings?section=training"
          testId="today-first-run-heart-rates"
        />
        <Door
          name={t('today.firstRun.programme')}
          where={t('today.firstRun.programmeWhere')}
          state={planState}
          to="/plan/bases"
          testId="today-first-run-programme"
        />
      </ul>
      {/* The pace the race carries, when the athlete has run one: the
          fact the first run is about. */}
      {race?.pace ? (
        <p className="mt-2 text-[12px] text-ink-faint">
          {race.label} · {renderedText(race.pace)}
        </p>
      ) : null}
    </section>
  )
}
