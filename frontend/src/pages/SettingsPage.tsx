/**
 * Settings.
 *
 * Three inputs change what the app says: the weekly goal, a pause, and
 * the connection. Everything else here is plumbing — the import, the
 * storage and About.
 *
 * **The voice is the hard part of this screen.** Nothing on it tells the
 * athlete what to do with their training, and nothing on it is a verdict.
 * "Delete all data" is a fact about a button, not a command to the
 * athlete; the promise is a fact about the app.
 *
 * Three rules the screen holds:
 *
 *   - **the goal is one number, and a blank is no goal.** The app never
 *     invents a default, and a goal of zero would read as a failure
 *     rather than as the absence of one;
 *   - **the key is never here.** The connection shows the last four
 *     characters of the key and nothing else — and on the phone the
 *     action opens the native setup screen, because the field is the
 *     desktop's alone;
 *   - **the one destructive action says exactly what it deletes**, and it
 *     takes the word.
 */

import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'
import { Link, useSearchParams } from 'react-router-dom'
import { api } from '../lib/api'
import { connectGarmin } from '../lib/connect'
import { formatDateShort, formatRelative, renderedText } from '../lib/format'
import { currentHost } from '../lib/transport'
import type { ChallengeKind, PauseReason } from '../lib/types'
import { t } from '../i18n'
import { FitImport } from '../components/FitImport'
import { KeyField } from '../components/KeyField'
import { PlanImport } from '../components/PlanImport'
import { PageHeader } from '../ui/layout/PageHeader'
import { SyncControls } from '../components/SyncControls'
import { UpdateSettings } from '../components/UpdateSettings'
import { Choice, Field, Notice, SettingRow, SettingsGroup } from '../ui/settings/SettingsGroup'
import { HeartRatesCard } from './heartRates'
import { ThresholdCard } from './threshold'
import { RacesCard } from './races'

/** The reasons a pause can have. The athlete's own words for it. */
const REASONS: { value: string; label: string }[] = [
  { value: 'travel', label: t('settings.pause.reason.travel') },
  { value: 'sick', label: t('settings.pause.reason.sick') },
  { value: 'injured', label: t('settings.pause.reason.injured') },
  { value: '', label: t('settings.pause.reason.none') },
]

/** The word the delete takes. */
const CONFIRMATION = t('settings.delete.word')

