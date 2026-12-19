/**
 * The plan import.
 *
 * A plan file — markdown, CSV, JSON or Garmin's own CSV export — becomes
 * a plan block. The file that cannot be read is refused: an unrecognised
 * session is unclassified, never labelled "easy" by guesswork.
 *
 * ## The preview
 *
 * **The file is read before it is written.** The app asks the route to
 * read the file and answer with what it found — the block's name, its
 * days, the kinds the file holds, and its first seven days — and nothing
 * is written until the athlete says so. The preview is the same read the
 * import makes, so the two cannot disagree.
 *
 * ## The refusal
 *
 * **The reason is the most useful part of a refusal.** The reader says
 * where the reading stopped ("the markdown plan could not be read: line 3
 * has no date"), and the app shows that sentence rather than a generic
 * failure.
 *
 * ## The name
 *
 * The block is named by the plan's own name when the file carries one,
 * and by the file's name otherwise — **without its extension**. The
 * preview is where the athlete sees the name and can change it before the
 * block lands.
 */

import { useMutation, useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'
import { api } from '../lib/api'
import { ApiError } from '../lib/transport'
import { formatDateMedium, renderedText } from '../lib/format'
import type { PlanPreview } from '../lib/types'
import { t } from '../i18n'

/**
 * The reason a file was refused.
 *
 * **The route's own sentence**, when it has one: the reader says where the
 * reading stopped, and that is the most useful thing on the screen.
 */
function reasonOf(error: unknown): string {
  if (error instanceof ApiError && error.message) return error.message
  return t('runs.import.failed')
}

export function PlanImport() {
  const client = useQueryClient()
  // The file that was read, and what the reader found in it.
  const [file, setFile] = useState<{ name: string; content: string } | null>(null)
  const [preview, setPreview] = useState<PlanPreview | null>(null)
  const [name, setName] = useState('')
  const [notice, setNotice] = useState<string | null>(null)
  const [reason, setReason] = useState<string | null>(null)

  // The read: the file's own text, and the route's answer about it.
  const look = useMutation({
    mutationFn: async (chosen: File) => {
      const content = await chosen.text()
      const answer = await api.planImport({
        content,
        file_name: chosen.name,
        preview: true,
      })
      return { name: chosen.name, content, preview: answer.preview }
    },
    onSuccess: (answer) => {
      setFile({ name: answer.name, content: answer.content })
      setPreview(answer.preview)
      setName(answer.preview?.name ?? '')
      setNotice(null)
      setReason(null)
    },
    onError: (error) => {
      setFile(null)
      setPreview(null)
      setNotice(null)
      setReason(reasonOf(error))
    },
  })

  // The write: the block lands, with the name the athlete chose.
  const commit = useMutation({
    mutationFn: (chosen: { name: string; content: string; block: string }) =>
      api.planImport({
        content: chosen.content,
        file_name: chosen.name,
        name: chosen.block,
      }),
    onSuccess: (answer) => {
      setFile(null)
      setPreview(null)
      setNotice(answer.imported ? t('plan.import.done') : t('runs.import.failed'))
      setReason(null)
      void client.invalidateQueries()
    },
    onError: (error) => {
      setNotice(null)
      setReason(reasonOf(error))
    },
  })

  return (
    <div data-testid="plan-import">
      <label className="tap flex cursor-pointer items-center justify-center rounded-md border border-edge bg-surface px-4 text-[14px] font-semibold text-ink-soft">
        <input
          type="file"
          accept=".md,.csv,.json"
          className="hidden"
          data-testid="plan-file"
          onChange={(event) => {
            const chosen = event.target.files?.[0]
            event.target.value = ''
            if (!chosen) return
            setNotice(null)
            setReason(null)
            look.mutate(chosen)
          }}
        />
        {look.isPending ? t('plan.import.reading') : t('plan.import')}
      </label>

      {notice ? (
        <p className="mt-2 text-[13.5px] text-ink-soft" data-testid="plan-import-answer">
          {notice}
        </p>
      ) : null}
      {reason ? (
        <p className="mt-2 text-[13.5px] text-ink-soft" data-testid="plan-import-refused">
          {reason}
        </p>
      ) : null}

      {/* What the reader found, before anything is written. */}
      {file && preview ? (
        <section className="mt-3" data-testid="plan-import-preview">
          <h3 className="caps-sm">{t('plan.import.preview.heading')}</h3>
          <label className="mt-1 block">
            <span className="block caps">{t('plan.import.preview.name')}</span>
            <input
              type="text"
              className="tap mt-1 w-full rounded-md border border-edge bg-surface px-2 py-1 text-[13px] text-ink"
              value={name}
              data-testid="plan-import-name"
              onChange={(event) => setName(event.target.value)}
            />
          </label>
          <dl className="mt-2 grid grid-cols-2 gap-x-3 gap-y-1 text-[12.5px]">
            <dt className="text-ink-muted">{t('plan.import.preview.days')}</dt>
            <dd className="text-ink" data-testid="plan-import-days">
              {formatDateMedium(preview.start_date)}
              {preview.end_date ? ` – ${formatDateMedium(preview.end_date)}` : ''}
            </dd>
            <dt className="text-ink-muted">{t('plan.import.preview.sessions')}</dt>
            <dd className="text-ink" data-testid="plan-import-sessions">
              {preview.sessions}
            </dd>
            <dt className="text-ink-muted">{t('plan.import.preview.kinds')}</dt>
            <dd className="text-ink" data-testid="plan-import-kinds">
              {preview.kinds.join(', ')}
            </dd>
            {preview.shifted ? (
              <>
                <dt className="text-ink-muted">{t('plan.import.preview.shifted')}</dt>
                <dd className="text-ink" data-testid="plan-import-shifted">
                  {preview.anchor ? formatDateMedium(preview.anchor) : ''}
                </dd>
              </>
            ) : null}
          </dl>

          {/* The first seven days: the sessions the reader found there. */}
          {preview.week.length > 0 ? (
            <div className="mt-2">
              <h4 className="caps-sm">{t('plan.import.preview.week')}</h4>
              <ul className="mt-0.5 space-y-0.5" data-testid="plan-import-week">
                {preview.week.map((session) => (
                  <li key={`${session.date}-${session.session_type}`} className="text-[12.5px] text-ink-soft">
                    <span className="tabular-nums">{formatDateMedium(session.date)}</span>
                    <span className="ml-2">{session.session_type}</span>
                    {session.target ? (
                      <span className="ml-2 tabular-nums">{renderedText(session.target)}</span>
                    ) : null}
                  </li>
                ))}
              </ul>
            </div>
          ) : null}

          <div className="mt-3 flex flex-wrap items-center gap-3">
            <button
              type="button"
              className="tap inline-flex items-center rounded-md bg-brand-600 px-4 text-[14px] font-semibold text-white disabled:opacity-50"
              disabled={commit.isPending}
              data-testid="plan-import-commit"
              onClick={() => commit.mutate({ name: file.name, content: file.content, block: name })}
            >
              {t('plan.import.confirm')}
            </button>
            <button
              type="button"
              className="tap text-[13px] text-brand-700 underline"
              data-testid="plan-import-dismiss"
              onClick={() => {
                setFile(null)
                setPreview(null)
              }}
            >
              {t('plan.import.dismiss')}
            </button>
          </div>
        </section>
      ) : null}
    </div>
  )
}
