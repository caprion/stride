/**
 * A duration the athlete typed, in seconds.
 *
 * **Two shapes**: `43:10` and `1:12:30`. A plain number is read as
 * seconds. Anything else has no value — and a duration of no value is
 * never zero.
 *
 * This is the app's own reading of the athlete's own writing, and it is
 * the same rule the desktop's race form uses. It is **not** the core's
 * rendering: the core renders a duration it is given, and the app shows
 * what the core rendered.
 */

/**
 * Read a duration the athlete typed.
 *
 * `null` when the text is not a duration: an empty field, a field with
 * letters, a field with four parts, or a duration of no seconds.
 */
export function parseDuration(text: string): number | null {
  const trimmed = text.trim()
  if (trimmed === '') return null
  const parts = trimmed.split(':')
  if (parts.length > 3) return null
  let seconds = 0
  for (const part of parts) {
    const trimmedPart = part.trim()
    if (trimmedPart === '') return null
    const value = Number(trimmedPart)
    if (!Number.isFinite(value) || value < 0) return null
    seconds = seconds * 60 + value
  }
  if (seconds <= 0) return null
  return seconds
}
