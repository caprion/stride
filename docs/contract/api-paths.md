# Stride v2 — the frozen route table

**FROZEN.** Part of the contract freeze (Slice 0). Changing a route is a plan change and must travel with a `PLAN.md` edit in the same pull request.

The route table is inherited from the old core where its behaviour is right, then shaped for v2: every route below exists on **both** hosts, and the phone reaches them in-process through the FFI — the desktop reaches the same router over loopback HTTP. Neither can disagree about a number.

Source: `PLAN.md` §6.2. The old implementation's routes live in `crates/stride-api/src/routes.rs`; the historical OpenAPI surface is captured in `fixtures/stride-api/openapi_paths.json` (the pre-cut route set, for reference only).

---

## Start here: what a change requires

**May I change a route?** Not on its own. The table is frozen as part of Slice 0, so adding, changing or removing a route is a **plan change** and must travel with a **`PLAN.md` edit in the same pull request**.

That is how every change so far arrived:

- The last five rows of the App table arrived with the settings slice (`PLAN.md` §8, slice 8), and they are the first change to the frozen table since the freeze. They travelled with the plan edit in the same pull request, as the freeze requires.
- The four rows after them arrived with the run update (the plan's amendment of 2026-11-19). They travelled with the plan edit in the same pull request too.
- The row after those arrived with the classifier's route (the plan's amendment of 2026-12-16). It travelled with the plan edit in the same pull request too, as the freeze requires.

**What has to travel with the change:**

1. **The `PLAN.md` edit, in the same pull request.** No route change ships without it.
2. **The shape, on both sides.** The route table names the routes; the *shapes* name the fields. The app's own declarations are in `frontend/src/lib/types.ts`, and `crates/stride-api/tests/frontend_shapes.rs` holds the router to them: it reads the app's file and compares the **shapes**, field by field, so a renamed field, a changed nullability or a `format:` hint fails the build. **The written contract and the app's declarations are checked against each other**: a contract that is not checked is a document, not a gate.
3. **Nothing from the cut list.** Nothing may reintroduce a cut route. A CI grep asserts that `pair-code`, `pairing` and `qr` never appear in the route table.

**Does this route exist, and on which hosts?** Every route in the table exists on **both** hosts. The phone reaches them in-process through the FFI; the desktop reaches the same router over loopback HTTP. Neither can disagree about a number. The table below is the table: the routes are listed in **The route table**, the fields each one answers in **The shapes of the answers**.

**What does a route answer — which fields, which query parameters, and where is that checked?** Fields: the shape table below, plus the per-route sections. Query parameters: **Query parameters and windows**. Where it is checked: `frontend/src/lib/types.ts` against `crates/stride-api/tests/frontend_shapes.rs`, field by field.

**What is deliberately not there?** See **Cut from the old table**. **Where two sources disagree?** See **Where the sources disagree** — recorded, never silently chosen.

---

## What every answer obeys

### The shape of an answer

**The answer is the body, and the status is the status.**

- The router answers with the response **body** — the DTO, and nothing around it. Not an envelope, not a wrapper, not a `{"json": "..."}` inside a JSON.
- **A failure is a failure, not a body.** The transport reports it as a failure: the HTTP layer puts the status in the status line, and the phone's bridge rejects the call. A body that says `{"error": …}` with a 200 is never the shape.
- The two hosts therefore hand the app **the same answer**: the desktop's HTTP layer puts the body on the wire, and the phone's plugin hands the body across the bridge. A host that answered with an envelope would make the app unwrap it — and an unwrap is where a second implementation grows.
- **The same answer, not necessarily the same bytes.** The phone's JSON is parsed and re-serialised by the platform's parser on the way through the bridge, so a number's *spelling* can change in transit (`162.0` may arrive as `162`, and a `/` may arrive escaped). The **fields, their names, their nullability and their values** are the contract; the spelling of a number is not — and that is exactly why the app never parses a number to show it. The words on screen are the core's rendered text, which is why the two hosts cannot disagree about what a value *says*, whatever the transport does to its digits.

### The path the app asks for

- The app asks for `/api/v1/...` — the same path the desktop's HTTP layer passes, query string and all.
- **The router matches on the path without the query string.** `/api/v1/activities?limit=10` is the route `/api/v1/activities`, with `limit=10` as its parameters. A decision made on the raw path — or on a path with a different prefix — is a bug, and the phone's bridge exists precisely because the old one made it.

### The two shape rules

The route table names the routes; the **shapes** name the fields. They are written down here because a shape that lives in one file is a shape that drifts: the app and the router must agree on the fields, and the agreement needs a source on both sides.

Two rules hold for every shape below.

- **A domain value crosses as a rendered value**: `{"text": "8.4 km", "raw": 8400}` — the core's words and the number a chart draws (core-contract §8). There is no `format:` hint: a hint tells the app how to render, which is the hole §8 closes. A value that is not there is `null`, never a `text` of `"0"`.
- **A sentence crosses as a sentence**: the direction word, the arithmetic, the travel, the Rest line, the pattern sentences and the statements are the core's, already written. There is no template in a body.

### No value, and no score

**No value is the absence of the value, and it is never a zero.** Every route that can fail to answer says why in its own `unavailable` / `missing` / `reason` field, and the reasons are the **core's own** — the api maps the core's reasons onto stable keys and never writes a reason of its own, and never writes a sentence of its own. Where a route can hold a zero, the source says so explicitly: a window with no runs holds 0 km and that is a fact about the window, while the *shares* and the *streaks* are the values that are absent when they cannot be computed.

**May an answer carry a score, a band or a verdict?** No answer in this table carries a score, a grade, a traffic light or anything that tells the athlete what to do. The routes that say so in their own words:

- **the training load** — no verdict: no band name, no "high risk", no "optimal", no traffic light and nothing that tells the athlete what to do; the band of the ratio is named as a **range** (`0.8 to 1.3`), and the scenario says what it assumes;
- **the rolling view** — no verdict, no grade, no traffic light; the zones carry **no target range beside them**;
- **the year** — no verdict, no score;
- **the streaks** — a count and a date, no "you are consistent";
- **the Sunday checkpoint** — no score, no grade, no verdict, and the app never says which branch of the plan's own rule the week falls in;
- **the whole block** — no grade, no percentage, no traffic light, and the word "missed" is not in it;
- **the week against the plan** — nothing is a score, a grade or a verdict;
- **the run's classification** — a role is a description, not a verdict: no score, no grade, no verdict anywhere in the answer;
- **the run's judgement** — a set of facts, not a mark: no score, no grade, no verdict; a check says where a number sits against a band, and that is all it says;
- **the session's shape** — the two facts sit side by side and neither is a verdict: no score, no "too hard", no "wrong";
- **the fingerprint** — observations and no composite; the reference implementation's `form_score` was a grade, and the product does not ship grades;
- **the compression reading** — never a band, never a label, never a verdict, never a score, and no physiological label;
- **the Eddington number** — a fact, not a score: it says how many days reached how many kilometres, over which weeks, and the reader decides what it means.

Where a route does carry a band, it is a **band the athlete's own model or the method's own rule printed**, stated beside the measured value, never a judgement of the athlete.

---

## The route table

### Data

| Route | Notes |
|---|---|
| `/activities` | the feed, windowed by date |
| `/activities/{id}` | one run |
| `/activities/{id}/fit` | the run's **original FIT file** — the source of truth, byte for byte as Garmin served it; the athlete's own file, downloaded to their own machine; the app never uploads it anywhere |
| `/activities/{id}/film` | the run's **film** — the run's own series, playable: the samples with their pace, their heart rate and **the zone each one sits in**, the ground, the splits, and the zone model the zones were measured against (see "The run film") |
| `/physiology/{daily,sleep,hrv,vitals,latest,sources}` | Body inputs: the vitals and their directions (no score) |
| `/fitness/{fingerprint,trends,zones}` | `fingerprint` answers **one run's fingerprint** — the observations of the run's mechanics, and the shares of the moving time in the athlete's own zones — and the **run detail shows them** (see "The fingerprint and the run's mechanics"). `trends` is the measured trend of pace and heart rate. `zones` answers the per-run time in zone from the athlete's **stored zone model** — the one in force on the day of the run — and names the model with the day it was read (see "The zones and the zone model") |
| `/stats/{summary,weekly,pace-trends,elevation,personal-records}` | Progress |

### Plan & insight

