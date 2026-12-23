# Stride v2 — the plan of record

> The approved amendments below govern current behavior.
> [Current screenshots and demo](docs/media/README.md) show the implemented UI.
> [`docs/plan.html`](docs/plan.html) preserves the original, historical wireframes.

Stride has one Rust core, a responsive React/TypeScript UI, an Android Kotlin/Capacitor host and a local desktop HTTP host. One information architecture adapts to phone and desktop widths.

---

## Read this first

**What this file is.** `PLAN.md` is the plan of record for Stride v2: the product's rules, its frozen contracts' history, and the amendments and notes that govern current behaviour. It is not a backlog and it is not a release authorisation.

**What is in force.** Four kinds of section live in this file, and they are not equal:

| Kind | How it is marked | In force? |
|---|---|---|
| **Approved amendments** | "Approved product-reset amendments (2026-11-04)", "Runner-first interaction refinement (2026-11-05)", and the sections headed **"Amendment —"** (2026-12-16 → 2026-12-21) | **Yes.** They govern current behaviour. |
| **Notes** | "### Note — …", each travelling with a change to a frozen file | **Yes.** A note is the record a frozen-file change must carry. |
| **Corrections** | "### Note — corrections to the plan of record (2026-11-25)" | **Yes.** "These are corrections, not proposals. Each one is a decision the user has already made." |
| **Proposals** | "### Proposed amendment — …", each carrying "**Proposal, not approved.**" | **No.** They record a change and the rule it serves. Some describe work that has since been built; they remain proposals until the user approves them. |
| **Retired headings** | "**Retired (2026-11-25).**" / "**Retired in part (2026-11-25).**" | **No.** Kept as history; the note that supersedes them is named in place. |

**Current state.** **Status (2026-11-05):** **v1.0.0** promotes the signed **v0.12.0-rc.3** application to stable without feature changes. Both hosts, Garmin sync, local history exploration, responsive screens and native recovery workflows are implemented. The original vertical line and slice lists below are historical delivery records, not work still waiting to be wired. Physical-phone acceptance and complete provider history remain open. No standalone PWA is delivered by this release.

**The one rule for a frozen file.** A frozen file changes only with a plan note in the same change. The frozen files are `docs/contract/api-paths.md`, `docs/contract/schema.sql` and `docs/contract/voice.md`. Every note in §5.3 below is an instance of that rule.

**What this document does not authorise.** Approving anything in this file approves rules and refusals — **not a release**: it is not permission to ship, publish, install, migrate or sync production data. "No publish, install or production-data pull is part of verification."

---

## 1. What this file is, and what is in force

### 1.1 The approved amendments (in force)

* **Approved product-reset amendments (2026-11-04)** — §5.1.
* **Runner-first interaction refinement (2026-11-05)** — §5.2.
* **The nineteen Notes** of 2026-11-24 → 2026-12-19 — §5.3.
* **The corrections** of 2026-11-25 — §5.3 (they are decisions already made, not proposals).
* **The ten "Amendment —" sections** of 2026-12-15 → 2026-12-21 — §5.4.

### 1.2 What is *not* in force

* Every section headed **"Proposed amendment —"** — §6. "The approvals below are the user's to give. This section records the change and the rule it serves; it is not permission to ship, publish, migrate or sync production data."
* The **sixteen amendments** named in *The approval* section, and the earlier weeks' proposals, "stand in the file as they stand, and this set does not change them."
* The **retired** headings: the pace page (2026-11-20), the pace page's route (2026-11-25), the zone model's date on the run detail (2026-11-17), and the parts retired in the fingerprint, the rolling view and the year.

### 1.3 Acceptance still open

* **Physical-phone acceptance** is open. The signed GitHub pre-release was authorised for physical-phone testing, then stable promotion as v1.0.0 was explicitly authorised on 2026-11-05; "That promotion does not establish physical-device acceptance or complete provider history."
* **Desktop/mobile browser acceptance does not establish physical-phone acceptance** or pixel-identical reproduction of the synthetic Stitch prototype.
* **Isolated recovery tests do not establish physical-device document-provider or process-death acceptance.**
* **Complete provider history** remains open. The initial history target is the last 12 months, arriving incrementally; mobile data is permitted and older history is on request.
* **The ledger's repeated-work row** is a no value with the core's own reason: it needs a real workout file from the athlete's watch. No file in the corpus carries a workout step, and the ingest does not yet decode the step-name field.
* **The 80/20 base** is a spec, not a second base: its schedule has not been read cell by cell, its cells are minutes rather than miles, and its threshold candidate is an LTHR.

### 1.4 What you are not permitted to do on the strength of this document

* **Publish** — no release is authorised by this file.
* **Install** — no install is part of verification.
* **Migrate** production data — the approval is not permission to migrate.
* **Sync production data** — "No publish, install or production-data pull is part of verification."
* **Approve** anything: "The approvals below are the user's to give."

---

## 2. If you change a frozen contract file

**The rule.** A frozen file changes **only with a plan note in the same change**. The notes in §5.3 are the precedent; each one opens with the sentence *"This note travels with a change to `docs/contract/api-paths.md` (or `docs/contract/schema.sql`), which the contract freeze says is a plan change: a frozen file changes only with a plan note in the same change."*

**What a note must carry** (from the notes that exist):

1. **Which frozen file changed**, and whether a route changed, a shape changed, or only prose.
2. **The rule the change serves**, and what it may and may not say.
3. **The numbers, for the record** — dates, hours, window lengths, schema versions, table and column names.
4. **What is superseded**, named in place (e.g. the ledger note of 2026-11-25 supersedes the four-insight-routes note of 2026-11-24 "on one point").
5. **The files it touches**, including the phone's copy of the route table.

**The copies that must travel with a route change.**

* **The phone's bridge table** — `android/app/src/main/java/app/stride/running/bridge/PhoneRoutes.kt` and its test — carries a copy of the frozen route table. "The bridge refuses a path that its table does not name, so the phone **404'd**" on eleven routes; a route the router serves and the copy does not name is a **404 on the phone**.
* **The drift check** — `scripts/check-contract-greps.sh` compares the router's patterns with the bridge's table, both read out of the code, "so a route cannot go missing from the phone again."
* **The api's parity test** holds the router, the frozen table and the phone's copy to the contract, route for route.
* **The app's copy of a shape** — `frontend/src/lib/types.ts` — travels with a new answer; several routes carry the shape and no screen.

**The bundle.** `scripts/check-desktop-bundle.sh` holds `desktop/assets` to the build of `frontend/`, and `scripts/gate.sh` runs it. The bundle is still **replaced in the same change** as the app it carries; the check does not rewrite the tree for you — it names the one command that does (`./scripts/sync-desktop-bundle.sh`).

**One limitation recorded rather than papered over.** `/activities/{id}/fit` answers with the file's bytes and not with a DTO. The bridge carries JSON, so the file travels base64 and the phone does not offer the file for download; the export control is the desktop's. A native delivery path on the phone is a separate piece of work, not a route.

---

## 3. The rules that constrain the change you are about to make

### 3.1 The voice — vitals, direction, options; no verdicts

Not a data dump, and not a set of orders. The app shows the vitals, says which way each has moved against the athlete's own usual, and lists what is on the table. It draws no conclusion. **Enforced in CI.**

**1 · Vital — the measurement.** Label, value, unit. Nothing added: *Sleep — 6 h 10 m · HRV — 48 ms · Resting HR — 63 bpm.* No score, no band colour, no icon standing in for a word.

**2 · Direction — which way it moved.** A direction word from a **closed set** — *better than usual · about usual · could be better* — beside the muted arithmetic (*5 above your usual*) and the direction of travel (*3rd night down*, *steady*). "Usual" is defined once and drawn on every chart: **the median of the last 30 nights, band = median ± 1.5 × MAD**. Which side is better is a fact about the measurement (more sleep, higher HRV, lower resting HR) — and because the band is drawn, the athlete can disagree with it.

**3 · Options — what is on the table.** The plan's own sessions and alternatives, listed unranked and **never conditioned on the vitals**. *Today — 10 km · easy · from your imported plan · Also in your plan — a 5 km on Friday, a 30-minute one on Sunday.* The app never says which to pick, and never says "because your sleep was low" — that link would be the judgement.

**4 · Pattern — the history, in the history screen.** What usually happened to this athlete, as a fact about the past, always with its sample size: *"the 5 other times your sleep was below your usual, you ran 8.4 km or less."* It lives on **Body**, over the visible history — not on the morning screen, and never next to a suggestion. Never from fewer than three cases.

**The Progress headline** is the factual mirror of the evidence, in one of three wordings — *fitter than 8 weeks ago*, *the same pace as 8 weeks ago*, *slower than 8 weeks ago* — with the evidence in a clause. It never claims a change it cannot see.

