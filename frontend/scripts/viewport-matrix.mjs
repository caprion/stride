#!/usr/bin/env node
/**
 * The viewport matrix.
 *
 * Six widths, every screen, on a real browser: no horizontal scroll, no
 * clipped labels, tap targets of at least 44 px at compact, the same four
 * destinations everywhere, and the screen's primary action reachable
 * without a horizontal scroll.
 *
 * The browser is real, because jsdom has no layout engine and "no
 * horizontal scroll" is a layout claim.
 *
 *   node scripts/viewport-matrix.mjs
 */

import { spawn, spawnSync } from 'node:child_process'
import { existsSync, readdirSync, statSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { chromium } from 'playwright-core'

const here = dirname(fileURLToPath(import.meta.url))
const root = join(here, '..')
// the port may be given, so two worktrees can run the gate at once
const port = Number(process.env.STRIDE_MATRIX_PORT ?? 4173)
const base = `http://127.0.0.1:${port}`

/** The six widths the gate runs at. */
const VIEWPORTS = [
  { name: '360x640 small phone', width: 360, height: 640 },
  { name: '390x844 phone', width: 390, height: 844 },
  { name: '430x932 large phone', width: 430, height: 932 },
  { name: '768x1024 tablet', width: 768, height: 1024 },
  { name: '1024x768 landscape', width: 1024, height: 768 },
  { name: '1280x800 desktop', width: 1280, height: 800 },
]

/**
 * The screens the gate runs at.
 *
 * `chrome: false` is the first-run page: it stands alone, with no app
 * chrome and no destinations, so the destination set does not apply to
 * it. `fixture` is the state the screen is reviewed in.
 */
const ROUTES = [
  {
    path: '/',
    name: 'Today',
    primary: '[data-testid="today-session"]',
    // The hero with a route on it, so the map is in the layout: the
    // cockpit's map is the wide widths' business, and the phone has none.
    fixture: 'route',
    wideOnly: '[data-testid="today-hero-route"]',
  },
  {
    path: '/runs',
    name: 'Runs',
    primary: '[data-testid="run-101"]',
    // The feed with a route on it, so the thumbnail is in the layout.
    fixture: 'route',
    wideOnly: '[data-testid="run-route"]',
  },
  {
    path: '/runs/101',
    name: 'Activity',
    primary: '[data-testid="activity-detail"]',
    fixture: 'route',
  },
  {
    // The run film: reached by an explicit action on the run detail, and
    // drawn by the app from the series the answer carries.
    path: '/runs/101/film',
    name: 'Run film',
    primary: '[data-testid="film"]',
    fixture: 'film',
  },
  {
    // The heatmap: reached by an explicit action, and drawn by the app
    // itself from the cells the answer carries.
    path: '/heatmap',
    name: 'Heatmap',
    primary: '[data-testid="heatmap-grid"]',
  },
  {
    path: '/progress',
    name: 'Progress',
    primary: '[data-testid="progress-headline"]',
    /*
      The narrow layout: below the compact band the Progress screen is
      **an index of the questions** — six rows, each with the athlete's
      answer — and the dashboard of panels is not on the screen at all.
      From the medium band up the dashboard is the screen, and the index
      is not.
    */
    bands: [
      {
        maxWidth: 599,
        shown: '[data-testid="progress-index"]',
        hidden: '[data-testid="progress-dashboard"]',
      },
      {
        minWidth: 600,
        shown: '[data-testid="progress-dashboard"]',
        hidden: '[data-testid="progress-index"]',
      },
    ],
  },
  {
    // The athlete profile: a destination of its own, with its own wall
    // on the wide screens and its own index on the phone.
    path: '/profile',
    name: 'Athlete profile',
    primary: '[data-testid="profile-range"]',
    bands: [
      {
        maxWidth: 599,
        shown: '[data-testid="profile-index"]',
        hidden: '[data-testid="profile-dashboard"]',
      },
      {
        minWidth: 600,
        shown: '[data-testid="profile-dashboard"]',
        hidden: '[data-testid="profile-index"]',
      },
    ],
  },
  {
    // The index opens one panel at a time: this is that doorway.
    path: '/progress/week',
    name: 'Progress · this week',
    primary: '[data-testid="progress-panel-week"]',
  },
  {
    // A panel of the athlete profile: the shape, on its own page.
    path: '/profile/shape',
    name: 'Athlete profile · the shape',
    primary: '[data-testid="profile-panel-shape"]',
  },
  {
    // The athlete's shape: the same panel, on its own. The chart has to
    // read at 390 pixels: the labels shrink, the chart does not overflow.
    //
    // **The old link still opens it.** The shape is a panel of the
    // athlete profile now, and the link that was saved last month still
    // lands on it — under the profile, and with the back link pointing
    // at the place it came from.
    path: '/progress/shape',
    name: 'Progress · the shape',
    primary: '[data-testid="profile-panel-shape"]',
  },
  {
    // The pace: a panel of Progress now, and the panel draws the cloud
    // and the bands.
    path: '/progress/pace',
    name: 'Progress · the pace',
    primary: '[data-testid="progress-panel-pace"]',
  },
  {
    // The cost curve: the drill-through behind the ladder, on its own
    // panel.
    path: '/progress/curve',
    name: 'Progress · the cost curve',
    primary: '[data-testid="progress-panel-curve"]',
  },
  {
    // The ledger's two blocks: the app's own zone time and the watch's
    // own zone minutes.
    path: '/progress/zone-time',
    name: 'Progress · where the time went',
    primary: '[data-testid="progress-panel-zone-time"]',
  },
  {
    // The programmes the athlete can adopt: the four, with the entry
    // requirement beside their own mileage.
    path: '/plan/bases',
    name: 'Plan · the programmes',
    primary: '[data-testid="plan-bases"]',
  },
  {
    // The year, as a film: the months, the calendar of the days and what
    // changed. It is a page reached from Progress, not a destination.
    path: '/year',
    name: 'Year',
    primary: '[data-testid="year-months"]',
  },
  { path: '/body', name: 'Body', primary: '[data-testid="body-signals"]' },
  { path: '/plan', name: 'Plan week', primary: '[data-testid="plan-week"]' },
  {
    // The whole plan: every week of the block in force, on one surface.
    // It is reached from the plan's week, and it is a page and not a
    // destination.
    path: '/plan/block',
    name: 'Plan · the whole plan',
    primary: '[data-testid="plan-block-head"]',
  },
  { path: '/compare/101', name: 'Compare', primary: '[data-testid="compare-metrics"]' },
  { path: '/settings', name: 'Settings', primary: '[data-testid="settings-connection"]' },
  { path: '/settings?section=training', name: 'Training preferences', primary: '[data-testid="settings-goal"]' },
  { path: '/settings?section=files', name: 'Imports', primary: '[data-testid="settings-import"]' },
  { path: '/settings?section=about', name: 'About', primary: '[data-testid="settings-about"]' },
  {
    path: '/connect',
    name: 'Connect',
    primary: '[data-testid="key-input"]',
    chrome: false,
    fixture: 'fresh',
  },
]

/**
 * The five destinations — the set that must never change.
 *
 * The athlete profile is one of them, and the phone's tab bar has to
 * carry all five and the settings link without squashing a tap target.
 */
const DESTINATIONS = ['/', '/runs', '/progress', '/profile', '/body']

/**
 * The width the app calls wide.
 *
 * The shell's wide arrangement — the left rail — begins here, and it is
 * where the blocks that need room for themselves appear.
 */
const WIDE = 1024

// ------------------------------------------------------------------ build

function newestSourceMtime(dir) {
  let newest = 0
  for (const name of readdirSync(dir)) {
    const path = join(dir, name)
    const info = statSync(path)
    if (info.isDirectory()) newest = Math.max(newest, newestSourceMtime(path))
    else newest = Math.max(newest, info.mtimeMs)
  }
  return newest
}

function ensureBuild() {
  const dist = join(root, 'dist/index.html')
  const sources = Math.max(
    newestSourceMtime(join(root, 'src')),
    statSync(join(root, 'index.html')).mtimeMs,
  )
  if (existsSync(dist) && statSync(dist).mtimeMs >= sources) return
  console.log('building the bundle…')
  const result = spawnSync('npx', ['vite', 'build'], {
    cwd: root,
    stdio: 'inherit',
    env: process.env,
  })
  if (result.status !== 0) {
    console.error('the bundle did not build')
    process.exit(1)
  }
}

// ----------------------------------------------------------------- server

async function startServer() {
  const vite = join(root, 'node_modules/.bin/vite')
  const child = spawn(
    vite,
    ['preview', '--port', String(port), '--strictPort', '--host', '127.0.0.1'],
    {
      cwd: root,
      stdio: ['ignore', 'pipe', 'pipe'],
      detached: true,
    },
  )
  child.stdout.on('data', () => {})
  child.stderr.on('data', (chunk) => process.stderr.write(chunk))

  const stop = () => {
    try {
      process.kill(-child.pid, 'SIGTERM')
    } catch {
      child.kill('SIGTERM')
    }
  }

  // Twenty seconds is enough on a warm machine and not enough on a cold CI
  // runner, where the preview server is starting for the first time.
  for (let attempt = 0; attempt < 300; attempt += 1) {
    try {
      const response = await fetch(base)
      if (response.ok) return { stop }
    } catch {
      /* not up yet */
    }
    await new Promise((resolve) => setTimeout(resolve, 200))
  }
  stop()
  throw new Error('the preview server did not start')
}

// ------------------------------------------------------------------ gates

/**
 * The checks, run inside the page.
 *
 * They are written as one function so the browser does exactly one round
 * trip per screen.
 */
const IN_PAGE_CHECKS = `
() => {
  const problems = []
  const doc = document.documentElement

  // 1. No horizontal page scroll.
  if (doc.scrollWidth > doc.clientWidth + 1) {
    problems.push('the page scrolls sideways: ' + doc.scrollWidth + ' > ' + doc.clientWidth)
  }

  // 2. No horizontal scroll inside the content column either.
  const main = document.querySelector('.shell__main')
  if (main && main.scrollWidth > main.clientWidth + 1) {
    problems.push('the content scrolls sideways: ' + main.scrollWidth + ' > ' + main.clientWidth)
  }

  const visible = (element) => {
    const style = getComputedStyle(element)
    if (style.display === 'none' || style.visibility === 'hidden') return false
    const box = element.getBoundingClientRect()
    return box.width > 0 && box.height > 0
  }

  // 3. Nothing sticks out past the right edge of the window.
  for (const element of document.querySelectorAll('body *')) {
    if (!visible(element)) continue
    const box = element.getBoundingClientRect()
    if (box.right > window.innerWidth + 1) {
      problems.push('an element sticks out past the right edge: ' + element.tagName + '.' + element.className)
      break
    }
  }

  // 4. No clipped labels: an element that hides its overflow and still
  //    has more text than fits is a truncated label.
  for (const element of document.querySelectorAll('body *')) {
    if (!visible(element)) continue
    if (element.children.length > 0) continue
    const style = getComputedStyle(element)
    if (style.overflowX !== 'hidden' && style.textOverflow !== 'ellipsis') continue
    if (element.scrollWidth > element.clientWidth + 1) {
      problems.push('a label is clipped: "' + element.textContent.trim().slice(0, 40) + '"')
    }
  }

  // 5. Tap targets.
  const compact = window.innerWidth < 600
  for (const element of document.querySelectorAll('.tap, button, nav a')) {
    if (!visible(element)) continue
    const box = element.getBoundingClientRect()
    const minimum = compact ? 44 : 32
    if (box.height < minimum - 0.5 || box.width < minimum - 0.5) {
      problems.push('a tap target is smaller than ' + minimum + 'px: ' + Math.round(box.width) + 'x' + Math.round(box.height))
    }
  }

  // 6. Every chart's axis label carries a unit, and the unit is the
  //    core's own words ("148 bpm", "5:24 /km"). A bare number on an
  //    axis is the app printing a domain number on its own.
  //
  //    **The one exception is a dimensionless quantity.** The training
  //    load is not measured in anything: the core renders it as the
  //    number itself, so its ticks carry no unit and say so with the
  //    data-dimensionless attribute. Those ticks are the core's words,
  //    not the app's, and inventing a unit for them would be the app
  //    writing the model's wording.
  for (const label of document.querySelectorAll('[data-testid="chart-axis-label"]')) {
    if (label.getAttribute('data-dimensionless') === 'true') continue
    const text = (label.textContent ?? '').trim()
    if (!/[a-z/]+$/i.test(text)) {
      problems.push('a chart axis label carries no unit: "' + text + '"')
      break
    }
  }

  // 7. The destination set.
  const destinations = [...document.querySelectorAll('[data-destination]')]
    .filter(visible)
    .map((element) => element.getAttribute('data-destination'))
  const unique = [...new Set(destinations)].sort()

  const columns = (selector) => {
    const node = document.querySelector(selector)
    return node ? getComputedStyle(node).gridTemplateColumns.split(' ').length : null
  }
  if (window.innerWidth >= 1024) {
    for (const selector of ['.progress-grid', '.compare-grid', '.compare-charts']) {
      const count = columns(selector)
      if (count !== null && count !== 2) problems.push(selector + ' must have two desktop columns, got ' + count)
    }
    const toggle = document.querySelector('.compare-toggle')
    if (toggle && visible(toggle)) problems.push('the compact comparison toggle is visible on desktop')
  }
  const table = document.querySelector('[data-testid="compare-metrics"] table')
  if (table) {
    const positions = [...table.querySelectorAll('thead th')].map((cell) => cell.getBoundingClientRect().right)
    for (const row of table.querySelectorAll('tbody tr')) {
      if ([...row.children].some((cell, index) => Math.abs(cell.getBoundingClientRect().right - positions[index]) > 1)) {
        problems.push('comparison values do not align with their column headers')
        break
      }
    }
  }
  return { problems, destinations, unique }
}
`

// ------------------------------------------------------------------- main

async function main() {
  ensureBuild()
  const server = await startServer()

  const executable = chromium.executablePath()
  if (!existsSync(executable)) {
    server.stop()
    console.error(
      'no chromium for playwright-core at ' +
        executable +
        '\ninstall it with: npx playwright install chromium',
    )
    process.exit(1)
  }

  const browser = await chromium.launch()
  const failures = []
  const seenDestinations = new Map()
  let checks = 0

  try {
    for (const viewport of VIEWPORTS) {
      const context = await browser.newContext({
        viewport: { width: viewport.width, height: viewport.height },
        deviceScaleFactor: 1,
      })
      const page = await context.newPage()
      page.on('pageerror', (error) =>
        failures.push(`${viewport.name}: the page threw ${error.message}`),
      )

      for (const route of ROUTES) {
        const url = `${base}${route.path}${route.path.includes('?') ? '&' : '?'}fixtures=${route.fixture ?? 1}`
        await page.goto(url, { waitUntil: 'networkidle' })
        if (route.chrome !== false) {
          await page.waitForSelector('.shell', { state: 'attached', timeout: 10_000 })
        }
        await page.waitForTimeout(150)

        const result = await page.evaluate(`(${IN_PAGE_CHECKS})()`)
        checks += 1

        const label = `${viewport.name} · ${route.name}`
        for (const problem of result.problems) {
          failures.push(`${label}: ${problem}`)
        }

        // The destination set is identical at every width. The first-run
        // page has no destinations at all — it stands alone.
        if (route.chrome !== false) {
          if (result.unique.join(',') !== DESTINATIONS.slice().sort().join(',')) {
            failures.push(
              `${label}: the destination set is [${result.unique.join(', ')}], expected [${DESTINATIONS.join(', ')}]`,
            )
          }
          seenDestinations.set(viewport.name, result.unique.join(','))
        }

        // The primary action is reachable without a horizontal scroll.
        const primary = await page.$(route.primary)
        if (!primary) {
          failures.push(`${label}: the primary action (${route.primary}) is not on the screen`)
        } else {
          const box = await primary.boundingBox()
          if (!box || box.x + box.width > viewport.width + 1) {
            failures.push(`${label}: the primary action is outside the viewport`)
          }
        }

        // A block that belongs to the wide widths only: it is there when
        // there is room for it, and it is not there when there is not.
        if (route.wideOnly) {
          const element = await page.$(route.wideOnly)
          const shown = element ? await element.isVisible() : false
          if (viewport.width >= WIDE && !shown) {
            failures.push(`${label}: ${route.wideOnly} is not shown at the wide widths`)
          }
          if (viewport.width < WIDE && shown) {
            failures.push(`${label}: ${route.wideOnly} is shown at the narrow widths`)
          }
        }

        // The arrangement of a screen that has two of them: the one the
        // band asks for is on the screen, and the other one is not.
        for (const band of route.bands ?? []) {
          if (band.maxWidth !== undefined && viewport.width > band.maxWidth) continue
          if (band.minWidth !== undefined && viewport.width < band.minWidth) continue
          const shown = await page.$(band.shown)
          if (!shown || !(await shown.isVisible())) {
            failures.push(`${label}: ${band.shown} is not shown at this width`)
          }
          const hidden = await page.$(band.hidden)
          if (hidden && (await hidden.isVisible())) {
            failures.push(`${label}: ${band.hidden} is shown at this width`)
          }
        }
      }

      await context.close()
    }
  } finally {
    await browser.close()
    server.stop()
  }

  const sets = new Set(seenDestinations.values())
  if (sets.size !== 1) {
    failures.push(`the destination set differs between widths: ${[...sets].join(' | ')}`)
  }

  if (failures.length > 0) {
    console.error(`viewport matrix: ${failures.length} failure(s) over ${checks} screens\n`)
    for (const failure of failures) console.error(`  ✗ ${failure}`)
    console.error('')
    process.exit(1)
  }

  console.log(
    `viewport matrix: ${checks} screens over ${VIEWPORTS.length} widths — no sideways scroll, no clipped labels, tap targets, one destination set.`,
  )
}

await main()