| Route | Notes |
|---|---|
| `/plan/{current,today,week,blocks,sources,adherence,results,import}` | the plan engine |
| `/plan/block` | the **whole block in force**: every week of the plan, week by week — its dates, its target, its counts and its days, and the race the block ends on (see "The whole block") |
| `/plan/bases` | the **programmes** the app can adopt: the Pfitzinger 10K and half-marathon templates, with their entry requirement, their length and their weeks (see "The plan's bases") |
| `/plan/adopt` | the **adoption**: the athlete adopts a programme, and the plan that is in force is read back — its programme, its tier, its dates, what it was paced with, and the tier's entry requirement beside the athlete's own weekly mileage (see "The adopted plan") |
| `/checkpoint` | the **Sunday checkpoint**: the week that ended, against the plan — the week's sessions and what happened on them, the readings the week carries, **the plan's own rule** and **the athlete's own decision** (see "The Sunday checkpoint") |
| `/checkpoint/amendment` | the **amendment**: the athlete's decision, and the future sessions of the active block it changed, read against the methods' own rules (see "The Sunday checkpoint") |
| `/insights/{today,progress,load,chips,rolling,streaks,challenges}` | Today and the feed chips; `progress` is the Progress screen's answer, `load` is the training load over the same window (see "The training load"), `rolling` is the rolling view (see "The rolling view"), `streaks` is the streak of days and weeks (see "The streaks") and `challenges` is the athlete's own challenges, week by week (see "The challenges") |
| `/insights/{paces,pacing-curve,threshold,stimulus}` | the ladder of the training paces, the physiological-cost curve, the threshold's four candidates and the stimulus ledger (see "The four insight routes") |
| `/insights/compression` | the **compression reading**: what a short race predicts at a long distance, against what the long race did — the seconds, the s/km, the share of the maximum each race held and the drop, and no band and no verdict (see "The compression reading") |
| `/insights/{today,progress,load,chips,rolling,streaks,year,challenges}` | Today and the feed chips; `progress` is the Progress screen's answer, `load` is the training load over the same window (see "The training load"), `rolling` is the rolling view (see "The rolling view"), `streaks` is the streak of days and weeks (see "The streaks") and `year` is the year: the months, the calendar of the days and what changed (see "The year") |
| `/insights/{today,progress,load,heatmap,chips,challenges}` | Today and the feed chips; `progress` is the Progress screen's answer and `load` is the training load over the same window; `heatmap` is the grid over the stored positions, computed on the device (see "The heatmap") |
| `/compare` | the metric diff |
| `/compare/candidates` | the runs you can compare against (the Compare screen's "choose a different run" action) |

> The three `/insights/…` group rows above are reproduced as the frozen file records them; together they name `today`, `progress`, `load`, `chips`, `rolling`, `streaks`, `year`, `heatmap` and `challenges`.

### App

| Route | Notes |
|---|---|
| `/health` · `/health/daily` | liveness and the sync window |
| `/sync/{status,run,runs,history,settings}` | incremental sync |
| `/auth/{status,garmin/personal-key,garmin/personal-key/test,garmin/fit-import,garmin/logout}` | the one credential |
| `/calendar` | the local month calendar (activities per day) — **not** Garmin's scheduled-workout calendar |
| `/settings` | the weekly goal, the pause and the storage — the inputs that change what the app says |
| `/settings/export` | write a backup of the database |
| `/settings/delete` | delete everything, with the typed confirmation the request carries |
| `/settings/import` | read an export back into the database (the rig's own) |
| `/activities/{id}/note` | the athlete's note on a run — the only free text the product stores |
| `/activities/{id}/classification` | the run's **classification**: what kind of run it was — the role, the sublabel, the confidence, the evidence and the checks — read at request time against the run's own file and the week the run sits in (see "The run's classification") |
| `/activities/{id}/judgement` | the run against **the plan's own target for the day**: the marker, the checks, the commentary and the values that are missing (see "The run's judgement") |
| `/measures/{measure}` | a **named measure** over a window, against a comparison: the series, the comparison series and the sample size of every bucket (see "The measure") |
| `/activities/{id}/update` | the run's **update**: the model's own reading of the run, attributed to the writer and the reviewer, with the checks it passed and the hash of the payload it was written from (see "The run update") |
| `/activities/{id}/update/payload` | the **payload** of a run: the facts a model may read, and nothing else (see "The run update") |
| `/activities/{id}/update/request` | the **prompt** the rig sends to a model — the writer, the reviewer or the repair — with the payload it carries |
| `/update/settings` | the update's own settings: which model writes, which model reviews, and whether anything may leave the machine at all |
| `/athlete/{races,threshold,heart-rates}` | the **athlete's own facts**: the races they typed, the threshold they chose and the heart rates they declared (see "The athlete's own facts") |
| `/athlete/heart-rates` | the **athlete's own heart rates**: the declaration in force, the bands it yields, and the watch's own floors beside them (see "The athlete's own facts") |

The last five rows arrived with the settings slice (`PLAN.md` §8, slice 8), and they are the first change to the frozen table since the freeze. They travel with the plan edit in the same pull request, as the freeze requires.

The four rows after them arrived with the run update (the plan's amendment of 2026-11-19). They travel with the plan edit in the same pull request too.

The row after those arrived with the classifier's route (the plan's amendment of 2026-12-16). It travels with the plan edit in the same pull request too, as the freeze requires.

---

## Cut from the old table

`/network/*` · `/tiles/*` · `/gear` · `/auth/garmin/{login,mfa,developer-key,callback}` · `/auth/{pair-code,pair,devices}` · `/stats/monthly` · `/stats/hr-zones`

Nothing may reintroduce these. A CI grep asserts that `pair-code`, `pairing` and `qr` never appear in the route table.

---

## Discrepancies with `docs/plan.html` §6.2 (recorded, not silently chosen)

Discrepancies with `docs/plan.html` §6.2:

1. **`/compare/candidates`** appears in plan.html §6.2 in *both* the "Plan & insight" list and the "Cut from the old table" list. This file keeps it: the Compare screen's "choose a different run" action needs it, and the in-list is the more recent intent.
2. **`/fitness/fingerprint`** was dropped from the `{…}` brace list by the route-table fix, but the same commit's note says it "stays (the data is already synced) but has no screen". The route stayed, and it stayed endpoint-only — until the fingerprint became a set of **observations** on the run detail. The route now answers **one run's** fingerprint, named by the query, and the run detail shows it: the "endpoint-only" note is superseded by the fingerprint's own section below.
3. **`/physiology/readiness`** is renamed **`/physiology/vitals`** (resolved by the plan after Slice 0 flagged it): v2 has no readiness score, so the route returns the vitals and their directions. The table above already uses the new name.

---

## The shapes of the answers

| route | the fields |
|---|---|
| `/activities` | `activities: ActivitySummary[]`, `next_cursor: string \| null`, `generated_at: string` |
| `/activities/{id}` | `ActivitySummary` and `splits: {lap_index, distance, duration, pace, heart_rate}[]`, `samples: {offset_s, distance_m, pace, heart_rate, altitude_m, kind}[]`, `plan_line: {text} \| null`, `note: string \| null` |
| `/activities/{id}/film` | `activity_id`, `local_date`, `basis: string \| null`, `model: ZoneModel \| null`, `zones: {label, range, from_bpm, to_bpm}[]`, `outside_label: string \| null`, `samples: {elapsed, distance, pace, heart_rate, zone}[]`, `ground: {offset_s, elevation}[]`, `splits: {lap_index, offset_s, distance, duration, pace, heart_rate}[]`, `unavailable: string \| null`, `zones_unavailable: string \| null`, `generated_at` |
| `/physiology/vitals` | `date`, `generated_at`, `rest: {label, line}`, `vitals: {key, label, value_text, direction_text, deviation_text, travel_text, status_text, band}[]`, `history: {sleep, hrv, resting_hr}` (each point: `date`, nullable `value`, nullable core-rendered `text` with units), `patterns: {id, text, sample_size}[]` |
| `/plan/week` | `block_name`, `source`, `week_start`, `week_end`, `today`, `target`, `sessions: {date, session_type, title, sentence, target, actual, status, source, shape: PlanShape \| null, training: PlanTraining \| null}[]`, `adherence: {done, planned} \| null`, `counts: {done, planned, not_done}`, `adopted: AdoptedWeek \| null`, `against: PlanWeekAgainst` |
| `/checkpoint` | `date`, `week_start`, `week_end`, `state`, `state_line: string \| null`, `plan: {name, source, notes: string \| null} \| null`, `sessions: {date, session_type, title, sentence, target, actual, status, source, shape: PlanShape \| null, training: PlanTraining \| null}[]`, `counts: {done, planned, not_done}`, `totals: {planned, actual, difference, line} \| null`, `evidence: {lens, what, value, previous, sample, note, cite}[]`, `rule: {cite, lines} \| null`, `decision: {text, at, from, to, sessions, cite} \| null`, `amendment: {state, days, findings, existing, unread, refusal} \| null`, `missing: {what, why}[]`, `generated_at` |
| `/plan/block` | `block: {name, source, start_date, end_date, goal, session_count, is_baseline}`, `today`, `race: {date, label, distance} \| null`, `race_unavailable: string \| null`, `weeks: {week, week_start, week_end, state, phase, target, counts, race, sessions}[]`, `generated_at` |
| `/settings` | `goal: {value: {text, raw} \| null, km: number \| null}`, `pause: {start_date, end_date, reason} \| null`, `storage: {size, activity_count, wellness_day_count, plan_session_count, note_count}`, `calendar: {offset_minutes, machine_offset_minutes, source, offset_label, machine_offset_label, stated_offset}`, `generated_at` |
| `/settings/export` | `exported: boolean`, `size: {text, raw} \| null`, `generated_at` |
| `/settings/delete` | `deleted: boolean`, `generated_at` |
| `/settings/import` | `activities`, `wellness`, `plan_blocks`, `plan_sessions`, `notes`, `rows`, `generated_at` |
| `/activities/{id}/note` | `note: string \| null`, `generated_at` |
| `/activities/{id}/classification` | `activity_id`, `local_date`, `role`, `sublabel: string \| null`, `reading: string \| null`, `confidence`, `rule`, `evidence: string[]`, `checks: {what, range, actual, position, note, cite}[]`, `week: {from, to, distance, longest, runs, line}`, `source: string \| null`, `sources: {kind, line, date, date_label}[]`, `missing: string[]`, `generated_at` |
| `/activities/{id}/judgement` | `activity_id`, `local_date`, `state`, `session: {date, kind, target, shape} \| null`, `marker: {what, range, actual, position, note, cite} \| null`, `checks: {what, range, actual, position, note, cite}[]`, `commentary: {lens, sentence, cite}[]`, `missing: string[]`, `generated_at` |
| `/measures/{measure}` | `measure`, `label`, `metric`, `filter`, `aggregate`, `grouping`, `window: {from, to, label, days}`, `comparison: {kind, label, window: {from, to, label, days} \| null}`, `buckets: {key, label, values: {label, value: RenderedValue \| null}[], sample_size}[]`, `comparison_buckets: {key, label, values: {label, value: RenderedValue \| null}[], sample_size}[]`, `sample_size`, `comparison_sample_size`, `headline: string \| null`, `unavailable: string \| null`, `source: string \| null`, `sources: {kind, line, date, date_label}[]`, `generated_at` |
| `/insights/today` | `generated_at`, `date`, `planned`, `options`, `last_run`, `distance_comparison: string \| null`, `week: {distance, sessions, days: {date, sessions}[], previous: {from, to, distance, sessions}, difference: RenderedValue \| null}` |
| `/activities/{id}/update` | `activity_id`, `update: RunUpdate \| null` (each: `writer`, `reviewer`, `payload_hash`, `draft`, `checks: {check, findings: string[]}[]`, `verdict`, `created_at`), `generated_at` |
| `/activities/{id}/update/payload` | `activity_id`, `payload_hash: string \| null`, `payload: UpdatePayload \| null` (each: `model`, `read_on`, `facts: {label, value}[]`, `splits: {lap_index, distance, pace, heart_rate}[]`, `zones: {label, time, share}[]`, `observations: {label, value, direction, signed, quantity}[]`), `text`, `unavailable: string \| null`, `generated_at` |
| `/activities/{id}/update/request` | `role`, `prompt`, `payload_hash`, `payload`, `findings: string[]`, `generated_at` |
| `/update/settings` | `enabled`, `allow_remote`, `writer_model`, `writer_family`, `writer_base_url`, `reviewer_model`, `reviewer_family`, `reviewer_base_url`, `key_env`, `updated_at`, `generated_at` |
| `/insights/today` | `generated_at`, `date`, `planned`, `options`, `last_run`, `distance_comparison: string \| null`, `week: {distance, sessions, days: {date, sessions}[]}` |
| `/insights/progress` | `generated_at`, `date` (the core's local calendar date), `period: {from, to, distance, duration, sessions, recorded_weeks}`, `headline`, `headline_note`, `weekly_volume`, `typical_week`, `pace_at_hr`, `bests`, `consistency`, `sessions_per_week`, `adherence`, `eddington: {number, days_needed_for_next, longest_day} \| null` |
| `/insights/load` | `generated_at`, `date`, `window: {from, from_label, to, to_label, weeks, warmup_days}`, `load: LoadSeries \| null`, `unavailable: string \| null`, `scenario: LoadScenario \| null` |
| `/insights/rolling` | `generated_at`, `date`, `window: {from, from_label, to, to_label, days}`, `comparison: {from, from_label, to, to_label, days}`, `distance: {current, previous, difference}`, `duration: {current, previous, difference}`, `sessions: {current, previous, difference}`, `zones: {models, source, shares, distribution, weeks, unavailable}`, `distances: {key, label, sessions, distance, elevation, duration}[]`, `profile: {key, label, value, total, previous, movement}[]`, `weekday: {weekday, sessions, distance, duration, share}[]`, `daytime: {key, label, from_hour, to_hour, sessions, distance, duration}[]`, `months: {key, label, sessions, distance, duration, elevation}[]`, `years: {key, label, sessions, distance, duration, elevation}[]` |
| `/insights/streaks` | `generated_at`, `date`, `days: {current, longest}`, `weeks: {current, longest}` |
| `/insights/paces` | `generated_at`, `date`, `window: {from, from_label, to, to_label, weeks}`, `source: string \| null`, `sources: {kind, line, date, date_label}[]`, `chain: string \| null`, `race: RaceRow \| null`, `equivalents: {distance, time, vdot_time, pace, difference_s}[]`, `rungs: {kind, label, rule: {id, citation, line}, anchor, pace: PaceRow, finish_pace: PaceRow, heart_rate: HeartRateRow, heart_rate_reserve: HeartRateRow}[]`, `norwegian: {source: string \| null, rules: {id, citation, line}[] , reps: {duration_minutes, anchor, pace: PaceRow, inversion: PaceRow, recovery, inside: string \| null, last: string \| null}[], sessions: {reps, duration_minutes, line}[], budget: string \| null, ceiling: string \| null, fastest: string \| null, inversion: string \| null, caveats: string[], unavailable: string \| null}`, `hard_session: {source: string, zones: {key, label, share_low, share_high, avoided, pace: PaceRow \| null}[]}`, `unavailable: string \| null` |
| `/insights/pacing-curve` | `generated_at`, `date`, `window: {from, from_label, to, to_label, weeks}`, `source: string \| null`, `sources: {kind, line, date, date_label}[]`, `curve: {minutes, percent_max, pace}[]`, `races: {label, time, minutes, percent_max, pace, date, date_label}[]`, `sessions: {kind, label, from_minutes, to_minutes, pace: PaceRow, from_percent_max, to_percent_max, rule: {id, citation, line}, missing}[]`, `field_test: {minutes, percent_max, pace} \| null`, `equivalents: {distance, time, vdot_time, pace, difference_s}[]`, `unavailable: string \| null` |
| `/insights/compression` | `generated_at`, `date`, `source: string \| null`, `sources: {kind, line, date, date_label}[]`, `short: {label, time, pace, percent_max, date, date_label} \| null`, `long: {label, time, pace, percent_max, date, date_label} \| null`, `predicted: {time, pace} \| null`, `gap: {seconds, s_per_km} \| null`, `drop: RenderedValue \| null`, `lines: string[]`, `unavailable: string \| null` |
| `/insights/threshold` | `generated_at`, `date`, `window: {from, from_label, to, to_label, weeks}`, `source: string \| null`, `sources: {kind, line, date, date_label}[]`, `candidates: {source, label, value, heart_rate_bpm, pace: PaceRow \| null, date, date_label, rule, missing}[]`, `in_force: ChoiceRow \| null`, `history: {date, date_label, line, value, base, in_force}[]`, `unavailable: string \| null` |
| `/insights/stimulus` | `generated_at`, `date`, `window: {from, from_label, to, to_label, weeks}`, `source: string \| null`, `sources: {kind, line, date, date_label}[]`, `kinds: {key, label, time, share, runs, last: {date, date_label, days_before_end} \| null}[]`, `weeks: {week_start, week_start_label, bands: {key, label, time}[]}[]`, `coverage: {runs, with_heart_rate, measured, with_source_zones}`, `longest: {date, date_label, distance, time, share} \| null`, `repeated: {time, runs, last_on, last_on_label} \| null`, `repeated_missing: string \| null`, `source_zones: {zone, time, share, runs}[]`, `source_weeks: {week_start, week_start_label, zones}[]`, `overlap: {from, from_label, to, to_label, runs, app_moving, source_elapsed, difference} \| null`, `overlap_missing: string \| null`, `more_runs: boolean`, `unavailable: string \| null` |
| `/athlete/races` | `generated_at`, `races: RaceRow[]` |
| `/athlete/races` (the write) | `race: RaceRow`, `generated_at` |
| `/athlete/threshold` (the write) | `choice: ChoiceRow`, `generated_at` |
| `/athlete/heart-rates` | `generated_at`, `declaration: DeclarationRow \| null`, `bands: DeclaredBandsRow \| null`, `watch: WatchBandsRow \| null`, `difference: BoundaryRow[] \| null`, `history: DeclarationRow[]`, `sources: {key, label}[]`, `kinds: {key, label}[]`, `unavailable: string \| null` |
| `/athlete/heart-rates` (the write) | `declaration: DeclarationRow`, `generated_at` |
| `/plan/bases` | `generated_at`, `bases: {id, label, method, distance, distance_label, entry_requirement, entry_line, entry_from_m, entry_to_m, weeks}[]`, `athlete_mileage: string \| null`, `unavailable: string \| null` |
| `/plan/adopt` | `generated_at`, `plan: AdoptedPlan \| null`, `unavailable: string \| null` |
| `/plan/adopt` (the write) | `adopted: boolean`, `plan: AdoptedPlan`, `generated_at` |
| `/insights/year` | `generated_at`, `date`, `window: {from, from_label, to, to_label, days}`, `comparison: {from, from_label, to, to_label, days}`, `months: {key, label, sessions, distance, duration, elevation, longest, form, weeks: {start, start_label, distance, sessions}[], mix: {zone, share}[], high}[]`, `days: {date, sessions, distance, high}[]`, `changed: string[]` |
| `/insights/streaks` | `generated_at`, `date`, `days: {current, longest}`, `weeks: {current, longest}`, `months: {current, longest}` |
| `/insights/challenges` | `generated_at`, `date`, `window: {from, from_label, to, to_label, weeks}`, `challenges: {key, kind, label, target, streak, weeks: {week_start, label, met, measured}[]}[]`, `unavailable: string \| null` |
| `/insights/heatmap` | `generated_at`, `date`, `runs`, `runs_outside`, `more_runs`, `cell_size: RenderedValue \| null`, `cells: {x, y, south, west, north, east, runs}[]`, `extent: {south, west, north, east} \| null`, `unavailable: string \| null` |
| `/auth/status` | `connected`, `method`, `key_source`, `key_last4`, `last_sync_at`, `generated_at` |
| `/auth/garmin/fit-import` | `imported`, `duplicate`, `activity_id`, `date`, `distance`, `generated_at` |
| `/plan/import` | `imported`, `block_id`, `sessions`, `generated_at` |
| `/compare` | `basis_text`, `metrics: {key, label_key, a, b, delta}[]`, `a: CompareRun`, `b: CompareRun`, `series: {a: {offset_s, pace, heart_rate}[], b: …}` |
| `/compare/candidates` | a list of `{id, label, date, distance}` |
| `/sync/status` | `last_sync_at: string \| null`, `last_error: string \| null`, `activity_count: number`, `cursor`, `pulled`, `skipped`, `deleted`, `more_pending: boolean`, `history: {activities, wellness} \| null` |
| `/sync/run` | `activities`, `wellness_days`, `skipped`, `deleted`, `complete: boolean`, `more_pending: boolean`, `failure: {code, detail, status, retry_after_seconds} \| null`, `finished_at`, `generated_at` |
| `/health/daily` | `date`, `generated_at`, `stale: boolean` |
| `/fitness/zones` | `basis: string \| null`, `model: ZoneModel \| null`, `bands: DeclaredBandsRow \| null`, `bands_basis: BandsBasisRow \| null`, `apply_from: string \| null`, `zones: ZoneBand[]`, `outside: RenderedValue \| null`, `stopped: RenderedValue \| null`, `unavailable: string \| null` |
| `/fitness/fingerprint` | `activity_id`, `local_date`, `basis: string \| null`, `laps`, `observations: FingerprintObservation[]` (each: `key`, `label`, `value: RenderedValue \| null`, `reason: string \| null`), `zones: FingerprintZones` (`model: ZoneModel \| null`, `shares: ZoneShare[]` (each: `label`, `share: RenderedValue`, `time: RenderedValue \| null`), `outside: RenderedValue \| null`, `unavailable: string \| null`, `note: string \| null`), `unavailable: string \| null`, `generated_at` |

> Two routes appear twice in the table above because the frozen file records two rows for each: `/insights/today` (with and without `week.previous` / `week.difference`) and `/insights/streaks` (with and without `months`). Both rows are kept as recorded.

The app's own declarations are in `frontend/src/lib/types.ts`, and `crates/stride-api/tests/frontend_shapes.rs` holds the router to them: it reads the app's file and compares the **shapes**, field by field, so a renamed field, a changed nullability or a `format:` hint fails the build. **The written contract and the app's declarations are checked against each other**: a contract that is not checked is a document, not a gate.

### The shapes the app does not read

The routes the app does not read — `/physiology/{daily,hrv,latest,sources}`, `/stats/*`, `/plan/{current,today,blocks,sources,adherence,results}`, `/fitness/trends`, `/insights/chips`, `/athlete/races`, `/health/daily`, `/sync/{runs,history,settings}` and `/auth/garmin/logout` — are the router's own, and they are written down in `crates/stride-api/src/dto.rs`. They follow the same two rules: a domain value is a rendered value, and a sentence is a sentence.

The list was corrected on 2026-11-24. The app reads `/plan/import` and four of the five `/auth/*` routes, and it reads neither `/fitness/trends` nor `/health/daily`. **No route changed**: the table above is the table, and what was corrected is the prose about which of its routes the app reads. It travels with the phone's bridge, whose own copy of the table was eleven routes short.

The list was corrected again on 2026-11-25, when the app's own screens landed: the app now reads `/insights/{paces,pacing-curve,threshold,stimulus}` — the ladder, the cost curve, the threshold and the ledger — and `/plan/bases` and `/plan/adopt`, the adoption and the plan in force, and it makes the threshold's choice through `/athlete/threshold`. **`/athlete/races` stays on the list**: the race is typed on the rig's own page, and the write goes through the same route. **No route changed** again — the table above is the table, and what was corrected is the prose about which of its routes the app reads.

### Sync history, ownership and rate limits

Each non-null sync history resource has `target_from`, nullable `checked_from`, nullable `checked_to` and nullable `next_date`. These describe one contiguous checked range and the next older date, not guaranteed provider availability. `complete` is true only when the requested history is exhausted without failure. A normal bounded pause has `more_pending: true` and `failure: null`; clients must surface a non-null partial failure even when HTTP succeeded and records landed. The API rejects a concurrent owner with `sync_busy` (409). A provider rate limit or an unexpired persisted retry delay returns `rate_limited` (429), not a refused key. The persisted delay prevents another provider request after process restart. See core-contract section 7 for recent refresh, historical continuation and retry ownership.

---

## Query parameters and windows

| route | parameter | what it does |
|---|---|---|
| `/physiology/vitals` | `date` (optional ISO), `days` | `days` between 1 and 366, default 28. History contains one entry per calendar day ending on that date, including null entries for missing observations. Changing the chart window does not change the baseline's own calculation window. Weekly markers count recorded sessions, not proof that a day was completely checked or that an empty day was a rest day. Each marker also carries its core-rendered recorded `distance`. |
| `/activities` | `since`, `until` (inclusive ISO dates) | the same stable date/id cursor within the selected window. Reversed bounds are refused. Date filters search stored history, not just already loaded pages; client-side text search remains scoped to loaded results. The feed and Today include local FIT route previews, uniformly bounded to 64 points with endpoints retained. They do not request street tiles or decode every historical route for Today. |
| `/insights/progress` | `weeks` | 1 to 104, default 12. Its `period` totals include the current partial week and the preceding calendar weeks in the selected window. `recorded_weeks` counts weeks with saved sessions, not source coverage. Measurements remain core-rendered; no frontend unit formatter is introduced. |
| `/calendar` | `year`, `month` | typed by the frontend for monthly history navigation. It describes saved activities, not Garmin's future plan. |
| `/insights/load` | `weeks` | the Progress window's own parameter: 1 to 104, default 12, the same calendar weeks the volume chart draws, the current partial week included. |
| `/insights/rolling` | `weeks`, `days` | `weeks` is the Progress route's own parameter (1 to 104, default 12) and the window is the last `weeks` calendar weeks. `days` is the same window counted in days (1 to 728), and it is what the athlete profile's ladder asks for: thirty, sixty and ninety days. When both parameters are given, **`days` is the one that counts**. |
| `/insights/challenges` | `weeks` | the athlete's own challenges, measured week by week. |
| `/insights/{paces,pacing-curve,threshold,stimulus}` | `weeks` | the Progress window's own parameter, 1 to 104, twelve by default; every answer names the window it answers for. |
| `/insights/threshold` | `run` | the activity's id the field test reads. Without it, the field-test candidate is "no value" with its reason; the athlete points at the run, and the app never picks one. |
| `/fitness/zones` | `id` | the run. |
| `/fitness/fingerprint` | `id` | the run. |
| `/checkpoint` | `date` | the Sunday. |
| `/measures/{measure}` | `weeks`, `days`, `comparison` | `weeks`: the window's length in weeks — N spans of seven days, ending on the day the answer is about; one to 104, four by default. `days`: the window's length in days — one to 728; **the days win when both are given**, as they do on the rolling route. `comparison`: `previous` (the default), `last_year` or `none`. |

**One window, one comparison.** Every window-shaped answer in the product uses this rule: the Progress totals and the pace page already draw the calendar weeks, and the rolling route now draws the same ones. The window's length is therefore **the window's own length** and not a round number of days: the last twelve calendar weeks are seventy-eight days on a Monday and eighty-four on a Sunday, and `window.days` says which. The comparison period is **the same span, seven days earlier** — the week that came in weighed against the week that fell out, so a partial week is compared with a partial week.

---

## The Eddington number

**The Eddington number travels in the same answer** (`/insights/progress`). The number is the largest *E* such that at least *E* days in the selected window covered at least *E* **kilometres** — consistency over peaks. It is counted in kilometres, the contract's unit; the core's miles variant is not used by this route.

* `eddington` is **`null`** when the selected window holds no distance. A window with no distance has no number: that is "no value", never a zero.
* When it is there it carries `number`, `days_needed_for_next` (the days still needed to reach *E+1*, at *E+1* kilometres) and `longest_day` (the longest distance in a day in the window, as the core renders it — the conversion happens at the display boundary, not inside the arithmetic).
* The window is the one the answer's `period` names: the same calendar weeks the volume chart draws. The card and the chart therefore cannot disagree about the period they describe.

The number is a fact, not a score: it says how many days reached how many kilometres, over which weeks, and the reader decides what it means.

---

## The training load

`/insights/load?weeks=N` answers with the **training load** over a window: the daily series, the two exponentially weighted series, the form, the ratio, the week's impulse, monotony and strain, and the recovery scenario with the assumption it rests on.

It is a route of its own, and not another field on `/insights/progress`: the load needs its own window and its own "no value" reasons, and the progress payload is already wide.

**The numbers are the core's.** The route reads them through the api's seam (`crates/stride-api/src/load.rs`), which hands the core the athlete's stored zone model, the measured resting heart rate of the daily summary and the stored activities. The daily loads, the acute and chronic loads, the form, the ratio, the week and the scenario all come from `stride-core`'s load engine; the route writes them as they are.

### The window and the warm-up

The window is the Progress window: the same `weeks` parameter (1 to 104, default 12) and the same calendar weeks the volume chart draws, the current partial week included.

The load's own constant is longer than most windows — the chronic series is weighted over **forty-two** days — so the series is **warmed** with `window.warmup_days` (210) days of history read *before* the window. The warm-up's days are weighed and are not part of the window's series; without them the numbers at the start of a window would be the numbers of a series that began there. The warm-up is the reference implementation's own (`TrainingLoadChart::EMA_WARMUP_DAYS`).

### The fields

| field | what it is |
|---|---|
| `window.from` · `window.to` | the first and last day of the window, in the athlete's own calendar |
| `window.from_label` · `window.to_label` | the same days, **as the api writes a date**: "4 May 2026" |
| `window.weeks` | how many calendar weeks the window covers |
| `window.warmup_days` | how many days of history the series was warmed with |
| `load.days[]` | one day of the window: `date`, `label`, `load` (a rendered value) and `reason` |
| `load.states[]` | the state of the two series at each of those days: `acute`, `chronic`, `form`, `ratio` |
| `load.week` | the seven-day values: `impulse`, `monotony`, `strain` — `null` when the week is not complete |
| `load.assumptions` | the assumption the numbers rest on: the coefficient, the maximum heart rate, the threshold, the day the zone model was read, the two windows and `statement` |
| `scenario` | the recovery scenario: `days_to_ratio_band`, `days_to_positive_form`, `band`, `statement`, `assumption`, `projection` |
| `unavailable` | why there is no load, or `null` when there is one |

The load is **dimensionless** — there is no unit to write — so the number is the value, and every one of them crosses as a rendered value with the core's own precision: whole numbers for the day's load, the impulse and the strain, one decimal for the acute load, the chronic load and the form, two for the ratio and the monotony.

### No value

**No value is the absence of the value**, and it is never a zero:

- no zone model has been read → `load: null`, `scenario: null`, and the reason in `unavailable`. Never a guessed maximum heart rate, never an age formula, never a zero;
- the stored model carries no maximum heart rate, or its floors do not increase → the same shape, and the reason;
- the window holds no recorded day → `load: null`, `scenario: null`, and the reason.

A day inside the window that holds nothing which could be weighed carries `load: null` and its own `reason` — a day is not a zero because nothing on it could be weighed. A week that is not complete carries no `week` at all: no impulse, no monotony and no strain.

The reasons are the **core's own** — the api maps the core's reasons onto stable keys and never writes a reason of its own.

### The voice

The load is the product's most misused number, so the route carries **no verdict**: no band name, no "high risk", no "optimal", no traffic light and nothing that tells the athlete what to do. The band of the ratio is named as a **range** — `0.8 to 1.3` — and the scenario says what it assumes: a complete rest day, the Banister coefficient, the zone model the maximum heart rate came from and the day it was read, and the two windows.

---

## The rolling view

`/insights/rolling?weeks=N` answers with what a **window of history** holds: the window against the window before it, the split of the training across the athlete's own zones, what usually happened on which day of the week and when in the day, and what each month and each year of the history holds.

It is a route of its own, and not another field on `/insights/progress`: the rolling view has its own window, its own "no value" reasons and its own tables, and the progress payload is already wide.

**The numbers are the core's.** The route reads them through the api's seam (`crates/stride-api/src/rolling.rs`), which hands the core the stored runs and the stored zone model. The window's totals, the split of the zones, the weekday and daytime splits and the monthly and yearly tables all come from `stride-core`'s rolling view; the route writes them as they are. **Nothing is stored**: every one of them is recomputed on read, like every other derived value.

### The window

The window is **the last `N` calendar weeks, from the start of the earliest one through the day the answer is about**, and the comparison period is **the same span, seven days earlier** — the week that came in weighed against the week that fell out, so a partial week is compared with a partial week.

**One window, one comparison.** Every window-shaped answer in the product uses this rule: the Progress totals and the pace page already draw the calendar weeks, and this route now draws the same ones. The window's length is therefore **the window's own length** and not a round number of days: the last twelve calendar weeks are seventy-eight days on a Monday and eighty-four on a Sunday, and `window.days` says which.

`weeks` is the Progress route's own parameter (1 to 104, default 12) and the window is the last `weeks` calendar weeks, so the card on Progress follows the range selector the screen already has.

**`days` is the same window, counted in days** (1 to 728), and it is what the athlete profile's ladder asks for: thirty, sixty and ninety days. A month is not four weeks, and the router answers the days exactly. When both parameters are given, **`days` is the one that counts**. The days' window is compared with **the same span, seven days earlier**, like every other window.

The window applies to **the comparison, the split of the zones, the distance breakdown and the profile**. The weekday and daytime splits and the monthly and yearly tables cover the **whole saved history** — a weekday is a fact about every Monday the athlete has run, not about the last twelve weeks — and the cards say so.

### The distribution, the breakdown and the profile

Three more answers ride on the same window.

* **`zones.distribution`** is the **distribution** of the training across the athlete's own zones: the time in each of the five, and the share of the time in the zones that was. It comes from the same time-in-zone computation as the bands, so the two cannot disagree. The ranges are the model's own floors.
* **`zones.weeks`** is the **window's weeks, and the band each one held**: one row per calendar week that carries a run, oldest first, and the time in each of the three bands — the low (Z1–Z2), the moderate (Z3) and the high (Z4–Z5) — that week. The weeks come from the same time-in-zone computation as the bands, so a week cannot disagree with the window it belongs to.

  **A band with no time in a week is no value, never a zero.** The field is absent for that band in that week, so the absence can be drawn as the white space it is: a week with no hard running is a hole in the high row, and the hole is the finding.
* **`distances`** is the **distance breakdown**: the runs by how far they went. The bucket size is the reference implementation's own — it is taken from the longest run in the window, so that the longest run lands in the last bucket and there are about eleven of them. A window with no run has no buckets.
* **`profile`** is the athlete's shape over the window, as **seven values and their movements**: volume, consistency, intensity, duration, density, sport variety and the days of the week. It is **not a radar**: a polygon over fixed anchors is a claim about a shape, and the anchors are somebody else's coaching assumptions. Each facet is the athlete's own number, and each says which way it moved against the window before it. A window with no run has **no facets at all** — every value is no value, never a zero — and a facet with no value in the window before it has **no movement** to report.

  **Each facet carries two numbers.** `total` is what the window holds: the distance of the window, the days it carries a run — the number a reader asks for when they ask "how far did I run in three months?". `value` is the **comparable** number: the volume is a distance **a week** and the consistency the **share of the window's days** that carry a run, so that a thirty-day window and a ninety-day window can be read against each other at all. The intensity (a median), the duration (a median) and the density (an average per active day) do not grow with the window, so their `value` **is** their own number; the variety is a count of the athlete's sports and is a count in every window. The division is the core's, so every consumer gets a comparable number and nobody has to remember to divide.

### The zones

The split of the training is measured against the athlete's **stored zone model**, and the models travel with it: **each run is measured against the model that was in force on its own day**, so the answer names every model it used — `zones.models` — and carries **one hoisted source line**, `zones.source`, for the screen to name. A window measured against more than one model says so: the line names the days the models were read. The time in the zones comes from the runs' own FIT files, decoded on read, and only the moving samples — the same filter `/fitness/zones` has always used, so the two cannot disagree.

The three bands are named for what they are — **low (Z1–Z2), moderate (Z3), high (Z4–Z5)** — and there is **no target range beside them**: a range that says how the split ought to be is a prescription, not a fact about what happened, and the product does not prescribe.

### No value

**No value is the absence of the whole result**, and it is never a zero:

- no zone model has been read → `zones.shares: null` and the reason in `zones.unavailable`;
- zone models have been read, but **none of them was in force** for the runs in the window — they all predate the first stored model → `zones.shares: null` and that reason;
- the stored model's floors do not increase → the model is named, and there is no value: `zones.shares: null` and the reason;
- the runs in the window carry no heart-rate samples → `zones.shares: null` and the reason.

The window's **totals** are values: a window with no runs holds 0 km, and that is a fact about the window rather than a missing measurement. The **shares** and the **streaks** are the values that are absent when they cannot be computed.

A month with no runs is **not a row** in the monthly table, and a year with one run in it is a year with one run in it: the table holds the periods the athlete ran in, and no row of zeros.

### The voice

The rolling view invites conclusions, and the product draws none. The answer states the two windows' numbers side by side and the difference between them, and says which way each share moved against the window before it — "up", "down", "steady" — and stops there. There is no verdict, no grade, no traffic light and nothing that tells the athlete what to do.

---

## The four insight routes

`/insights/{paces,pacing-curve,threshold,stimulus}` answer four questions about the athlete's own facts: **the ladder** of the training paces, **the physiological-cost curve**, **the threshold** and **the ledger**.

They are four routes and not one field on `/insights/progress`: each has its own inputs, its own "no value" reasons and its own tables, and the progress payload is already wide.

### The window

Every one of them takes the Progress window's own parameter — `weeks`, from 1 to 104, twelve by default — and **names the window it answers for**: the last `weeks` calendar weeks through the day the answer is about, the current week in it and partial. The ladder's own numbers do not depend on the window (the paces come from the athlete's own race, and a race is a fact about a day rather than a period), but the answer still names the window it is shown over.

### The source line is hoisted

Every answer carries **one** source line for the screen to name — `source` — and the lines it was built from travel behind a click, in `sources`. The hoisted line is the **zone model's** own line, the one the bands were measured against, and the list behind it carries the model's read day and the race the paces came from. The lines are the core's own words; the api asks the core's catalogue for them and passes them on.

### No value

**No value is the absence of the whole value**, and it is never a zero:

| route | when there is no value | what the answer carries |
|---|---|---|
| `/insights/paces` | no race has been entered | the rungs are still there, each pace `null` with its reason; `unavailable` says why |
| `/insights/pacing-curve` | no race has been entered | an empty curve; `unavailable` says why |
| `/insights/threshold` | a candidate's own input is missing | that candidate is `null` with its reason, and the other three still stand |
| `/insights/stimulus` | the period could not be measured | the rows are absent and `unavailable` says why |

The reasons are the **core's own** — the api maps the core's reasons onto stable keys and never writes a reason of its own.

### The ladder

The ladder is the method's own chain, read from the athlete's own facts: **a race the athlete typed → a fitness number → the equivalent race times → the rungs**.

* **`rungs`** — the rungs, fastest first. Each carries its **pace** (or the reason it has none), its **heart-rate band** in both of the method's forms — the share of the athlete's maximum heart rate, and the share of their heart-rate reserve — its **rule** and its **citation**. A rung with no pace is still a rung: the method fixes no pace for the general-aerobic day, and the card says that rather than inventing one.
* **`anchors`** — each rung names what its numbers hang on. The **goal race pace** and the **hour-pace band** are two different numbers, and neither is ever quoted as the other.
* **`race`** — the athlete's own race: the distance, the time, the day, the label, the day it was entered, the day it was last changed and its source.
* **`equivalents`** — the equivalent race times, by both models, with the gap between them.

### The Norwegian Singles lens

The paces answer carries **one more reading**: the same window, under a second method's own rule. It is a **lens**, and the lens rules are the ones in `exploration/method-lens.md` — the rule is quoted with its source, the athlete's own facts stand beside it, and there is **no arrow, no verdict and no comparison** between the two.

* **`rules`** — the guide's own sentences, each with the section it comes from. They are statements about someone else's writing, and the app never mixes them with the athlete's own numbers.
* **`reps`** — the guide's table resolved against the athlete's own current fitness: the **band** (or the reason it has none), the **second model** beside it, the **recovery**, and what the window holds under that band. A run's average pace is not a repetition, and the row says what it counted.
* **`sessions`** — the guide's own arithmetic: the session's length and the quality minutes in it.
* **`budget`** — the guide's share of the athlete's own week, with the athlete's own running time beside it.
* **`ceiling`** — the guide's easy-day cap, on the athlete's own maximum heart rate.
* **`fastest`** — the window's fastest run, in the athlete's own words.
* **`caveats`** — what the view cannot check: the lactate number, the effort dials, the heart-rate guardrail and the repetition structure.

A lens is **opt-in** and never asserts a method: nothing in this answer issues a session, adopts a programme or changes a plan.

### The cost curve

The curve is the engine's own relation: **the share of VO₂max that a duration holds**, against the time it is held for. It is a second reading of the athlete, not a second ladder.

* **`curve`** — the relation, read over the durations the surface draws.
* **`races`** — the athlete's own races, each at its own time and the share of their maximum that time held.
* **`sessions`** — the method's own sessions: the **threshold session** (twenty to forty minutes at the hour-pace band) and the **recovery run** (three to five miles at its pace), each as a band over its duration and its prescribed pace. The **long run's** length comes with the plan's own weeks: its duration is `null` with the reason. The general-aerobic day is not here — the method fixes no pace and no duration for it.
* **`field_test`** — the book's forty-five-minute time trial, and its place on the curve.
* **`equivalents`** — the pace equivalents, along the bottom.

The method's heart-rate bands and this curve's %maxVO₂ axis are two different numbers, and the route never converts one into the other.

### The threshold

The app **computes candidates**; the athlete **chooses one**. The route never says which candidate is right.

* **`candidates`** — the four, in the product's own order: the **watch's own zone model** (the floor of the fifth zone), **from a race** (the hour-pace band), **from a field test** (the estimate from the run the athlete pointed at) and **typed** (the athlete's own most recent typed number). Each carries its value, its date, its rule, the note that says what it cannot know, and the reason it has no value.
* **`in_force`** — the choice in force: the value, the base it was made for, the day it was made and the day the row was last changed.
* **`history`** — the choices in their dated history, newest first. The earlier choices are not deleted and not edited.

The run the field test reads is named by the **`run`** query — the activity's id. Without it, the field-test candidate is "no value" with its reason; the athlete points at the run, and the app never picks one.

### The ledger

The ledger answers against the athlete's **own recorded history**.

* **`kinds`** — the athlete's own bands (Z1–Z2 low, Z3 moderate, Z4–Z5 high): the time in each, the share of the measured moving time, the runs that carried it, and **when it last happened** — searched over the athlete's whole retained history, not over the window alone.
* **`weeks`** — the weeks × bands matrix. **A band a week held none has no cell**: the absence is drawn as white space, never as a zero.
* **`coverage`** — what the period covers: the runs, the runs that carried heart-rate samples, the runs the app could measure, and the runs that carried the source's own zone minutes.
* **`longest`** — the run in the period that moved for the longest time.
* **`repeated`** — the runs the watch recorded as workouts with interval steps. The rig reads the watch's own workout steps now — a lap carries the step the watch recorded for it, with the step's own text, its grade and the pace it asked for — but **the step's own name is not read yet, and no file of the corpus carries a workout**, so the row is a no value with its reason.
* **`source_zones`** · **`source_weeks`** — the watch's own zone minutes, over the whole run. They are **never rolled up** into the athlete's own bands: the app does not know where those zones started.
* **`overlap`** — where both bases exist: the runs the app could measure and the watch recorded its own zone minutes for. It states the distance between the two measurements and says nothing about which is right.
* **`overlap_missing`** — why there is no overlap. **An empty overlap is a fact to state**, not a hole to hide: the period where the app can check its own zone arithmetic against the watch's own record is named, even when there is none.
* **`unavailable`** — why the app's own bands have no value at all. **Four situations, four reasons**: the runs carry no heart rate; no zone model has been read at all; a model was read but none of it was in force for these runs; a model was in force and the run carries no heart rate.

**The read covers the window.** Every run's file is decoded on read, through the router's one decode cache, and the ledger reads **every run the window holds**: the runs the cache holds are served from it, and the runs it cannot hold are decoded on the read and decoded again on the next one. **The cache is a cache, and it is never a bound on the answer.** The coverage line describes the window, not the cache. `more_runs` means one thing: **the store holds runs in this window that the answer does not cover**, and it is false whenever the store covers the window.

---

## The athlete's own facts

`/athlete/{races,threshold,heart-rates}` are the **athlete's own facts**: the races they ran and the threshold they use.

**They are never synced.** They are typed into the app and stored locally, in the encrypted database, and they are the only things the athlete enters about themselves. Nothing here is inferred from the training: a race the athlete did not type is not a race, and a threshold the athlete did not choose is not one.

### The discipline every write carries

The same discipline the wellness observations have: **the value, the day it was entered, the day it last changed, and the source.**

| field | what it is |
|---|---|
| `race.source` | where the race came from: `typed` — the only source there is |
| `race.entered_on` | the day the race was entered |
| `race.updated_on` | the day the row was last changed |
| `choice.entered_on` | the day the choice was made |
| `choice.updated_on` | the day the row was last changed |
| `choice.base` | the base the choice was made for: `pfitzinger` or `eighty_twenty` |

### The closed lists

Three, and the app never reads a value outside them:

* the **race's label** — `5K`, `10K`, `15K`, `10-mile`, `half marathon`, `marathon`. The label names the distance, and the distance comes from it: the app never invents a distance for a race it cannot name.
* the **choice's candidate** — `watch_zone_model`, `race`, `field_test`, `typed`.
* the **typed number's label** — `lab_test`, `coach`, `another_app`, `book_or_table`, `my_own_number`.

The **base** is a closed list too: `pfitzinger` or `eighty_twenty`.

### Writing a race

`POST /athlete/races` takes the **label**, the **time** in seconds, the **day** the race was run, and the athlete's own **name** for it. It answers with the race as it is now stored.

### Making a choice

`POST /athlete/threshold` names **which candidate** the athlete picked — the watch's own zone model, a race, a field test, or a number they brought — and the **base** the choice was made for. The value comes from that candidate, so the choice and the candidate cannot disagree; a typed choice carries the value itself, as `heart_rate_bpm`, `pace_fast_s_per_km` and `pace_slow_s_per_km`.

**One choice is in force at a time.** The earlier choices stay in the dated history with their base named, and a plan adopted in March is paced by March's number.

### What is refused

* a **race with a label the app does not know**;
* a **race with no time**, or with no day;
* a **choice with no value** — an empty choice is not a choice, and a row that holds nothing would be read as a threshold of no value, which is not the same thing;
* a **choice of a base the plan does not have**, or of a candidate that is not one of the four.

### The athlete's own heart rates

`/athlete/heart-rates` answers with the **declaration in force** — the maximum heart rate, the resting heart rate, or both — the **bands** it yields, the **watch's own floors** beside them, the **difference** between the two, and the **dated history** of the declarations that came before.

**Two facts, never blended.** The watch's zones (the floors configured in the watch, read once and dated) and the bands from the heart rates the athlete entered are two dated facts. The answer carries them side by side, says which one the bands come from, and states the difference boundary by boundary — a fact, and never a correction.

| field | what it carries |
|---|---|
| `declaration.max` / `declaration.resting` | the value, where it came from, and the day it was measured |
| `declaration.entered_on` / `entered_on_label` / `entered` | the day the declaration was made, and the entry in the core's own words |
| `bands.range` | the range the ladder was applied to: `reserve` (both numbers) or `max_share` (a maximum alone) |
| `bands.floors` | the five floors, in beats per minute |
| `bands.source` | the bands' own source line, in the core's words |
| `watch.floors` | the watch's own five floors |
| `watch.source` | the watch's own source line, in the core's words |
| `difference` | one row per boundary: the declared floor, the watch's floor, and the difference |
| `history` | the earlier declarations, newest first, each with its own dates |
| `sources` | the five sources a number can come from, in the runner's words |
| `kinds` | the two kinds of heart rate, in the runner's words |
| `unavailable` | why there are no bands, in the core's own words |

**The bands are Garmin's published five-zone ladder** — 50 %, 60 %, 70 %, 80 %, 90 % — applied to the range the declaration supports: the **heart-rate reserve** (the maximum minus the resting rate) when both numbers are given, and the **share of the maximum** when a maximum alone is given. **A resting rate alone yields no bands at all**, and the answer says why. The bands are **never stored**: they are recomputed on read.

#### Writing the heart rates

`POST /athlete/heart-rates` takes the **maximum** (`max_heart_rate_bpm`), the **resting rate** (`resting_heart_rate_bpm`), or **both**, each with the **source** it came from (`max_source`, `resting_source`) and, optionally, the **day it was measured** (`max_measured_on`, `resting_measured_on`).

**One declaration is in force at a time.** A change writes a **new** declaration and never edits the earlier one: the kind that is not given carries its value forward, so a declaration is always one coherent statement, and the earlier declarations stay in the dated history.

**What is refused**

* a **declaration with no heart rate at all**;
* a **source the app does not know** — the source is a closed list of five;
* a **heart rate with no source**;
* a **measurement day that cannot be read**.

### The basis the zones are measured on

`/fitness/zones` measures a run against **the athlete's declared bands** where a declaration exists — applied to **every** run — and against the **watch's own model** where one was in force and no declaration exists. The answer names the basis it used in `bands_basis` (`kind`: `declared` or `watch`; `label`; `source`; `dated_on`), and `model` carries the watch's own model as the other fact. **The two are never mixed inside one answer**, and the same rule holds for the ledger's own zone time.

---

## The plan's bases

`/plan/bases` answers with the **programmes** the app can adopt: the Pfitzinger 10K and half-marathon templates, each with its **entry requirement** — the weekly distance the athlete is expected to be at — its **length** in weeks, and its goal distance.

A programme is **an intent**, not a baseline: it is what the athlete adopts, and **the app never suggests one**. The tier's entry requirement is carried beside the athlete's own mileage, and the athlete picks.

**The entry requirement and the athlete's own mileage are two facts, side by side, unranked.** The requirement is the programme's own line — `entry_line`, "this level asks for 40.2-56.3 km a week" — and the mileage is the athlete's own, in `athlete_mileage`, "your last 4 weeks: 60.8, 61.1, 50.8, 6 km". The answer states them and never compares them.

**The mileage row is absent when the athlete has no runs.** `athlete_mileage` is `null` when the athlete ran in none of the last four weeks: there is then no mileage to set the requirement beside, so the answer carries no mileage row at all, and the card shows the level's own requirement alone. **With no runs there is no mileage to compare against, and that is a fact and not a failure** — no runs is a fact about the athlete's history, and the app states it by leaving the row out, never by saying the mileage is missing.

**The templates have landed.** The four programmes are read cell by cell from the book's own tables and they are in the catalogue, so the list is not empty. An empty catalogue is still a **no value with a reason** in `unavailable`, never a programme that is not there.

---

## The adopted plan

`POST /plan/adopt` is the athlete **adopting a programme**; `GET /plan/adopt` reads back the plan that is in force.

An adopted plan is a **dated copy** of a programme: the sessions are worked out **once**, at the adoption, from the threshold in force that day, and they are stored with it. A later correction to the catalogue cannot re-pace a running plan, and a later threshold does not re-pace it either.

### The body

| field | what it is |
|---|---|
| `programme_id` | the programme's catalogue id — "pfitzinger-half-marathon-tier-2" |
| `tier` | the tier the athlete chose — "tier 2", or the number 2. Optional: the id carries it |
| `start_date` | the plan's first day. Optional: it is the Monday eleven weeks before the race week |
| `race_date` | the day of the goal race |
| `goal_distance_m` | the goal race's own distance. Optional: the programme's own goal distance is used |
| `threshold` | the threshold to pace with: `{"source": "watch_zone_model" \| "race" \| "field_test" \| "typed"}`, and for a typed one the `heart_rate_bpm`, the `pace_fast_s_per_km` and the `pace_slow_s_per_km` with its `label` |

### What is refused

* a **programme or a tier that is not in the catalogue**;
* a **start date that leaves no room** for the twelve weeks and the race week — the two dates cannot both be true;
* a **goal race the programme does not print**;
* a **plan that is already in force** — one plan at a time.

**The athlete's own mileage being below the tier's entry requirement is not a refusal.** The requirement is stated beside their own mileage and the athlete chooses; the app never suggests a tier and never blocks one.

### A plan may be adopted before a race is typed

Its sessions then carry their kinds and their distances and **no paces**, with the reason, and the plan records that it has no pacing yet. The paces are worked out **once**, when there is something to work them out from.

### The fields

| field | what it is |
|---|---|
| `plan.programme_id` · `plan.programme_version` | the programme it was adopted from, and the catalogue's version at the time |
| `plan.label` · `plan.method` · `plan.tier` | the programme's own name, whose method it is, and the tier the athlete chose |
| `plan.goal_distance` · `plan.goal_label` | the goal race's own distance, and its name |
| `plan.race_date` · `plan.start_date` · `plan.end_date` · `plan.adopted_on` | the plan's own days |
| `plan.source` | where the plan came from — an adopted programme is a **prescription** |
| `plan.pacing` | what the plan was paced with: `paced`, the `threshold` (its `value`, the `date` it was read, its `source` and its `base`), the `rule` (the race the plan's own rule was read from), the `missing` reason, and the two lines that say it |
| `plan.entry` | the tier's `requirement`, the plan's own `band`, and the athlete's own `mileage` — **three facts side by side, unranked** |
| `adopted.week` · `adopted.label` · `adopted.start_date` · `adopted.end_date` | the adopted week's own facts |
| `adopted.sessions` | the week's sessions: their `date`, `weekday`, `kind`, `method_kind`, `distance`, `pace`, `finish_pace`, `detail`, `label`, `sentence`, `line`, `no_pace` and `lt_last`, and **what happened on their day**: the `actual` distance, the `difference` against the distance planned, the `pace_comparison`, the plain `status`, the `run_kind` and the `kind_comparison` |
| `adopted.source` · `adopted.source_line` | the plan's own source, and the line that names it |
| `adopted.pacing` · `adopted.entry` | as the plan's own |

---

## The week against the plan

`GET /plan/week` carries the answer to one question: **how is this week, against the plan?** It is in the `against` block, and it is there in every state — the state itself says which one it is.

| field | what it is |
|---|---|
| `against.state` | `none` (no plan has been adopted), `before` (the plan's first day is after this week), `running` (this week is inside the plan) or `after` (the plan's last day is before this week) |
| `against.note` | the state's own sentence, in the core's words |
| `against.choose` | the line that points at the programmes there are to adopt |
| `against.source_line` | the plan's own source: "the Pfitzinger half marathon tier 2 plan" |
| `against.paced_with` | what the plan was paced with — the threshold and the day it was read |
| `against.entry` | the tier's entry requirement beside the athlete's own mileage — **three facts side by side, unranked** |
| `against.totals` | the week's totals against the plan's: the `planned` distance, the `actual` distance, the signed `difference`, and the line that says both |

**Done and not done are facts.** A session's `status` is `done`, `not_done` or `planned`, and it is absent for a day that is not a run: a rest day is neither done nor not done.

**The paces are compared only when both of them exist.** A session's `pace_comparison` is absent unless the plan gave that session a pace and the run had one; the general aerobic day carries a heart-rate band and no pace, and it is compared on its distance or on nothing.

**The kind of run is read against the kind the plan prescribed.** A session's `run_kind` is what the run on its day turned out to be — "a long run" — and its `kind_comparison` is that read against the kind the plan prescribed: "a long run · a different kind from the planned session". Both are absent when the day held no run, and the comparison is absent when the plan's session prescribed no kind to compare against — a rest day, or a kind the vocabulary does not name.

**The two kinds are different axes, and the comparison is not a mark.** The plan's kind is what the plan prescribed and the run's kind is what the run was: the distance comparison beside it stays the neutral one, the adherence stays a count ("7 of 8 sessions run"), and nothing here is a score, a grade or a verdict.

**A run's kind is read at the time of the question and never stored.** It is a function of the run *and* of the week the run sits in — the long-run rule reads the week's own distance, its longest run and how many runs it holds — so a stored kind would be a value as of a week, and the reader would not know which week.

### The training block a day carries

A session may carry a **training block** beside its run: the gym work or the plyometric work the day holds. The block is the athlete's own — the rig resolves the id the plan wrote against the athlete's own blocks, and it invents nothing.

| field | what it is |
|---|---|
| `training.id` | the block's id, as the plan wrote it |
| `training.name` | the block's own name — "Legs" — or absent when the rig holds no block by that id |
| `training.kind` | `gym` or `plyo` |
| `training.day` | the kind of day the block belongs on: `hard` or `easy` |
| `training.minutes` | how long the block takes, in minutes |
| `training.guidance` | the athlete's own note about it |
| `training.exercises` | its movements: each with a `name`, `sets`, `reps`, `load` and the `line` the rig prints |
| `training.placement` | where the block sits against the day it is on, in the rig's words |
| `training.missing` | what the rig says when it holds no block by that id |

**The block rides beside the run.** The session's own `sentence` is the session's own, and the block never replaces it.

**A block the rig does not hold is not invented.** The rig resolves the id against its own blocks; a block it does not carry comes back with the id and the `missing` line, and nothing else.

**The placement is a fact about the plan, not a verdict on the athlete.** `training.placement` states where the block sits against the kind of day the session's own kind makes — a hard day, an easy day, or neither, for a day off.

---

## The Sunday checkpoint

`GET /checkpoint?date=<the Sunday>` carries the answer to one question: **the week that ended, against the plan.** It is a week against a plan and not a report card: there is no score, no grade and no verdict in it, and the app never says which branch of the plan's own rule the week falls in.

| field | what it is |
|---|---|
| `state` | `no_plan`, `not_started`, `running` or `complete` |
| `state_line` | the state's own sentence, in the core's words |
| `plan` | the plan in force: its name, its source and **its own notes** |
| `sessions` | the week's sessions, each with what happened on it — the same rows `/plan/week` carries |
| `counts` | the week's counts, by status: `done`, `planned`, `not_done` |
| `totals` | the week's totals against the plan's, **like for like**: the days that have passed on both sides |
| `evidence` | the readings the week carries: the lens, what was measured, the value, what it is read against, **the sample size** and where the lens is printed |
| `rule` | **the plan's own rule**, quoted: the plan's notes, line by line, with the place they are printed |
| `decision` | **the athlete's own decision**: their own words, the days it touched, when it was made, and how many sessions it changed |
| `amendment` | what the amendment did: the days it touched, the findings, the findings the block's other weeks carry, the rules that could not be read, and the refusal |
| `missing` | the values the checkpoint does not have, and why |

**The rule is quoted, never applied.** The plan's own notes are the athlete's own words with the plan — its rule and its checklist live there — and the checkpoint carries them as they stand. A plan that carries no words of its own has no rule to quote, and the answer says so in `missing`.

**The readings are numbers with their sample size.** The steady reading is the median easy pace and heart rate over the fortnight up to the day, against the fortnight before it, with the number of comparable days it was read from — and the measure's own reason in `note` when it has one, because a number read from one run is that run.

**The repetition decay is named, not approximated.** The first repetition against the last is the watch's own — it comes from the workout steps in the run's own file, and no file the rig holds carries them. It is in `missing`, with the reason.

**Soreness, sleep quality and motivation are the athlete's own.** They are not a measurement the rig makes, and the rig invents none: they belong to the athlete's own decision, in the athlete's own words.

### The amendment

`POST /checkpoint/amendment` writes the plan: the athlete's decision, and the **future** sessions of the active block it changed.

| field | what it is |
|---|---|
| `decision` | **the athlete's own words** — the decision is required, and the rig decides nothing |
| `changes` | the sessions the decision changed: the day, and the kind, the title, the details, the target distance and the shape it becomes |
| `date` | the day of the checkpoint the decision belongs to |

**Only the future is changed.** A change to a day that has passed is refused: the day is a fact, and the plan does not rewrite facts. A change to a day the block holds no session on is refused too.

**A rule the amendment breaks is reported, not shipped.** The block is read against the methods' own rules — the recovery week, the progression, the taper, the VO₂max workout and the quality budget — and the findings of the weeks the decision touches stop it. The findings of the other weeks are the block's own, and they are reported beside them.

**A rule that cannot be read is named.** The book's recovery week and its taper are the **plan's own** weeks: a block that does not say which of its weeks is a recovery week, and which it comes down in, cannot be read against those two rules, and the answer says so in `unread`.

**The decision is recorded.** The note holds the athlete's own words, the days the decision touched, the number of sessions it changed, and the moment it was made: the record of who decided what and when.

---

## The session's shape

A session may carry a **shape** — what it asks for, as data — beside the athlete's own words. The shape is **additional**: the words stay exactly as they were written, and the shape never replaces them.

| field | what it is |
|---|---|
| `shape.reps` | the repetitions, as the core states them: "2 x 10 min" |
| `shape.recovery` | the recovery between them: "2 min recovery" |
| `shape.anchor` | the anchor they were run at: "half marathon pace" |
| `shape.slots` | the strength block's slots, in the plan's own words: `{name, exercises}[]` |
| `shape.table` | the guide's own row for the repetition's length, with the band it resolves to for this athlete |
| `shape.asked` | what the session asked for, with the band it resolves to for this athlete |

**The two facts sit side by side, and neither is a verdict.** A ten-minute repetition anchored at the half-marathon pace is a fact about two tables — the guide anchors ten minutes at the 25–30k race pace — and the app states both and stops there. There is no score, no "too hard" and no "wrong".

**A session with no shape has no shape.** It is `null`, and it is never a zero repetition or an empty string: the words the plan wrote are all it holds.

---

## The whole block

`GET /plan/block` answers one question: **what does the whole plan look like, from here to the race?** The Plan page shows one week and a row of links to the others; this is the answer that needs no clicking — the block in force, week by week, in one answer.

| field | what it is |
|---|---|
| `block.name` · `block.source` | the block's own name, in the plan's words, and where it came from: `baseline`, `prescribed` or `typed` |
| `block.start_date` · `block.end_date` | the block's own span: the first day and the last day the plan named. `null` when the block holds no day |
| `block.goal` · `block.session_count` · `block.is_baseline` | the block's goal, how many days it holds, and whether it is a **baseline** — inferred from the athlete's own history rather than written down |
| `today` | the athlete's day, as the api counts it |
| `race` | the race the block ends on: the athlete's own race, with its `date`, their own `label` for it and its `distance`. `null` when no race of theirs falls inside the block |
| `race_unavailable` | why the block holds no race, in the core's words |
| `weeks[]` | every week of the block, in the block's own order |
| `weeks[].week` · `weeks[].week_start` · `weeks[].week_end` | the week's number, and the calendar week it is: Monday through Sunday, the same week the plan's week route and the athlete's own history use |
| `weeks[].state` | `past`, `current` or `future` — where the week stands against the athlete's day |
| `weeks[].phase` | the phase the plan names for the week, in the plan's own words. `null` when the plan names none: **the rig never names one itself** |
| `weeks[].target` | the week's target, as the core renders it: the sum of the days the plan named |
| `weeks[].counts` | the week's counts by status: `done`, `planned` and `not_done`. Three numbers and never a percentage |
| `weeks[].race` | whether the week holds the block's race |
| `weeks[].sessions[]` | the days the plan named, oldest first, each one as the plan's week carries it: the `sentence`, the `target`, the `actual`, the plain `status`, the `run_kind` and the `kind_comparison` |

**The weeks are the calendar weeks of the plan's own days.** A day the plan did not name is not a rest day: it is a day the plan said nothing about, and it is not in the week.

**The past and the future are the same shape.** A week that has gone carries what happened — the actual against the target, the status and the kind comparison — and a week that is to come carries the plan's intent. There is no grade, no percentage and no traffic light anywhere in the answer, and the word "missed" is not in it.

**The race is the athlete's own.** It is the last race they declared that falls inside the block; a race before the block or after it is not this block's race. A block that holds no race says so, and the reason is in `race_unavailable`.

**One model at a time.** A session's shape — its repetitions, its anchor and the band they resolve to — is read against the athlete's own race, exactly as the plan's week reads it. The block brings in no second model and no other pace.

---

## The heatmap

`/insights/heatmap` answers with **a grid over the stored positions**: how many runs went through each cell. It is computed **on the device** — the route fetches nothing, asks nobody and sends nothing, and there is no tile server, no geocoder and no third-party service in the path that draws it.

The grid is a **derived series**, like the samples, the laps and the zones: it is recomputed on read from the stored FIT files and **never stored**. There is no grid, no tile and no heatmap blob in the database.

### The grid

The grid is the slippy-tile grid at **zoom 14** — the reference implementation's own resolution. A cell is about **two kilometres** across at the latitudes a runner lives at, and the coarseness is the point: a cell is a part of town and not a street, and a coarse grid is both faster to compute and less identifying than a fine one.

The cells are in the Web Mercator projection, so a cell is a rectangle in the athlete's own coordinates and a square on the ground. A position that falls exactly on a cell edge belongs to the cell the edge opens — the higher one, east or north.

### A cell's value is a count, never a route

| rule | what it means |
|---|---|
| the count is of **runs** | a cell holds how many runs went through it, not how many positions and not how long |
| a run counts **once** in a cell | a run that loops round a block crosses the same cell many times, and the cell counts the run |
| a cell carries **no time** | there is no per-cell time, so no cell can be placed in a day |
| a cell carries **no order** | the answer is a set of rectangles, not a sequence, so no path can be read back out of it |
| a cell carries **no connection** | the cells are not joined to each other, so two neighbouring cells do not say a route ran between them |
| a cell is a **place, not a person** | nothing names a street, an address or a neighbourhood, and nothing here is a conclusion about the athlete |

### The fields

| field | what it is |
|---|---|
| `window.from` · `window.to` | the first and last day of the window, in the athlete's own calendar |
| `window.from_label` · `window.to_label` | the same days, **as the api writes a date**: "18 Feb 2026" |
| `window.days` | how many days the window covers |
| `comparison` | the same span, seven days earlier: the period the window is compared against |
| `distance` · `duration` | the value in the window, the value in the period before it, and the difference between them |
| `sessions` | the runs in the window, the runs in the period before it, and the difference |
| `zones.models` | the models the window's runs were measured against, oldest first: each with the day it was read and the model's own source line. **Each run is measured against the model that was in force on its own day**, so a window that spans a change of the athlete's configuration holds more than one model |
| `zones.source` | the **one source line the screen names**: the model's own line when the window was measured against one model, and the line that names them all — by the days they were read — when it was measured against several |
| `zones.shares` | the three bands — low (Z1–Z2), moderate (Z3), high (Z4–Z5) — with the share of the time in the zones, the share in the window before it, and which way it moved |
| `zones.distribution` | the five zones one by one: the label, the range the model gives the zone, the time in it and its share of the time in the zones |
| `zones.unavailable` | why there is no split, in the core's own words |
| `distances` | the distance breakdown: the buckets, the runs in them, their distance, their climb and their time |
| `profile` | the seven facets of the athlete's shape: the label, the value, the value in the window before it and which way it moved |
| `weekday[]` | one row per day of the week: the runs, the distance, the moving time and the day's share of the moving time |
| `daytime[]` | one row per time of day: the runs, the distance and the moving time, with the hours the bucket starts and ends at |
| `months[]` · `years[]` | one row per month and per year of the history: the runs, the distance, the moving time and the elevation gain |
| `runs` | how many runs carried a position and were counted |
| `more_runs` | whether the store holds runs this answer did not read: the answer is bounded, and says so rather than letting a partial map read as the whole history |
| `cell_size` | the size of one cell on the ground, as the core renders it: "2 km". `null` when there is no cell |
| `cells` | the cells, north to south and west to east: `x` and `y` are the cell's place in the grid, `south` · `west` · `north` · `east` are its corners, and `runs` is its count |
| `extent` | the box the cells cover, or `null` when there is none |
| `unavailable` | why there is no heatmap, or `null` when there is one |

> The table above is reproduced as the frozen file records it; the `window`, `comparison`, `distance`, `duration`, `sessions`, `zones.*`, `distances`, `profile`, `weekday[]`, `daytime[]` and `months[]` · `years[]` rows are the window-shaped fields the rolling view also carries.

The difference between two windows is the **core's** rendering of it, sign and all: "+5 km", "−20 m". The sign is the number's own, and nothing in the answer says which way is the better way.

### No value

**No value is the absence of the whole result**: a store whose runs carry no position answers with `cells: []`, `extent: null`, `cell_size: null`, `runs: 0` and the reason in `unavailable` — never an empty grid of cells that says "nowhere".

---

## The challenges

`/insights/challenges?weeks=N` answers with **the athlete's own challenges, measured week by week**. A challenge is something the athlete set themselves — a run of at least so many kilometres, or so many kilometres across the week — and the grid says, week by week, whether the week reached it.

**The weekly goal is a challenge already.** It is the same shape, so it is in the grid from the first day without anything being set up; the athlete's own challenges are written through `/settings` and sit beside it.

**A week is met or it is not.** The answer is a fact: the week's distance was what it was, and the longest run in it was what it was. **A week that did not reach the target is not a failure** — it is a week, and the reader draws the conclusion. Nothing in this answer is coloured as a problem, because nothing in it is a problem.

The challenges are written as rows of the `notes` table, with the kinds `challenge_week` and `challenge_run`; the target is in `value`, in kilometres, and the athlete's own words for it, when they gave any, in `text`. The weekly goal is a row of its own kind, `goal`, and is not one of the challenge rows.

---

## The streaks

`/insights/streaks` answers one question about the whole history: **how long is the streak**. It carries the current run of days, the run of weeks, the run of months, and the longest one of each, with the days they cover.

**The arithmetic is the reference implementation's, exactly.** The days are the distinct local days that carry a run; the walk goes from the newest day backwards; the current streak survives one quiet day (the last run may have been yesterday), and a streak that ended longer ago is not current. The week streak counts weeks with a run in them, and the weeks are the athlete's own: Monday through Sunday. The month streak counts **months** with a run in them, and a month with no run in it breaks it — the same rule with a month's span, so the month itself may still come.

| field | what it is |
|---|---|
| `days.current` · `weeks.current` · `months.current` | the streak that is still going: the count and the day it started |
| `days.longest` · `weeks.longest` · `months.longest` | the longest one in the history: the count and the days it covers |

**A streak of zero days is no streak**: `current` is `null` when the last run was more than a day ago, and the whole answer is empty when there are no runs at all. A number that could be read as "zero" is not a number here.

The start of a **week** streak is the newest run day in the streak's oldest week — the reference's own value — and the longest week's dates run from the oldest day of that walk to the newest. A **month** streak follows the same rule with the month: the start is the newest run day in the streak's oldest month, and the answer names the **month** — `2026-03` and "March 2026" — because the month is the unit of a month streak, not the day inside it.

The voice is the plan's: a streak is a count and a date. There is no "you are consistent" anywhere near it.

---

## The year

`/insights/year` answers with **a year of the athlete's own history**: the twelve calendar months, each with its own character; the **calendar of the days**, coloured by the zones the days were run in; and **what changed** — the diff against the athlete's own past.

It is a route of its own, and not another field on `/insights/rolling`: the year has its own window (the twelve calendar months, and the period before them), its own "no value" reasons and its own sentences, and the rolling payload is already wide.

**The numbers are the core's.** The route reads them through the api's seam (`crates/stride-api/src/year.rs`), which hands the core the stored runs, their zone times and the load's form. The days, the months, the window's totals and the sentences of the diff all come from `stride-core`'s year. **Nothing is stored**: every one of them is recomputed on read, like every other derived value.

### The window

The window is **the last twelve calendar months**, ending on the day the answer is about, and the period it is compared against is **the same span, seven days earlier** — the one comparison rule the product has. The current month is the month so far. The answer names both windows, so a number is never read apart from the period it describes.

### The fields

| field | what it is |
|---|---|
| `window` · `comparison` | the two windows: their first and last day, the api's own rendering of those days, and how many days each covers |
| `months[]` | one row per calendar month, oldest first: the runs, the distance, the moving time, the elevation gain, the longest run, the form at the month's end, the weeks the month touches, the mix of the zones and the share of the high zones |
| `months[].weeks[]` | one row per calendar week the month touches: the week's first day, the distance of the week's days that fall in the month, and the runs in them |
| `months[].mix[]` | one row per zone: the zone's label and its share of the time in the zones |
| `days[]` | one row per day of the window, oldest first: the day, the runs on it, its distance and the share of its time in the zones that was in the high zones |
| `changed[]` | what changed, in the core's own sentences |

### The calendar colours days, never places

**The calendar is about *when* and *how hard*.** The days carry the zone mix of that day's runs and nothing else: no position, no place name and nothing that says where the athlete ran. Where they ran is the **heatmap's** surface, and it has its own screen, its own disclosure and its own rules. The two answers are deliberately different things, and the year's calendar is not a map.

### The zone mix

The mix of a day — and of a month — is the **same time-in-zone computation** the bands use: the athlete's **stored model** — **the one in force on the day of each run** — the runs' own FIT files decoded on read, and only the moving samples. A day's mix is the time of the runs that could be measured; a day whose runs carry none has **no mix at all**.

### No value

**No value is the absence of the whole result**:

- a day with no run has **no distance**;
- a day whose runs carry no zone times — no file, no stored model, no heart-rate samples — has **no mix**, and no share of the high zones;
- a month with no runs has **no distance, no longest run, no form and no mix**, and its weeks hold no distance;
- a diff with nothing to compare has **no line** for that value.

The window's **totals** are values: a window with no run holds 0 km, and that is a fact about the window rather than a missing measurement.

### The voice

The year invites conclusions — that it was a good year, that the training was unbalanced, that the athlete peaked — and the product draws none. Each month is a fact about a month, the year says what happened and what changed, and the sentences of the diff are the diff's own numbers. There is no verdict, no score and nothing that tells the athlete what to do.

---

## The week on Today

`/insights/today` answers with the plan's session for the day, the plan's other sessions, the last run and **the week to date** — and, beside the week, **the same elapsed days of the previous calendar week**.

The comparison is **like for like**. The week to date runs from the Monday of the athlete's calendar week to today; the comparison runs from the Monday of the week before to the same weekday a week back. The two windows are the same length, so the difference weighs the same number of days against the same number of days. A week to date weighed against a **whole** week would weigh a part against the whole, and the number would be about the calendar rather than about the running.

| field | what it is |
|---|---|
| `week.distance` | the distance of the week to date, as the core renders it |
| `week.sessions` | how many runs there were in it |
| `week.days` | the seven days of the calendar week, each with the sessions recorded on it — recorded sessions, never an inferred rest day |
| `week.previous` | the same elapsed days of the previous calendar week: the days it covers, the distance and the sessions |
| `week.difference` | the week's distance against the previous one's, as the core renders the difference: the sign is the number's own, and nothing here says which way is the better way |

**A week with no runs in it is zero kilometres** — the distance that was covered, which is a fact — and the difference against the same days last week says so. It is never a made-up number, and it is never the whole previous week.

The voice is the plan's: a distance, a difference, and the days they cover. There is no verdict about any of it.

---

## The settings, the goal, the pause and the calendar

Five inputs change what the app says, and four of them live in the `notes` table (the schema is frozen, and it holds them already).

- **The goal** is a weekly distance, in kilometres — the schema's own unit. **A blank goal is no goal**: the answer carries `null`, never a zero that reads as a failure. The rendered value's `raw` is in metres, like every other distance the app draws, and `km` is the number the field holds.
- **The pause** is a start, an end and one of the athlete's own three reasons — `travel`, `sick` or `injured`. A reason outside that set is refused.
- **While the plan is paused**, the adherence is suspended: `/plan/adherence` carries `suspended: true` and the reason, and the count is not a verdict about a week the athlete was not running.
- **The note** is the only free text the product stores. A run carries one; a new note replaces it.
- **The storage** is what is on the device: the size of the database and the number of runs, wellness days, planned sessions and notes in it. The size is rendered by the **host** — the core has no unit for bytes, and a file's size is not one of its values.
- **The calendar** is the offset the athlete's own hours are read in. **The host's own offset is the one in force** — the machine's zone, read from the operating system — and the athlete's own offset, when they state one, is in force over it. The answer carries the offset in force (`offset_minutes`), the machine's own (`machine_offset_minutes`), where the one in force came from (`source`: `stated` or `machine`) and both offsets as they are written (`offset_label`, `machine_offset_label`). It is a fact about the machine, and the answer says which of the two is in force.
- **The delete** refuses the call unless the request carries the word that confirms it, and it deletes the data in one transaction. The sync cursors go with it: they point at runs that are no longer there.

---

## The zones and the zone model

`/fitness/zones?id=…` answers one question about one run: **how long was the athlete in each of their zones**. The zones are the athlete's own — the watch's configuration, read from Garmin at `/biometric-service/heartRateZones/v2` and stored with the day it was read. The route does not rebuild bands from the run's own maximum heart rate: two runs measured on two scales are not comparable, and a band that is not the athlete's configuration cannot be named, dated or audited.

**The model is the one in force on the day of the run.** Every run is measured against the last model that was read **on or before the end of the day the run fell on** — the configuration the athlete was wearing when they ran it. A run that **predates the first stored model** has no model in force: it is not calibrated, the answer says so, and it never borrows a later model. The rule is the same for every zone-time answer: the run detail's zone table, the run's film, the fingerprint's distribution and efficiency factor, the window's split and the year's mix. **The training load is the exception**: it weighs a whole window of days against one model, and that moves with its own change.

The route keeps its name and its place in the table; its **meaning** changed, and the old computation is gone rather than left beside the new one.

### The fields

| field | what it is |
|---|---|
| `basis` | the basis the times were computed on: `"moving"` — the spans of the run's FIT file whose sample says the athlete was moving |
| `model` | the zone model the times were computed against — **the one in force on the day of the run** — or `null` when no model was in force |
| `model.sport` | the sport Garmin reported the model for: `"DEFAULT"` |
| `model.training_method` | the training method the model was set with: `"HR_MAX"`, `"LACTATE_THRESHOLD"`, `"HR_RESERVE"` or `"CUSTOM"` |
| `model.max_heart_rate` | the maximum heart rate the model was built on, when Garmin reported one: a rendered value |
| `model.floors.zone1` … `zone5` | the five floors, in beats per minute, as rendered values |
| `model.read_at` | when the model was read from Garmin: an ISO-8601 UTC instant |
| `model.read_on` | the **day** the model was read, in the athlete's own calendar, in the api's own date rendering: "10 May 2026" |
| `model.source` | the model's own source line, in the core's words: the method it was set with, the maximum heart rate it was built on and the day it was read |
| `zones` | the five bands, each with the time spent in it: `label`, `range`, `from_bpm`, `to_bpm`, `time` |
| `zones[].time` | the time in the band, as a rendered value; the number beside the words is the time in **seconds** |
| `outside` | the time outside the zones — no heart-rate reading, or a reading at or below the first floor — as a rendered value |
| `stopped` | the time the athlete was **not moving**: the stretches they stood still, as a rendered value. The zones and the outside add up to the movement they were measured over, and the stopped time sits beside it |
| `unavailable` | why there is no value, in the core's words |

The model's floors are the **exclusive lower bounds** of the zones: the interval of zone *n* is `(floor_n, floor_{n+1}]`, and a reading at or below the first floor is outside the zones. **A reading exactly on a floor belongs to the lower zone** — the reading at `floor_n` is in zone *n−1*, and only a reading strictly above `floor_n` reaches zone *n*. The band drawn on a chart runs from `floor_n` to `floor_{n+1}`; the top band runs from `floor_5` to the maximum heart rate the model was built on, and has no upper edge when the model carries no maximum heart rate.

### The date of the model

The day the model was read is rendered by the **api**, in the api's own form — "10 May 2026", the form the run detail already uses for the run's own date. The core's canonical form (`2026-05-12`) stays inside the core: the core's source line is handed the rendered string and never formats a date for a screen, and a third form would be a form nobody owns.

### No value

**No value is the absence of the whole result**, and it is never band 1 and never a zero:

- no model has been read → `model: null`, `zones: []`, `outside: null`, and the reason in the core's words;
- the stored model's floors are not strictly increasing → the model is named, and there is no value: `zones: []`, `outside: null`, and the reason;
- the run has no samples to read → no value, and the reason.

The reason is the core's own sentence, asked for out of the core's catalogue and passed on. The api never writes a sentence of its own.

### The samples

The times are computed from the run's own FIT file, decoded on read, and from the **moving** samples only — the standing samples are filtered out, exactly as they always were, so the numbers stay comparable with what the route answered before the model came in. The derived series are recomputed on read and never stored; the zone **model** is the exception, because it is not in the FIT: it is the watch's configuration, and it is stored, dated.

---

## The fingerprint and the run's mechanics

`/fitness/fingerprint?id=…` answers one question about one run: **what did this run's laps say about this run**. The observations are the run's own mechanics — the cadence and how it varied, the pace's variation, the drift between the first third of the run and the last, the half-split drift of the heart rate and of the pace, the efficiency factor, the aerobic decoupling, and the shares of the moving time in the athlete's own zones.

The run is named by the query, like the zones. The **basis** is named too — the run's laps and its moving samples — and the answer says how many laps the analysis used: the **running** ones.

### There is no score

The answer carries **observations**, and no composite. The reference implementation ended with a `form_score`: a weighted mean of three bounded component scores, with the weights renormalised around whichever component was missing. That number is a grade, and the product does not ship grades. What is worth keeping is the observations the score was built from, each of which says what it measured.

### The fields

| field | what it is |
|---|---|
| `activity_id` | the run's id |
| `local_date` | the athlete's local date |
| `basis` | the basis the numbers were computed on: `"laps and moving samples"` |
| `laps` | how many laps the analysis used: the running ones |
| `observations` | the observations, in the order the app shows them |
| `observations[].key` | the observation's name: `cadence`, `cadence_variability`, `efficiency`, `pace_variability`, `cadence_drift`, `heart_rate_drift`, `pace_drift`, `decoupling`, `stride_length` |
| `observations[].label` | the label, in the core's own words: "Cadence" |
| `observations[].value` | the value, as the core renders it: "163.0 spm" |
| `observations[].reason` | why there is no value, in the core's words |
| `zones` | the zone distribution: the shares of the moving time in the athlete's own zones |
| `zones.model` | the zone model the shares were measured against — **the one in force on the day of the run** — named and dated |
| `zones.shares` | one per zone: `label` ("Z1"), `share` (the share of the time **in the zones**) and `time` |
| `zones.outside` | the time outside the zones: no heart-rate reading, or a reading at or below the first floor |
| `zones.note` | where the model came from, in the core's words: "your zone model, read on 2026-05-10" |
| `unavailable` | why there is no value at all, in the core's words |
| `generated_at` | when the answer was produced |

### The observations

| observation | what it is |
|---|---|
| `cadence` | the mean cadence of the running laps, in steps per minute |
| `cadence_variability` | the **coefficient of variation** of the cadence: the sample standard deviation over the mean, as a percentage, from three laps or more |
| `efficiency` | the **efficiency factor**: the speed over the heart rate as a fraction of a maximum heart rate — speed and not pace, because the pace-to-heart-rate ratio is the reciprocal and would make a slower run look more efficient |
| `pace_variability` | the coefficient of variation of the paces |
| `cadence_drift` | the change in the cadence between the **first third** and the **last third** of the running laps, as a percentage |
| `heart_rate_drift` | the **half-split** drift: the difference between the mean heart rate of the first half of the running laps and the second |
| `pace_drift` | the half-split drift of the pace, in seconds per kilometre. A negative number is a negative split |
| `decoupling` | how far the efficiency factor fell between the first third and the last, as a percentage |
| `stride_length` | the mean of the laps' own stride lengths, in centimetres. A stride longer than three metres is rejected as implausible |

The **sign of a difference is the direction**: `+5 bpm` is a heart rate that rose, `−4 s/km` is a pace that quickened. The pace variation leaves out a last lap that holds less than a fifteenth of the run's distance: a fragment of a lap says more about where the watch stopped than about how the run was run.

### No value

**No value is the absence of the value**, and it is never a zero:

- the run has no file → there are no observations at all, and the reason in the core's words;
- the run's laps carry no cadence → the cadence, its variation and its drift say so;
- the run is too short to split → the drifts say so: fewer than three laps for the thirds, fewer than two for the halves;
- the file carries no stride length → the stride length says so;
- there is no maximum heart rate to measure the efficiency factor against → the efficiency factor and the decoupling say so;
- no zone model has been read → the zone distribution is "no value", and says why.

The reason is the core's own sentence, asked for out of the core's catalogue and passed on. The api never writes a sentence of its own.

### Where the inputs come from

The observations are computed from the run's **own laps**, and the zone shares from the run's **moving samples** — the same filter the zones route uses, so the two answers cannot disagree. The derived series are recomputed on read from the FIT file and are never stored.

The maximum heart rate the efficiency factor is measured against is the one from the athlete's **stored zone model**: their watch's own configuration, read once and stored with the day it was read. It is never the run's own observed maximum — two runs, two scales — and never an age formula. It is **the model in force on the day of the run**: the configuration the athlete was wearing when they ran it.

---

## The run film

`/activities/{id}/film` answers one question about one run: **what this run looked like while it was happening**. The film is the run's own series, drawn as a timeline and played back: the pace, the heart rate and the ground on one axis, the athlete's own zones behind them, and the route beside it with a camera that follows the runner.

It is a route of its own because it is a **surface**, not a metric: the answer is one run's whole timeline, and no other route answers that. It sits with the run's other sub-routes — `/activities/{id}/fit`, `/activities/{id}/note` — and it is named by the run it belongs to, so the run's own facts and the film's own series are two halves of one page.

### The name of the route

`/activities/{id}/film` and not `/fitness/film?id=…`. The `/fitness/*` routes answer questions about the athlete's **fitness** — the zones, the fingerprint, the trends — and they are named by a query because they are about the athlete. The film is about a **run**: it is that run's samples, that run's ground and that run's splits. The zone model travels with it, named and dated, exactly as it travels with `/fitness/zones`.

### The fields

| field | what it is |
|---|---|
| `activity_id` | the run's id |
| `local_date` | the athlete's local date of the run |
| `basis` | the basis the series was read on: `"samples"` — every sample of the run's file, standing ones included |
| `model` | the zone model the zones were measured against — **the one in force on the day of the run** — named and dated; `null` when no model was in force |
| `zones` | the five bands of the athlete's zones: `label` ("Z1"), `range` ("106-121 bpm"), `from_bpm` and `to_bpm` |
| `outside_label` | the name of the space **outside** the zones, in the core's words: "outside your zones" |
| `samples` | the run's samples: `elapsed`, `distance`, `pace`, `heart_rate` and `zone` |
| `samples[].elapsed` | the time from the start of the run, as the core renders it: "42 m". The number beside the words is the time in **seconds** |
| `samples[].distance` | the distance from the start, as the core renders it: "3.2 km". The number beside the words is the distance in **metres** |
| `samples[].zone` | the zone the sample sits in: the index of the band in `zones`, counted from zero. `null` when the reading is outside the zones |
| `ground` | the run's ground: `offset_s` (the seconds from the start) and `elevation` |
| `splits` | the run's splits: `lap_index` (the lap's number — a lap, not a kilometre), `offset_s` (the seconds from the start **to the beginning of the split**), `distance`, `duration`, `pace` and `heart_rate` |
| `unavailable` | why there is no film at all, in the core's words |
| `zones_unavailable` | why the zones have no value, in the core's words. The film itself may still be there: the pace, the heart rate and the ground do not need a zone model |
| `generated_at` | when the answer was produced |

### The zone of a sample

The zone of a sample is the **core's**: the athlete's stored model, read through `stride-core`'s own classifier — the one the time-in-zone computation uses — so the ribbon behind the film's timeline and the bands on the run detail cannot disagree about which zone a reading is in.

The boundary rule is the contract's: a reading exactly on a floor belongs to the **lower** zone, and a reading at or below the first floor is **outside** the zones, as is a reading that is not there at all. The samples carry the zone as the index of the band in `zones`, and `null` for outside — so the ribbon has six bands: the five zones and the space outside them.

### The ground is on the run's time axis

**One series, one axis.** The run detail's samples carry the distance, the altitude and the movement kind beside the pace and the heart rate, so every reading of the run is over the **elapsed** time — and the run detail draws one chart, with one cursor, over that axis. The altitude keeps **its own scale** on the chart: metres and seconds per kilometre cannot share one, and the ground is scenery, not an effort signal.

The film's ground is the same altitude on the same elapsed axis, so the pace, the heart rate and the ground share one cursor there too, and the playhead crosses all three at the same moment.

### No value

**No value is the absence of the whole result**, and it is never a zero:

- the run has no file → there is no series at all, and the reason in the core's words;
- the run's file carries no samples → the same shape, and the reason;
- no zone model has been read → the film is still there, the **zones** have no value, and the reason says so;
- the stored model's floors are not strictly increasing → the same: the model is named, and the zones have no value.

The reason is the core's own sentence, asked for out of the core's catalogue and passed on. The api never writes a sentence of its own.

---

## The run update

Every run gets a short **update**: four to six sentences saying what the run was and how it went. A language model writes it from the run's own numbers, a **second** model reviews the draft before it reaches the athlete, and three mechanical checks stand between the two models and the screen.

The update is **not the product's voice**. It is the model's reading, it is attributed — the writer and the reviewer are named — and it lives beside the app's own facts and not inside them. The app's numbers stay the app's: computed in Rust, from the stored series, with their sources named.

### The routes

| route | what it answers |
|---|---|
| `/activities/{id}/update` | the stored update of a run, with its checks and its verdict — `null` when the run has none |
| `/activities/{id}/update/payload` | the facts a model may read for that run, and the hash of them |
| `/activities/{id}/update/request` | the prompt for a role — `writer`, `reviewer` or `repair` — with the payload it carries |
| `/update/settings` | the update's own settings |

**The rig owns the calling, not the router.** The rig asks the model to write, asks the second model to review, and asks this router what to send it and whether a draft may be kept. The router never calls a model.

### The payload is metrics only

The payload carries the run's own facts — the distance, the duration, the pace, the heart rate, the splits, the time in the athlete's own zones, the run's own mechanics, the writer's model name and the day it was read — and **nothing else**: never the positions, never the athlete's note, never their name, never the plan. The payload route is the answer to "what would be sent", and the app shows it before the first send.

A run with no file to read has no payload: the answer says why in the core's own words, and there is no update for it.

### The three checks

The core owns them, beside the other derived values, and they are mechanical:

| check | what it asks |
|---|---|
| groundedness | does every number in the draft appear in the payload? |
| direction | does a claim with a sign agree with the payload's signed value? |
| register | does the draft use a word the product forbids? |

The register's word list is the core's own ban list — the one `docs/contract/voice.md` freezes and the one the app's lint reads out of the export — plus the words that would make an observation a prediction. **One list, two readers**: the app's lint and the reviewer's check cannot drift apart.

### What may be kept

Only a draft that passes the three checks **and** that the reviewer shipped. A repair is a second pass with the reviewer's findings; a discard keeps no update. A draft that does not pass the checks keeps nothing, and the answer says what the checks found.

The stored update keeps the writer, the reviewer, the **hash of the payload**, the draft, the checks and their findings, the verdict and the day it was made. An update you cannot re-check is just a sentence, and the product's whole claim is that its numbers can be inspected.

### The settings, and what may leave the machine

The feature is **off by default**, and **nothing leaves the machine** until the athlete says so. The settings name the writer, the reviewer and the two base URLs; the **key is not in them** — the settings name the environment variable it is read from, so the key is never in the database, never in an export and never in a log line.

The reviewer's family has to differ from the writer's: a reviewer of the writer's own family repeats the writer's misreadings. The settings refuse that, and the rig refuses it again before it writes anything.

---

## The run's classification

`/activities/{id}/classification` answers one question about one run: **what kind of run was this?** It carries the five things a decision carries — the **role**, the **sublabel**, the **confidence**, the **evidence** and the **checks** — and the rule that decided it.

A role is a **description**, not a verdict: it says what the run was, and the evidence says why, in numbers. There is no score, no grade and no verdict anywhere in the answer.

### The role is computed on read, and never stored

A role is a function of the run **and the week the run sits in** — the long-run rule reads the week — so the same run is the week's long run in one week and an easy run in another. A stored role would be a value *as of a week*, and the reader would not know which week. So nothing about the classification is stored: it is read, computed and answered on every request.

The route therefore reads three things:

| what | where it comes from |
|---|---|
| the run | the stored row's own facts, and the run's **file** for its samples and laps — read through the decode cache, the one place a FIT file is decoded |
| the week | a **query over the stored activities**: the week's distance, its longest run and how many runs it holds |
| the ladder | the rig's own, built by the core from the athlete's typed race and their stored zone model |

**The run is read once, for every reader of the classifier.** The route and the plan's week (`/plan/week`) both ask what kind of run a run was, so they read it the same way: one seam, one reading of the file, and the same lap bounds. Two readings would answer differently about one run, and the rig has one answer.

### What the answer says

| field | what it is |
|---|---|
| `role` | the role the run was given: `easy`, `long`, `quality` or `race`. The key is the core's own name for the role, so a role the vocabulary grows later travels under its own name |
| `sublabel` | the finer reading inside the role, in the core's own words; `null` when the role carries none |
| `confidence` | how much the evidence supports the decision: `high`, `medium` or `low` |
| `rule` | the rule that decided it — the first rule of the cascade that matched |
| `evidence` | the sentences that say why, in the core's own words |
| `checks` | the measured value beside the band it was read against: `what`, `range`, `actual`, `position` (`inside`, `above`, `below`, `faster` or `slower`), the `note` the measurement earned, and the `cite` — where the band comes from |
| `week` | the week the decision was read in: `from`, `to`, the week's `distance` and `longest`, how many `runs` it holds, and the week in one `line` |
| `source` | the line the decision was read against, in the core's own words; `null` when there is none |
| `sources` | the lines behind a click: the race the training paces come from and the zone model the bands come from |
| `missing` | what the ladder could not read, in the core's own words — empty when it reads |

Every sentence in the answer is the **core's**, out of the core's catalogue. The api writes none of its own.

### No ladder, no guess

A run with no typed race and no zone model is still classified: the rules that read the ladder say so, and nothing is guessed. The answer names what could not be read in `missing`, and the run's own facts are still answered.

---

## The run's judgement

`/activities/{id}/judgement` answers one question about one run: **how did it stand against the session the plan asked for?** It carries the **marker**, the **checks**, the **commentary** and the **missing** values.

**A judgement is a set of facts, not a mark.** There is no score, no grade and no verdict anywhere in the answer: a check says where a number sits against a band, and that is all it says. The app never tells the athlete what to do.

### The lenses it reads

| lens | what it reads | where it is printed |
|---|---|---|
| the plan | the session's own target — its distance, and its pace when the plan gave the session one | the plan's week |
| the guide | the **Norwegian Singles** rep table: the row for the plan's repetition length, the band it resolves to for this athlete, the repetitions the watch recorded, the recovery between them, and the heart rate across the repetitions | Norwegian Singles §2.2 · *Norwegian Singles Method*, ch. 2 (pp. 80–81) |
| the method | the guide's **easy-day cap**, at 70 % of the athlete's own maximum heart rate, and the **Norwegian model's own zone split** | Norwegian Singles §1.3 · *Norwegian Method*, ch. 6 (p. 61) |
| the week | the week's distance, against the plan's own week, and the athlete's **own split** of the week's running time | the plan's week |

**The lenses never merge.** Each line is one model's own reading, and two models that disagree are two lines — the rig prints the gap and does not average it. Every band is resolved from the athlete's own race: the population model is not the individual.

### What the answer says

| field | what it is |
|---|---|
| `state` | `judged`, `no_plan` or `no_session` — where the run stands against the plan |
| `session` | the plan's session for the run's day: its `date`, its `kind`, its `target` and its `shape`; `null` when the plan holds no session for that day |
| `marker` | the one check the answer leads with, in the check's own shape; `null` when no lens had both sides of a comparison |
| `checks` | every measurement the lenses produced, each one a measured value beside the band it was read against: `what`, `range`, `actual`, `position` (`inside`, `above`, `below`, `faster` or `slower`), the `note` the measurement earned, and the `cite` — where the band is printed |
| `commentary` | one short line per lens: the `lens` it came from, the `sentence` and the `cite` — where that lens is printed |
| `missing` | the values that are not there, each with its reason — never a zero |

### The marker is chosen by a stated rule

The marker is **not** a grade and not the worst news in the answer: it is the check that answers the session's own question, in a fixed order — the session's own pace, then the repetitions' pace, then the easy-day cap, then the session's distance. The week's check is never the marker: it is about the week, not about this session.

### The repetitions are the watch's own

The repetitions come from the **workout steps in the run's own file**, and they are there only when the watch recorded the session as a workout. A run whose average pace is not a repetition is never read as one: without the steps, the repetition checks are absent and the answer says why. The guide's row for the plan's repetition length is printed either way, because the row is the guide's and not the run's.

---

## The measure

`/measures/{measure}` answers one question about a **window**: a named measure, over a window, against a comparison. It is a **shape**, and every measure the product grows is an instance of it — a new question is a parameter set, not a new route.

### The shape of a measure

| | |
|---|---|
| **metric** | what is measured |
| **filter** | which runs count |
| **aggregate** | how they are folded |
| **window** | which days |
| **comparison** | what the answer is read against |
| **grouping** | the buckets |

The answer is a **series**, a **comparison series** and the **sample size** of every bucket. The sample size is not decoration: a median over two runs and a median over ninety are not the same fact.

**Nothing is stored.** Every measure is computed on read, inside the window being answered, and the runs' own files are read through the router's one decode path. A window that holds more runs than the decode cache holds is still answered in full: the cache is a cache, never a bound on the answer.

### The window and the comparison are parameters

| parameter | what it is |
|---|---|
| `weeks` | the window's length in weeks — N spans of seven days, ending on the day the answer is about. One to 104, four by default |
| `days` | the window's length in days — one to 728. **The days win when both are given**, as they do on the rolling route |
| `comparison` | `previous` (the default), `last_year` or `none` |

**The comparison is the previous equal span** — the lab's precedent, and the answer to "is this getting better lately?". The same period last year answers a different question, and it is available. **The comparison is always named in the answer**, so the reader always knows which span they are looking against.

### The first measure: the steady one

`/measures/steady` is the lab's own steady measure, ported: the **median pace and the median heart rate** of the steady stretches over the window, against the previous equal span.

A run qualifies when it holds **one continuous stretch of at least twelve minutes inside the athlete's own easy heart-rate band**, after the warm-up; the measure uses the **longest** such stretch, so every run is measured the same way. Races, quality sessions, long runs that carry a tempo or progression block, runs under twenty minutes and runs with no heart rate are left out.

**The band is the athlete's own**: the general-aerobic rung of their ladder, and never a number typed in. **The pace is read where the pace was measured** — from the file's own samples — and the heart rate from the same samples; neither is ever converted into the other.

### No value

A window that cannot be measured says so, and it is **never a zero**:

- fewer than two qualifying runs → `unavailable` says so, and `headline` is `null`. The median of one run is not a median;
- no band in the athlete's own facts → `unavailable` says so, and the measure never falls back on a band typed in.

### The reading the classifier is read against

The **window's median steady pace** is the statistic the classifier's faster-run reading is read against. It is a window statistic, so it is **passed into the classifier's context** and never stored, and it is the same window — the last four weeks — wherever the reading is read. The classification route computes it and hands it over.

### The cost, stated

A twelve-week window is about sixty runs, and the decode cache holds sixty-four. A window of a decade does not: it would decode every file on every read. That is the per-run facts cache's work, and it is a separate slice.

---

## The compression reading

`/insights/compression` answers one question about the athlete's **own declared races**: **what a short race predicts at a long distance, against what the long race did.** It is a **statement about two races**, and it is the arithmetic — never a band, never a label, never a verdict.

### What it is read from

| | |
|---|---|
| the **short race** | the athlete's declared race below the goal distance |
| the **long race** | the athlete's declared race at the goal distance |
| the **goal distance** | the distance of the race the athlete pointed at |

Both races are **declared**: the ones the athlete typed. A race the athlete has not typed is not a race — a run's pace is not a declaration, and nothing is detected from the training. Where the athlete has run the same distance more than once, the race the chain reads the **highest fitness number** is the one the reading is read from.

### What it reports

| | |
|---|---|
| `predicted` | what the short race's fitness number predicts at the long distance |
| `gap` | the prediction against what happened — in seconds and in s/km |
| `drop` | the two races' fitness numbers, one against the other |
| `lines` | the reading's own sentences, in the core's words |

Each race carries the **share of the maximum it held** — the cost curve's own reading of its duration — beside its time and its pace.

### What it refuses

- **No band, and no label.** A band calibrated on one set of races describes that set, not the athlete: the same athlete reads differently depending on which of their races the app can see. So the reading is the drop and the two races, and nothing more.
- **No physiological label.** The rig has no lactate and never converts a pace into a heart rate, so the reading names no threshold and no zone.
- **No other athlete's races**, and no stored result.
- **No verdict and no score.** The reading states what two races say.

### No value

Every missing input says so in the core's own words, and none of them is a zero: no goal distance, no race at the goal distance, a race with no time, no race below the goal distance, two races more than two years apart, and a pair the chain cannot relate. `unavailable` carries the reason, and the numbers that could be read are still there.