**Forbidden:** commands (*take the day*, *rest day*, *rest up*, *rest today*, *go easy*, *you should*, *it'd be better to*) · verdicts (*good*, *bad*, *poor*, *missed*, *behind*, a readiness score) · **conclusions** (the app never combines vitals into a verdict — it reports each direction and the athlete reads the combination) · ranking the options (*recommended*) · shame (red, *should have*).

```
TODAY · Tue 12 May
Rest         could be better · 2 of 3 signals below your usual
            (the count names the side the signals are literally on — "above" when a resting heart rate is the one
             on its worse side, "outside" when they disagree; the sentence must be true as written)
Sleep        6 h 10 m   · could be better · 1 h 10 m less than your usual
HRV          48 ms      · could be better · 14 below your usual · 3rd night down
Resting HR   63 bpm     · about usual · 5 above your usual
Today        10 km · easy · from your imported plan
Also in plan a 5 km on Friday · a 30-minute one on Sunday
Last run     8.4 km · 42 m · Sat 10 May
```

**The catalogue and the lint.** Every user-facing string lives in one catalogue and is typed — the four registers (`vital`, `direction`, `option`, `pattern`) and the three supporting types (`statement`, `status`, `instruction`), **seven in all**, and the contract's list is the authority (`docs/contract/voice.md`).

The lint fails the build on **the contract's twenty-three banned words, word for word** (`crates/stride-core/src/strings.rs`, `BANNED_PHRASES`): `should`, `must`, `take the day`, `rest day`, `rest up`, `rest today`, `go easy`, `missed`, `bad`, `poor`, `fail`, `behind`, `good`, `keep it easy`, `ready to`, `recommended`, `better to`, `need to`, `red`, `readiness score`, `not recovered`, `you are ready`, `you are not ready`. It requires a `direction` string to come from the closed set, and requires a `pattern` string to carry its sample size. The core's own comment says why there is one list: *"two lists is how a lint ends up passing a string the contract bans."*

| old product | v2 |
|---|---|
| "Take the day, or make it very easy." | "Rest — could be better · 2 of 3 signals below your usual", and the plan's options, unlinked |
| "Keep it easy today." | "Sleep — 6 h 10 m · could be better · 1 h 10 m less than your usual" |
| "You missed Tuesday's 10 km." | "Tuesday — 10 km planned · not done" |
| "0.62 km over your target." | "10.6 km — 0.6 km more than the 10 km target" (and only when the gap is over 10%) |
| Readiness 63/100 | no score exists |

**The gap, recorded.** The host's own surfaces (`/rig`, the tools page, the first-run page) are **outside the catalogue and the lint**; the wording was fixed to match the app's ("Backup, restore and export"), and bringing them under the lint is proposed, not shipped.

### 3.2 The dated facts

* **A number is only a fact against a stated period.** Every window-shaped answer names the window it answers for.
* **A number is reported with its source**, and the screen hoists **one** source line; the lines it was built from travel behind a click, in `sources`.
* **The window is the last *N* calendar weeks, through today** — from the Monday of the earliest week to the day the answer is about, with the current week in it and partial. **The comparison is the same span, seven days earlier.** The window has two ends: `window.days` says how many days the window holds. A twelve-week window through Wednesday the 13th of May 2026 is the 23rd of February to the 13th of May: **eighty days**; the period it is compared against is the 16th of February to the 6th of May.
* **Every run is measured against the zone model in force on the day of the run** — the last model read on or before the end of that day. A run that predates the first stored model is **not calibrated**: it has no model in force, the answer says so, and it never borrows a later model. **Every zone number therefore changes, retroactively**, for an athlete who has changed their watch configuration.
* **Where a declaration exists, the declared bands are applied to every run**, so the series is comparable across the whole window; the watch's own model is used where one was in force and **no declaration exists**. The seam is in one place (`crates/stride-api/src/zonemodel.rs`).
* **The load model does not move.** It keeps the watch's dated model; moving it is its own change with its own announcement.
* **A later read never deletes a row.** It replaces the value it carried and keeps the reading time of the read that carried it. A failed read keeps the previous model and its date.
* **A date is a date.** The app never warns that a threshold needs retesting or that anything is stale.

### 3.3 One plan, one threshold, one declaration, one anchor

* **One plan at a time** (D13/D14). A plan is in force from its first day to its last; a second plan cannot start while another one is running; the write archives the plan that was in force **in the same transaction** as the new one.
* **One threshold in force at a time.** At most one row carries `in_force`; earlier choices stay in the dated history with their base named, and **a plan adopted in March is paced by March's number**. A choice with no value is refused, and so is a write that would leave two choices in force.
* **One heart-rate declaration in force at a time** — the most recent. A pair entered together is one declaration with two rows; a later pair is a new declaration.
* **At most one race row carries the anchor**; entering another race never moves it by itself.
* **The paces are worked out once, at the adoption** (B4), from the threshold in force on the day of the adoption, and stored with the plan. A later threshold does not re-pace a running plan, and a later correction to the catalogue cannot either: the sessions are the dated copy (B1). Re-pacing is an **explicit act**.
* **The tier is the athlete's choice.** The entry requirement is **stated beside** the athlete's own weekly mileage (B2); the app never suggests a tier and never blocks one.

### 3.4 What is typed and never synced

* **The races and the threshold are the athlete's own and are never synced**: they are typed into the app and stored locally, in the encrypted database. Nothing is inferred from the training — a race the athlete did not type is not a race, and a threshold the athlete did not choose is not one.
* **Every write carries the value, the day it was entered, the day it last changed, and the source.**
* **The candidates are computed and never stored**; only the choice is kept.
* **The source's own facts come from a payload the sync already holds** — `hrTimeInZone_1..5` ride on the activity-search payload the sync already fetches, **no extra request**, and a test compares the request counts so the pull's budget cannot grow by accident.
* **Garmin's estimates are not stored**: the VO₂ max, the training stress score, the activity training load, the lactate threshold, the intensity factor, the stress and the body battery are judgements, and the contract excludes them.
* **The device's verdicts are not observations** — sleep scores, HRV status, VO₂ max and the like are not kept.
* **The export and the backup carry every table**, with their counts in the manifest; an export of an older schema is still refused.

### 3.5 Absence is never a zero

* **No value is the absence of the whole result.** A run with no stored model has no bands and no time outside them, and says why in the core's words. It is never band 1 and never a zero.
* **A field the source never sent has no row; a field it sent as null has a row whose value is null; never a zero for "no time".**
* **A measured zero is not a missing value.** A window with one easy run answers **0 m** of Z4–Z5 and no date — a measurement. A window with no stored zone model answers **no value**, with the reason.
* **A run with no heart rate carries no measurement** — the time in a band would be a zero where there is no measurement at all.
* **Chart windows preserve missing observations** rather than compressing gaps or substituting zero; a band with no time in a week is drawn as white space.
* **A session with no pace is a session with no pace**: the pace's ends are null, never zero.
* **An incomplete listing never authorizes deletion or a successful activity-scan timestamp.** Wellness failures are surfaced, preserve previous successful coverage, and stop subsequent provider requests instead of masquerading as absent readings. Partial provider failures remain failures even when some data landed.
* **An empty catalogue is a no value with a reason** in `unavailable`, never a programme that is not there.
* **The mileage row is absent when the athlete has no runs**: `athlete_mileage` is `null` when the athlete ran in none of the last four weeks, and the card shows the requirement alone. "With no runs there is no mileage to compare against, and that is a fact and not a failure."

### 3.6 The other standing rules

* **The core owns the sentences.** Every line of commentary is the core's own, out of the core's catalogue; the api writes none of its own and the app writes no sentence of its own.
* **Derived series are recomputed on read and never stored** — samples, laps, zones, fingerprint features. Only the **decode** is cached (`routes/series.rs::decoded`, keyed on the run's id **and** the file's SHA-256, `decode_cache_capacity` sixty-four by default). The cache may make the second read cheap; **it may never decide what the first read includes**.
* **The picture first, and the sentence second** (D11). A card is read as a picture; the sentence is the caption. Two bars are not two facts.
* **Explanation is not product content** (D22). The surface carries the picture, its labels, the numbers, the period, and — only where something is missing — the reason. Explanation is moved to the notes, never deleted.
* **The surface speaks the runner's language** (D24). No field names, no model names, no jargon on a surface; notes may use the precise terms. Numbers and their formats are not touched — `crates/stride-core/src/units.rs` is the authority.
* **The audience is the intermediate runner** (D14). No onboarding for a first run, no beginner's tier, no beginner's vocabulary. Not a coach, not a marketplace, not a plan recommender, not a scored product.
* **The lenses never merge.** The plan's own session, the Norwegian Singles rep table, the guide's easy-day cap and the plan's week are four readings, printed side by side and never averaged.
* **The plan's cells are intent and the watch's zones and lap structure are evidence** — no adherence score, no count of what was not done, no quality verdict on a session.
* **No colour marks a problem.** Colours say *whose* number it is: amber the method's rule, azure the athlete's own data, grey the engine's own derivation.
* **A classifier is a function of a run *and a context*, computed on read and never stored.**
* **The rig holds no LTHR and never converts a pace into a heart rate** — "zone compression", "LT1", "LT2" and "vVO₂max" are not shippable.
* **A quotation cites the book it came from**; a rule the rig cannot quote is read from a source it holds or not stated at all.

---

## 4. Where the current state lives

### 4.1 The route table

**Authority:** `docs/contract/api-paths.md` — the frozen table. **Copies that must agree:** the router (`crates/stride-api/src/router.rs`), the phone's bridge table (`android/…/PhoneRoutes.kt`), and the api's parity test. **Drift check:** `scripts/check-contract-greps.sh`.

Routes named in this plan:

| Route | Note |
|---|---|
| `/insights/rolling` | the rolling view; `window.days`, `zones.models`, `zones.source`, `calendar` |
| `/insights/progress` | Progress; carries `pace_at_hr` |
| `/insights/paces` | the ladder |
| `/insights/pacing-curve` | the cost curve (not `/insights/pace-curve`) |
| `/insights/threshold` | the four candidates, the choice in force, the dated history |
| `/insights/stimulus` | the ledger; `more_runs`, `overlap_missing` |
| `/insights/year` | the year, as a film |
| `/insights/compression` | the compression reading |
| `/insights/load?weeks=N` | **proposed**, not approved |
| `/insights/pace` | **retired** — in neither the router, the frozen table, nor the bridge table |
| `/fitness/zones` | the per-run zone answer |
| `/fitness/fingerprint` | one run's fingerprint |
| `/fitness/trends`, `/health/daily` | named on the contract's list of routes the app does not read |
| `/plan/import` | read by the app |
| `/plan/bases` | the programmes the app can adopt; `entry_line`, `athlete_mileage` |
| `POST /plan/adopt`, `GET /plan/adopt` | adopt a programme; read back the plan in force |
| `/plan/week` | the adopted week's own sessions |
| `/plan/block` | the whole block in force, week by week |
| `/athlete/races`, `/athlete/threshold` | the athlete's own facts — **typed, never synced** |
| `/activities/{id}/fit` | answers with the file's bytes, not a DTO |
| `/activities/{id}/classification` | what kind of run a run was |
| `/activities/{id}/judgement` | the run read against the plan's own session |
| `/measures/{measure}` | a named measure over a window, against a comparison |
| `/checkpoint`, `/checkpoint/amendment` | the week that ended, against the plan; the athlete's decision |
| `/runs/{id}/film` | **proposed**, not approved |
| `/auth/*` | four of the five are read by the app |
| `/rig`, `/rig/tools`, `/rig/race` | the **host's own**, outside the frozen API prefix; the phone has no such page |
| `/pace` (app path) | **redirects** to `/progress/pace` |
| `/progress/pace`, `/progress/curve` | the pace panel and the cost-curve panel |

**The contract's list of the routes the app does not read** has been corrected twice; `/athlete/races` stays on it — the race is typed on the rig's own page, and the write goes through the api's own route.

### 4.2 The schema version

**Authority:** `docs/contract/schema.sql`; the store's own is `crates/stride-store/src/schema.rs`.

| Version | What it adds |
|---|---|
| 5 → **6** | `race_observations`, `threshold_observations`, `activity_observations` — one bump, one transaction, all three tables and their indexes |
| 6 → **7** | `adopted_plans`, `adopted_sessions` — one bump, one transaction |
| 7 → **8** | the athlete's declared heart rates — one table |
| 8 → **9** | **five columns** on `plan_sessions`: the repetitions, the length of each, the recovery, the anchor, and the strength slots with their exercise counts |
| 9 → **10** | one column on `plan_sessions`: the plan's own role for the week (`Week phase` column, or a session's `week_phase`); the notes table gains one kind, `amendment` |
| 10 → **11** | one column on `plan_sessions`: `training_block` |

**The current schema version is 11.** A database that already ran a version changes nothing.

### 4.3 The screen list

**Five destinations, at every width:** Today · Runs · Progress · Body · **Profile**. Compare and the Plan week are reached **contextually**, never as extra tabs. §1 and §9 said four and now say five (D8).

**The screen inventory is complete; what was missing was the states.** All nine screens of §5 exist: Today · Runs · Activity · Run film · Progress · Body · Plan week · Compare · Connect · Settings. Original specifications remain in `docs/plan.html`; the approved amendments and [current media](docs/media/README.md) supersede their layout and old status claims.

