/**
 * The athlete's own races: the list, and the form that adds one.
 *
 * **A race is one of the four things only the athlete can give it.** The
 * app had three doors — the threshold, the heart rates and the programme —
 * and this is the fourth: the race is the anchor for the paces, one of the
 * threshold's four candidates, what an imported plan's block is shifted
 * onto, and the athlete's own dot on the cost curve. The rig's own page
 * carried a form for it; the app did not, and the rig's own page is the
 * *host's* face — it is not on the phone.
 *
 * ## What the card says
 *
 * The races the athlete typed, each with its label, its day and its time,
 * and the one the paces come from marked as such. **A race the athlete has
 * not typed is a row that is not there** — the card says so in one line,
 * and it never shows a distance it cannot name.
 *
 * ## What the card never does
 *
 * It never infers a race from the training, it never offers a label the rig
 * does not know (the **closed list travels with the answer**), and it never
 * ranks one race against another.
 */

import { useState } from 'react'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { t } from '../i18n'
import { api } from '../lib/api'
import { ApiError } from '../lib/transport'
import { formatDateMedium, renderedText } from '../lib/format'
import { parseDuration } from '../lib/duration'

/**
 * The races the athlete typed, and the form that adds one.
 */
export function RacesCard() {
  const query = useQuery({
    queryKey: ['athlete-races'],
    queryFn: () => api.athleteRaces(),
  })
  const client = useQueryClient()
  const [label, setLabel] = useState<string>('')
  const [time, setTime] = useState('')
  const [date, setDate] = useState('')
  const [name, setName] = useState('')
  const [notice, setNotice] = useState<string | null>(null)

  const write = useMutation({
    mutationFn: (race: Parameters<typeof api.writeRace>[0]) => api.writeRace(race),
    onSuccess: () => {
      setNotice(t('settings.races.saved'))
      setTime('')
      setName('')
      void client.invalidateQueries({ queryKey: ['athlete-races'] })
      void client.invalidateQueries({ queryKey: ['insights-paces'] })
      void client.invalidateQueries({ queryKey: ['insights-threshold'] })
    },
  })

  const data = query.data
  const labels = data?.labels ?? []
  const failure = write.error instanceof ApiError ? write.error : null

  const add = () => {
    const seconds = parseDuration(time)
    if (!label || seconds === null || !date) {
      setNotice(t('settings.races.incomplete'))
      return
    }
    setNotice(null)
    write.mutate({
      label,
      time_s: seconds,
      date,
      ...(name.trim() === '' ? {} : { name: name.trim() }),
    })
  }

  return (
    <div data-testid="races-card">
      {query.isError && !data ? (
        <p className="text-[13px] text-ink-muted">{t('common.error')}</p>
      ) : null}
      {!data ? (
        <p className="text-[13px] text-ink-muted">{t('common.loading')}</p>
      ) : (
        <>
          {/* The races the athlete typed. */}
          {data.races.length === 0 ? (
            <p className="text-[13px] text-ink-muted" data-testid="races-empty">
              {t('settings.races.empty')}
            </p>
          ) : (
            <ul className="space-y-1" data-testid="races-list">
              {data.races.map((race) => (
                <li key={race.id} className="text-[13px] text-ink-soft">
                  <span className="font-semibold text-ink">{race.label}</span>
                  <span className="ml-2 tabular-nums">{renderedText(race.time)}</span>
                  <span className="ml-2 text-ink-muted">{formatDateMedium(race.date)}</span>
                  {race.name ? (
                    <span className="ml-2 text-ink-muted">{race.name}</span>
                  ) : null}
                  {race.anchor ? (
                    <span className="ml-2 text-brand-700" data-testid={`races-anchor-${race.id}`}>
                      {t('settings.races.anchor')}
                    </span>
                  ) : null}
                </li>
              ))}
            </ul>
          )}

          {/* The form: the label, the time, the day, and the athlete's own name. */}
          <div className="mt-3 grid gap-2 sm:grid-cols-2">
            <label className="flex flex-col gap-1 text-[11.5px] text-ink-muted">
              {t('settings.races.label')}
              <select
                className="tap rounded-md border border-edge bg-surface px-2 py-1 text-[13px] text-ink"
                value={label}
                data-testid="races-label"
                onChange={(event) => setLabel(event.target.value)}
              >
                <option value="">{t('settings.races.pickLabel')}</option>
                {labels.map((option) => (
                  <option key={option} value={option}>
                    {option}
                  </option>
                ))}
              </select>
            </label>
            <label className="flex flex-col gap-1 text-[11.5px] text-ink-muted">
              {t('settings.races.time')}
              <input
                type="text"
                inputMode="numeric"
                placeholder="43:10"
                className="tap rounded-md border border-edge bg-surface px-2 py-1 text-[13px] text-ink"
                value={time}
                data-testid="races-time"
                onChange={(event) => setTime(event.target.value)}
              />
            </label>
            <label className="flex flex-col gap-1 text-[11.5px] text-ink-muted">
              {t('settings.races.date')}
              <input
                type="date"
                className="tap rounded-md border border-edge bg-surface px-2 py-1 text-[13px] text-ink"
                value={date}
                data-testid="races-date"
                onChange={(event) => setDate(event.target.value)}
              />
            </label>
            <label className="flex flex-col gap-1 text-[11.5px] text-ink-muted">
              {t('settings.races.name')}
              <input
                type="text"
                className="tap rounded-md border border-edge bg-surface px-2 py-1 text-[13px] text-ink"
                value={name}
                data-testid="races-name"
                onChange={(event) => setName(event.target.value)}
              />
            </label>
          </div>
          <button
            type="button"
            className="tap mt-2 inline-flex items-center rounded-md bg-brand-600 px-4 text-[14px] font-semibold text-white disabled:opacity-50"
            disabled={write.isPending}
            data-testid="races-add"
            onClick={add}
          >
            {t('settings.races.add')}
          </button>
          {notice ? (
            <p className="mt-2 text-[12px] text-ink-muted" data-testid="races-notice">
              {notice}
            </p>
          ) : null}
          {failure ? (
            <p className="mt-2 text-[12px] text-ink-muted" data-testid="races-refused">
              {t('settings.races.refused')}
            </p>
          ) : null}
        </>
      )}
    </div>
  )
}