export function SettingsPage() {
  const [params] = useSearchParams()
  const requested = params.get('section')
  const section = ['training', 'files', 'about'].includes(requested ?? '') ? requested : 'data'
  const settings = useQuery({ queryKey: ['settings'], queryFn: api.settings })
  const connection = useQuery({ queryKey: ['auth-status'], queryFn: api.authStatus })
  const health = useQuery({ queryKey: ['health'], queryFn: api.health })
  const client = useQueryClient()

  const [goal, setGoal] = useState<string | null>(null)
  const [challengeKind, setChallengeKind] = useState<ChallengeKind>('run_distance')
  const [challengeKm, setChallengeKm] = useState<string | null>(null)
  const [challengeLabel, setChallengeLabel] = useState<string | null>(null)
  const [notice, setNotice] = useState<string | null>(null)
  const [goalNotice, setGoalNotice] = useState<string | null>(null)
  const [pauseNotice, setPauseNotice] = useState<string | null>(null)
  const [pauseStart, setPauseStart] = useState<string | null>(null)
  const [pauseEnd, setPauseEnd] = useState<string | null>(null)
  const [pauseReason, setPauseReason] = useState<string | null>(null)
  const [offsetValue, setOffsetValue] = useState<string | null>(null)
  const [offsetNotice, setOffsetNotice] = useState<string | null>(null)
  const [showKey, setShowKey] = useState(false)
  const setup = useMutation({ mutationFn: () => connectGarmin() })
  const [confirming, setConfirming] = useState(false)
  const [confirmation, setConfirmation] = useState('')

  const save = useMutation({
    mutationFn: (change: Parameters<typeof api.saveSettings>[0]) => api.saveSettings(change),
    onSuccess: (state, change) => {
      // The api answers with the whole state, so the screen never has to
      // guess what it did with the number it sent.
      client.setQueryData(['settings'], state)
      if ('goal_km' in change) {
        setGoalNotice(
          change.goal_km === null ? t('settings.goal.cleared') : t('settings.goal.saved'),
        )
        setGoal(null)
      }
      if ('challenges' in change) {
        setChallengeKm(null)
        setChallengeLabel(null)
      }
      if ('pause' in change) {
        setPauseNotice(
          change.pause === null ? t('settings.pause.cleared') : t('settings.pause.saved'),
        )
        setPauseStart(null)
        setPauseEnd(null)
        setPauseReason(null)
      }
      if ('utc_offset' in change) {
        setOffsetNotice(
          change.utc_offset === null
            ? t('settings.calendar.cleared')
            : t('settings.calendar.saved'),
        )
        setOffsetValue(null)
      }
      void client.invalidateQueries({ queryKey: ['insights-today'] })
      void client.invalidateQueries({ queryKey: ['plan-week'] })
      void client.invalidateQueries({ queryKey: ['insights-challenges'] })
    },
  })

  const exportBackup = useMutation({
    mutationFn: async () => {
      if (currentHost() === 'native') {
        const open = window.__stride_bridge__?.openData
        if (!open) throw new Error(t('settings.storage.exportFailed'))
        await open()
        return null
      }
      throw new Error(t('settings.storage.exportFailed'))
    },
    onError: () => setNotice(t('settings.storage.exportFailed')),
  })

  const deleteAll = useMutation({
    mutationFn: () => api.deleteEverything(confirmation),
    onSuccess: (result) => {
      setNotice(result.deleted ? t('settings.storage.deleted') : null)
      setConfirming(false)
      setConfirmation('')
    },
  })

  const state = settings.data
  const link = connection.data
  const version = health.data?.version ?? null

  if (settings.isPending) {
    return (
      <div>
        <PageHeader title={t('settings.heading')} />
        <p className="text-[14px] text-ink-muted">{t('common.loading')}</p>
      </div>
    )
  }

  if (!state) {
    return (
      <div>
        <PageHeader title={t('settings.heading')} />
        <div className="card py-6 text-center">
          <p className="text-[14px] text-ink-soft">{t('common.error')}</p>
          <button
            type="button"
            className="tap mt-3 inline-flex items-center rounded-md border border-edge bg-surface px-4 text-[14px] font-semibold text-ink-soft"
            onClick={() => {
              settings.refetch()
            }}
          >
            {t('today.state.retry')}
          </button>
        </div>
      </div>
    )
  }

  // The goal's field: the number the api sent, and what the athlete has
  // typed since. A blank field is no goal.
  const goalSent = state.goal.km === null ? '' : String(state.goal.km)
  const goalValue = goal ?? goalSent
  const goalChanged = goal !== null && goal !== goalSent

  // The pause's fields: the api's pause, until the athlete changes one.
  const startValue = pauseStart ?? state.pause?.start_date ?? ''
  const endValue = pauseEnd ?? state.pause?.end_date ?? ''
  const reasonValue = pauseReason ?? state.pause?.reason ?? ''

  return (
    <div>
      <PageHeader title={t('settings.heading')} />

      <section className="card mb-3 border-brand-200 bg-brand-50 py-4">
        <h2 className="text-[16px] font-semibold text-brand-700">{t('common.local')}</h2>
        <p className="mt-1 text-[14px] text-ink-soft">{t('common.saved')}</p>
      </section>
      <nav className="mb-3 flex flex-wrap gap-1" aria-label={t('settings.sections')}>
        {(
          [
            ['data', 'settings.tab.data'],
            ['training', 'settings.preferences'],
            ['files', 'settings.import.heading'],
            ['about', 'settings.about.heading'],
          ] as const
        ).map(([key, label]) => (
          <Link
            key={key}
            to={`/settings?section=${key}`}
            aria-current={section === key ? 'page' : undefined}
            className={`tap-inline rounded-md px-3 text-[13px] font-semibold ${section === key ? 'bg-brand-600 text-white' : 'text-ink-muted hover:bg-brand-50'}`}
          >
            {t(label)}
          </Link>
        ))}
      </nav>
      <div className="settings-grid">
        {section === 'data' ? (
          <SettingsGroup title={t('settings.connection.heading')} testId="settings-connection">
            <SettingRow
              label={t('settings.connection.status')}
              value={
                connection.isError
                  ? t('settings.connection.unknown')
                  : connection.isPending
                    ? t('common.loading')
                    : link?.connected
                      ? t('settings.connection.connected')
                      : t('settings.connection.notConnected')
              }
              testId="settings-connection-state"
            />
            <div className="mt-2">
              <SyncControls details />
            </div>
            <details className="mt-2 text-[13px] text-ink-muted">
              <summary className="tap-inline cursor-pointer">
                {t('settings.connection.manage')}
              </summary>
              <SettingRow
                label={t('settings.connection.key')}
                value={link?.key_last4 ?? '—'}
                testId="settings-connection-key"
              />
              <SettingRow
                label={t('settings.connection.lastSync')}
                value={
                  link?.last_sync_at
                    ? formatRelative(link.last_sync_at)
                    : t('settings.connection.never')
                }
                testId="settings-connection-sync"
              />
              <p className="mt-1 text-[12.5px] text-ink-faint">
                {t('settings.connection.keyNote')}
              </p>
              {connection.isSuccess && link?.connected && !showKey ? (
                <div className="mt-2">
                  <button
                    type="button"
                    className="tap inline-flex items-center rounded-md border border-edge bg-surface px-4 text-[14px] font-semibold text-ink-soft"
                    data-testid="settings-reconnect"
                    onClick={() => {
                      if (currentHost() === 'native') {
                        setup.mutate()
                        return
                      }
                      setShowKey(true)
                    }}
                  >
                    {currentHost() === 'native'
                      ? t('settings.connection.setup')
                      : t('settings.connection.reconnect')}
                  </button>
                </div>
              ) : null}
            </details>
            {showKey ? (
              <div className="mt-3">
                <KeyField />
              </div>
            ) : null}
            {setup.isError ? <p role="alert">{t('today.state.connectFailed')}</p> : null}
            {connection.isSuccess && !link?.connected && !showKey ? (
              <button
                type="button"
                className="tap mt-2 rounded-md bg-brand-600 px-4 text-[14px] font-semibold text-white"
                disabled={setup.isPending}
                onClick={() => {
                  if (currentHost() === 'native') setup.mutate()
                  else setShowKey(true)
                }}
              >
                {t('settings.connection.connect')}
              </button>
            ) : null}
          </SettingsGroup>
        ) : null}
        {/*
        The run update's own settings: which model writes, which model
        reviews, and whether anything may leave the machine at all.

        They live beside the connection and not inside it: the feature is
        off until it is turned on, and the key is never here — the
        settings name the environment variable it is read from.
      */}
        {section === 'data' ? <UpdateSettings /> : null}

        {/* -------------------------------------------- the challenges */}
        {section === 'training' ? (
          <SettingsGroup title={t('challenge.heading')} testId="settings-challenges">
            {state.challenges.length > 0 ? (
              <ul className="space-y-1.5" data-testid="settings-challenges-list">
                {state.challenges.map((challenge) => (
                  <li
                    key={`${challenge.kind}:${challenge.km}`}
                    className="flex items-baseline justify-between gap-3"
                  >
                    <span className="min-w-0 text-[13.5px] text-ink-soft">
                      {challenge.label ??
                        t(
                          challenge.kind === 'run_distance'
                            ? 'challenge.kind.run'
                            : 'challenge.kind.week',
                        )}
                      <span className="text-ink-faint"> · {challenge.km} km</span>
                    </span>
                    <button
                      type="button"
                      className="tap shrink-0 text-[12.5px] font-semibold text-brand-700 underline"
                      data-testid={`settings-challenge-remove-${challenge.kind}-${challenge.km}`}
                      onClick={() =>
                        save.mutate({
                          challenges: state.challenges
                            .filter(
                              (other) =>
                                !(other.kind === challenge.kind && other.km === challenge.km),
                            )
                            .map((other) => ({
                              kind: other.kind,
                              km: other.km,
                              label: other.label,
                            })),
                        })
                      }
                    >
                      {t('challenge.remove')}
                    </button>
                  </li>
                ))}
              </ul>
            ) : (
              <p className="text-[13px] text-ink-muted" data-testid="settings-challenges-none">
                {t('challenge.empty')}
              </p>
            )}
            <div className="mt-3 space-y-2">
              <label className="block">
                <span className="block caps">{t('challenge.add')}</span>
                <select
                  value={challengeKind}
                  onChange={(event) => setChallengeKind(event.target.value as ChallengeKind)}
                  data-testid="settings-challenge-kind"
                  className="tap mt-1 w-full rounded-md border border-edge bg-surface px-3 text-[15px] text-ink"
                >
                  <option value="run_distance">{t('challenge.kind.run')}</option>
                  <option value="week_distance">{t('challenge.kind.week')}</option>
                </select>
              </label>
              <Field
                label={t('challenge.target')}
                value={challengeKm ?? ''}
                inputMode="decimal"
                onChange={setChallengeKm}
                testId="settings-challenge-km"
              />
              <Field
                label={t('challenge.label')}
                value={challengeLabel ?? ''}
                onChange={setChallengeLabel}
                testId="settings-challenge-label"
              />
              <button
                type="button"
                className="tap inline-flex items-center rounded-md bg-brand-600 px-4 text-[14px] font-semibold text-white disabled:opacity-50"
                disabled={save.isPending}
                data-testid="settings-challenge-add"
                onClick={() => {
                  const km = Number((challengeKm ?? '').trim())
                  if (!Number.isFinite(km) || km <= 0) return
                  save.mutate({
                    challenges: [
                      ...state.challenges.map((other) => ({
                        kind: other.kind,
                        km: other.km,
                        label: other.label,
                      })),
                      {
                        kind: challengeKind,
                        km,
                        label: (challengeLabel ?? '').trim() || null,
                      },
                    ],
                  })
                }}
              >
                {t('challenge.add')}
              </button>
            </div>
          </SettingsGroup>
        ) : null}

        {/* ------------------------------------------ the threshold */}
        {section === 'training' ? (
          <SettingsGroup title={t('settings.threshold.heading')} testId="settings-threshold">
            {/*
              The threshold: the four candidates, the choice in force, and
              the dated history. **The app computes the candidates and the
              athlete chooses one** — it never says which candidate is
              right, and it never carries the note that says what a
              candidate cannot know.
            */}
            <ThresholdCard />
          </SettingsGroup>
        ) : null}

        {/* ------------------------------------------ the heart rates */}
        {section === 'training' ? (
          <SettingsGroup title={t('settings.heartRates.heading')} testId="settings-heart-rates">
            {/*
              The athlete's own heart rates: the declaration in force, the
              bands it produced, and the watch's own floors beside them.

              **The wording is the core's.** The labels of the two numbers,
              the five sources, the source lines and the reasons all come
              from the api, which asks the core's catalogue for them.
            */}
            <HeartRatesCard />
          </SettingsGroup>
        ) : null}

        {/* ---------------------------------------------- the races */}
        {section === 'training' ? (
          <SettingsGroup title={t('settings.races.heading')} testId="settings-races">
            {/*
              The athlete's own races: the anchor for the paces, one of
              the threshold's four candidates, and what an imported plan's
              block is shifted onto.

              **The closed list of labels comes with the answer**, so the
              app offers the labels the rig accepts and holds no second
              copy of the list.
            */}
            <RacesCard />
          </SettingsGroup>
        ) : null}

        {/* ------------------------------------------------ the goal */}
        {section === 'training' ? (
          <SettingsGroup title={t('settings.goal.heading')} testId="settings-goal">
            <Field
              label={t('settings.goal.unit')}
              value={goalValue}
              inputMode="decimal"
              onChange={setGoal}
              testId="settings-goal-input"
            />
            <p className="mt-1.5 text-[13px] text-ink-muted">{t('settings.goal.empty')}</p>
            <div className="mt-2 flex flex-wrap items-center gap-3">
              <button
                type="button"
                className="tap inline-flex items-center rounded-md bg-brand-600 px-4 text-[14px] font-semibold text-white disabled:opacity-50"
                disabled={!goalChanged || save.isPending}
                data-testid="settings-goal-save"
                onClick={() => {
                  const km = goalValue.trim() === '' ? null : Number(goalValue.trim())
                  if (km !== null && (!Number.isFinite(km) || km <= 0)) {
                    setGoalNotice(t('common.invalidGoal'))
                    return
                  }
                  setGoalNotice(null)
                  save.mutate({ goal_km: km })
                }}
              >
                {t('settings.goal.save')}
              </button>
              {state.goal.value ? (
                <span className="text-[13px] text-ink-muted" data-testid="settings-goal-value">
                  {renderedText(state.goal.value)}
                </span>
              ) : (
                <span className="text-[13px] text-ink-muted" data-testid="settings-goal-value">
                  {t('settings.goal.none')}
                </span>
              )}
            </div>
            <Notice text={goalNotice} testId="settings-goal-notice" />
            {save.isError && save.variables && 'goal_km' in save.variables ? (
              <p role="alert" className="mt-2 text-[13px] text-ink-muted">
                {t('common.saveFailed')}
              </p>
            ) : null}
          </SettingsGroup>
        ) : null}

        {/* ----------------------------------------- the calendar */}
        {section === 'training' ? (
          <SettingsGroup title={t('settings.calendar.heading')} testId="settings-calendar">
            {/*
              The hours the athlete's own day is read in. **The offset in
              force is stated, and so is where it came from** — the
              athlete's own when they stated one, and the machine's own
              when they did not. It is a fact about the machine, and never
              a verdict on the athlete.
            */}
            <p className="text-[13px] text-ink-muted" data-testid="settings-calendar-state">
              {state.calendar.source === 'stated'
                ? t('settings.calendar.hint.stated')
                : t('settings.calendar.hint')}
            </p>
            <div className="mt-1">
              <SettingRow
                label={t('settings.calendar.inForce')}
                value={state.calendar.offset_label}
                testId="settings-calendar-in-force"
              />
              <SettingRow
                label={t('settings.calendar.machine')}
                value={state.calendar.machine_offset_label}
                testId="settings-calendar-machine"
              />
            </div>
            <div className="mt-3">
              <Field
                label={t('settings.calendar.label')}
                value={offsetValue ?? state.calendar.stated_offset ?? ''}
                onChange={setOffsetValue}
                placeholder="+05:30"
                testId="settings-calendar-input"
              />
              <p className="mt-1.5 text-[13px] text-ink-muted">{t('settings.calendar.empty')}</p>
              <div className="mt-2 flex flex-wrap items-center gap-3">
                <button
                  type="button"
                  className="tap inline-flex items-center rounded-md bg-brand-600 px-4 text-[14px] font-semibold text-white disabled:opacity-50"
                  disabled={save.isPending}
                  data-testid="settings-calendar-save"
                  onClick={() => {
                    const stated = (offsetValue ?? '').trim()
                    save.mutate({ utc_offset: stated === '' ? null : stated })
                  }}
                >
                  {t('settings.calendar.save')}
                </button>
              </div>
              <Notice text={offsetNotice} testId="settings-calendar-notice" />
            </div>
          </SettingsGroup>
        ) : null}

        {/* ----------------------------------------------- the pause */}
        {section === 'training' ? (
          <SettingsGroup title={t('settings.pause.heading')} testId="settings-pause">
            {state.pause ? (
              <p
                className="text-[14px] font-medium text-ink"
                data-testid="settings-pause-state"
              >
                {state.pause.reason
                  ? t('common.paused.untilReason', {
                      date: formatDateShort(state.pause.end_date),
                      reason: t(
                        state.pause.reason === 'travel'
                          ? 'settings.pause.reason.travel'
                          : state.pause.reason === 'sick'
                            ? 'settings.pause.reason.sick'
                            : 'settings.pause.reason.injured',
                      ),
                    })
                  : t('common.paused.until', { date: formatDateShort(state.pause.end_date) })}
              </p>
            ) : null}

            <div className="mt-2 settings-pair">
              <Field
                label={t('settings.pause.start')}
                type="date"
                value={startValue}
                onChange={setPauseStart}
                testId="settings-pause-start"
              />
              <Field
                label={t('settings.pause.end')}
                type="date"
                value={endValue}
                onChange={setPauseEnd}
                testId="settings-pause-end"
              />
            </div>
            <div className="mt-3">
              <Choice
                label={t('settings.pause.reason')}
                value={reasonValue}
                options={REASONS}
                onChange={setPauseReason}
                testId="settings-pause-reason"
              />
            </div>

            <div className="mt-3 flex flex-wrap items-center gap-3">
              <button
                type="button"
                className="tap inline-flex items-center rounded-md bg-brand-600 px-4 text-[14px] font-semibold text-white disabled:opacity-50"
                disabled={startValue === '' || endValue === '' || save.isPending}
                data-testid="settings-pause-save"
                onClick={() => {
                  setPauseNotice(null)
                  save.mutate({
                    pause: {
                      start_date: startValue,
                      end_date: endValue,
                      reason: reasonValue === '' ? null : (reasonValue as PauseReason),
                    },
                  })
                }}
              >
                {t('settings.pause.save')}
              </button>
              {state.pause ? (
                <button
                  type="button"
                  className="tap-inline text-[13.5px] font-medium text-ink-muted underline underline-offset-2"
                  data-testid="settings-pause-clear"
                  onClick={() => {
                    setPauseNotice(null)
                    save.mutate({ pause: null })
                  }}
                >
                  {t('settings.pause.clear')}
                </button>
              ) : null}
            </div>
            <Notice text={pauseNotice} testId="settings-pause-notice" />
            {save.isError && save.variables && 'pause' in save.variables ? (
              <p role="alert" className="mt-2 text-[13px] text-ink-muted">
                {t('common.saveFailed')}
              </p>
            ) : null}
          </SettingsGroup>
        ) : null}

        {/* ----------------------------------------------- the import */}
        {section === 'files' ? (
          <SettingsGroup title={t('settings.import.heading')} testId="settings-import">
            <p className="mb-2 caps">
              {t('settings.import.fit')}
            </p>
            <FitImport />
            <p className="mb-2 mt-4 caps">
              {t('settings.import.plan')}
            </p>
            <PlanImport />
          </SettingsGroup>
        ) : null}

        {/* -------------------------------------------------- about */}
        {section === 'about' ? (
          <SettingsGroup title={t('settings.about.heading')} testId="settings-about">
            {/*
            The version, in the app's own words and the api's own number:
            the app holds no version of its own.
          */}
            <SettingRow
              label={t('status.version', { version: version ?? '—' })}
              testId="settings-about-version"
            />
            <SettingRow
              label={t('settings.about.licence')}
              value={t('settings.about.licenceValue')}
              testId="settings-about-licence"
            />
            <SettingRow
              label={t('settings.about.source')}
              value={
                <a
                  href={t('settings.about.sourceUrl')}
                  target="_blank"
                  rel="noreferrer"
                  className="underline underline-offset-2"
                >
                  {t('settings.about.sourceValue')}
                </a>
              }
              testId="settings-about-source"
            />
            <p className="mt-2 text-[14px] text-ink-soft" data-testid="settings-about-promise">
              {t('common.promise')}
            </p>
          </SettingsGroup>
        ) : null}

        {/* ----------------------------------------------- the storage */}
        {section === 'data' ? (
          <SettingsGroup title={t('settings.storage.heading')} testId="settings-storage">
            {/*
            The database's size is a fact about the host's disk, and it is
            only shown when the api answers it: a size that changes from
            one moment to the next is not a fact the app can hold.
          */}
            {state.storage.size ? (
              <SettingRow
                label={t('settings.storage.size')}
                value={renderedText(state.storage.size)}
                testId="settings-storage-size"
              />
            ) : null}
            <div className="mt-2 flex flex-wrap items-center gap-3">
              {currentHost() === 'http' ? (
                <a
                  href="/rig/tools"
                  data-testid="settings-export"
                  className="tap-inline rounded-md border border-edge bg-surface px-4 text-[14px] font-semibold text-ink-soft"
                >
                  {t('settings.storage.yourData')}
                </a>
              ) : (
                <button
                  type="button"
                  className="tap inline-flex items-center rounded-md border border-edge bg-surface px-4 text-[14px] font-semibold text-ink-soft disabled:opacity-50"
                  disabled={exportBackup.isPending}
                  data-testid="settings-export"
                  onClick={() => {
                    setNotice(null)
                    exportBackup.mutate()
                  }}
                >
                  {t('settings.storage.yourData')}
                </button>
              )}
            </div>

            {/* The one destructive action, and it is last. */}
            <div className="mt-4 border-t border-edge pt-3">
              {confirming ? (
                <div data-testid="settings-delete-confirm">
                  <p className="text-[13.5px] text-ink-soft">{t('settings.delete.what')}</p>
                  <p className="text-[13.5px] text-ink-soft">{t('settings.delete.undo')}</p>
                  <p className="mt-2 text-[13px] text-ink-muted">
                    {t('settings.delete.confirm')}
                  </p>
                  <input
                    type="text"
                    value={confirmation}
                    autoComplete="off"
                    spellCheck={false}
                    onChange={(event) => setConfirmation(event.target.value)}
                    data-testid="settings-delete-input"
                    className="tap mt-1 w-full rounded-md border border-edge bg-surface px-3 font-mono text-[14px] text-ink outline-none focus:border-brand-400"
                  />
                  <div className="mt-3 flex flex-wrap items-center gap-3">
                    <button
                      type="button"
                      className="tap inline-flex items-center rounded-md border border-edge bg-surface px-4 text-[14px] font-semibold text-ink-soft disabled:opacity-50"
                      disabled={confirmation !== CONFIRMATION || deleteAll.isPending}
                      data-testid="settings-delete-confirm-button"
                      onClick={() => {
                        deleteAll.mutate()
                      }}
                    >
                      {t('settings.delete.action')}
                    </button>
                    <button
                      type="button"
                      className="tap-inline text-[13.5px] font-medium text-ink-muted underline underline-offset-2"
                      onClick={() => {
                        setConfirming(false)
                        setConfirmation('')
                      }}
                    >
                      {t('common.close')}
                    </button>
                  </div>
                </div>
              ) : (
                <button
                  type="button"
                  className="tap inline-flex items-center rounded-md border border-edge bg-surface px-4 text-[14px] font-semibold text-ink-soft"
                  data-testid="settings-delete"
                  onClick={() => {
                    setNotice(null)
                    setConfirming(true)
                  }}
                >
                  {t('settings.storage.delete')}
                </button>
              )}
            </div>
            <Notice text={notice} testId="settings-notice" />
            {deleteAll.isError ? (
              <p role="alert" className="mt-2 text-[13px] text-ink-muted">
                {t('common.error')}
              </p>
            ) : null}
          </SettingsGroup>
        ) : null}
      </div>
    </div>
  )
}
