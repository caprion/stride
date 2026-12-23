# Stride v2 — the frontend: how to change it

The shared Android and desktop UI, written once for every width. You know React; this page is what you need to run it, find your screen, and get past the checks.

- [Run it](#run-it)
- [Find the screen you are changing](#find-the-screen-you-are-changing)
- [What fails the build: the core owns the words and the numbers](#what-fails-the-build-the-core-owns-the-words-and-the-numbers)
- [Look at a screen's states without a backend](#look-at-a-screens-states-without-a-backend)
- [The checks to run before you open a pull request](#the-checks-to-run-before-you-open-a-pull-request)
- [Contracts: what to do if you touch a route or a response shape](#contracts-what-to-do-if-you-touch-a-route-or-a-response-shape)
- [The rules that shape a component: bands, tokens, files, the key](#the-rules-that-shape-a-component-bands-tokens-files-the-key)

Current screenshots and a short demo are in [`../docs/media/README.md`](../docs/media/README.md); they show the real rc.3 interface with entirely fabricated observations. The original [HTML wireframes](../docs/plan.html) are historical design references.

---

## Run it

```
npm --prefix frontend ci
npm --prefix frontend run dev          # http://localhost:5173
npm --prefix frontend run build        # the bundle, in frontend/dist
```

## Find the screen you are changing

**Four destinations, always:** Today · Runs · Progress · Body. Compare and Plan week are contextual — you reach them from a run or from Today, and they are not part of the destination set.

| route | screen |
|---|---|
| `/` | **Today**: recorded weekly distance and linked dates, named latest run, plan and available body observations |
| `/runs` | **Runs**: compact feed, monthly calendar, stored-history date windows, loaded-page text search and two-run comparison selection |
| `/compare/:id` | **Compare**: aligned metric table, named basis, HR/pace signal selection, paired wide charts and compact A/B controls |
| `/runs/:id` | **Activity**: actual name, route/optional street map, pace and HR, visible splits/elevation, notes and matching-night sleep |
| `/progress` | **Progress**: selected-period totals, calendar weeks, saved-history links and separate descriptive pace/HR medians |
| `/body` | **Body**: URL-selected date, seven-day navigation, inline sleep stages and dated HRV/resting-HR history with gaps |
| `/plan` | **Plan week** — the week, and today's plan: *done · planned · not done* |
| `/settings` | **Settings**: Data & connection, Training preferences, Import and About sections |
| `/connect` | **Connect** — the first run. It stands alone: no chrome, no tabs, no destinations |

### Where the shared pieces live

| what | file |
|---|---|
| every string the app writes (chrome only) | `src/i18n/catalogue.ts` |
| the response shapes the screens render | `src/lib/types.ts` |
| the one typed API client | `src/lib/api.ts` |
| the transport under it (native Capacitor bridge, or `fetch` over loopback HTTP) | `src/lib/transport.ts` |
| which host's key surface to use | `src/lib/connect.ts` |
| whether a control can deliver a file | `src/lib/download.ts` |
| chrome formatting only — dates, counts, the sport's own name, the em dash | `src/lib/format.ts` |
| the synthetic fixture set and its variants | `src/fixtures/index.ts` |
| the palette switch | `src/lib/palette` (`setPalette`) |
| every colour, size, radius and shadow | [`tokens.ts`](tokens.ts) |

### Settings

Settings groups data/connection, training preferences, import and About through its section query parameter. Host-owned file actions remain host-owned: desktop opens `/rig`; Android opens the guarded native data screen.

- **the goal** is one number, and **a blank is no goal**. The app never invents a default, and a goal of zero would read as a failure rather than as the absence of one. The number in the field is the api's, in kilometres, and the app sends it back unchanged.
- **the pause** is a start, an end and one of three reasons — travel, sick, injured. While it is on, the app says the plan is paused: *"paused until 19 May · travel"*. The reason is not free text: a run's note is a separate free-text field.
- **the connection** shows Garmin's state and the last sync. The key's four-character identifier stays on the native setup surface on Android. The key action opens the **native setup screen on the phone** — the field is the desktop's alone, because the phone's bridge refuses the key routes by design.
- **the storage** shows the size of the database, an export, and the one destructive action: *delete all data*, behind the typed word. Native passphrase recovery and readable exports are separate from desktop bundles.
- **About** carries the version, the licence, the promise and the source. The version is the one `/health` answered — the app holds no version of its own, and there is one version string in the source.

### Compare

The runs are the athlete's own: the screen asks the **candidates route** which runs there are, leaves out the one it is already on, and puts the nearest distances first. The picker ("Choose a different run") opens and the chosen pair is rendered as A and B. The basis is stated and swapping the pair reverses its deltas.

Runs can also open an explicitly selected pair. Safe return links preserve the originating history window. Neither the picker nor the tray invents an id.

---

## What fails the build: the core owns the words and the numbers

**The core owns the domain's sentences and the domain's numbers** (`docs/contract/core-contract.md` §8). The app renders app chrome only.

So the direction word, the arithmetic, the direction of travel, the Rest line and the pattern sentences **arrive already rendered** — the API sends a sentence, not a template with holes in it. `src/lib/types.ts` says so:

```ts
export interface VitalReading {
  key: VitalKey
  label: string // the catalogue's: "Sleep"
  value_text: string | null // "6 h 10 m"
  direction_text: string | null // "could be better"
  deviation_text: string | null // "1 h 10 m less than your usual"
  travel_text: string | null // "6th night down"
  status_text: string | null // "not enough data for a comparison yet"
  band: VitalBand | null // the numbers the chart draws
}
```

The app's own catalogue (`src/i18n/catalogue.ts`) holds the chrome — the headings, the buttons, the labels, the empty states — and nothing else.

### The numbers are rendered too

The core's `units.rs` is the one implementation of "how do we say 30 seconds" and "how do we say 8.4 km", so the API sends the words beside the numbers, and the app shows the words:

```ts
export interface RenderedValue {
  text: string // "8.4 km", "42 m", "148 bpm", "5:24 /km"
  raw: number | null // the number, for a chart
}
```

`text` is what the athlete reads; `raw` is what a chart draws. **The app has no rounding of its own.** There is no `src/lib/units.ts` and no `src/lib/format.ts` that formats a domain value: `src/lib/format.ts` is the chrome — the dates, the counts, the sport's own name, the em dash for a value that is not there — and nothing else.

A value that is not there crosses as a null value, never as a `text` of "0" and never as a `raw` of zero: the core's renderers return nothing for a missing value (`render_distance(None)` is `None`), so the API sends nothing, and the app shows the em dash.

The app's charts keep their own scales (the x-axis is in minutes, the volume chart is in kilometres). A chart's scale is the app's; a chart's *words* are the core's, and the tooltips show the text the API sent.

Two hosts that disagree about a number is a bug. Two hosts that disagree about a *sentence* is the same bug, and it is worse, because a sentence is what the athlete reads.

### The chart axes

Domain-value axes use the **core's own rendering** of the number: *"148 bpm"*, *"5:24 /km"*, *"38.6 km"*. A bare number on an axis — the pace axis used to be raw seconds — is the app printing a domain number of its own, which is what §8 of the core contract forbids. The axis's ticks are the values the api sent, and their labels are its words.

Elapsed-time scales and chart geometry remain frontend concerns. Their numeric ticks are not another implementation of the core's pace or HR renderer.

### The test that holds the line

A convention is not a rule. The port of `units.rs` was exact, and it still drifted — because nothing failed when it did. So `tests/ownership.test.ts` scans the app's own source for the shapes a second implementation of the domain would take: a formatter for a domain value, a rounding of one, a `format:` hint in the types, a port of the core's units under another name. A chart's own geometry is allowed — the x-axis is in minutes and the volume chart is in kilometres, because a chart's scale is the app's. A chart's *words* are the core's.

### The voice

Every string the app writes lives in `src/i18n/catalogue.ts`, typed and closed:

```ts
export const catalogue = {
  'today.heading': { type: 'status', text: 'Today' },
  // …
} as const
```

The lint (`npm --prefix frontend run lint:voice`) fails the build on:

- a banned word or construction, word for word from the contract — *should · must · take the day · rest day · rest up · rest today · go easy · keep it easy · missed · bad · poor · fail · behind · good · red · readiness score · not recovered · you are ready · you are not ready · ready to · recommended · better to · need to*. (`rest` is banned as a command; the "Rest" summary label on Today is a noun and is exempt.)
- a `direction` string outside the closed set — *better than usual · about usual · could be better*;
- a `pattern` string with no sample size;
- a `statement` string with a hole in it — a statement is a whole sentence, and the values it talks about are already in it;
- an `option` string that mentions a vital (an option is never linked to a vital);
- a banned word written inline in a component instead of in the catalogue.

It then reads the core's export — `crates/stride-core/strings.json`, which carries the catalogue's strings *and the rules with them* — and fails on the same four rules inside it, on a ban list that has drifted from the contract's, and on a direction set that has been extended. The export is regenerated, never hand-edited:

```
cargo run -p stride-core --example export_catalogue
```

Three lists have to agree, and the contract wins: `docs/contract/voice.md`, the lint's transcription of it, and the export. `tests/catalogue.test.ts` compares all three, so they cannot drift apart again.

**The list of words that name a vital is not written out twice.** It lives in the export — `rules.vital_words` — and the lint reads it from there, so the app's catalogue and the core's export are checked against the same list. A second copy of that list is how the two drift, and they had.

The lint is a function (`scripts/voice-lint.mjs`) and is tested against deliberately bad catalogues: a scanner that never fails is worse than no scanner.

### Colours are tokens too

`npm --prefix frontend run tokens:check` is part of the gate: it compares the generated files with what the tokens say, and scans the app's source for raw hex values. A component that names a colour is named in the failure.

---

## Look at a screen's states without a backend

Every screen has states, and the states are what a reviewer tries first. They are in the screens, not in a branch of them.

| state | what the screen says |
|---|---|
| **empty** | what is missing and what to do — *"Connect your Garmin key to see today's numbers"*, *"No activities yet"*, *"No plan is active"* — and no invented numbers |
| **not enough data** | the honest empty state: *"not enough data for a comparison yet"*, the value alone, and how many more weeks the core wants |
| **stale** | when it was last synced, and which day the numbers are from |
| **the sync failed** | the reason and a retry; the numbers are the last good ones, greyed with their date |
| **the plan's states** | a baseline, an imported plan and no plan at all, each named as the source it is |
| **a duplicate import** | one line, once: *"Already have this run (9 May, 10.2 km)"* |

`src/fixtures/index.ts` is a synthetic, typed fixture set — no athlete, no real numbers, no real dates. With `?fixtures=1` the app answers from the fixtures instead of the network, so every screen can be rendered, reviewed and tested without a backend. The fixture set holds the states as **variants**, so each one can be looked at and tested. The list is at the top of the fixture file.

```
?fixtures=1          everything present
?fixtures=over       the last run beyond 10% of the plan's target
?fixtures=noclose    the last run inside 10% of the target: no comparison
?fixtures=empty      nothing at all: no key, nothing ever synced
?fixtures=nowellness synced, but no wellness data yet
?fixtures=fresh      no key yet: the first-run page takes it
?fixtures=connected  a key has been taken: the app is connected
?fixtures=route      the runs carry a route, so the map can be seen
?fixtures=stale      the last sync three days old
?fixtures=failed     the last sync did not finish
?fixtures=baseline   a plan inferred from the athlete's history
?fixtures=noplan     no plan at all
?fixtures=notenough  too little history to compare anything
?fixtures=paused     the plan is paused until the 19th, for travel
?fixtures=duplicate  a FIT file that is already in the log
```

`over` is the only fixture where the distance comparison appears; `noclose` is the one inside 10%, where it does not.

To look at a change rather than imagine it, `scripts/shots.mjs` writes a screenshot of every screen at a width. It is a development aid, not a gate:

```
node scripts/shots.mjs 390 empty   # the screens at 390 px, in the empty state
```

The fixture's sentences are the core's, written out: the fixture is a captured answer, not a computation, so the app has nothing to recompute. The fixture's rendered values are written out the same way — "12.4 km", "1 h 7 m", "148 bpm", "5:24 /km" — next to the number a chart draws. **The fixture set holds no key.** The connection's answer carries the last four characters — an identifier, four characters cannot be a Garmin Personal API key — and nothing else.

---

## The checks to run before you open a pull request

```
npm --prefix frontend run typecheck     # tsc, app and node configs
npm --prefix frontend run lint:voice    # the voice contract
npm --prefix frontend run test:unit     # vitest (happy-dom)
npm --prefix frontend run test:viewport  # the viewport matrix, on a real browser
npm --prefix frontend test               # all four, in that order
npm --prefix frontend run build          # the bundle
```

The **viewport matrix** (`scripts/viewport-matrix.mjs`) checks screens and states at six widths — 360×640, 390×844, 430×932, 768×1024, 1024×768, 1280×800 — in Chromium, and asserts: no horizontal page scroll, no content column scroll, nothing sticking out past the right edge, no clipped labels, tap targets of at least 44px at compact, the same four destinations at every width, and the screen's primary action reachable without a sideways scroll.

The first-run page is in the matrix too, with `chrome: false`: it stands alone, so it has no destinations and the destination set does not apply to it.

It needs a browser: `npx playwright install chromium` (the `playwright-core` in `devDependencies` does not download one by itself).

---

## Contracts: what to do if you touch a route or a response shape

The route contract and deliberate amendments live in [`api-paths.md`](../docs/contract/api-paths.md). The current response shapes are implemented in the backend, declared in `src/lib/types.ts` and checked by `crates/stride-api/tests/frontend_shapes.rs`; they are not backend proposals.

**Route or DTO changes travel with their contract, tests and matching plan amendment.**

The one shape to look at first is `RenderedValue` — `{ text, raw }` — because it is where §8 reaches the numbers: the API sends the core's words beside the number, and the app shows `text` and draws `raw`. Three names are worth knowing about: `TodayInsight.planned` is the plan's own session for today, `TodayInsight.options` are its other options, and `TodayInsight.distance_comparison` is the neutral distance comparison the core states only beyond a 10% gap.

The shapes follow §8: the domain's sentences are `*_text` fields, already written by the core, and the domain's numbers are `RenderedValue`s, also written by the core. There is no `format:` hint anywhere in the client's types — a hint that tells the frontend how to render a value is the template-with-holes shape §8 forbids. The api slice owns the templates for the three sentences the core does not have a template for yet — the distance comparison, the Progress headline and the Compare basis — and the frontend shows what it is given.

### Settings and Connect routes

These routes are implemented and recorded in the API contract.

| route | answer |
|---|---|
| `GET /settings` | `SettingsState` — the goal, the pause and the storage |
| `POST /settings` | `SettingsState` — the goal and/or the pause are written; `null` clears |
| `POST /settings/export` | `SettingsExportResult` — the host writes the backup |
| `POST /settings/delete` | `SettingsDeleteResult` — the word travels with the request |
| `POST /activities/{id}/note` | `NoteResult` — the note on a run |

Related response fields:

| route | what changed |
|---|---|
| `/auth/status` | gains `key_last4` — four characters, never the key |
| `/auth/garmin/fit-import` | answers with the duplicate: `duplicate`, `date` and the rendered `distance` |
| `/plan/week` | gains the week's three `counts` and the athlete's `today` |
| `/insights/progress` | gains `weeks_needed` — how many more weeks the core wants |

**A failure is typed, and the app reads the kind.** The router's answer names it — `no_plan`, `stale_data`, `not_enough_history`, `garmin_rejected` — and the transport reads that code out of the body, because a plan that is not there and a run that is not there are both a 404. The phone's bridge carries the status and the message but not the code, so on the phone the kind falls back to the status.

### The API client

`src/lib/api.ts` is one typed client over the frozen route table (`docs/contract/api-paths.md`). One transport, two implementations: `src/lib/transport.ts` — the native Capacitor bridge when it is there, `fetch` over loopback HTTP otherwise. The same request, the same response shape, whichever host the app is on.

```ts
const client = createApiClient(transport)
client.insightsToday()
```

**The answer is the body, and the status is the status.** That is the contract's rule (`docs/contract/api-paths.md`, "The shape of an answer"), and the transport is where it is kept:

- **No envelope.** The body is the body. The plugin hands the app the same bytes the desktop's HTTP layer puts on the wire, and the app's DTO *is* that body. Nothing unwraps anything.
- **A failure is a failure.** The desktop's HTTP layer puts the status in the status line; the phone's bridge rejects the call. A rejected call becomes a typed `ApiError` — with the status the plugin reported ("404", "403", "400") — and never reaches the app as data. A body that says `{"error": …}` with a 200 is not a shape this app reads.

The status means slightly different things on the two hosts, and the transport says which: a 403 on the desktop is a refused credential, and a 403 on the phone is a locked screen.

### The fixture set, and the file the api reads

The fixture set is **the router's answers**, not a mock someone wrote: the stories are the core's own sentences (never empty — a row without one is the spreadsheet the plan forbids), the plan's line is absent because the plan has no session on the run's day, and the pace's raw number is the core's own rounding. The api's parity test proves it, byte for byte, against a seeded store.

The app's fixture set is a TypeScript module: the screens render from it and the tests assert against it. The api's test has to read **the same answers**, byte for byte, and compare them with the router's — so the answers are written down in machine-readable files, and a test holds that the files and the module agree:

| file | what it holds |
|---|---|
| `src/fixtures/answers.json` | every answer the app renders — the prescribed variant and the baseline variant — and the seed they come from: the runs, the nights and the plan sessions |
| `src/fixtures/captured.json` | one captured answer, exactly as the router answered it, for the pair the demo shows |
| `src/fixtures/compare-answers.json` | the compare answer for every pair the screen can ask about |

They are generated, never hand-edited:

```
# 1. write the seed — the runs, the nights and the plan sessions — from
#    the app's own fixture module
npm --prefix frontend run fixtures:export -- --seed

# 2. ask the router: the api's parity test seeds a store from that seed
#    and writes the router's answers
STRIDE_FIXTURES_OUT=/tmp/router-answers.json \
STRIDE_COMPARE_OUT=/tmp/router-compare.json \
  cargo test -p stride-api --test fixture_parity

# 3. write the router's answers, with the seed they came from
npm --prefix frontend run fixtures:export -- \
  /tmp/router-answers.json /tmp/router-compare.json
```

**The seed is the app's, and the answers are the router's.** The seed is what a store has to hold for the router to answer the same way, and it is written from `src/fixtures/index.ts` — so the seed and the screens cannot drift apart. The answers are the router's own text, copied out of its dump and not re-serialised: the router writes `62.0` where a JavaScript `JSON.stringify` writes `62`, and the api's test compares the answers value for value. The baseline variant — the same seed with no plan block, so the router infers the baseline from the athlete's own history — travels with them.

The export refuses to write a dump that was taken from another seed: the answers would be about a different store.

The api's test reads `captured.json` and `answers.json` — **not a copy of them** — so the fixture stops being a mock someone wrote and becomes an answer the test keeps true.

---

## The rules that shape a component: bands, tokens, files, the key

### The bands

| band | width | arrangement |
|---|---|---|
| compact | `< 600px` | a bottom tab bar |
| medium | `600–1023px` | a top bar, the column capped at 680px |
| wide | `>= 1024px` | a left rail, content capped at 1240px with page-specific columns |

The band is decided by **container** width, in CSS (`@container shell`), not by the viewport: split-screen, an unfolded foldable and a resized window all land correctly without a reload, and no JavaScript reads the viewport for layout. All three arrangements are in the markup; the container query picks one. The destination set is therefore identical at every width by construction, not by a test.

The shell uses `100dvh`, honours the safe-area insets, never scrolls sideways, and every tap target is at least 44px tall at compact.

### The tokens

**One source: [`tokens.ts`](tokens.ts).** Every colour, size, radius and shadow the app uses is in that file, and nothing else holds a copy.

| what | where it comes from |
|---|---|
| the Tailwind theme | `tailwind.config.js` reads the token file; it holds no colour of its own |
| the colours the app is painted with | `src/tokens.css` is **generated** from the token file |
| the phone's own chrome | `android/app/src/main/res/values/colors.xml` (and `values-night/`) are **generated** from it |
| the charts | the chart's colours are tokens too — `var(--chart-line)`, `var(--chart-band)` and the rest |

```
npm --prefix frontend run tokens:generate   # write the generated files
npm --prefix frontend run tokens:check      # the gate's check: parity, and no raw colour
```

The token file holds **palettes**, not one set of colours:

| palette | what it is |
|---|---|
| `stride` | today's: the deep azure, the warm amber, the white cards |
| `dreeve` | the one the athlete prefers: the orange-red `#fc5200`, the warm ground `#f9fafb`, the hairline `#e5e7eb`, the ink `#111827`, the muted `#6b7280`, white cards |
| `night` | the dark variant |

**The swap is one attribute.** `data-palette` on the root element, and the whole app follows: the Tailwind classes resolve to CSS variables, and the variables are the palette's.

```ts
import { setPalette } from './lib/palette'

setPalette('dreeve')
```

The choice is kept in the WebView's own storage, on the device, and never leaves it. It is deliberately not part of the api's settings: those are the athlete's training — the goal and the pause — and a colour scheme is a property of this screen.

The phone's native chrome is generated from the same file, so the status bar and the launcher's backdrop cannot drift from the bundle the phone embeds; `values-night/colors.xml` carries the phone into its dark mode.

**What a component may name.** A component names a token, never a colour:

```tsx
<div className="bg-brand-600 text-white" />     // a Tailwind class
<path stroke="var(--chart-line)" />             // a chart's own token
```

The type scale, the spacing rhythm, the radii and the shadows are in the token file for the same reason: a number that is not on the rhythm is a number somebody chose at random.

### The files the app makes

The plan's two file-making actions are real, and they are offered **only where the host can deliver a file**:

- **Share the comparison** (Compare) writes the comparison as an HTML document — the basis, the metric diff and the two runs, in the core's words, and the desktop downloads it. This action is not offered on Android: the generic native share delivery bridge is not implemented.
- **Export FIT** (Activity) fetches `/activities/{id}/fit` and hands the run's original bytes to the host. The bridge carries JSON, so the phone cannot fetch a file yet.

A control is hidden where `src/lib/download.ts` cannot deliver it. Android's native recovery and dated CSV/JSON export screen is a separate capability, not a generic bridge for comparison HTML or original FIT downloads.

### The route on a map

The seeded store holds no FIT file, so **the router answers no points** and the app draws no route: that is the honest answer. The `route` variant puts a route on the runs — a loop around nowhere, whose coordinates mean nothing — so that the map, the feed's thumbnail and Today's mini thumbnail can be seen and reviewed. The default outline is the app's own SVG and makes no tile requests. Run detail also offers an explicit **Street map** action using Leaflet/OpenStreetMap. It discloses the viewed area, keeps attribution visible and falls back to the local outline when tiles fail.

### Connect, and the key

The first run, and **not a page inside the app**: it stands alone, with no chrome and no tabs, and it disappears once the app is connected. It is **the desktop's page** — the phone's first run is a native screen, because the key never enters a WebView.

It states the promise in one line, takes the key in a masked field, offers *test the key* and *connect*, and offers *not now* — which leaves the app in an honest empty state, with no invented numbers anywhere.

The key never belongs to the app. The desktop's server keeps it on the desktop; the phone's Keystore keeps it on the phone — and the phone's bridge refuses the key routes, because the plan's acceptance check is that the key never appears in any WebView-reachable surface.

So there are two key surfaces, and `src/lib/connect.ts` is the one place that decides between them:

| host | the key surface | the client |
|---|---|---|
| the desktop | a field | `api.setGarminPersonalKey(key)` sends it to the desktop's server |
| the phone | the native setup screen | `api.setGarminPersonalKey(key)` refuses locally, and sends nothing |

**The field is not shown on the phone at all** — a field that cannot be typed into is a trap. On the phone the Connect entry opens the native setup screen instead: asking for the key route with *no key in it* makes the plugin open its own screen and refuse the call, and that refusal is how the phone says "the screen is open". `api.openGarminKeySetup()` does exactly that, and `connectGarmin()` in `src/lib/connect.ts` is the host-aware entry a screen calls.

`tests/connect.test.ts` holds the line: the key never crosses the bridge, the phone sends no key with the setup call, and the desktop's key goes to its own server.

---

## Next steps

1. `npm --prefix frontend ci`, then `npm --prefix frontend run dev` and open http://localhost:5173.
2. Find your route in [the screen table](#find-the-screen-you-are-changing); open it with `?fixtures=<variant>` to see its states.
3. If your change writes a domain sentence or a domain number in the app, stop: that is §8, and `tests/ownership.test.ts` will fail it.
4. Run `npm --prefix frontend test` and `npm --prefix frontend run build`.
5. If you touched a route or a response shape, update `docs/contract/api-paths.md` with its tests and the matching plan amendment in the same change.