**Screens added by the build:** the ladder, the cost curve, the ledger, the threshold, the programmes (`/plan/bases`), the whole plan (`/plan/block`), Settings › Training preferences, Settings › Training › Your heart rates, and the rig's own `/rig`.

### 4.4 Retired or superseded

* **The `/pace` page** — retired into the Progress panels by the surface cut (D7); the ladder and the cost curve are what the page became. Its **route** `/insights/pace` is gone from the router, the frozen table and the bridge table. The weekly pace-at-heart-rate chart stays (it is `/insights/progress`'s `pace_at_hr`).
* **The zone model's date on the run detail** (2026-11-17) — retired; superseded by the fingerprint amendment and by the Note of 24 November, "the zone model in force on the day of the run".
* **The fingerprint's "the model is the current one"** — retired; every run is measured against the model in force on the day of the run.
* **The rolling view's window basis** — retired; calendar weeks through today, compared with the same span seven days earlier.
* **The year's comparison period** — retired; the same span ending seven days earlier.
* **The ledger's read bound** — the Note of 24 November ("the four insight routes, and the decode cache") is superseded on one point by the Note of 25 November: **the read is bounded by the window, and not by the cache.**
* **The one-bump-each rule for new tables** — superseded by the Note of 24 November: the three tables ship in one step, version 6.
* **The host's tools page title** "Backup and restore" — now the app's phrase, "Backup, restore and export".
* **The day's four parts** — morning was 06:00, night was 23:00; they are now 04:00 and 21:00.
* **The threshold band's arithmetic** — the printed band was wrong; see §5.3.

### 4.5 The scripts and checks

* `bash scripts/gate.sh` — the gate; CI runs the same script.
* `scripts/check-contract-greps.sh` — router patterns vs the phone's bridge table.
* `scripts/check-desktop-bundle.sh` — `desktop/assets` against the build of `frontend/`.
* `./scripts/sync-desktop-bundle.sh` — the one rewrite the check shares with the sync.
* The **viewport matrix gate** (six widths, every PR): 360×640 · 390×844 · 430×932 · 768×1024 · 1024×768 · 1280×800.

---

## 5. The amendments and notes in force

### 5.1 Approved product-reset amendments (2026-11-04)

The user approved a staged, in-place reset retaining the local Rust foundation, Android-first delivery and original azure/amber identity. The historical design below remains applicable except where these amendments explicitly supersede it. **This approval is not permission to publish, install, migrate or sync production data.**

* Today leads with recorded weekly activity on phone and desktop. Only an explicitly imported or typed plan supplies sessions; inferred habits are not prescriptions. A session comparison uses its matched actual result, never an unrelated last run.
* Independent weekly pace/heart-rate medians remain descriptive. They cannot substantiate a matched-effort fitness headline; no such claim is emitted without validated paired evidence. Chart windows use calendar weeks and preserve missing observations rather than compressing gaps or substituting zero.
* An incomplete listing never authorizes deletion or a successful activity-scan timestamp. Wellness failures are surfaced, preserve previous successful coverage, and stop subsequent provider requests instead of masquerading as absent readings.
* Initial history targets the last 12 months, arriving incrementally; mobile data is permitted and older history is on request. The import now stores dated checkpoints independently for activities and wellness. Each job is bounded; Android continues unfinished history through one separate WorkManager owner. This is implementation progress, not production/device acceptance.
* Azure evolved light is the accepted default, including native setup/data screens. Available measurements lead; wholly absent signals stay in collapsed disclosure, while historical readings and available activity details remain.
* Phone backup/restore now uses a native user-chosen passphrase independent of the original device key and Android document delivery. Separate dated CSV/JSON exports are readable, not recovery backups. Isolated recovery tests do not establish physical-device document-provider or process-death acceptance.
* Body explores selected dates and 7/28/90/365 calendar-day windows, preserving gaps. Today shows recorded-session dates, not inferred rest days. Progress uses the core's calendar anchor and offers 52 weeks. Android refreshes the current phone offset before requests and sync without reopening the store.
* Run-detail routes are decoded from every valid position in the stored FIT, bounded by the response sample limit across the full route with endpoints retained. The import summary's first/last GPS metadata is not the route. The GPS outline renders locally without tile requests. An explicit Street map action enables OpenStreetMap tiles with attribution and disclosure of the viewed area, pan/zoom and automatic local-outline fallback on tile failure.

### 5.2 Runner-first interaction refinement (2026-11-05)

The user accepted Stitch's compact Azure style as a design reference, not its invented measurements, diagnostics or unverified capability claims. Apply the shared responsive UI to the signed Android testing APK first; assess PWA delivery separately afterwards. The same destinations remain available at phone and desktop widths.

Body puts selected-date sleep stages inline, with dated charts and explicit missing observations. Today and run detail reuse that presentation, with the run's night matched to its date. Stages do not establish sleep quality; do not invent a score or chronological timeline. Pace and heart rate share an elapsed time cursor; distance-based elevation and untimed route geometry remain separate.

Runs supports an explicit two-run comparison tray. Date filters now search stored history; text search remains scoped to loaded pages. Progress describes saved activity history, marks the partial current week and distinguishes separate weekly medians from matched-effort evidence. Average session counts are scoped to recorded weeks. Data & connection leads with local storage and actual Garmin status; diagnostics are secondary and connection failures are not interpreted as disconnection. Saving and loading failures remain visible and do not claim success or replace saved records with invented emptiness.

The user initially authorized a signed GitHub pre-release for physical-phone testing, then explicitly authorized stable promotion as v1.0.0 on 2026-11-05. That promotion does not establish physical-device acceptance or complete provider history.

The rc.3 interaction pass adds shared date/history links, monthly run browsing, bounded local route previews and preserved history return paths. Progress totals follow the selected period, and its weekly bars open saved runs. Compare uses an aligned table, paired desktop charts and compact A/B switches for heart rate or pace. Settings separates data, preferences, imports and About; desktop backup opens the host-owned tools rather than an unconfigured export destination. Desktop/mobile browser acceptance does not establish physical-phone acceptance or pixel-identical reproduction of the synthetic Stitch prototype.

**The pull's bounds, for the record.** The initial target is a **365-day lookback**, approximately twelve months, inclusive of today. A foreground pull checks the latest **fourteen** activity dates and up to **three** wellness dates; continuation visits older checkpointed dates. The target can be extended explicitly to **3650 days** without resetting completed history. Default per-attempt bounds are **20 FIT download attempts, 14 historical wellness dates, 80 actual HTTP attempts, 32 MiB response-body bytes and 45 seconds**. Byte and elapsed-time limits stop the next request; an already bounded in-flight response can exceed those soft limits. They are not wire-byte measurements.

Successful no-data days count as checked dates, not measurements or a provider retention guarantee. Wellness data and its cursor commit together; missing provider fields preserve existing observations. Activity reconciliation requires an entirely enumerated dated window. Capped windows shrink, and an unenumerable single day produces an explicit failure instead of an endless automatic loop. Partial provider failures remain failures even when some data landed.

The Android `history_days` preference is new. The former `sync_days` value bounded a single recent pull and is **preserved, not reinterpreted or overwritten**. Automatic history continuation requires enabled network and auto-sync, allows mobile data and waits for sufficient battery and an unlocked phone. WorkManager backoff paces continuations, so completion is inexact and can span days. A failed key stops automatic retries; rate limits and connection failures defer instead. **No publish, install or production-data pull is part of verification.**

Optional explainable nudges are accepted product direction, but no new nudge contract or wording is introduced by this slice; existing voice checks remain.

### 5.3 The Notes

#### Note — the phone's route table and the contract's list of unread routes (2026-11-24)

Travels with a change to `docs/contract/api-paths.md`. **No route changed.** What changed is the phone's copy of the route table, and one sentence of prose.

* **The phone's bridge was eleven routes short.** The bridge refuses a path that its table does not name, so the phone **404'd** on the Progress wall's load card, the rolling window, the pace panel, challenges and streaks, on the run's film, and on the run update — the model's own reading of a run. The bridge's table now names every route the router serves, in the router's own relative order.
* **A copy that drifts is now checked.** `scripts/check-contract-greps.sh` compares the router's patterns with the bridge's table, both read out of the code.
* **The contract's list of the routes the app does not read was wrong in both directions.** The app reads `/plan/import` and four of the five `/auth/*` routes, and reads neither `/fitness/trends` nor `/health/daily`. The list is corrected. The table of routes itself is untouched.
* **One limitation is recorded rather than papered over.** `/activities/{id}/fit` answers with the file's bytes and not with a DTO; the bridge carries JSON, so the file travels base64 and the phone does not offer the file for download. A native delivery path on the phone is a separate piece of work, not a route.

#### Note — one window for the whole wall, and one comparison (2026-11-24)

Travels with a change to `docs/contract/api-paths.md`. **No route changed, and no shape changed.**

* **The window is the last *N* calendar weeks, through today.** From the Monday of the earliest week to the day the answer is about, with the current week in it and partial. This is the window the Progress totals and the pace page already draw; the rolling view now draws the same one.
* **The comparison is the same span, seven days earlier.** The week that came in is weighed against the week that fell out, so a partial week is compared with a partial week. It replaces the one-day shift the rolling view used.
* **The window has two ends now.** `window.days` says how many days the window holds.
* **What the athlete reads.** The Progress totals do not change. The **profile's volume a week and its consistency do**, because the rate is measured against the window's own length — eighty days for a twelve-week window through a Wednesday, not eighty-four. The **year's "what changed"** compares the same span seven days earlier.
* **The numbers, for the record.** A twelve-week window through Wednesday the 13th of May 2026 is the 23rd of February to the 13th of May: eighty days. The period it is compared against is the 16th of February to the 6th of May.

#### Note — the zone model in force on the day of the run (2026-11-24)

Travels with a change to `docs/contract/api-paths.md`. **The zone model's shape changed on one route** (`/insights/rolling`), and the rule behind every zone-time answer changed with it.

* **The rule.** Every run is measured against the **zone model in force on the day of the run** — the last model read on or before the end of that day. The answers that carry it: the run detail's zone table, the run's film, the fingerprint's distribution and efficiency factor, the window's split, and the year's mix.
* **A run that predates the first stored model is not calibrated.** It has no model in force, the answer says so, and it never borrows a later model. **Every zone number therefore changes, retroactively**, and a run from before the first stored model has **no zone times at all**.
* **The source line is hoisted.** The window's answer names **every** model it used — `zones.models`, oldest first — and carries **one** source line, `zones.source`. When the window was measured against more than one model, the line names them by the days they were read.
* **The load model does not move.** It weighs a whole window of days against one model, and it moves later, in its own change, with its own announcement.
* **One seam.** The api reads the stored models in one place (`crates/stride-api/src/zonemodel.rs`).

#### Note — the storage for the races, the threshold and the source's own facts (2026-11-24)

Travels with a change to `docs/contract/schema.sql`. **The schema version moves from 5 to 6**, and three tables are added. No route changed, and no shape changed.

* **The athlete's races** (`race_observations`). The distance, the finish time, the day of the race, the day it was entered, the day it was last changed, and the **label** — a closed list: `5K`, `10K`, `15K`, `10-mile`, `half marathon`, `marathon`. The distance is in metres, the core contract's own unit. The **anchor** is a flag, and **at most one row carries it**.
* **The athlete's threshold** (`threshold_observations`). One dated fact per **choice**: the heart rate, the pace band's two ends, or **both** — a typed value from a lab test carries the pair — with the **source** (the watch's zone model, a race, a field test, or typed), the **rule** that computed it where one applied, the **base** it was made for, the day the choice was made and the day the row was last changed. **At most one row carries `in_force`.** The candidates are computed and never stored.
* **The source's own facts about an activity** (`activity_observations`). One row per (activity, source, field, item), in the shape `wellness_observations` already uses: the value, the day the response carried it, the day it was read, and the source. The watch's own zone minutes (`hrTimeInZone_1..5`, over the **elapsed** time) are the fourth path for the imported history, and ride on the **activity-search payload the sync already fetches** — **no extra request**. A field the source never sent has **no row**; a field it sent as null has a row whose value is null; **never a zero for "no time"**.
* **What stays out.** Garmin's estimates — the VO₂ max, the training stress score, the activity training load, the lactate threshold, the intensity factor, the stress and the body battery. The races and the threshold are **never synced**.
* **The export and the backup carry every table**, with their counts in the manifest, held locally in an encrypted database.
* **One bump.** The three tables are read and written together: a database at version 5 takes version 6 and gets all three tables and their indexes, in one transaction.

#### Note — the four insight routes, and the decode cache they read through (2026-11-24)

Travels with a change to `docs/contract/api-paths.md`. **Four routes were added**, and the phone's copy of the route table travels with them. *(Superseded on one point by the Note of 25 November, "the ledger covers the window": the read is bounded by the window, and not by the cache.)*

* **The four routes.** `/insights/paces` — the **ladder**. `/insights/pacing-curve` — the **cost curve**. `/insights/threshold` — the **four candidates**, the choice in force and the dated history. `/insights/stimulus` — the **ledger**: the weeks × bands matrix, the last occurrence of each kind, the coverage, the longest run, the repeated work, and the two bases with the overlap.
* **One window for all of them.** Each takes the Progress window's own `weeks` parameter and **names the window it answers for**.
* **The source line is hoisted.** Every answer carries **one** line for the screen to name; the lines it was built from travel behind a click, in `sources`.
* **The decode cache.** The decode happens in one place — `routes/series.rs::decoded` — and the decoded file is held in a **bounded cache** on the `Api`: the run's id and the file's own SHA-256 are the key, the cache holds **sixty-four** decoded runs by default, and the oldest is thrown away when it is full. A re-imported file has a new digest, so the old decode is never served for it. **Only the decode is cached**: every derived series is still recomputed on read.
* **The read is bounded** *(superseded)*: the ledger read the newest **sixty-four** runs, and a store holding more said so in `more_runs`.
* **What the ledger cannot read yet.** The **repeated-work row** is a no value: the watch's own workout steps are not read from the FIT file yet, and the corpus's lap field numbering is the project's own convention, so the step name's field was not guessed at.
* **The phone's table.** The copy names the four new routes, and the bridge's test says so.
* **The app reads them now.** The contract's list of the routes the app does not read was corrected with that step.

#### Note — corrections to the plan of record (2026-11-25)

These are **corrections, not proposals**. Each one is a decision the user has already made, and the file was carrying an older answer. Nothing here changes the product's behaviour; it makes the plan of record say what is true.

* **Five destinations, not four** (D8). The code ships five: Today · Runs · Progress · Body · **Profile**. The profile keeps a door of its own, and the surface cut sizes both readings to the same panel count, so this is a placement decision and not a size decision. §1 and §9 said four and now say five. The older amendments that say *"the four destinations stay the four"* are corrected by this note; their text is kept as history.
* **Seven string types, not five** — the contract's, in `docs/contract/voice.md`. The four registers are `vital` · `direction` · `option` · `pattern`; the three supporting types are `statement` · `status` · `instruction`. §0 listed five and left out `statement` and `instruction`, which is the product's own instruction to a model and the only kind the app never shows.
* **The ban list is the contract's twenty-three, word for word** (`crates/stride-core/src/strings.rs`, `BANNED_PHRASES`). §0 carried sixteen and was missing seven: `good`, `keep it easy`, `red`, `readiness score`, `not recovered`, `you are ready` and `you are not ready`.
* **§2's scope is corrected in both directions.** The **heatmap** and the **monthly table** are no longer out — the heatmap is computed on the device and the year carries the months. The **athlete profile** is in, and so are the **training paces** and the **cost curve**, the **threshold** and the athlete's own races, the **stimulus ledger**, and the **plan programmes**.

#### Note — the adoption, and the plan that is in force (2026-11-24)

Travels with a change to `docs/contract/api-paths.md`. **Two routes were added** and one was extended.

* **The two routes.** `POST /plan/adopt` — the athlete **adopting a programme**: the body names the programme, the tier, the plan's first day, the goal race's distance and the day it is run, and the threshold to pace with — a candidate, or a number the athlete brought. `GET /plan/adopt` reads back the plan in force: its programme, its tier, its dates, what it was paced with and the threshold it was paced with, and the tier's entry requirement **beside the athlete's own weekly mileage**.
* **The paces are worked out once, at the adoption** (B4), from the threshold **in force on the day of the adoption**, and stored with the plan.
* **The refusals**, each with the core's own reason: a programme or a tier that is not in the catalogue, a start date that leaves no room for the twelve weeks and the race week, a goal race the programme does not print, and a plan that is already in force — **one plan at a time** (D13/D14).
* **What is not a refusal:** the athlete's own weekly mileage being below the tier's entry requirement (B2). The app never suggests a tier and never blocks one.
* **A plan may be adopted before a race is typed.** Its sessions carry their kinds and their distances and **no paces**, with the reason, and the plan records that it has no pacing yet.
* **`/plan/week` now carries the adopted week's own sessions**: their kinds, their distances, their paces where they have one, and the plan's own source. The adopted week is `null` when no plan is in force, or when the week asked for is not in it.
* **The phone does not need a screen for this** — the route is in the bridge's table and in its test. **The app reads the two routes now**: the adoption is the app's own page, `/plan/bases`, and the plan in force is read there and on the plan week.

#### Note — the athlete's own facts, and the programmes they can adopt (2026-11-24)

Travels with a change to `docs/contract/api-paths.md`. **Three routes were added.**

* **The athlete's own facts.** `/athlete/races` reads the races the athlete typed and writes new ones; `/athlete/threshold` makes the choice of a threshold. **They are never synced**: entered in the app, stored locally in the encrypted database. Nothing is inferred from the training.
* **The same discipline the wellness observations have.** Every write carries **the value, the day it was entered, the day it last changed, and the source**.
* **The choice names its candidate, and the value comes from it.** The body names which candidate the athlete picked — the watch's own zone model, a race, a field test, or a number they brought — and the base the choice was made for. A typed choice carries the value itself.
* **One threshold is in force at a time.** A choice **with no value is refused**, and so is a write that would leave two choices in force.
* **The closed lists.** The race's **label** names the distance, and the distance comes from it. The **candidate**, the **typed number's label** and the **base** are closed lists too.
* **`/plan/bases` answers with the programmes the app can adopt**: the Pfitzinger 10K and half-marathon templates, with their entry requirement, their length and their weeks. A programme is an intent, not a baseline, and **the app never suggests one**. **The templates' data has landed**: the catalogue holds the four programmes. An empty catalogue is still a no value with a reason, never a programme that is not there.
* **The app reads two of the three now.** The threshold is Settings → Training preferences; the programmes are the adoption page. **The races are still not read by the app**: the race is typed on the rig's own page, and the write goes through the api's own route.

#### Note — the storage for the adopted plan (2026-11-24)

Travels with a change to `docs/contract/schema.sql`. **The schema version moves from 6 to 7**, and two tables are added. No route changed, and no shape changed.

* **The adopted plan** (`adopted_plans`). A **dated copy** of a programme from the catalogue (B1): the programme's id **and the version** it was adopted from, the tier, the plan's first day, the goal race's own distance and the day it was run, the day the plan was adopted, and the record of **what it was paced with** — the threshold's value and the day it was read, the source, and the base. A plan adopted before a race was typed carries its sessions **without paces**: `paced` is 0 and the reason is in the row.
* **The plan's own sessions** (`adopted_sessions`). The day, the method's own kind, the distance, the pace where the session has one, the **rule** the pace came from and the **threshold** it came from, and the **detail** the book prints for that day ("3 × 8 min, jog 3"). A session with no pace has null pace ends, never zero.
* **Why the sessions are stored and not derived.** Derived on read, a later correction to the catalogue — or a new threshold — would silently re-pace a plan that is already running.
* **One plan is in force at a time.** The adoption route refuses a second one with the core's own reason.
* **The export and the backup carry every table**, with their counts in the manifest, and an export of an older schema is still refused.
* **One bump.** A database at version 6 takes version 7 and gets both tables and their indexes, in one transaction.

#### Note — the desktop rig's own page, and the three decisions it offers (2026-11-25)

The rig is the app's face on the athlete's own machine, and step 6 of the rig-v2 build gave it a landing surface of its own: `/rig`. **It is the host's face, not the app's.**

* **The four parts.** The **index** — the screens the rig serves, the new ones included: the ladder, the cost curve, the ledger, the threshold and the programmes — the **status** (the version being served, the database's schema version, what the log holds, and where the first run stands), the **storage** (the folder, the database and its size, and the files the keys live in), and the **connection** (whether a Garmin key is kept, and when the log was last filled from the source).
* **Facts, never verdicts.** Nothing is scored, ranked or graded, and **the key never reaches the page**: it says *whether* a Garmin key is kept and where the file is.
* **The three decisions.** A race to type, a threshold to choose, a programme to adopt — **side by side, unranked, and never as a recommendation**. The vitals are never linked to them; a fresh rig leaves all three empty, names each one, and asks for nothing.
* **Where each choice is made.** The **race** is typed on the rig's page and the write goes through `stride-api`'s own route. The **threshold** and the **programme** are made in the app, and the page says which screen, and what is in force now.
* **The tools moved.** The export, the import and the FIT import are at `/rig/tools`, and the app's **Data & connection** link points there.
* **No route changed.** The rig's page is the host's own, outside the frozen API prefix, and the phone has no such page.
* **The bundle check.** `scripts/check-desktop-bundle.sh` holds `desktop/assets` to the build of `frontend/`.

#### Note — the plan bases' own card, and the routes the app reads now (2026-11-25)

Travels with a change to `docs/contract/api-paths.md`. **No route changed, and no field changed.** What changed is the wording of two passages and the state of one answer.

* **The mileage row is absent when the athlete has no runs.** `athlete_mileage` is **nullable**: `null` when the athlete ran in none of the last four weeks. The answer then carries no mileage row at all and the card shows the requirement alone. **With no runs there is no mileage to compare against, and that is a fact and not a failure.**
* **The catalogue is not empty.** The four programmes are read cell by cell from the book's own tables. An empty catalogue is still a **no value with a reason** in `unavailable`.
* **The list of the routes the app does not read is corrected again.** The app draws the ladder, cost curve, threshold, ledger and the two plan routes, and makes the threshold's choice. `/athlete/races` stays on the list.

#### Note — the day's four parts, and the labels that say when (2026-11-24)

This note records a change to a **stated fact**. **No frozen file changed:** `/insights/rolling` answers with the same four rows and the same fields (`key`, `label`, `from_hour`, `to_hour`), and the contract's field table does not name the cut points.

* **The reason.** The athlete, on their own history: *"another sort of a bug is that night time is taken as 23:00 to 6:00. A lot of my runs would have started at around 5ish. So everything gets reported to night time. We should move night to 21:00 to 4:00 am. And label it that way."*
* **The four parts, and the hours.**

  | part | was | is |
  |---|---|---|
  | morning | 06:00 | **04:00** |
  | afternoon | 12:00 | 12:00 |
  | evening | 17:00 | 17:00 |
  | night | 23:00 | **21:00** |

  The night **wraps around midnight**, so it runs from 21:00 to 04:00 — seven hours — and the morning from 04:00 to 12:00 — eight. The hour a run **started in** is still the only thing that places it.
* **The label carries the window.** "Morning (04:00–12:00)", "Afternoon (12:00–17:00)", "Evening (17:00–21:00)" and "Night (21:00–04:00)". The hours are **rendered from the cut points** and are never typed into the wording.
* **The calendar day does not move.** A run at 05:10 still belongs to that calendar day — for the load, the ledger and the plan — and it is a *morning* run in the day's four parts. Sleep and wellness are read by the calendar day, and they are untouched.

#### Note — the ledger covers the window, and names the right reason (2026-11-25)

Travels with a change to `docs/contract/api-paths.md`. **One field was added** (`overlap_missing`), and the ledger's read and its reasons changed. It supersedes the Note of 24 November, *"the four insight routes, and the decode cache they read through"*, on one point: **the read is bounded by the window, and not by the cache.**

* **The reason it was found.** The athlete's own **twelve months** finally arrived — 105 runs, from 25 November 2025 to 25 November 2026 — and the ledger answered for **64** of them, because the ledger read the newest sixty-four runs.
* **The cache is a cache.** The ledger now reads **every run the window holds**. Runs the cache cannot hold are decoded on the read and again on the next one — `routes/series.rs::decoded_uncached`. **The cache may make the second read cheap; it may never decide what the first read includes.** The cache's own bound is unchanged (`decode_cache_capacity`, sixty-four by default).
* **The coverage line describes the window.** It counts the runs the window holds, the runs that carried heart rate, the runs the app could measure and the runs that carried the watch's own zone minutes. `more_runs` now means exactly one thing: **the store holds runs in this window that the answer does not cover**.
* **The last occurrence keeps its rule.** The last date a kind occurred is searched over the athlete's **whole retained history**, newest first, and **stops as soon as every kind has been found**. A run with no model in force is not read at all.
* **Four reasons, not one.** The runs carry no heart rate; no zone model has been read at all; **a model was read, but none of it was in force for these runs**; a model was in force and the run carries no heart rate. The third is the case the two bases exist for.
* **A run with no heart rate carries no measurement.**
* **An empty overlap is a fact to state** — a no value with a reason, in `overlap_missing`.

#### Note — the athlete's declared heart rates are the bands (2026-11-25)

Travels with a change to `docs/contract/schema.sql` and `docs/contract/api-paths.md`. **The schema version moves from 7 to 8**, one table is added, two routes answer a new question, and the rule behind every zone-time answer changes.

* **The athlete's declaration.** The **maximum heart rate**, the **resting heart rate**, or **both** — each with where it came from (a closed list of five: *from my watch · from a test · from a doctor or a lab · from my training partner's watch · typed*), the day it was measured (optional) and the day it was entered. A pair entered together is **one declaration with two rows**; a later pair is a **new declaration**. **One declaration is in force at a time** — the most recent.
* **The declared pair is the bands** (D27). Garmin's published five-zone ladder — 50 %, 60 %, 70 %, 80 %, 90 % — applied to the range the declaration supports:
  * **both numbers** → the **heart-rate reserve**: `resting + p × (maximum − resting)`;
  * **a maximum alone** → the **share of the maximum**: `p × maximum`;
  * **a resting rate alone** → **no bands at all**, and the answer says why.
  Each floor is rounded to the nearest beat per minute, halves up. The bands are **never stored**: recomputed on read from the declaration in force.
* **The citation.** Garmin publishes the ladder — the *Forerunner 245 Owner's Manual*, "About Heart Rate Zones" → "Heart Rate Zone Calculations" — and the two ranges it can be expressed on. **One rule with two ranges**, not two rules.
* **Two facts, never blended.** The **watch's zones** and the **bands from the heart rates the athlete entered** are two dated facts. Every answer **names the basis it used**, the two are **never mixed inside one answer**, and the difference is stated as a fact — boundary by boundary — never as a correction.
* **The change to Z's rule.** Where a declaration exists, **the declared bands are applied to every run**; the watch's own model is used where one was in force and **no declaration exists**. The seam is `crates/stride-api/src/zonemodel.rs`.
* **What does not move.** The watch's own zone minutes, the watch's configured floors, the **load model**, the plan's session bands and the threshold.
* **The app.** Settings › Training › **Your heart rates**, beside the threshold. And the **rig's first-run page** — *"three things only you can give it"* becomes **"four things only you can give it"**: a race to type, a threshold to choose, a programme to adopt, **your heart rates**. Side by side, unranked; **no vital is linked to any of them**.

#### Note — the week against the plan (2026-11-25)

Travels with a change to `docs/contract/api-paths.md`. **No route is added** — `/plan/week` answers a new question in a new block — but the shape of an answer is part of the frozen table.

* **The question.** The Progress wall mixed load ratios, streaks, sleep stages and weekday comparisons **without answering whether the week's training fits a goal**. The app now answers: **how is this week, against the plan?**
* **The answer is a fact.** Each planned session is *done* or *not done* — the plan engine's own statuses — and for the sessions that happened, the distance run is read against the distance planned and the pace against the plan's pace. **No grade, no percentage, no traffic light**, and the word "missed" is not in the app.
* **The paces are compared only when both of them exist.** The general aerobic day carries a heart-rate band and no pace.
* **The comparison is like for like.** The days that have gone are compared with the days that have gone.
* **One plan.** The app never compares two plans, never says which plan is better, and never offers a programme the athlete did not adopt.
* **The card is merged into *This week*.** The panel behind the card, the Plan page and Today carry the same answer in full.
* **The core owns it.** `crates/stride-core/src/plan_week.rs` reads the athlete's own adopted plan and the week that happened, and writes every sentence.

#### Note — the hours are the machine's own, and the athlete may state theirs (2026-11-24)

Travels with a change to `docs/contract/api-paths.md`. **One field was added** (`calendar`), and the hours the product reads moved from UTC to the machine's own zone.

* **The reason.** The athlete's own schedule card on the desktop rig read *"Night 23 -> 6 · 93 sessions · 884.6 km"*, and *"Evening 17 -> 23 · 0 sessions"*. **The hours were in UTC** — a run at **05:00 IST** is **23:30 UTC**.
* **The rig reads the machine's zone.** The offset is read from the operating system when the rig starts and **again before every pull**. **The athlete's own day never moved**: it comes from Garmin's own local date.
* **The athlete may state their own offset.** Settings › Training carries a zone field beside the heart rates: the machine's own value is the default, the athlete's own is in force over it, and **the screen says which of the two is in force** — "Your hours are read in this machine's time" or "in the time you stated".
* **The day's four parts are the athlete's own hours** — 04:00, 12:00, 17:00, 21:00, the night wrapping 21:00 to 04:00, the label carrying the window it covers. **The calendar day does not move.**

#### Note — the run's own zones say when they begin to apply (2026-11-25)

Travels with a change to `docs/contract/api-paths.md`. **One field was added** to the run's zones answer, and one reason was brought into the register the other reasons use.

* **The run's own page says when the zones begin to apply.** The answer now carries **`apply_from`**, in the core's own words: **"your watch's zones apply to the runs from 25 Nov 2026"**. The field is **absent** when no model has ever been read.
* **The reasons are one register.** `zones.no_model` now reads **"not measured — your watch's zones were not read, and the watch's own zone minutes are the only zone time here"**. The ledger's own test asserted the old sentence, and that one expectation was changed with it; **the ledger's behaviour did not change**.
* **The ban list and the closed direction set are untouched.**

#### Note — the threshold band's arithmetic (2026-12-18)

Travels with a change to the core and with a change to the app's captured answers: **the threshold band the surfaces print was wrong**.

* **The arithmetic was wrong.** The book states the offsets in **seconds per mile** — "10 to 15 seconds per mile slower than 10K race pace" — and the engine multiplied by the metres in a mile instead of dividing by them, so 10 s/mi became 16.1 s/**km**. The band the app printed for a 10K athlete was 5:49–5:57 /km; the book's rule gives **5:39–5:42 /km**. The capture now says **4:16–4:19** for the canonical athlete, and the percentages of maximum that hang off that band with it.
* **The test that pinned the wrong number is now a test of the arithmetic.** The band's two edges are five seconds per mile apart — 3.11 s/km — and the shortest-distance branch is 6.21 s/km wide.

#### Note — the methods' own rules, as data the core reads (2026-12-18)

Travels with a change to the core. No route is added and the contract's route table is unchanged by it.

* **The rules were prose.** The book's week and session rules — the hard/easy pattern, the recovery week, the mileage progression, the long run's own lengths, the VO₂max workout, the taper — lived in `exploration/pfitzinger-spine.md`. They now live in `crates/stride-core/src/method_rules.json`, each with the chapter it is printed in, and the core reads them (`crates/stride-core/src/method_rules.rs`). The exploration copy is the verification copy, and a test in the crate holds the two in step.
* **A finding is a fact.** `method_rules::check_week` reads a planned week against the rules and names the rule, the chapter and the numbers. It never grades the athlete, never says what to do, and never invents a rule the book does not print.
* **The plan maker reads the same file**, so the plan and the app cannot disagree about what the book says.

#### Note — the pace page's two tables, and the hard-session bands (2026-12-19)

Travels with a change to the contract's answer table: the `/insights/paces` answer carries one more block, and the pace panel draws two tables.

* **The tables.** The panel prints the ladder as a table — each rung, the pace the method's rule gives it, and the rule's own line printed under the name — and, beside it, the **hard-session bands**: the polarised scale's zones, their share of threshold speed, and the paces that share resolves to.
* **The scale is a product's own documentation**, and the app says so: the seven zones and their shares are the 80/20 product's, not a research finding.
* **The anchor, and the difference from the product.** The product's scale is set from an **LTHR — a heart rate**. The rig holds no LTHR for this athlete, so the zones are anchored on the **threshold band the ladder holds**, which is a pace band. That difference is stated in the core's own words and on the screen.
* **The two avoided zones** — X (90–95 %) and Y (100–102 %) — are carried with their shares and marked as the scale marks them.
* **No threshold, no paces.** The zones always carry their shares; the paces are there only when there is a threshold to anchor them on.
* **Nothing is coloured and nothing is ranked.**

### 5.4 The "Amendment —" sections (in force)

#### Amendment — the classifier's route (2026-12-16)

The frozen route table gains **one** route: `/activities/{id}/classification` — what kind of run a run was. The role is computed on read and **never stored**. The route reads the run's own facts and file, queries the week the run sits in, builds the athlete's ladder from their typed race and stored zone model, and answers with five things — the **role**, the **sublabel**, the **confidence**, the **evidence** and the **checks**. **It carries no score, no grade and no verdict.** The route is the **shape only**; the app's surface is a later slice.

Files: `crates/stride-api/src/router.rs`, `routes/classification.rs`, `dto.rs`, `classify.rs` (one reading of a run, shared with the plan's week) · `docs/contract/api-paths.md` · `crates/stride-core/src/strings.rs` and `strings.json`.

#### Amendment — the measure engine, its first measure and its route (2026-12-16)

The frozen route table gains **one** route: `/measures/{measure}`. The engine takes a **metric**, a **filter**, an **aggregate**, a **window**, a **comparison** and a **grouping**, and answers with a **series**, a **comparison series** and the **sample size** of every bucket. **The comparison is the previous equal span**; the same period last year is available; **the comparison is always named in the answer**.

The first measure is the lab's own: the median pace and the median heart rate of the **steady stretches** over a window. A run qualifies when it holds one continuous stretch of at least **twelve minutes** inside the athlete's own easy heart-rate band, after the warm-up; the measure uses the longest such stretch. The band is the **general-aerobic rung of the athlete's own ladder** and never a number typed in; **no pace is ever converted into a heart rate**. A window that cannot be measured says so — "not enough qualifying runs" — and it is never a zero. The engine passes the window's median steady pace into the classifier's context.

The cost: a twelve-week window is about sixty runs and the decode cache holds sixty-four; a decade would decode every file on every read. That is the **per-run facts cache's** work, a separate slice.

Files: `crates/stride-core/src/measure.rs`, `steady.rs` · `crates/stride-api/src/measure.rs`, `routes/measures.rs`, `dto.rs`, `router.rs`, `routes/classification.rs` · `docs/contract/api-paths.md` · `crates/stride-core/src/strings.rs`, `strings.json` · `frontend/src/lib/types.ts`.

#### Amendment — the compression reading, and its route (2026-12-16)

The frozen route table gains **one** route: `/insights/compression` — the compression reading, as a **statement** about the athlete's own races. What is shippable is the arithmetic: **the seconds and the s/km by which a short race predicts a long one, the share of the maximum each race held, and the drop** — read through `vo2::effort_from_race`, `vo2::time_for_vdot`, `vo2::percent_max_at`. **The band is the thing left out.** The reading is **the drop, and the two races it was read from** — never a label, never a personality, never a comparison with a named athlete.

**A race the athlete has not typed is not a race.** The **goal distance** is the distance of the race the athlete pointed at, the **long race** is their declared race at it, and the **short race** is their declared race below it. **Missing is missing**: a race with no time, a pair more than two years apart, a pair the chain cannot relate, no goal distance, no race at the goal distance — each says so in the core's own words.

Files: `crates/stride-core/src/compression.rs`, `strings.rs`, `strings.json` · `crates/stride-api/src/routes/compression.rs`, `dto.rs`, `router.rs` · `docs/contract/api-paths.md` · `frontend/src/lib/types.ts` · `android/.../PhoneRoutes.kt`.

#### Amendment — the run against the plan's own target (2026-12-19)

The frozen route table gains **one** route: `/activities/{id}/judgement` — the run read against **the session the plan asked for on that day**.

**A judgement is a set of facts, not a mark.** The answer has four parts: the **marker** — the one check the answer leads with; the **checks** — every measurement the lenses produced, each a measured value beside the band it was read against, in the classifier's own shape (`what`, `range`, `actual`, `position`, `note`, `cite`); the **commentary** — one short line per lens, each naming the lens and where it is printed; the **missing** — the values that are not there, each with its reason, never a zero.

**The lenses never merge.** **The marker is chosen by a stated rule, not by taste**: the session's own pace, then the repetitions' pace, then the easy-day cap, then the session's distance. The week's check is never the marker. The marker is **not** a grade and **not** a direction from the closed set — that set is a *vital's* vocabulary. **A run's average pace is not a repetition**: the repetitions are the watch's own workout steps, present only when the watch recorded the session as a workout. **The core owns the sentences**; the **model** is not part of this route.

Files: `crates/stride-core/src/judgement.rs`, `strings.rs`, `strings.json` · `crates/stride-api/src/routes/judgement.rs`, `dto.rs`, `router.rs` · `docs/contract/api-paths.md` · `docs/judgement.md` · `frontend/src/lib/types.ts` · `android/.../PhoneRoutes.kt`.

#### Amendment — the method's own books, and what they can judge (2026-12-19)

**James Copeland**, *Norwegian Singles Method: Subthreshold Running Kept Simple* (2025), is **the source** of the community guide at norwegiansingles.run that `norwegian.rs` was written from. **Brad Culp**, *Norwegian Method* (2024), is the history and the principles. The readings are in `exploration/norwegian-method-books.md`, with the page each principle is printed on. **Marius Bakken's book is not on the machine** — *LØPING!* and *The Norwegian Method Applied* are known only through the publisher's preview and two coaches' readings, so every number that comes from Bakken is a **reading of a book we do not hold**, and it is labelled as one.

*Copeland's heart-rate guardrail* (ch. 2, pp. 80–81): the **pattern** is judged — the first repetition's heart rate, the last one's, and the gap — and the guardrail's own number is **named as missing**, because it is a rule about the lactate threshold heart rate and the rig has no LTHR. *Culp's zone split* (ch. 6, p. 61): the athlete's **own** split of the week's running time is printed **beside** the Norwegian model's own split. Two models side by side, never merged.

Files: `exploration/norwegian-method-books.md` · `crates/stride-core/src/norwegian.rs`, `judgement.rs`, `strings.rs`, `strings.json` · `crates/stride-api/src/routes/judgement.rs` · `docs/judgement.md`, `docs/contract/api-paths.md`.

#### Amendment — the Sunday checkpoint, and the amendment of the plan (2026-12-19)

The frozen route table gains **two** routes: `/checkpoint` — the week that ended, against the plan — and `/checkpoint/amendment` — the athlete's decision, and the future sessions of the active block it changed.

**A checkpoint is a week against the plan, not a report card.** **The rule is quoted, never applied**: the plan's own notes are the athlete's own words, and the checkpoint carries them line by line, with the place they are printed. **The readings are numbers with their sample size** — the steady reading (the median easy pace and heart rate over the fortnight up to the day, against the fortnight before) carries the number of comparable days it was read from. **The repetition decay is named, not approximated** — it is in `missing`. **Soreness, sleep quality and motivation are the athlete's own**: they belong to the **plan's own checklist**, and the athlete's answers belong to the **decision**. No new input and no new schema for them.

**The amendment writes the plan.** The decision — the athlete's own words, required — and the **future** sessions of the active block it changed. A change to a day that has passed is refused. **A rule the amendment breaks is reported, not shipped**: the block is read against the methods' own rules — the recovery week, the progression, the taper, the VO₂max workout and the quality budget — **twice**, as it is and as the change leaves it; a rule broken where it was not broken before stops it; the week after matters too. **A rule that cannot be read is named.**

**The schema moves from version 9 to 10.** `plan_sessions` gains one column: the **plan's own role for the week** (`Week phase` column, or a session's `week_phase`). The notes table gains one kind, `amendment`.

Files: `crates/stride-core/src/checkpoint.rs`, `amendment.rs`, `plan_week.rs`, `strings.rs`, `strings.json` · `crates/stride-store/src/schema.rs`, `model.rs`, `repos/plan.rs`, `repos/notes.rs` · `crates/stride-api/src/routes/checkpoint.rs`, `dto.rs`, `router.rs`, `planfile.rs`, `routes/plan.rs` · `docs/contract/api-paths.md`, `docs/contract/schema.sql`, `docs/checkpoint.md` · `android/.../PhoneRoutes.kt`.

#### Amendment — the whole block, in one answer (2026-12-20)

The frozen route table gains **one** route: `/plan/block` — the whole block in force, week by week, in one answer. Twelve calls to `/plan/week` would make the app a second implementation of the block, would render "Today" on thirteen Mondays, and would cost thirteen calls.

The answer is the core's: the **calendar weeks** of the plan's own days (Monday through Sunday), the **target** of each week, the **counts** by the engine's own statuses, and the **state** each week stands in. **The past and the future are the same shape.** No grade, no percentage, no traffic light; the word "missed" is not in it. **The race is the athlete's own** — the last race they declared that falls inside the block; a block that holds no race says why and the race is `null`. **A phase is the plan's word, and the rig never writes one** — it is `null` when the plan names none, which is the case for every plan file the rig reads today.

Files: `crates/stride-core/src/plan_block.rs`, `strings.rs`, `strings.json` · `crates/stride-api/src/routes/plan.rs`, `dto.rs`, `router.rs` · `docs/contract/api-paths.md` · `frontend/src/lib/types.ts`, `frontend/src/pages/PlanBlockPage.tsx` · `android/.../PhoneRoutes.kt`.

#### Amendment — the training block a day carries (2026-12-21)

A plan session may carry a **training block** beside its run: the gym work or the plyometric work the day holds. The schema gains **one column**, `training_block`, and **the schema version moves from 10 to 11**.

**Why a block and not free text.** The athlete's plan already named the gym and the plyometric work, and the rig dropped it: the words went into the plan file's detail column, the rig stored that column, and no route ever returned it. A block is **data the rig can resolve**: the id the plan wrote is looked up in the athlete's own blocks, and the answer carries the movements, the guidance and where the block sits.

**The block is the athlete's own, and the rig invents nothing.** The catalogue lives in `crates/stride-core/src/training.json`, beside the rules that place the blocks — and the plan maker reads the same file. A block the rig does not hold comes back with the id and the rig's own "the rig holds no block called …" and nothing else. **The placement rules are the athlete's own, and they are not in a book**: the gym work is on a hard day, the plyometric work is on an easy day, and the two gym days keep the athlete's own distance apart. **A day off is neither a hard day nor an easy day.** **The block rides beside the run** — the session's own sentence is the session's own, and the shape is unchanged.

Files: `crates/stride-core/src/training.rs`, `training.json`, `plan.rs`, `amendment.rs`, `strings.rs`, `strings.json` · `crates/stride-api/src/planfile.rs`, `routes/plan.rs`, `dto.rs` · `crates/stride-store/src/schema.rs`, `model.rs` · `docs/contract/api-paths.md`, `docs/contract/schema.sql` · `frontend/src/lib/types.ts`, `frontend/src/components/TrainingBlock.tsx`.

#### Amendment — the plan session carries its shape (2026-12-16)

The frozen schema gains **five columns** on `plan_sessions`, and **the schema version moves from 8 to 9**.

A plan session carries a **shape** beside its words: the **repetitions**, the **length of each**, the **recovery** between them, and the **anchor** they were run at — and, for a strength session, the **slots** and their exercise counts. The shape is **additional**: the athlete's own words stay exactly as they were written.

**The anchor is a distance.** "half-marathon effort" is the half marathon's pace and "10K effort" the 10K's; the vocabulary is closed, and **an anchor the vocabulary does not name is no anchor**. A session with no anchor has no pace, and the rig never invents one. **The resolution is the method's own table** — the Norwegian Singles rep table (`norwegian.rs`): a duration, an anchor race and a recovery. When the session's duration and anchor do not agree with the table's row, **the table's row and what the session asked for sit side by side**. It is **not a verdict**. **A shape the reader cannot read is no shape** — the plan-file reader parses the shape out of the prose by a **stated rule**.

Files: `crates/stride-core/src/plan.rs`, `norwegian.rs`, `strings.rs`, `strings.json` · `crates/stride-store/src/schema.rs`, `model.rs`, `repos/plan.rs` · `crates/stride-api/src/planfile.rs`, `plan.rs`, `dto.rs` · `docs/contract/schema.sql` · `frontend/src/lib/types.ts`.

#### The two decisions given (2026-12-15)

**A faster run is a reading, not a fifth role.** The reference's kind — a run at least 45 s/km quicker than the window's median steady pace — rides beside the role. The median steady pace is a window statistic, so it is passed into the classifier's context and never stored.

**A race is a race when it was declared.** The race rule reads the athlete's declared race — its distance and its day — and an inferred race is not a race: it falls through to the rules below and says so in its evidence.

The kinds a measure groups by are exclusive and ordered: **race → long run → quality → faster run → easy**. A long run that is also faster than the usual steady pace is a long run.

The lab is the contract (`stride-mvp/docs/classifier-semantics.md`), and the rig's core is the port of it (`crates/stride-core/src/classify.rs`).

---

## 6. Proposals — not approved

Every section below is headed "Proposed amendment" and carries "**Proposal, not approved.**" Some describe work that has since been built; the approval is the user's to give. Each names the rule it serves, what it may and may not say, the files it touches, and what is still open.

### 6.1 The earlier weeks' proposals

| Proposal | Date | Status | What it would change |
|---|---|---|---|
| **The zone model is a dated fact** | 2026-11-15 | not approved | `hr_zone_models` in `docs/contract/schema.sql`; a dated history, one row per model change; a read that fails keeps the previous model and its date; a run with no stored model is **not calibrated**; Garmin reports one model (one `DEFAULT` sport), no per-sport models invented |
| **The zone model on the contract** | 2026-11-16 | not approved | `/fitness/zones` keeps its name and place and answers from the **stored model**, naming it; the old computation is gone; **a reading exactly on a floor belongs to the lower zone** — the interval of zone *n* is `(floor_n, floor_{n+1}]`; samples are the run's own, moving only |
| **The Eddington number on Progress** | 2026-11-16 | not approved | the `eddington` field of `/insights/progress`; counted in **kilometres**; a window with no distance has **no number at all** |
| **The source's wellness observations are kept** | 2026-11-17 | not approved | the `wellness_observations` table in `docs/contract/schema.sql`; one row per (day, source, field, item); field names are the source's own; a later read never deletes a row; the device's verdicts are not observations |
| **The fingerprint as observations on the run detail** | 2026-11-17 | **retired in part** | `read_on` and `source` of the `model` in `docs/contract/api-paths.md`; the source line under the bands; "the model is the current one" is **retired** |
| **The zone model's date on the run detail** | 2026-11-17 | **retired** | superseded by the fingerprint amendment and by the Note of 24 November, "the zone model in force on the day of the run" |
| **The training load on Progress** | 2026-11-17 | not approved | `/insights/load?weeks=N`; `k = 1.92`; the chronic series weighted over **forty-two days**, warmed with **210 days** of history; the ratio's band named as a range ("0.8 to 1.3"); no age, no date of birth, no sex, no athlete table, no FTP and no power |
| **The rolling view on Progress, the streak on Today** | 2026-11-18 | **retired in part** | the window-basis bullet is retired; the three bands are **low (Z1–2), moderate (Z3), high (Z4–Z5)** with no target range; nothing is stored |
| **The zone distribution, the distance breakdown and the training profile** | 2026-11-18 | not approved | fields of `/insights/rolling`; the distance breakdown's bucket size comes from the longest run in the window; the profile is **seven values and their movements, and not a radar** |
| **The run update, the model's reading of a run** | 2026-11-19 | not approved | `run_updates` and `update_settings` in `docs/contract/schema.sql`; a writer model and a **different-family** reviewer; three mechanical checks; metrics-only payload; off by default; a local model on `127.0.0.1` is a first-class choice |
| **The year, as a film** | 2026-11-20 | **retired in part** | `/insights/year`; the comparison-period bullet is retired; the calendar's colours are days, never places |
| **The run film, with the flyby** | 2026-11-20 | not approved | `/runs/{id}/film`; a surface reached by an explicit action, not a destination |
| **The pace page** | 2026-11-20 | **retired** | superseded by the pace engine; the `/pace` page was retired into the Progress panels (D7) |
| **The cockpit Today** | 2026-11-21 | not approved | the hero, *where you stand* and *what's on the table* |
| **The heatmap, computed on the device** | 2026-11-17 | not approved | zoom 14 of the slippy-tile grid, a cell about two kilometres across; a cell holds a count, never a route; no tile request, no geocoding, no outbound anything; no schema change |
| **A stopped stretch is not time in a zone** | 2026-11-23 | not approved | `TimeInZone` gains `stopped_s`; the route answers with `stopped`; on the rig's runs a 56-minute easy run answered 62 minutes of zone time |
| **The ledger's weeks, and the band each one held** | 2026-11-24 | not approved | `/insights/rolling` carries `zones.weeks`; a band with no time in a week is **no value**, never a zero |
| **One chart on the run detail, over the run's own time** | 2026-11-24 | not approved | the samples carry distance, altitude and movement kind; the separate elevation array goes; one cursor; the altitude off by default |

### 6.2 The sixteen amendments of *The approval* (2026-11-24 → 2026-11-25)

**The amendments, by title.** The **stimulus ledger** and the card it lives on · the **pace engine** — the chain, the ladder and the cost curve · the **threshold** — four candidates, one choice, a dated fact · the **two bases of zone time**, with the overlap as the app's check against itself · the **picture first** rule · **explanation is not product content** · **the surface speaks the runner's language** · the **plan bases** — Pfitzinger first, one at a time, the 80/20 base a spec and not yet a second one · the **audience** — the intermediate runner · the **storage** — the dated facts and the plan's own rows · the **decode cache** — one decode per run, bounded at sixty-four · the **versioned plan catalogue** the athlete adopts · the **step-5 cards** and the three answers that changed · the **rig's own surface** — the host's face and the three first-run decisions · the **bundle check** — the rig carries the app · and the **host's own surfaces** — outside the catalogue and the lint.

**The rules and the refusals.** One zone model in force on the day of the run · the athlete's own facts typed and never synced · the candidates computed and never stored · one threshold and one plan in force at a time · the tier **stated beside the athlete's own mileage and never suggested** · absence drawn, never a zero · the cache holds the **decode** and nothing derived · and the refusals, each with the core's own reason: a programme or a tier not in the catalogue, a start date that leaves no room for the twelve weeks and the race week, a goal race the programme does not print, a plan already in force, and a choice with no value.

**The corrections** are not proposals — the user has already decided them: **five destinations** rather than four · the contract's **seven string types** and its **twenty-three banned words** · **§2's scope**, in both directions.

**The two open items.** The ledger's **repeated-work row** is a **no value with the core's own reason**. The **80/20 base** is a **spec, not a second base**.

**The retirements are marked, not deleted** — the pace page's heading and its route, the zone model's date on the run detail, and the parts retired in the fingerprint, the rolling view and the year — and everything above stays **proposal, not approved** until the user says so.

### 6.3 The classifiers and the measures (2026-12-15)

**Proposal, not approved.** The rig has thirty surfaces and no generalisation. The rule it serves: **one classifier vocabulary and one measure engine, so that a new question is a parameter set and not a module.** The vocabulary is written once, in the lab, and **ported, not copied**. A classifier is a function of a run *and a context*, computed at read time and never stored. A measure answers with a series, a comparison series and a sample size. A measure carries no score, no grade and no verdict; infers no band; makes no physiological claim; keeps every missing value missing. The sanctioned pattern for a long-range measure is a **cache** like `activity_samples` — prunable, always re-derivable, never a second source of truth — and the cache holds **facts, not classifications**.

**The full design, the measures worth building and the open decisions are in `docs/classifiers-and-measures.md`.** The decisions left open there — the comparison default, the steady tolerance, what counts as a race, whether a pace-at-usual-heart-rate measure is a conversion, and whether the fuel log is in or out — are the user's to give.

---

## 7. The plan's standing sections

### 7.1 §1 The product in one page

Stride is a private, local-first running log for one athlete. It shows you **your own numbers against your own normal**, in plain language — and leaves the decision with you.

* **Loop:** Plan → Execute → Understand → Adapt.
* **Promise:** "Your data stays on this phone." One credential — a Garmin Personal API key — in the Android Keystore on Android. No Stride account or hosted Stride data store; desktop uses a local HTTP server and Garmin pulls require a network.
* **Five destinations, at every width:** Today · Runs · Progress · Body · Profile. Compare and the Plan week are reached **contextually**, never as extra tabs.
* **The rule that kills drift:** *if a screen cannot exist on the phone, it does not exist.* The desktop is the same five destinations with more room; it never grows features of its own.

### 7.2 §2 Scope

**In:** Connect (Garmin key) · Sync (incremental) · Today · Runs · Activity detail · Run film · Progress · Body · Profile · Plan week · Compare · FIT import (any watch) · Settings (goal, pause, note, connect, about) · the **heatmap**, computed on the device · the **year as a film**, with its months · the **training paces** and the **cost curve** · the **threshold**, the athlete's own races and the choice in force · the **stimulus ledger** · the **plan programmes** — the 10K and the half marathon, as a catalogue the athlete adopts.

**Out (deferred, with reasons):** Garmin account login/MFA and the scheduled-workout calendar · MCP/agent harness · running-form fingerprint **page** (the fingerprint itself is a section on the run detail) · gear · tiles proxy · an HR-zone **page** (the zone time lives on the wall and in the ledger's card) · network egress routing · phone plan editor · desktop-only screens · the **method lens** — designed, then deferred (D13) · the **5K, 8K and 15K plan programmes** — cut (D15) · the **80/20 base as a second base** — decided (D14), but its schedule has not been read cell by cell, so it is a spec and not a plan yet.

### 7.3 §3 Architecture

```
stride-core    pure domain: plan engine, vitals & direction, story, fitness, compare   (no I/O, no clock)
stride-ingest  Garmin Personal API client · FIT decoder · segmentation
stride-store   SQLCipher schema, migrations, repositories, FIT blobs
stride-api     the one router · DTOs · the FFI surface · the trust gate
stride-testkit frozen golden corpus · parity differ · UI fixtures
desktop        one binary: embedded SPA + router + trust model
android/…/stride-ffi   UniFFI bindings, panic catching, JSON in / JSON out
```

* The dependency graph is a DAG: core ← ingest, core ← store, api → {core, ingest, store}. No cycles.
* **One core, two hosts:** the phone reaches it in-process through the FFI; the desktop reaches it over loopback HTTP. Neither can disagree about a number.
* **FIT is the source of truth.** The original file is stored; derived series are recomputable.
* **Views are computed on read** from stored primitives — a changed engine needs no re-sync, and a stored score can never rot.
* **The old Rust core is the oracle** during the migration; Python is retired and its outputs frozen as JSON fixtures first.

**The engine contract**

| engine | contract |
|---|---|
| vitals & direction | never a 0–100 score, never a grade, never a recommendation — a value and a direction word from a closed set, with the band drawn on the chart |
| pattern | the athlete's own history of comparable states; always carries its n; never from fewer than three cases; lives on Body, not Today |
| today's state | recorded weekly activity first, then the plan and available body observations. No commands, verdicts or link between an option and a vital. Today and Body read the same **values and directions** from the core |
| plan | plain fact: *done* · *not done* · *planned*. Never a red "missed". An inferred baseline never yields "not done" |
| story | descriptive, never evaluative; reads the same primitives the charts read; the feed shows the sentence, the detail shows it plus the why |
| fitness | no trend percentage without a real baseline; consistency is stated, never graded |
| compare | the basis is always stated; swapping A and B flips every delta |

### 7.4 §4 The screen system — one IA, every width

**Bands:** compact `<600` (bottom tabs) · medium `600–1023` (top bar, column capped 680 px) · wide `>=1024` (left rail, content capped at 1240 px with page-specific columns).

Bands are decided by **container** width, not viewport — split-screen, unfolded foldables and resized windows all land correctly without a reload.

**Reflow rules:** destination set constant · no page-level horizontal scroll · tap targets ≥44 px at compact · safe-area insets honoured · `dvh` not `vh` · no device sniffing for layout (a build flag only for genuinely native capabilities).

**Viewport matrix gate** (six widths, every PR): 360×640 · 390×844 · 430×932 · 768×1024 · 1024×768 · 1280×800. Each asserts: no horizontal scroll, no clipped labels, tap targets, **identical destination set**, charts legible, safe-area applied.

### 7.5 §5 Screens

Today · Runs · Activity · Run film · Progress · Body · Plan week · Compare · Connect · Settings — each with purpose, what it must never do, content blocks, layout per width, states, and acceptance checks.

**Today** leads with recorded weekly activity and the named latest run, then the plan and available body observations. Vitals retain their values, closed-set directions and arithmetic; unavailable signals do not become fabricated values. The **distance comparison appears only when the gap exceeds 10%**, stated neutrally ("2.4 km more than the 10 km target"); within 10% it is absent — 10.2 km against a 10 km target is simply not news, and neither more nor less is good or bad.

**Compare is the canonical form to get right:** metric rows (`metric · A · B · Δ`) at every width; two columns and side-by-side charts only when there is room; an A/B chart toggle on narrow screens; the basis always named.

### 7.6 §6 Security and trust

* Garmin key: native field → non-exportable Keystore key → `noBackupFilesDir`. Never in the WebView, the database, or a log. The 24 h token is disposable: a 401 triggers exactly one re-exchange and one retry.
* Database: SQLCipher, key from the caller, never logged or API-returned. Android wraps it with Keystore; desktop persists its live key in a private file. Every query is parameterised.
* **Desktop trust model:** loopback always allowed · explicitly trusted CIDRs via `STRIDE_TRUSTED_NETWORKS` · everything else refused with a message naming the variable. No pairing codes, no QR, no device tokens — ever.

### 7.7 §7 Open-source posture

**AGPL-3.0.** Public repository **from day one** (no history scrub later — the old repo's history contains personal data from the demo-seed incident). `SECURITY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SUPPORT.md` ("issues welcome, features are mine").

CI gates from commit #1: cargo test + clippy (deny `unwrap`/`expect`/`panic`) · **corpus integrity** (FIT SHA-256) · **secret scan** · **privacy scan**. Golden parity, frontend checks and the responsive viewport matrix are implemented in `scripts/gate.sh`. The APK/core/signature checks run in the release pipeline; desktop trust-model tests run with the Rust workspace.

> The old repo's `android.yml` is **not** fork-safe — its APK job needs the signing secret, so every outside contributor's build fails, and it grants `contents: write` to pull requests. v2: `contents: read` globally, secrets only in the release job, release only from upstream tags.

The current release ships a signed APK with release notes. Desktop can be built from source with the checked-in shared UI bundle. Demo videos and screenshots are release assets, not additional application binaries.

### 7.8 §8 Delivery plan (historical)

This is the original implementation sequence. It is not the current backlog; see the status and approved amendments above for remaining acceptance boundaries.

| Slice | Content | Done when |
|---|---|---|
| 0 | Contract freeze: public repo, corpus extracted + sanitised, fork-safe CI, schema/API frozen | **done** — merged |
| 1 | Thin vertical line: key → sync → one run → today's readout → APK | a real key syncs a real run and the app shows its true numbers |
| 2 | FIT decode + segmentation + store | golden parity on every corpus activity |
| 3 | Vitals & direction engine + pattern engine + string catalogue + voice lint + Body | Today and Body render the same values and directions; the lint forbids every imperative, verdict and ranking word |
| 4 | Plan engine (sources, active block, adherence, results) | adherence matches the old core number-for-number |
| 5 | Runs feed + activity detail | every row carries a story sentence |
| 6 | Progress + fitness + bests | no percentage without a baseline |
| 7 | Compare + FIT import + dedupe | deltas flip on swap; a duplicate import adds no row |
| 8 | Settings, goal, pause, notes, export/import | the desktop export opens on the phone |
| 9 | Responsive pass + viewport matrix gate | all six widths pass; identical IA everywhere |
| 10 | Release: signed APK, binaries, docs, first public tag | a stranger clones, builds and runs it |

Rules: the old core is the oracle until parity is 100% · one slice at a time · every slice ships and is gated · Rust owns the domain engine; host tooling can use Python or shell. Acceptance is a golden assertion wherever possible.

### 7.9 §9 Defaults applied

AGPL-3.0 · public from day one · old repo kept private as the oracle, sanitised public archive at the end · Rust core with a shared React UI and native host boundaries · desktop local host (loopback + CIDR allowlist) · five destinations everywhere with Compare and Plan contextual · Garmin account flow out · MCP out · "issues welcome, features are mine" · **voice: vitals, direction (closed set), options — no verdicts** · **distance comparison only beyond a 10% gap** · **the picture first, and the sentence second** · **explanation is not product content — the notes carry it** · **one plan at a time: Pfitzinger first, 80/20 as the second base when its schedule has been read** · **the athlete's own facts are typed, never synced**.

**Still open to change on request:** MIT instead of AGPL · anything from the cut list · the destination names · the plan-source set · a native phone UI (a separate project, not v2).

### 7.10 §11 Historical post-v0.9 planning notes

This section records the plan made after the v0.9.0 vertical line. Its slice table is retained as history, not a claim that those implemented features are still missing from rc.3. The ownership and honest-state rules remain applicable.

**Two rules this stretch earned**

**The plan engine has one owner: the core.** `crates/stride-core/src/plan.rs` holds the baseline inference, the week, the adherence, the results and the distance comparison. The api reads the plan out of the store and hands it to the core; the frontend renders what the core rendered. **A rule that lives in two places is a rule that will drift.**

**The screen inventory is complete; what was missing was the states.** All nine screens of §5 exist. The states each must cover:

* **empty** — no runs, no wellness, no plan: the screen says what is missing and what to do, in the app's voice, with no invented numbers;
* **not enough data** — the honest form of the empty state, where a comparison is impossible;
* **stale** — the data is older than it should be, and the screen says when it was last synced;
* **the plan's states** — a baseline plan, an imported plan and no plan at all, each named as the source it is;
* **a baseline is not a prescription** — a plan inferred from the athlete's own history never produces a "not done";
* **an unrecognised session is unclassified**, never labelled "easy" by guesswork.

**The delivery plan from here** (history)

| slice | what | done when |
|---|---|---|
| **1** | the vertical line — key → sync → one run → today's readout → the phone | **done** (merged; released as v0.9.0) |
| **2** | the plan engine in the core: the baseline, the week, the adherence, the results, the 10% rule | the baseline infers a week from a synthetic history and says how many weeks it used; a thin history yields nothing |
| **3** | the api's plan, settings, notes, import and export — all on the core's engine | every route in the frozen table answers; the import refuses what it cannot read; the shapes are written into the contract |
| **4** | the app's screens: Settings, Connect, and the states on every screen | the viewport matrix passes at six widths; the lint passes; no screen invents a number |
| **5** | the phone's first run, its notifications, and the key's whole life | the key goes in, the pull lands the runs, the app says so; "forget the key" keeps the history |
| **6** | the rig: the connect page, the export, the import, the stranger's README | a stranger clones it, runs it, gives it a key and sees their own runs |
| **7** | the second review, and the release that carries it | an independent review of the whole product, and a release an Instinct can install |

Slices 2 to 6 run in parallel where they touch different crates. 3 and 4 meet at the shapes — the app's declarations are the contract, and the api is held to them — and 5 and 6 are independent of everything but the router.

---

## 8. Next steps for a maintainer

**Before you change anything**

1. Read `CONTRIBUTING.md` — it has the reasoning behind every rule in `.bb/AGENTS.md`.
2. Check whether the file you are about to touch is frozen (`docs/contract/api-paths.md`, `docs/contract/schema.sql`, `docs/contract/voice.md`). If it is, **write the plan note in the same change**.
3. Check whether your change adds, removes or reshapes a route. If it does, the phone's bridge table (`android/…/PhoneRoutes.kt`), its test, the api's parity test and `frontend/src/lib/types.ts` travel with it, and `scripts/check-contract-greps.sh` must pass.
4. Check whether your change adds a table or a column. If it does, the schema version moves and `docs/contract/schema.sql` moves with it.

**While you write**

5. Every user-facing sentence goes in the catalogue, typed; the lint fails the build on the contract's twenty-three banned words.
6. A missing value is a no value with a reason — never a zero, never an empty chart that looks like a run of nothing.
7. The athlete's own facts are typed, never synced; Garmin's estimates are not stored.
8. One plan, one threshold, one declaration, one anchor — at a time, dated.
9. Derived series are recomputed on read; only the decode is cached.
10. Run `bash scripts/gate.sh` once, before you open or update a pull request. If you changed `frontend/`, rebuild and commit the bundle with `./scripts/sync-desktop-bundle.sh`.

**What you may not do on the strength of this document**

11. Publish, install, migrate or sync production data. Approval of this plan approves rules and refusals — **not a release**.
12. Treat a "Proposed amendment" as approved. The approvals are the user's to give.
