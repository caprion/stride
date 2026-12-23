#!/usr/bin/env node
/**
 * Regenerate the public screenshots and the short demo.
 *
 * The captures come from the built app in its synthetic fixture mode
 * (`?fixtures=...`), never from a personal database. Every screen carries
 * the FICTIONAL DEMO DATA banner; the sidebar's "your own data" note is
 * hidden in the captures because the fixture data is invented.
 *
 *   node scripts/media.mjs <output-directory>
 *
 * Requires ffmpeg (H.264 MP4 output). Screenshots are 1600×930 desktop and
 * 390×930 compact; the demo is 1600×900 with no audio.
 */

import { spawn, spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { chromium } from 'playwright-core'

const here = dirname(fileURLToPath(import.meta.url))
const root = join(here, '..')
const out = process.argv[2] ?? join(root, 'shots', 'media')
const port = Number(process.env.STRIDE_MEDIA_PORT ?? 4177)
const base = `http://127.0.0.1:${port}`

const SCREENS = [
  { name: 'stride-today', path: '/', fixture: 'route', width: 1600, height: 930 },
  { name: 'stride-runs', path: '/runs', fixture: 'route', width: 1600, height: 930 },
  { name: 'stride-run', path: '/runs/101/film', fixture: 'film', width: 1600, height: 930 },
  { name: 'stride-body', path: '/body', fixture: '1', width: 1600, height: 930 },
  { name: 'stride-progress', path: '/progress', fixture: '1', width: 1600, height: 930 },
  { name: 'stride-profile', path: '/profile', fixture: '1', width: 1600, height: 930 },
  { name: 'stride-plan', path: '/plan', fixture: '1', width: 1600, height: 930 },
  { name: 'stride-plan-block', path: '/plan/block', fixture: '1', width: 1600, height: 930 },
  { name: 'stride-settings', path: '/settings', fixture: '1', width: 1600, height: 930 },
  { name: 'stride-mobile', path: '/', fixture: 'route', width: 390, height: 930 },
]

const TOUR = [
  { title: 'Today', path: '/', fixture: 'route', seconds: 4.5, scroll: 220 },
  { title: 'Saved runs and calendar', path: '/runs', fixture: 'route', seconds: 4.5, scroll: 260 },
  { title: 'Run film: pace, heart rate, route and splits', path: '/runs/101/film', fixture: 'film', seconds: 5.5, scroll: 160 },
  { title: 'Body: sleep, HRV and resting heart rate', path: '/body', fixture: '1', seconds: 4.5, scroll: 180 },
  { title: 'Progress: the recent work', path: '/progress', fixture: '1', seconds: 4.5, scroll: 200 },
  { title: 'My running: the long pattern', path: '/profile', fixture: '1', seconds: 4.5, scroll: 140 },
  { title: 'Plan week', path: '/plan', fixture: '1', seconds: 4.0, scroll: 0 },
  { title: 'The whole plan', path: '/plan/block', fixture: '1', seconds: 4.0, scroll: 0 },
  { title: 'Settings: data and connection', path: '/settings', fixture: '1', seconds: 3.5, scroll: 0 },
]

const COMPACT_SECONDS = 4.5

function ensureBuild() {
  const result = spawnSync('npx', ['vite', 'build'], { cwd: root, stdio: 'inherit' })
  if (result.status !== 0) process.exit(1)
}

async function startServer() {
  const vite = join(root, 'node_modules/.bin/vite')
  const child = spawn(vite, ['preview', '--port', String(port), '--strictPort', '--host', '127.0.0.1'], {
    cwd: root,
    stdio: ['ignore', 'pipe', 'pipe'],
    detached: true,
  })
  child.stdout.on('data', () => {})
  child.stderr.on('data', (chunk) => process.stderr.write(chunk))
  const stop = () => {
    try {
      process.kill(-child.pid, 'SIGTERM')
    } catch {
      child.kill('SIGTERM')
    }
  }
  for (let attempt = 0; attempt < 150; attempt += 1) {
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

/** Run in every page before the app draws: mark the synthetic capture. */
function injectDemoNotice() {
  const add = () => {
    if (document.getElementById('demo-banner')) return
    const style = document.createElement('style')
    style.textContent = [
      '#root { padding-top: 29px; box-sizing: border-box; }',
      '.shell { height: calc(100dvh - 29px) !important; }',
      '.nav-rail__foot { visibility: hidden !important; }',
      '#demo-banner { position: fixed; top: 0; left: 0; right: 0; height: 29px; background: #0b3a5e; color: #fff;',
      '  display: flex; align-items: center; justify-content: center; font: 600 11px/1 Inter, sans-serif;',
      '  letter-spacing: 0.08em; z-index: 9999; }',
      '#demo-badge { position: fixed; right: 12px; bottom: 10px; background: #0b3a5e; color: #fff;',
      '  padding: 5px 10px; font: 600 10px/1.2 Inter, sans-serif; letter-spacing: 0.08em; z-index: 9999; border-radius: 2px; }',
    ].join('\n')
    document.head.appendChild(style)
    const banner = document.createElement('div')
    banner.id = 'demo-banner'
    banner.textContent = 'FICTIONAL DEMO DATA'
    document.body.appendChild(banner)
    if (window.innerWidth >= 1024) {
      const badge = document.createElement('div')
      badge.id = 'demo-badge'
      badge.textContent = 'FICTIONAL DEMO DATA'
      document.body.appendChild(badge)
    }
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', add)
  else add()
}

async function openPage(browser, width, height, video) {
  const context = await browser.newContext({
    viewport: { width, height },
    deviceScaleFactor: 1,
    ...(video ? { recordVideo: { dir: video.dir, size: video.size } } : {}),
  })
  const page = await context.newPage()
  await page.addInitScript(injectDemoNotice)
  return { context, page }
}

async function goto(page, path, fixture) {
  await page.goto(`${base}${path}?fixtures=${fixture}`, { waitUntil: 'networkidle', timeout: 30000 })
  await page.evaluate(() => document.fonts.ready)
  await page.waitForTimeout(350)
}

function ffmpeg(args) {
  const result = spawnSync('ffmpeg', ['-y', '-loglevel', 'error', ...args], { stdio: 'inherit' })
  if (result.status !== 0) throw new Error('ffmpeg failed')
}

function probeDuration(file) {
  const result = spawnSync('ffprobe', [
    '-v', 'error', '-show_entries', 'format=duration', '-of', 'default=nw=1:nk=1', file,
  ], { encoding: 'utf8' })
  return Number(result.stdout.trim())
}

ensureBuild()
if (!existsSync(out)) mkdirSync(out, { recursive: true })
const server = await startServer()
const work = mkdtempSync(join(tmpdir(), 'stride-media-'))
const browser = await chromium.launch()
const chapters = []
try {
  // ---------------------------------------------------------------- screenshots
  for (const screen of SCREENS) {
    const { context, page } = await openPage(browser, screen.width, screen.height)
    await goto(page, screen.path, screen.fixture)
    await page.screenshot({ path: join(out, `${screen.name}.png`) })
    console.log(`${screen.name}.png`)
    await context.close()
  }

  // ---------------------------------------------------------------- demo, desktop
  const desktopVideo = { dir: join(work, 'desktop'), size: { width: 1600, height: 900 } }
  mkdirSync(desktopVideo.dir, { recursive: true })
  const desktop = await openPage(browser, 1600, 900, desktopVideo)
  const started = Date.now()
  for (const step of TOUR) {
    chapters.push({ title: step.title, seconds: Number(((Date.now() - started) / 1000).toFixed(1)) })
    await goto(desktop.page, step.path, step.fixture)
    if (step.scroll) {
      await desktop.page.evaluate((top) => {
        const main = document.querySelector('.shell__main')
        if (main) main.scrollTo({ top, behavior: 'smooth' })
      }, step.scroll)
    }
    await desktop.page.waitForTimeout(step.seconds * 1000)
  }
  const desktopVideoFile = desktop.page.video()
  await desktop.context.close()
  const desktopRaw = await desktopVideoFile.path()

  // ---------------------------------------------------------------- demo, compact
  const mobileVideo = { dir: join(work, 'mobile'), size: { width: 390, height: 900 } }
  mkdirSync(mobileVideo.dir, { recursive: true })
  chapters.push({ title: 'The same screens at a compact width', seconds: Number(((Date.now() - started) / 1000).toFixed(1)) })
  const mobile = await openPage(browser, 390, 900, mobileVideo)
  await goto(mobile.page, '/', 'route')
  await mobile.page.waitForTimeout(COMPACT_SECONDS * 1000)
  const mobileVideoFile = mobile.page.video()
  await mobile.context.close()
  const mobileRaw = await mobileVideoFile.path()

  // Join the two recordings into one 1600×900 MP4.
  const mp4 = join(out, 'stride-desktop-demo.mp4')
  const filter = '[0:v]fps=25,scale=1600:900[a];[1:v]fps=25,scale=390:900,pad=1600:900:(ow-iw)/2:0:color=0xe9eef4[b];[a][b]concat=n=2:v=1:a=0[out]'
  ffmpeg([
    '-i', desktopRaw, '-i', mobileRaw,
    '-filter_complex', filter, '-map', '[out]', '-an',
    '-c:v', 'libx264', '-preset', 'medium', '-crf', '20', '-pix_fmt', 'yuv420p',
    '-movflags', '+faststart', '-metadata', 'title=Stride: a short screen tour', mp4,
  ])
  console.log('stride-desktop-demo.mp4')

  const duration = probeDuration(mp4)
  const meta = {
    title: 'Stride: a short screen tour',
    app_version: '2.0.0',
    duration_seconds: Number(duration.toFixed(3)),
    resolution: '1600x900',
    codec: 'H.264 / MP4',
    audio: 'None; screen-focused walkthrough',
    period: { from: '2026-02-11', to: '2026-05-13' },
    synthetic_runs: 7,
    synthetic_nights: 30,
    privacy: 'Every observation is invented: the app runs on its synthetic fixture set (7 runs, 30 nights, 2026). No personal database, FIT file, Garmin credential, Garmin account or browser profile supplied the data. The route is a synthetic loop around the fixture anchor at -35.0, -140.0, not a recorded run.',
    map_attribution: 'No map tiles are requested in these captures; they show the local GPS outline. Choosing Street map in the app loads OpenStreetMap tiles: https://www.openstreetmap.org/copyright',
    garmin_account_connected: false,
    chapters,
  }
  writeFileSync(join(out, 'demo-info.json'), JSON.stringify(meta, null, 2) + '\n')
  console.log('demo-info.json')
} finally {
  await browser.close()
  server.stop()
  rmSync(work, { recursive: true, force: true })
}
