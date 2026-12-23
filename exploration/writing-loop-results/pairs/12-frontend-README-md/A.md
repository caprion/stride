# Stride v2 — the frontend

The shared Android and desktop UI, written once for every width. You can run
it, change a screen, and see every state of that screen without a backend.

## Run the app

```
npm --prefix frontend ci
npm --prefix frontend run dev          # http://localhost:5173
npm --prefix frontend run build        # the bundle, in frontend/dist
```

[Current screenshots and short demo](../docs/media/README.md) show the real
rc.3 interface, with fabricated observations. The original
[HTML wireframes](../docs/plan.html) are historical design references.

## Find the screen you are changing

Four destinations, always: **Today · Runs · Progress · Body**. Compare and
Plan week are contextual: you reach them from a run or from Today. The
routes behind those screens, and what each screen shows, are in
[The screens](#the-screens).

The band is decided by **container** width, in CSS (`@container shell`), not
by the viewport. No JavaScript reads the viewport. The widths are in
[How the layout picks an arrangement](#how-the-layout-picks-an-arrangement).

## What the app renders, and what it is given

This rule decides most review comments.

**The core owns the domain's sentences and the domain's numbers**
([`docs/contract/core-contract.md`](../docs/contract/core-contract.md) §8).
The core is the code under `crates/stride-core/`. The app renders app chrome
only, and does no rounding.

- The direction word, the arithmetic, the direction of travel, the Rest line
  and the pattern sentences **arrive already rendered**. The API sends a
  sentence, not a template with holes.
- A domain number arrives as a `RenderedValue` — `{ text, raw }`. `text` is
  what the person reading the screen sees; `raw` is what a chart draws.
- There is no `format:` hint in the client's types. Such a hint is the
  template-with-holes shape §8 forbids.
- There is no `src/lib/units.ts`. `src/lib/format.ts` is chrome only — the
  dates, the counts, the sport's name, the em dash for a value that is not
  there.
- Every string the app writes lives in `src/i18n/catalogue.ts`, typed and
  closed. A banned word written inline in a component fails the build. The
  list is in
  [The words the voice lint refuses](#the-words-the-voice-lint-refuses).

The field-by-field shapes are in
[The types the app is given](#the-types-the-app-is-given).
`tests/ownership.test.ts` scans for a second implementation of the domain:
see [The test that holds the line](#the-test-that-holds-the-line).

## See any state without a backend

`?fixtures=1` makes the app answer from `src/fixtures/index.ts` instead of
the network. Every screen can then be rendered, reviewed and tested without
a backend.

The variants are the states: `?fixtures=empty` shows nothing at all,
`?fixtures=stale` a sync three days old. They are in
[The fixture variants](#the-fixture-variants), and the list is at the top of
`src/fixtures/index.ts`. What each state says is in
[Every state a screen can be in](#every-state-a-screen-can-be-in).

The fixture set is synthetic: no real person, no real numbers, no real dates.

## Check your change

```
npm --prefix frontend run typecheck     # tsc, app and node configs
npm --prefix frontend run lint:voice    # the voice contract
npm --prefix frontend run test:unit     # vitest (happy-dom)
npm --prefix frontend run test:viewport  # the viewport matrix, on a real browser
npm --prefix frontend test               # all four, in that order
npm --prefix frontend run build          # the bundle
```

- `lint:voice` is a gate. It fails on a banned word, in the catalogue or
  inline, and on the four voice rules.
- `test:viewport` needs a browser: `npx playwright install chromium`. It runs
  the matrix at six widths; the assertions are in
  [What the viewport matrix asserts](#what-the-viewport-matrix-asserts).

Two more gates come from the token file, the one source of colour, size,
radius and shadow. `npm --prefix frontend run tokens:check` compares the
generated files with the tokens and scans the source for raw hex values,
naming the component in the failure. `npm --prefix frontend run
tokens:generate` writes the token ones. The palettes, and what a component
may name, are in [Palettes](#palettes).

Generated files are regenerated, never hand-edited: `src/tokens.css`,
`android/app/src/main/res/values/colors.xml`, `crates/stride-core/strings.json`
and the fixture JSON files.

`scripts/shots.mjs` is a development aid, not a gate — see
[Screenshots for review](#screenshots-for-review).

## When your change touches a route or a response shape

`src/lib/api.ts` is one typed client over the frozen route table
([`docs/contract/api-paths.md`](../docs/contract/api-paths.md)). Route or DTO
changes travel with their contract, their tests and a matching plan
amendment.

The response shapes are implemented in the backend, declared in
`src/lib/types.ts` and checked by
`crates/stride-api/tests/frontend_shapes.rs`. They are not backend proposals.

The rules the client keeps are in
[How a request reaches the API](#how-a-request-reaches-the-api). The key is
in [Where the Garmin key lives](#where-the-garmin-key-lives). The Settings
and Connect routes are in
[Settings and Connect routes](#settings-and-connect-routes).

---

## The screens

| route | screen |
|---|---|
| `/` | **Today**: recorded weekly distance and linked dates, named latest run, plan and available body observations |
| `/runs` | **Runs**: compact feed, monthly calendar, stored-history date windows, loaded-page text search and two-run comparison selection |
| `/runs/:id` | **Activity**: actual name, route/optional street map, pace and HR, visible splits/elevation, notes and matching-night sleep |
| `/progress` | **Progress**: selected-period totals, calendar weeks, saved-history links and separate descriptive pace/HR medians |
| `/body` | **Body**: URL-selected date, seven-day navigation, inline sleep stages and dated HRV/resting-HR history with gaps |
| `/plan` | **Plan week** — the week, and today's plan: *done · planned · not done* |
| `/compare/:id` | **Compare**: aligned metric table, named basis, HR/pace signal selection, paired wide charts and compact A/B controls |
| `/settings` | **Settings**: Data & connection, Training preferences, Import and About sections |
| `/connect` | **Connect** — the first run. It stands alone: no chrome, no tabs, no destinations |

## How the layout picks an arrangement

| band | width | arrangement |
|---|---|---|
| compact | `< 600px` | a bottom tab bar |
| medium | `600–1023px` | a top bar, the column capped at 680px |
| wide | `>= 1024px` | a left rail, content capped at 1240px with page-specific columns |

The band is decided by **container** width, in CSS (`@container shell`), not
by the viewport. Split-screen, an unfolded foldable and a resized window all
land correctly without a reload. All three arrangements are in the markup;
the container query picks one. The destination set is therefore identical at
every width by construction, not by a test.

The shell uses `100dvh`, honours the safe-area insets, never scrolls
sideways, and every tap target is at least 44px tall at compact.

## Settings

Settings groups its sections through a section query parameter. Host-owned
file actions stay host-owned: desktop opens `/rig`; Android opens the guarded
native data screen.

- **the goal** is one number, and **a blank is no goal**. The app never
  invents a default: zero would read as a failure, not as the absence of a
  goal. The number in the field is the api's, in kilometres, and goes back
  unchanged.
- **the pause** is a start, an end and one of three reasons — travel, sick,
  injured. While it is on, the app says the plan is paused: *"paused until
  19 May · travel"*. The reason is not free text — a run's note is a separate
  field.
- **the connection** shows Garmin's state and the last sync. The key's
  four-character identifier stays on the native setup screen on Android. On
  the phone the key action opens that screen; the field is the desktop's
  alone, because the phone's bridge refuses the key routes by design.
- **the storage** shows the size of the database, an export, and the one
  destructive action: *delete all data*, behind the typed word. Native
  passphrase recovery and readable exports are separate from desktop bundles.
- **About** carries the version, the licence, the promise and the source.
  The version is the one `/health` answered. The app holds no version, and
  there is one version string in the source.

## Compare

The screen asks the **candidates route** which runs there are, leaves out
the one it is already on, and puts the nearest distances first. The picker
("Choose a different run") opens, and the chosen pair renders as A and B. The
basis is stated. Swapping the pair reverses its deltas.

Runs can also open an explicitly selected pair. Safe return links preserve
the originating history window. Neither the picker nor the tray invents an id.

## Connect

The first run is **not a page inside the app**. It stands alone, with no
chrome and no tabs, and it disappears once the app is connected. It is **the
desktop's page** — the phone's first run is a native screen, because the key
never enters a WebView.

It states the promise in one line and takes the key in a masked field. It
offers *test the key*, *connect* and *not now*. *Not now* leaves the app in
an honest empty state, with no invented numbers anywhere.

## The charts' axes

Domain-value axes use the **core's rendering** of the number: *"148 bpm"*,
*"5:24 /km"*, *"38.6 km"*. A bare number on an axis is the app printing a
domain number, which §8 of the core contract forbids. The axis's ticks are
the values the api sent, and their labels are its words. The tooltips show
the text the API sent.

Elapsed-time scales and chart geometry remain frontend concerns. Their
numeric ticks are not a second implementation of the core's pace or HR
renderer. A chart's scale is the app's; a chart's *words* are the core's.

## The files the app makes

The plan's two file-making actions are offered **only where the host can
deliver a file**:

- **Share the comparison** (Compare) writes the comparison as an HTML
  document — the basis, the metric diff and the two runs, in the core's
  words, and the desktop downloads it. This action is not offered on
  Android: the generic native share delivery bridge is not implemented.
- **Export FIT** (Activity) fetches `/activities/{id}/fit` and hands the
  run's original bytes to the host. The bridge carries JSON, so the phone
  cannot fetch a file yet.

A control is hidden where `src/lib/download.ts` cannot deliver it. Android's
native recovery and dated CSV/JSON export screen is a separate capability,
not a generic bridge for comparison HTML or original FIT downloads.

## Every state a screen can be in

Every screen has states, and a reviewer tries them first. They live in the
screens, not in a branch:

| state | what the screen says |
|---|---|
| **empty** | what is missing and what to do — *"Connect your Garmin key to see today's numbers"*, *"No activities yet"*, *"No plan is active"* — and no invented numbers |
| **not enough data** | the honest empty state: *"not enough data for a comparison yet"*, the value alone, and how many more weeks the core wants |
| **stale** | when it was last synced, and which day the numbers are from |
| **the sync failed** | the reason and a retry; the numbers are the last good ones, greyed with their date |
| **the plan's states** | a baseline, an imported plan and no plan at all, each named as the source it is |
| **a duplicate import** | one line, once: *"Already have this run (9 May, 10.2 km)"* |

## The fixture variants

The states are held as **variants**, so each can be looked at and tested:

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
?fixtures=baseline   a plan inferred from the run history
?fixtures=noplan     no plan at all
?fixtures=notenough  too little history to compare anything
?fixtures=paused     the plan is paused until the 19th, for travel
?fixtures=duplicate  a FIT file that is already in the log
?fixtures=uncalibrated  no zone model has been read, so the bands have no value
?fixtures=zones         the run's heart-rate samples have been read, so the zone ribbon has its times
```

The fixture's sentences are the core's, written out. The fixture is a
captured answer, not a computation, so the app has nothing to recompute. Its
rendered values are written out the same way — "12.4 km", "1 h 7 m",
"148 bpm", "5:24 /km" — next to the number a chart draws.

**The fixture set holds no key.** The connection's answer carries the last
four characters — an identifier; four characters cannot be a Garmin Personal
API key — and nothing else.

### The route on the runs

The seeded store holds no FIT file, so **the router answers no points** and
the app draws no route. The `route` variant puts a
route on the runs — a loop around nowhere, whose coordinates mean nothing.
The map, the feed's thumbnail and Today's mini thumbnail can then be
reviewed. The default outline is an SVG the app draws, and it makes no
tile requests. Run detail also offers an explicit **Street map** action
using Leaflet/OpenStreetMap. It discloses the viewed area, keeps attribution
visible and falls back to the local outline when tiles fail.

## Regenerating the fixtures

The fixture set is **the router's answers**, not a mock someone wrote. The
stories are the core's sentences, and never empty — a row without one is the
spreadsheet the plan forbids. The plan's line is absent because the plan has
no session on the run's day. The pace's raw number is the core's rounding.
The api's parity test proves it, byte for byte, against a seeded store.

The app's fixture set is a TypeScript module: the screens render from it and
the tests assert against it. The api's test reads **the same answers**, byte
for byte, and compares them with the router's. So the answers are
written down in machine-readable files, and a test holds that the files and
the module agree:

| file | what it holds |
|---|---|
| `src/fixtures/answers.json` | every answer the app renders — the prescribed variant and the baseline variant — and the seed they come from: the runs, the nights and the plan sessions |
| `src/fixtures/captured.json` | one captured answer, exactly as the router answered it, for the pair the demo shows |
| `src/fixtures/compare-answers.json` | the compare answer for every pair the screen can ask about |

They are generated, never hand-edited:

```
# 1. write the seed — the runs, the nights and the plan sessions — from
#    the app's fixture module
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

**The seed is the app's, and the answers are the router's.** The seed is
what a store has to hold for the router to answer the same way. It is
written from `src/fixtures/index.ts`, so the seed and the screens cannot
drift apart. The answers are the router's text, copied out of its dump and
not re-serialised: the router writes `62.0` where a JavaScript
`JSON.stringify` writes `62`. The api's test compares them value for value.
The baseline variant travels with them — the same seed with no plan block, so
the router infers the baseline from the run history.

The export refuses a dump taken from another seed: those answers would be
about a different store.

The api's test reads `captured.json` and `answers.json` — **not a copy of
them**. The fixture is an answer the test keeps true, not a mock someone
wrote.

## How a request reaches the API

One transport, two implementations:

- `src/lib/transport.ts` — the native Capacitor bridge when it is there,
  `fetch` over loopback HTTP otherwise. The same request, the same response
  shape, whichever host the app is on.

```ts
const client = createApiClient(transport)
client.insightsToday()
```

That is the contract's rule (`docs/contract/api-paths.md`, "The shape of an
answer"). The transport is where it is kept:

- **No envelope.** The body is the body. The plugin hands the app the same
  bytes the desktop's HTTP layer puts on the wire, and the app's DTO *is*
  that body.
- **A failure is a failure.** The desktop's HTTP layer puts the status in
  the status line; the phone's bridge rejects the call. A rejected call
  becomes a typed `ApiError` — with the status the plugin reported ("404",
  "403", "400") — and never reaches the app as data. A body that says
  `{"error": …}` with a 200 is not a shape this app reads.

The status means slightly different things on the two hosts, and the
transport says which. A 403 on the desktop is a refused credential, and a
403 on the phone is a locked screen.

**A failure is typed, and the app reads the kind.** The router's answer
names it — `no_plan`, `stale_data`, `not_enough_history`,
`garmin_rejected`. A plan that is not there and a run that is not there are
both a 404. The transport reads that code out of the body. The phone's
bridge carries the status and the message but not the code, so on the phone
the kind falls back to the status.

## Where the Garmin key lives

The key never belongs to the app. The desktop's server keeps it on the
desktop; the phone's Keystore keeps it on the phone. The phone's bridge
refuses the key routes: the plan's acceptance check is that the key never
appears in any WebView-reachable surface.

There are two key surfaces, and `src/lib/connect.ts` is the one place that
decides between them:

| host | the key surface | the client |
|---|---|---|
| the desktop | a field | `api.setGarminPersonalKey(key)` sends it to the desktop's server |
| the phone | the native setup screen | `api.setGarminPersonalKey(key)` refuses locally, and sends nothing |

**The field is not shown on the phone at all** — a field that cannot be typed
into is a trap. There the Connect entry opens the native setup screen.
Asking for the key route with *no key in it* makes the plugin open its screen
and refuse the call. That refusal is how the phone says the screen is open.
`api.openGarminKeySetup()` does exactly that; `connectGarmin()` in
`src/lib/connect.ts` is the host-aware entry a screen calls.

`tests/connect.test.ts` holds the line. The key never crosses the bridge, the
phone sends no key with the setup call, and the desktop's key goes to the
desktop's server.

## Settings and Connect routes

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
| `/plan/week` | gains the week's three `counts` and `today` |
| `/insights/progress` | gains `weeks_needed` — how many more weeks the core wants |

## The types the app is given

The app's catalogue (`src/i18n/catalogue.ts`) holds the chrome — the
headings, the buttons, the labels, the empty states — and nothing else.
`src/lib/types.ts` says the rest:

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

The core's `units.rs` (`crates/stride-core/src/units.rs`) is the one
implementation of "how do we say 30 seconds" and "how do we say 8.4 km". So
the API sends the words beside the numbers, and the app shows the words:

```ts
export interface RenderedValue {
  text: string // "8.4 km", "42 m", "148 bpm", "5:24 /km"
  raw: number | null // the number, for a chart
}
```

A value that is not there crosses as a null value, never as a `text` of "0"
and never as a `raw` of zero. The core's renderers return nothing for a
missing value (`render_distance(None)` is `None`), so the API sends nothing,
and the app shows the em dash.

Two hosts that disagree about a number is a bug. Two hosts that disagree
about a *sentence* is the same bug, and worse: a sentence is what the
person reading the screen sees.

`TodayInsight.planned` is the plan's session for today.
`TodayInsight.options` are its other options.
`TodayInsight.distance_comparison` is the neutral distance comparison the
core states only beyond a 10% gap.

The shapes follow §8: the domain's sentences are `*_text` fields, already
written by the core. The domain's numbers are `RenderedValue`s, also written
by the core. The api slice owns the templates for the three sentences the
core has no template for yet — the distance comparison, the Progress headline
and the Compare basis. The frontend shows what it is given.

## The words the voice lint refuses

Every string the app writes lives in `src/i18n/catalogue.ts`, typed and
closed:

```ts
export const catalogue = {
  'today.heading': { type: 'status', text: 'Today' },
  // …
} as const
```

The lint (`npm --prefix frontend run lint:voice`) fails the build on:

- a banned word or construction, word for word from the contract. `rest` is
  banned as a command; the "Rest" summary label on Today is a noun and is
  exempt.

  ```
  should · must · take the day · rest day · rest up · rest today · go easy ·
  keep it easy · missed · bad · poor · fail · behind · good · red ·
  readiness score · not recovered · you are ready · you are not ready ·
  ready to · recommended · better to · need to
  ```
- a `direction` string outside the closed set — *better than usual · about
  usual · could be better*;
- a `pattern` string with no sample size;
- a `statement` string with a hole in it — a statement is a whole sentence,
  and the values it talks about are already in it;
- an `option` string that mentions a vital (an option is never linked to a
  vital);
- a banned word written inline in a component instead of in the catalogue.

It then reads the core's export — `crates/stride-core/strings.json`, which
carries the catalogue's strings *and the rules with them*. It fails on the
same four rules inside it, on a ban list drifted from the contract's, and on
an extended direction set. The export is regenerated, never hand-edited:

```
cargo run -p stride-core --example export_catalogue
```

Three lists have to agree, and the contract wins: `docs/contract/voice.md`,
the lint's transcription of it, and the export. `tests/catalogue.test.ts`
compares all three, so they cannot drift apart.

**The list of words that name a vital is written once.** It lives in the
export — `rules.vital_words` — and the lint reads it from there.

The lint is a function (`scripts/voice-lint.mjs`) and is tested against
deliberately bad catalogues: a scanner that never fails is worse than no
scanner.

## The test that holds the line

A convention is not a rule. `tests/ownership.test.ts` scans the app's source
for the shapes a second implementation of the domain would take. It looks
for a formatter for a domain value, a rounding of one, and a `format:` hint
in the types. It also looks for a port of the core's units under another
name. A chart's geometry is allowed — see
[The charts' axes](#the-charts-axes).

## Palettes

**One source: [`tokens.ts`](tokens.ts).** Every colour, size, radius and
shadow the app uses is there, and nothing else holds a copy.

| what | where it comes from |
|---|---|
| the Tailwind theme | `tailwind.config.js` reads the token file; it holds no colour |
| the colours the app is painted with | `src/tokens.css` is **generated** from the token file |
| the phone's native chrome | `android/app/src/main/res/values/colors.xml` (and `values-night/colors.xml`) are **generated** from it |
| the charts | the chart's colours are tokens too — `var(--chart-line)`, `var(--chart-band)` and the rest |

The token file holds **palettes**, not one set of colours:

| palette | what it is |
|---|---|
| `stride` | today's: the deep azure, the warm amber, the white cards |
| `dreeve` | the one the runner prefers: the orange-red `#fc5200`, the warm ground `#f9fafb`, the hairline `#e5e7eb`, the ink `#111827`, the muted `#6b7280`, white cards |
| `night` | the dark variant |

**The swap is one attribute.** `data-palette` on the root element, and the
whole app follows: the Tailwind classes resolve to CSS variables, and the
variables are the palette's. `src/lib/palette.ts` sets it:

```ts
import { setPalette } from './lib/palette'

setPalette('dreeve')
```

The choice is kept in the WebView's storage, on the device, and never leaves
it. It is deliberately not part of the api's settings: those are the
runner's training — the goal and the pause.

The phone's native chrome is generated from the same file. The status bar
and the launcher's backdrop cannot drift from the bundle the phone embeds.
`values-night/colors.xml` carries the phone into its dark mode.

A component names a token, never a colour:

```tsx
<div className="bg-brand-600 text-white" />     // a Tailwind class
<path stroke="var(--chart-line)" />             // a chart's token
```

The type scale, the spacing rhythm, the radii and the shadows are there too.

## What the viewport matrix asserts

The **viewport matrix** (`scripts/viewport-matrix.mjs`) checks screens and
states at six widths — 360×640, 390×844, 430×932, 768×1024, 1024×768,
1280×800 — in Chromium. It asserts:

- no horizontal page scroll, and no content column scroll;
- nothing sticking out past the right edge, and no clipped labels;
- tap targets of at least 44px at compact;
- the same four destinations at every width;
- the screen's primary action reachable without a sideways scroll.

The first-run page is in the matrix too, with `chrome: false`. It stands
alone, so the destination set does not apply to it.

It needs a browser: `npx playwright install chromium` (the `playwright-core`
in `devDependencies` does not download one by itself).

## Screenshots for review

`scripts/shots.mjs` is a development aid, not a gate. It writes a screenshot
of every screen at a width, so a change can be looked at rather than
imagined.

```
node scripts/shots.mjs 390 empty   # the screens at 390 px, in the empty state
```
