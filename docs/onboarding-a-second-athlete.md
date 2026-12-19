# Onboarding a second athlete

> A design, not a change. It answers the five questions the thread asked, in
> the order they were asked, and names the slice that follows from the
> answers. The slice itself is in the pull request that carries this file.
>
> Written 2026-12-19. Nothing here touches the plan (`~/stride-plan`) or
> the judgement feature.

The rig is one athlete's machine: one Garmin Personal API key pulled from Key
Vault at launch, one encrypted SQLite database under the rig's data directory,
one declared race, one threshold, one plan. This document works out how
somebody else uses it.

## 0. The answers, in one page

| the question | the answer |
|---|---|
| **One rig per athlete, or one for several?** | **One rig per athlete.** The trust model, the key and the database are all singular by construction, and the contract's own voice is singular. A second athlete gets a second rig — a second data directory, a second service and a second tailnet address — and the athlete's own Garmin key enters through the app, not through Key Vault. |
| **What happens before there is any data?** | The app opens on Today with a card that names the **four things only the athlete can give it** — a race, a threshold, the heart rates, a programme — side by side, unranked, each one optional, each with the place it is entered. **The app refuses nothing.** Every dependent answer is already a *no value with a reason* (`pace.missing.race`, `threshold.missing.*`, `statement.plan.adoption.none`), and the first run's job is to name the doors, not to gate them. |
| **The threshold, set by the athlete?** | Four candidates, one choice, dated. The candidate that **could not** be made before this change is **from a race** — the app had no door for a race; only the rig's own page had one. The book's **30-minute field test** stays a *named published alternative* and is not computed (one rule per candidate, D19.1); the **talk test** is not a threshold input at all — it is advice-shaped, and it cannot produce a number a candidate could carry. A new choice changes what is in force now and rewrites nothing: an adopted plan keeps the number it was paced with and says so. |
| **"Upload their data"?** | Two different things. **Their plan** is imported by the reader (markdown, CSV, JSON, Garmin's own CSV) — and the slice adds the three things a **stranger's** file needs: a **preview** (the same read, writing nothing), a **refusal the athlete can read** (the reader's own sentence), and the **naming of the block** (the plan's own name, else the file's name without its extension). It also fixes what the slice found: **the app could not import a plan at all** — it sent the file in a shape the route does not read. **Their activities** can honestly mean two things: the **bounded, resumable Garmin sync** (repeated pulls, not one action), and **FIT files the athlete already has** (the corpus reads vendor exports too). It cannot mean *another service's copy of the athlete*, and the Strava API path is not built — its credentials are provisioned and no route reads them. |
| **What must the app never do to a stranger?** | The three scans and the voice contract, unchanged. A stranger adds one rule of their own: the second athlete's fixtures are **synthetic**, their key never enters the tree, and their rig's export carries only their own facts. |

---

## 1. The account model — one rig per athlete

### The recommendation

**One rig per athlete.** A second athlete gets their own rig: their own
machine (or their own rig process and data directory), their own tailnet
address, their own encrypted database, their own Garmin key.

### Why — the four singulars that are already in the code

The rig was not designed to be shared, and every part of it says so in a way
that is structural rather than cosmetic.

**1. The trust model is three lines, and there is no authentication.**
`desktop/src/trust.rs` is explicit: loopback is allowed, a CIDR in
`STRIDE_TRUSTED_NETWORKS` is allowed, everything else is refused — and *there
are no pairing codes, no QR codes, no device tokens and no capability
cookies*. The API itself has no authentication of its own; that list **is** the
whole of the trust model. A rig shared by two athletes would need a second
athlete's network list, and the list is a single environment variable read at
start-up. Making it per-athlete turns the trust model from "the networks this
machine trusts" into "the networks this athlete trusts", which is a different
product with a different set of failure modes — and it is the decision the
rig's own author already declined to make.

**2. The Garmin key is one secret, and the Personal API is bound to one
account.** The launch script (`~/cf-openclaw-ops/rig/stride-rig.sh`) reads one
secret — `garmin-api` from the Key Vault `claw-agent` — and hands it to the
rig in the environment. The key type has no `Display`, no accessor and a fixed
`Debug`: it is reached only through `with_secret`, because *a getter is a
string that can be printed*. The app's own route holds **one** key at a time
(`POST /auth/garmin/personal-key`), and the desktop writes it to `garmin.key`
with `0600` only after Garmin has accepted it.

A Personal API key is issued against one Garmin Connect account. Athlete B's
activities are simply not visible to athlete A's key, so a shared rig would
have to hold two keys and answer two athletes' requests from two providers'
accounts — with the sync state, the cursor and the wellness window all
singular (`/sync/settings` carries one `sync_days`, one `history_months`, one
`health_history_days`).

**3. The database is one encrypted file, and the schema has no owner.**
`stride.db` with `db.key` beside it, in one directory with `0700`. Every table
is *the athlete's*: `races`, `threshold_observations`, `heart_rate_declarations`,
`plan_blocks`, `wellness_observations`. There is no athlete column anywhere,
because there has only ever been one athlete to own a row. A shared rig would
add an owner to every table, and every read would carry it — and the export
(the athlete's own copy of their data) would become a file with two people's
runs in it.

**4. The contract's voice is singular, and it is not a style choice.**
`docs/contract/voice.md` speaks of *the athlete* throughout; the string
catalogue is a closed set of sentences about one athlete's own facts. "The
athlete's own races", "the athlete's own threshold", "the athlete's own heart
rates" are the *names of the routes*. The design's whole discipline — the app
computes candidates, the athlete chooses, the app never says which is right —
is a statement about a relationship between the app and **one** person.

### What it costs

Setup per athlete: a machine or a rig process, a data directory, a service, a
tailnet address, and a deploy. The **key** does not have to be provisioned at
all — the app accepts the athlete's own key and writes it with `0600`, and
that is the one credential the athlete ever types. So the provisioning list for
a second rig is: a data directory, a unit that points at it, an address on the
tailnet, and the athlete's key typed once.

### What the alternative would cost

One rig, several athletes, multiplies five things that do not exist today:

* **per-athlete keys** — the app holds one key, the sync state is global, and
  the Garmin Personal API is per-account;
* **a per-athlete data partition** — an owner on every table, an owner on
  every export, and a privacy review of what a partition even means;
* **an authentication layer the rig does not have** — and the rig's author
  wrote a whole module explaining why there is none;
* **a per-athlete tailnet identity** — the trusted-network list becomes a
  table, and "the athlete's devices" becomes a claim the rig has to check
  rather than assume;
* **a privacy review the current design has never needed** — one athlete, one
  file, one export, one scan.

### The seam, if the decision is ever revisited

Nothing here forecloses a shared host. The three places a second athlete would
have to be introduced are known and additive: the store's schema (an owner),
the router (an athlete in the path), and the trust model (a per-athlete
network list). That is a different product, and it should be a different
decision, taken on its own evidence — not a side effect of adding a user.

---

## 2. The first run — before there is any data

### The state today

The app opens on **Today**. With nothing in the log, Today shows one card:
"no records" (connected, nothing yet) or "no data" (not connected), a connect
button, and a link to the plan. That is an honest empty state, and it is
honest in the rig's own way: it says what is missing and it invents no
numbers.

The **rig's own page** (`/rig`, the desktop host's face) already carries the
answer to "what does this rig need from you": *Four things only you can give
it* — a race, a threshold, a programme, and the heart rates — side by side,
unranked, each optional, each with the place the choice is made.

**The app does not have that page.** And the gap is not cosmetic: of the four
doors, the app has three.

| the door | where it is entered today | in the app? |
|---|---|---|
| a **race** | the rig's own page (`/rig`), which is the *host's* face — it does not exist on the phone | **no** — the slice adds it |
| a **threshold** | Settings › Training — the four candidates, the app states them and does not choose | yes |
| the **heart rates** | Settings › Training — a declaration with a source from the closed list of five | yes |
| a **programme** | Plan › Adopting a programme — the four programmes with their entry requirement | yes |

So **a second athlete on a phone could not give the rig a race at all**. The
race is the anchor for the paces (`/insights/paces` reads a race → a fitness
number → the rungs), it is one of the threshold's four candidates, it is what
an imported plan's block is shifted onto, and it is the athlete's own dot on
the cost curve. Without it, three of the four doors lead nowhere. **This is
the gap the slice in §6 closes.**

### What the first run should say

Facts about the rig, and the four doors. Nothing else.

* **What the rig holds** — "no runs yet", "12 runs · 40 days" — and when it was
  last filled from the source.
* **The four doors**, side by side, unranked, in the same shape as the rig's
  own page: each with its label, whether anything is in force, and the place
  the choice is made.
* **Nothing asked for.** D27 is the standing decision: *four things only you
  can give it* — *side by side, unranked, and every one can stay empty* — and
  *the athlete is never asked again; nothing nags*.

### The order — which is a map of what unlocks what, not a prescription

The four doors are **not** sequential. But each one opens a different set of
answers, and that map is a fact the app may state:

| the door | what it opens |
|---|---|
| a **race** | the ladder's paces (`/insights/paces` — *no race time entered, the paces have no value yet*), the threshold's *from a race* candidate, the shift of an imported block onto the race week, the athlete's own dot on the curve |
| a **threshold** | the plan's pacing (a plan adopted in March is paced by March's number), the 80/20 base's bands |
| the **heart rates** | the bands every run is measured against (`/fitness/zones` — the declared bands, or the watch's own model where no declaration exists) |
| a **programme** | the week against the plan (`/plan/week` — *no plan has been adopted*) |

### What the app refuses to answer until they have done it

**Nothing.** That is the answer, and it is the repo's own: the rig's rule is a
**no value with a reason**, never a refusal and never a gate. The reasons
already exist and are already in the core's words:

| the answer | what it says when the door is shut |
|---|---|
| `/insights/paces` | `pace.missing.race` — *no race time entered — the paces have no value yet* |
| `/insights/threshold` | `threshold.missing.*` — *no zone model*, *no race time*, *no run chosen for the estimate*, *no number entered* |
| `/athlete/heart-rates` | `zones.no_model`, `zones.unusable_model` — and the difference between the watch's floors and the declared ones, boundary by boundary |
| `/plan/week` | `statement.plan.adoption.none` — *no plan has been adopted* |

A first run that *blocked* those answers would be a different product: it would
have to decide what an athlete may see before they have given the app
anything, which is a judgement the app does not make anywhere else. The
honest first run **names the doors and lets every answer be empty**.

---

## 3. The threshold, set by the athlete

Four candidates, one choice, dated (D19). The choice names the **base** it was
made for (`pfitzinger` | `eighty_twenty`), and the value comes from the
candidate — so the choice and the candidate cannot disagree.

### What each choice takes

| candidate | what it needs | where it happens | what it yields | what is missing |
|---|---|---|---|---|
| **the watch's own zone model** | a Garmin key, and a sync that has read the model | automatic, once, dated | the fifth zone's floor — a heart rate | nothing in the app; it needs a sync to have happened |
| **from a race** | a typed race | **before this change, the rig's own page only**; now also Settings › Training | the hour-pace band — 15K pace to 10-mile pace | nothing now that the app has the door |
| **from a field test** | a synced run, pointed at by the athlete (`?run=`) | the app, on the threshold card | a heart rate and a pace over the **last 30 minutes of a 45-minute trial** | the athlete must find a run by id; there is no "this was my test" marking |
| **typed** | a number and a label from the closed list of five | Settings › Training | a heart rate, a pace band, or both | nothing |

### The two ways the book has that the rig does not hold

**The 30-minute field test** (Bakken's 30-minute test, and Friel's version of
it: run as hard as you can for 30 minutes, and the average pace over the
30 minutes is the threshold pace). The rig computes the **book's 45-minute
time trial** instead — the *last* 30 minutes of a 45-minute run
(ch. 1, ch. 7). These are two different tests, not two ways of reading one
test. D19.1 settles it: *one rule per candidate; Friel's 30-minute rule
stays a **named published alternative**; the app does not compute four
estimates and choose among them*.

**Recommendation: do not compute it, and do not add a fifth card.** The four
candidates are four *sources*, not four rules, and a fifth card would be a
rule wearing a source's clothes. What the app may do is **name** the
alternative — the existing line for the field test says the estimate carries
the run's conditions, the effort across the window and the watch's
heart-rate accuracy, and D20.3's line says that other rules for this test are
published and are not computed here. A second athlete's own coach will hand
them a 30-minute number; the honest home for that number is **typed**, with
the label it deserves (`book_or_table`, `coach`, `another_app`) — where the
athlete's own provenance is recorded, exactly as it is for a lab test.

**The talk test** — can the athlete speak a full sentence?

**Recommendation: no, not as a threshold input.** Three reasons, and the
third is the one that decides it:

1. **It is advice-shaped.** The talk test's output is a judgement about effort
   (*you are at threshold*, *slow down*). The app's ban list has no place for
   a judgement it did not compute, and a threshold derived from a subjective
   "that felt right" is advice wearing a number's clothes.
2. **It cannot be a candidate.** A candidate carries a **value** — a heart rate
   or a pace band — and the choice's value comes from the candidate, so that
   the choice and the candidate cannot disagree. The talk test produces
   neither a heart rate nor a pace; it produces a feeling that the athlete
   already has a better instrument for. It has no place in a set whose whole
   design is "the app computes candidates, the athlete chooses one".
3. **The athlete's own cross-check already has a home, and it is not the
   threshold.** The watch's zone model *is* a cross-check made by a machine,
   and it stands beside the athlete's typed number as a second dated fact
   (D19.6 — never merged, and the difference stated). Where the athlete wants
   to keep their own words about a run — including the words they spoke
   mid-run — the rig has a place for that already: the run's own note
   (`/activities/{id}/note`). A note is where a feeling belongs in this
   product; a threshold is where a number belongs.

So: the talk test stays out of the threshold, and the 30-minute test stays a
named rule the app does not compute.

### What happens to the paces when the athlete changes the threshold

**The past does not move.** This is already the design (D19.4, D20), and it is
worth stating plainly, because a stranger will ask:

* **An adopted plan keeps its paces.** A plan is a dated copy, worked out
  **once**, at the adoption, from the threshold in force that day. A later
  threshold does not re-pace a running plan. The plan's card names the number
  it was paced with — the value and the date it was read — so a plan adopted
  in March and still running in July says *March's number*.
* **The ladder does not use the athlete's threshold at all.** The ladder
  keeps the method's own rule on the athlete's race (D20). It is a method's
  chain, not the athlete's choice.
* **The 80/20 bands read the threshold in force**, so they move with the
  choice — that is what a base is for.
* **The load model keeps the watch's zone model** (D19.3), so the load's
  history does not change because the athlete chose a different number.
* **The zones keep the declared heart rates** (D27), so a threshold change
  does not move a single run's zone minute.
* **Both choices stay.** The earlier choice remains in the dated history with
  its base named, and `in_force_at(day)` reads the choice that was in force
  on a day — so a March plan is paced by March's number even in July.

The honest summary for a second athlete: **a new choice changes what is in
force now; it rewrites nothing, and every answer that depends on the old
number says which number it used.**

---

## 4. "Upload their data" — two different things

### 4.1 Their existing plan

The importer already reads **markdown** (a table or a list of days), **CSV**,
**Garmin's own CSV** export and **JSON**; it shifts the block onto a declared
race of the same distance; it holds the sessions as dated intent; and it keeps
the session's **shape** (reps, recovery, the anchor) beside the athlete's own
words.

What was missing for a **stranger's** file — a file the rig has never seen, in
a shape the rig may not read, written by somebody else's programme — and what
the second slice in §6 adds:

**1. A preview before the import.** Before this change `POST /plan/import`
read and wrote in one step: the athlete picked a file and the block was in
the log. Nothing showed what was read — the block's name, its first and last
day, the sessions and their kinds, the shift onto the race week — before it
landed. For a plan the rig has never seen, the preview is the difference
between *importing a plan* and *importing a stranger's guess at one*. The
preview is a **read-only second pass over the same reader**: it writes
nothing, and it is the same code path, so the preview and the import cannot
disagree. **Shipped.**

**2. A refusal the athlete can read.** The reader already refused well: *the
markdown plan could not be read: line 3 has no date* — the refusal says where
the reading stopped, and the api's own voice test lints every sentence in the
crate. But the **app threw that sentence away** and showed a generic *the
import failed*. The reason is the most useful thing in a refusal, and it is
already written. It should be shown. **Shipped.**

**3. The naming of the block.** The name was the first of: the `name` in the
request body, the plan's own name from the file, the **file name**, or
*"Imported plan"*. A stranger's file usually carries no name of its own, and
its file name may be `plan_v3_final(2).csv`. The block's name should be **the
plan's own name when the file carries one, else the file's name without its
extension** — and the preview is where the athlete sees the name and can
change it before the block lands. **Shipped.**

**4. And the app could not import a plan at all.** The finding that changed
the slice: the app sent the file as base64 under `file`, while the route
reads the plan's own **text** under `content`. Every import the app
attempted was refused with *the import has no plan in it*. The app now sends
what the route reads, and the reader is reached at all.

### 4.2 Their existing activities

Three routes are honest today, and one phrase is not.

**1. The Garmin sync — real, and not one action.** The pull is bounded and
resumable: it reads up to `sync_days` (365) back, downloads at most
`max_activities_per_sync` (20) activities and `max_wellness_days_per_sync`
(14) wellness days per pull, keeps a cursor, and **continues on the next
pull** rather than starting over. So *import my history* from Garmin is
genuinely possible — but it is **a bounded pull that repeats**, not one
action. The app already offers *Check older history* and says when more is
pending (`more_pending`), and it shows the coverage it has checked; what it
does not show is **how much of the year is left**, so a second athlete with
years of runs sees a long series of batches with no end in sight. The honest
place for that is the same answer: the pull knows its window, and the window
it has covered is a fact the app could state beside the button.

**2. The files the athlete already has.** `POST /auth/garmin/fit-import` takes
a FIT file, keeps **the original bytes** with the run, and refuses a
duplicate with the run it is a copy of. The corpus carries the vendor
exports — Strava, COROS, Wahoo — because a file the athlete exported by hand
is the athlete's own data arriving by hand, and the rig reads it as a run.

**3. The Strava API — not built, and not buildable in the shape the phrase
implies.** The launch script reads the Strava application's credentials from
Key Vault (`stride-strava-clientid`, `stride-strava-clientsecret`) and hands
them to the rig, but **no route reads them**: there is no Strava connector in
`crates/`, no token store, no answer that carries a Strava activity. The
credentials are provisioned; the connector is not written. And the policy
(2026-06-01) would shape it if it were:

* only the athlete's own data, and privacy settings respected;
* **no AI or ML over Strava data** — the rig's measure engine is
  deterministic and would be fine, but the run update's model must never see
  a Strava-sourced fact;
* a **seven-day cache cap** — so a durable historical profile of Strava
  activities is not obviously compliant;
* following an athlete is not a data path.

**So: "import my history" cannot mean "connect Strava and pull everything".**
It can mean the Garmin sync (bounded, repeated), and it can mean the files the
athlete hands over (a FIT export, from any service). What it cannot mean is
*another service's view of the athlete*, and it cannot mean *a durable
archive of somebody else's copy of the athlete's runs*.

If a Strava connector is ever built, the shape the policy allows is narrow:
per-athlete OAuth (each athlete authorizes the app for their own data), a
cache that honours the seven-day cap, a deterministic analysis path only, and
no third party's copy kept beyond what the athlete's own export holds.

---

## 5. What the app must never do to a stranger

The three scans and the voice contract do not change. What a stranger adds is
one more reason to hold them.

**The voice.** A stranger's data is where the temptation to be helpful is
strongest, and helpfulness is the ban list. *"You have not run since 21
March"* is a fact. *"You have fallen behind"* is a verdict, and `behind` is on
the list. *"Your first week back is 10 km"* is a suggestion; the app states
the plan's own session and stops. The first run is the sharpest case of all:
an empty log looks like a problem, and the app must not write one.

**The privacy scan.** `scripts/scan-privacy.sh` fails the build on personal
data in tracked files. A second athlete means new fixtures, and a new fixture
is **synthetic**: a made-up name, a made-up device, a date on the corpus's
own calendar. A copy of a live dataset is an explicit integration check, never
a prerequisite.

**The secret scan.** The second athlete's Garmin key never enters the repo, a
log, a transcript, a test or a command line. The key type has no `Debug` that
prints it, and that discipline is what makes it safe to hand the rig to
somebody else.

**The rig's own data stays the athlete's.** One rig per athlete makes the
export one athlete's by construction, the backup one athlete's by
construction, and the rig's page — which says *whether* a key is kept and
where the file is, never the key — one athlete's by construction.

---

## 6. The changes that follow from this

The slice this design leads to is the **first run in the app**, because that is
where the second athlete is stopped.

### Slice A — the design (this document)

* this file;
* the plan note the contract freeze asks for, in `PLAN.md`;
* the closed list of labels in the contract, in `docs/contract/api-paths.md`.

### Slice B — the first run in the app

**B1 · The app gains the race door.** A race form in Settings › Training,
next to the threshold and the heart rates: the **label** (from the closed list
of six), the **time** (as the athlete writes it — `43:10` or `1:12:30`), the
**day**, and the athlete's own **name** for it. It writes through the
existing `POST /athlete/races` — no new route, no new table, no new
vocabulary — and the typed races are listed with their dates and their times.
The closed list of labels comes from the **answer**, not from the app's own
copy, so the app cannot offer a label the rig refuses.

**B2 · The first-run card.** On Today, when the rig holds none of the
athlete's own facts, the empty card grows the four doors: a race, a threshold,
the heart rates, a programme — side by side, unranked, each with what is in
force and where it is entered, and **nothing asked for**. The door's names
and the place it is entered are the app's chrome; **what is in force behind a
door is the core's own wording** — the threshold's value, the declaration's
rates, the plan's source line — so the card states facts and never invents
one.

### Slice C — the plan import: read, then write

**C1 · The app sends what the route reads.** The file's own text and its
name; the route reads the format from the file's name. The app holds no copy
of the reader.

**C2 · The preview.** A read-only pass over the same reader: the block's
name, its days, the kinds the file holds and its first seven days, and
**nothing written**. The preview is where the athlete names the block.

**C3 · The refusal, shown.** The reader's own sentence — where the reading
stopped — instead of a generic failure.

**C4 · The name.** The plan's own name, else the file's name without its
extension.

### What the slice does not do

* It does not gate an answer. No answer is refused for being empty.
* It does not ask twice. The card is the empty rig's state, not a nag.
* It does not add a threshold rule, a fifth candidate, or a talk test.
* It does not change the route table. `POST /athlete/races` already exists;
  the only contract change is a **field added to an answer** (`/athlete/races`
  carries the closed list of labels), which the contract freeze covers with a
  plan note in the same change.

---

## 7. What this document does not decide

* **The Strava connector.** Whether it is written at all, and in what shape,
  is a decision about a third party's policy and a third party's tokens. This
  document says only what the policy allows and what the rig does not have.
* **A shared host.** One rig per athlete may mean one machine per athlete. A
  host that runs two rigs, each with its own data directory, its own service
  and its own address, is an operations question — and the seam is named in
  §1 if it is ever asked.
* **The plan.** Nothing here touches `~/stride-plan` or the 10K block.
* **The judgement feature.** Nothing here touches it.
