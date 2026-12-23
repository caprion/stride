# Writing for humans

What reading research says about clear prose, why AI drafts read the way
they do, and what we should change in our long-form writing. The worked
example is [`docs/release-notes-v2.0.0.md`](../docs/release-notes-v2.0.0.md);
the same failure shows up in READMEs, PR descriptions, doc comments and
design notes.

## The short version

An LLM's draft is a summary of its inputs, addressed to nobody. Good
writing is a selection from those inputs, addressed to somebody with a
job to do. Release notes are read by someone deciding, in about thirty
seconds, whether to install an update and whether their data is safe.
The v2.0.0 notes answer none of that first. They recite the change log
in the project's internal vocabulary, at 18 words a sentence on average
and 47 at the longest, to a reader who does not know what "the core",
"the store", "the shapes" or "the compression reading" are.

## The evidence from the v2.0.0 notes

Measured on the file, prose and bullet labels included, headings and links
excluded:

| | v1.0.0 notes | v2.0.0 notes |
|---|---|---|
| words | 344 | 1,103 |
| sentences | 26 | 65 |
| mean sentence length | 13.3 | 17.7 |
| 90th percentile sentence | 19 | 33 |
| longest sentence | 20 | 47 |
| sentences over 25 words | 0 | 16 |

Three other counts matter more than the lengths:

- "own" appears 17 times in v2.0.0 ("the plan's own columns", "the
  plan's own role", "the athlete's own blocks", "the app's own words").
  It is a tic. It carries no information.
- "the athlete" appears 7 times in the third person. The app's own voice
  rules (`PLAN.md` §0) are written so the app addresses the athlete
  directly. The release notes are addressed to the same person and call
  them "the athlete".
- The reader-facing sentence comes last or not at all. "The schema moves
  to version 11" is the first sentence of the upgrade section. The
  question it answers for the reader is "will I lose my runs?", which is
  the third paragraph down, and even there phrased as "There is no reset
  and no lost history."

The readability formulas do not catch this. Flesch reading ease scores
v2.0.0 and v1.1.0 almost identically (67 and 71), because the words are
short and ordinary. The difficulty is conceptual: the notes are dense
with terms of art, non-referential subjects and sentences that hold four
claims at once.

## 1. How people read

### Reading is sampling and prediction, not decoding

The eye does not move smoothly across a line. It lands on a word for
about a fifth of a second, jumps forward, and sometimes jumps back.
Roughly one third of words are skipped altogether; regressions (backward
jumps) run around 10–15% of eye movements and rise when text is hard
(Rayner, 1998). A reader's brain predicts the next word from the context
before the eyes arrive at it.

What this means for writing: put the informative word where the reader
will land, and let the surrounding words make it predictable. A sentence
that withholds its meaning until a closing clause forces a reread or a
regression. "The schedule the athlete stated — plyometrics on the Monday
easy day, gym legs on the Tuesday threshold day, gym upper on the
Thursday X day; none in a recovery week or the race week — is the plan's
rule, not the app's" makes the reader hold four days in memory before
learning that the sentence is about whose rule it is.

### Working memory holds about four chunks

Short-term memory takes about four meaningful units, not seven letters
or seven words (Cowan, 2001). Language arrives faster than it can be
reprocessed, so comprehension depends on chunking: the reader packages
what they just read into a unit and passes it up (Christiansen &
Chater, 2016). Once a chunk is passed, its exact words are gone; only
the meaning survives.

A 40-word sentence with three parentheticals and two "and"s cannot be
packaged as one chunk. The reader keeps clauses open, the start gets
evicted, and comprehension is rebuilt by going back. Short sentences are
not a style preference; they fit the size of the buffer.

### Readers anchor new information to old information

The given-new contract (Haviland & Clark, 1974; Clark & Haviland, 1977):
a reader looks for a referent they already have, then attaches the new
information to it. Sentences that open with the familiar and end with
the new read smoothly; sentences that open with something unknown make
the reader stop and search. Joseph Williams turned this into the
practical rule behind the best style guides: begin with old information
and end with the emphasis (also Gopen & Swan, 1990).

This is where our bullets fail hardest. The first words of a bullet are
the most-read words on the page. Ours are "The compression reading",
"The steady measure", "The plan's own columns by shape", "Absence is
still not zero". None of those are things the reader already knows. They
are our internal names for features, put in the position reserved for
the anchor.

### On a screen, the reader scans first

In Nielsen's studies, 79% of users scanning a new page always scanned;
only 16% read word by word. The 2006 eye-tracking study (232 users)
showed the F-pattern, and Nielsen's estimate is that an average visit
covers at most 28% of the words on a page, 20% more likely (Nielsen,
1997, 2006, 2008). The F-shape itself is what scanning looks like when
a page offers nothing better; the durable finding is that headings,
first lines and first words get read and the rest has to earn attention.

The practical version: a reader who scans the bold label of each bullet
should learn what changed. Today they learn "the compression reading",
"the steady measure", "absence is still not zero". The labels look
scannable and give nothing. A reader scanning this note would conclude,
correctly, that they have to read every sentence — which guarantees
they read none.

### Readers build a model of events, not a list of facts

Comprehension means building a situation model: who did what to what,
when, and why it matters (Kintsch, 1988). Facts that connect causally or
temporally stick; unconnected facts fade. Cohesion — the visible threads
between sentences — predicts comprehension and recall, especially for
readers who don't already know the topic (McNamara et al., 1996).

Our notes are a list of components, each in its own bullet, with almost
no thread between them. Nothing says which of these things the reader
will notice, where in the app, or how one change depends on another. A
reader can't build a model of "what my app does now".

### Concrete beats abstract

Concrete words and referents are easier to learn and recall than abstract
ones (the concreteness effect; Paivio). And the writer's default
blind spot is the curse of knowledge (Pinker, 2014): once you have a
model in your head, you write as if the reader has it too. The v2.0.0
notes are a clear case: "the plan's own role for the week", "the shape a
plan session carries", "the plan's own columns by shape" are precise to
someone who wrote the schema and opaque to the person holding the phone.

A concrete test before any paragraph: what will the reader see on screen,
touch, or do? If the paragraph has no answer, it is written for the
record, not the reader.

### What does not matter much

- **Readability scores.** They measure word and sentence length, not
  whether the reader has the background. The v2.0.0 note scores the same
  as v1.1.0 and is much harder to use.
- **Sentence length as a mechanical target.** A 20-word sentence with one
  clear idea reads better than a 10-word sentence of jargon. The target
  is one idea per sentence, not a word count. The count is a smoke
  alarm.
- **Variety for its own sake.** Short sentences in a row are fine when
  each carries one step. The problem is monotone rhythm with equal-length
  bullets, which is what an LLM produces by default.

## 2. What AI does differently, and why

### Instruction tuning selects a dense, noun-heavy register

The largest study of this (Reinhart et al., 2025, PNAS) compared human
writing with text from GPT-4o and Llama 3 across genres. Instruction-tuned
models were several times more likely to use present participial clauses
(GPT-4o: 5.3× humans), nominalizations (2.1×), "that" clauses as subject
(2.6×) and phrasal coordination (1.9×). The paper's summary: a distinct
*"noun-heavy, informationally dense writing style"* that persists even
when the model is asked to match the human sample's style. Larger models
did not get closer to human style; instruction tuning pushed them
further away.

Nominalizations are the mechanism behind most of our bad sentences.
"Absence is still not zero", "the compression reading", "the threshold's
four candidates" turn an action (what the app does, what the you see)
into a thing-noun. The actor disappears, and the reader has to unpack
the label before they can read the sentence.

### The words drift to the middle of the distribution

Kobak et al. (2025, *Science Advances*) tracked 15 million biomedical
abstracts and found a burst of "excess vocabulary" after 2022 — words
like *delves*, *showcasing*, *underscores* — used far more than their
pre-2022 baseline. Doshi and Hauser (2024, *Science Advances*) found the
same dynamic at the level of content: AI-assisted writing was rated
better individually, but the outputs were significantly more alike.
Regressing to the mean is what a next-token predictor does. It picks the
phrasing that fits every occasion, which means it fits none.

### The failure is structural, not a word list

Wikipedia's community guide "Signs of AI writing" captures the surface
patterns: negative parallelism ("not just X, but Y"), rule-of-three
padding, avoiding the plain word "is" in favour of "serves as", trailing
"-ing" clauses that add a significance claim, over-bolded inline-header
lists, uniform paragraph shapes. The guide says explicitly that these
are symptoms, not the disease, and that fixing the symptoms to pass
detection misses the point.

Our register of the disease is different from Wikipedia's. We do not
write "tapestry" or "delve". We write *the core reads*, *the plan's own
role*, *the shape a session carries*, *the run against the plan's
target*. These are the tells of a model writing inside a codebase: it
has read `PLAN.md`, the schema, the PRs and the design notes, and it
compresses all of that into faithful, dense, context-free prose. The
better the model knows the repo, the worse the release notes get,
because it writes to show coverage rather than to be read.

### Why not just ban em dashes and adjectives?

The Wikipedia guide exists to help editors spot undisclosed AI text on
Wikipedia. That is not our problem. We want a person holding a phone to
know in skimming distance whether their plans survive the upgrade and
what is new. A word ban is cosmetic; removing "own" seventeen times
would leave the sentences just as hard. Fix the reader's question, the
structure, the subject-verb order and the concreteness; the surface
tells mostly disappear with them.

## 3. Diagnosis of the release notes

Patterns, with the original and the fix:

**Written to the record, not to the reader.**
> The store brings an existing database up to the current version the
> moment it is opened — each step in its own transaction, and it is
> idempotent, so opening it twice changes nothing.

The reader is deciding whether to install. What they need: *Upgrading
keeps your data. There is no reset and nothing is re-downloaded.* The
transaction detail belongs in the migration test, not the release page.

**Internal vocabulary as the subject.**
> The methods' rules live as data the core reads … the Norwegian Singles
> lens and its rep table sit beside the pace page's two tables and the
> hard-session bands.

"Core", "lens", "tables", "bands" are our words for our architecture. A
reader who has not read the source cannot picture any of it. Say what
appears on the pace page and what they can now do with it.

**Abstract labels in the anchored position.**
> **The compression reading.** Two of the athlete's own races are read
> side by side…

The bold lead gets read first. "Compare two races" is the feature. "The
compression reading" is our project name for it and assumes the reader
knows why two races are a "compression statement".

**Anthropomorphised agents.**
> A run without them says so rather than approximating them.

Runs do not say things; screens do. "If your watch didn't record steps,
the app now says so instead of guessing."

**The third person.**
> the athlete's saved runs, health history, plans and notes stay where
> they are

The release page is read by the athlete. Write "your runs, your health
history, your plans and your notes".

**Four claims in one sentence.**
> The gym work and the plyometric work are the plan's own blocks
> (`training.json`), resolved to the athlete's own blocks by id. The plan
> file's Block column is stored on the session. The schedule the athlete
> stated — plyometrics on the Monday easy day, gym legs on the Tuesday
> threshold day, gym upper on the Thursday X day; none in a recovery week
> or the race week — is the plan's rule, not the app's.

Three sentences, four ideas, and the only thing a user can *do* with
it (Monday is a plyo day, Tuesday is gym legs) is buried in the second
half of the third sentence.

**No inventory of what the reader will see.**
The note lists eleven features by internal name and gives no screenshot,
no screen name, no single example. A reader finishes it knowing less
about the app than they knew at the top.

## 4. Rules we can hold ourselves to

These apply to release notes, READMEs, PR descriptions, user docs and
anything an LLM drafts for a human to read. Internal design notes keep
the right to use internal vocabulary; even there, the sentence rules
help.

### Before writing

1. **Name the reader and their task.** "Someone on 1.1.0 deciding
   whether to install." If you cannot name them, you are writing to the
   record.
2. **Write the first 50 words last.** The lede is: what this is, what
   changed for you, what you need to do. If the first 50 words are
   about the schema, start again.
3. **Lead with the answer, then the reason.** Inverted pyramid, most
   important first; background after.
4. **Choose, don't inventory.** A release note is a selection, not a
   diff. Every paragraph must change what the reader knows or does.
   Delete the rest.

### Structure

5. **One section per reader question.** Release notes: Before you
   upgrade · What's new · Known limits. That is the order the reader
   asks them.
6. **Headings and bold leads are concrete noun phrases the reader
   recognises:** "Compare two races", "Workout steps from your watch".
   No slogans ("Absence is still not zero") and no internal feature
   names ("The steady measure").
7. **One point per bullet.** One bullet should fit on two lines of a
   phone screen. If it holds two changes, split it.
8. **Group by what the reader does,** not by which module changed.
9. **Show one example.** A number, a screen name, a line from the app.
   One concrete detail beats three abstractions.

### Sentences

10. **One idea per sentence.** Aim for a median under 18 words and a
    hard ceiling of about 30; fix anything over 25 unless it is a list.
11. **Subject = actor, verb = action.** "The app reads the workout
    steps" not "the workout steps are read by the decoder". People and
    screens do things; processes and measurements don't "say" or
    "answer".
12. **Old before new.** Open with something the reader already has (a
    run, the plan, the pace page), end with the new thing.
13. **Cut the nominalisation.** If a sentence has "the X reading", "the
    Y measure", "the Z amendment", rewrite it with the verb: "compare
    two races", "find a steady stretch", "amend a future session".
14. **Use "is" and "has".** Plain copulas are not a weakness. "The
    migration is safe to re-run" beats "re-running the migration
    exhibits idempotence".
15. **Prefer the concrete word.** *use* not *utilise*, *change* not
    *modification*, *you* not *the athlete*, *the app* not *the
    surface*.
16. **Drop "own" unless ownership is the point.** "The plan's columns"
    is the same fact as "the plan's own columns" and one word shorter.

### Process and review

17. **Draft in the reader's question.** Have the model write the
    reader's questions first ("Will my data survive? What is new? What
    can't it do yet?"), then answer them. This stops it summarising the
    PR.
18. **Ban source-mirroring.** The model may not use an internal term
    unless the reader already knows it from the app. Make a short list
    for each document of terms that must appear on screen or in a
    glossary, and grep for the rest.
19. **Cut 30% on the second pass.** LLM drafts run 20–40% long. Delete
    sentences that only restate the heading.
20. **Read it aloud once.** Any place you run out of breath, any place
    you'd say "wait, what's the X", is a regression waiting to happen.
21. **Check the scan test.** Read only the headings and the first four
    words of each bullet. If that doesn't tell the story, the anchors
    are in the wrong place.

### AI drafting contract (paste into the task)

> Write for a reader who uses this app and has not read the source or
> the design notes. They will skim for 30 seconds and read only the
> headings and the first words of each bullet. Open with what they need
> to know and do. Use second person. Use one idea per sentence, subject
> before verb, old information before new. Name screens, buttons, files
> and numbers. Do not use internal names for features unless they
> appear in the app. Do not use "the athlete", "the core", "the store",
> "the surface", "own", negative parallelism, or three-item lists that
> are not real lists. If a fact does not change what the reader knows
> or does, leave it out.

### Review checklist

- [ ] The first 50 words answer: what is this, what changes for me, is
      my data safe?
- [ ] Every heading and bold lead is concrete and scannable.
- [ ] No sentence over 30 words; median around 15–18.
- [ ] No sentence starts with an internal term the reader doesn't know.
- [ ] The reader appears as "you", not "the athlete".
- [ ] No "own", no slogan headings, no "not X, but Y".
- [ ] One example or screen name per section.
- [ ] Cutting 30% would lose no information the reader needs.
- [ ] Read the first four words of each bullet only: does the story
      appear?

A mechanical version of the checklist (sentence length, banned terms,
bullet length) would fit beside the existing voice lint in
`scripts/gate.sh` if we want the rule enforced rather than suggested.

## 5. The v2.0.0 notes, rewritten

Same facts, reader's order, roughly 700 words against 1,103.

---

# Stride 2.0.0

The Android release of the current Stride build. The phone and the
desktop run the same app, the same Rust core and the same router.

It keeps package `app.stride.running` and the same signing certificate
as earlier releases, so it installs over 1.1.0 and keeps your runs,
health history, plans and notes.

**Back up important history before upgrading.** Install over the
existing app; do not uninstall to work around an upgrade error, because
uninstalling removes local history. The
[v1.1.0 notes](https://github.com/caprion/stride/blob/v2.0.0/docs/release-notes-v1.1.0.md)
describe the previous release.

## Before you upgrade

- **Your data stays.** The database upgrades itself to version 11 when
  the app opens. Each step runs in its own transaction, so opening the
  app again changes nothing.
- **Nothing is deleted or re-downloaded.** Runs, health history, plans,
  notes and the sync cursor stay where they are.
- **Your data stays on the phone.** The database is encrypted on the
  device. The Garmin key is unwrapped for a sync and dropped again, and
  the app talks to no server. The only things that leave the phone are
  exports you choose to save and the optional Street map's tile
  requests.
- **A race is still set on the desktop.** The phone has no screen for
  it yet.

## What's new

- **What kind of run it was.** Stride now classifies each run as easy,
  long, quality or race. A run counts as a race only if you declared it;
  a fast run is shown as a fast easy or long run. Each label includes
  the evidence it was based on.
- **Workout steps from your watch.** Stride reads the steps your watch
  recorded — reps, intervals, tempo — so each session's warm-up, main
  set and cool-down come from the file instead of being guessed from
  average pace.
- **More detail from your plan.** Plan sessions now keep their structure
  (reps, distance, recovery, target pace and strength slots) alongside
  dates, notes and week roles.
- **Week and block views.** `/plan/week` compares what you ran with what
  the plan asked for. You can open any week of the block, and each day
  has a direct link.
- **Method rules and pace pages.** Recovery week, progression, taper,
  the VO₂max workout and the quality budget now come from the method's
  data. The threshold band calculation is fixed. A Norwegian Singles
  lens and its rep table sit beside the two pace tables and the
  hard-session bands.
- **Compare two races.** Pick two of your races and see them side by
  side; when they read the same, the comparison says "the same".
- **Steady stretches.** Stride finds continuous easy stretches inside a
  run and reports the series, the comparison and the sample size.
- **Run against the plan.** Each run is compared with the session the
  plan set for that day. One named check leads the answer, and the
  commentary is written by the app, not a model.
- **Weekly checkpoint and amendments.** `/checkpoint` reviews the week
  against the plan and quotes the plan's rule word for word.
  `/checkpoint/amendment` changes future sessions of the active block
  only, checks the change against the rules, and records it in your
  words. Past days cannot be changed, and a session is never moved to
  another day.
- **Gym and plyometric work.** Plan blocks from `training.json` are
  attached to the day by id, using the schedule you stated: plyometrics
  on Monday's easy day, gym legs on Tuesday's threshold day, gym upper
  on Thursday's X day, and none in a recovery or race week.
- **Missing data stays missing.** A missing value is shown as a blank or
  named in words; the app never prints `null`.

## Known limits

- A race can only be set on the desktop.
- Workout-step rules need runs where your watch recorded steps. An
  undeclared race is never inferred.
- Amendments change future sessions only and never move a session to
  another day.
- A plan with no week roles leaves the recovery-week and taper rules
  unread; the answer says `unread` instead of guessing.
- The 80/20 base is a specification, not yet a second programme. The
  picker offers four programmes, and you hold one base at a time.
- History import is bounded and resumable: it walks back in dated
  windows toward twelve months. Missing wellness data stays missing,
  the checked coverage is shown, and the check can be run again.
- Browser tests and a signed APK do not prove the app works on a
  physical phone. Upgrade and startup on a device, background work,
  locking, map gestures and phone-to-phone recovery still need device
  checks.

---

## What to change in the repo

1. Put the rules in `CONTRIBUTING.md` (a short "Writing for humans"
   section) and point `.bb/AGENTS.md` at it, so agents read them before
   drafting notes or docs.
2. Rewrite `docs/release-notes-v2.0.0.md` with the version above. The
   live GitHub release body has to be updated separately
   (`gh release edit v2.0.0 --notes-file …`); editing the tagged file
   alone does not change what is already published.
3. Optionally add a small check beside the voice lint: sentence ceiling,
   bullet ceiling, and a banned-terms list (own, the athlete, the core,
   the store, surface, lens as a feature name). A check that fails the
   gate would make the rule stick; a rule in a doc drifts.

## Sources

- Rayner, K. (1998). Eye movements in reading and information
  processing: 20 years of research. *Psychological Bulletin*.
- Cowan, N. (2001). The magical number 4 in short-term memory.
  *Behavioral and Brain Sciences*.
- Christiansen, M. H., & Chater, N. (2016). The now-or-never
  bottleneck. *Behavioral and Brain Sciences*.
- Haviland, S. E., & Clark, H. H. (1974). What's new? Acquiring new
  information as a process in comprehension. *Journal of Verbal
  Learning and Verbal Behavior*.
- Clark, H. H., & Haviland, S. E. (1977). Comprehension and the
  given-new contract.
- Gopen, G. D., & Swan, J. A. (1990). The science of scientific
  writing. *American Scientist*.
- Williams, J. M. Style: Lessons in Clarity and Grace.
- Pinker, S. (2014). The Sense of Style.
- Kintsch, W. (1988). The role of knowledge in discourse
  comprehension. *Psychological Review*.
- McNamara, D. S., et al. (1996). Are good texts always better?
  *Cognition and Instruction*.
- Nielsen, J. (1997). How users read on the web.
  <https://www.nngroup.com/articles/how-users-read-on-the-web/>
- Nielsen, J. (2006). F-shaped pattern for reading web content.
  <https://www.nngroup.com/articles/f-shaped-pattern-reading-web-content/>
- Nielsen, J. (2008). How little do users read?
  <https://www.nngroup.com/articles/how-little-do-users-read/>
- Reinhart, A., et al. (2025). Do LLMs write like humans? Variation in
  grammatical and rhetorical styles. *PNAS* 122(8):e2422455122.
  <https://doi.org/10.1073/pnas.2422455122>
- Kobak, D., et al. (2025). Delving into LLM-assisted writing in
  biomedical publications through excess vocabulary. *Science Advances*
  11(27). <https://doi.org/10.1126/sciadv.adt3813>
- Doshi, A. R., & Hauser, O. P. (2024). Generative AI enhances
  individual creativity but reduces the collective diversity of novel
  content. *Science Advances*. <https://doi.org/10.1126/sciadv.adn5290>
- Wikipedia contributors. Signs of AI writing.
  <https://en.wikipedia.org/wiki/Signs_of_AI_writing> (accessed
  December 2026).
- Release-note practice (short sections, breaking changes first,
  upgraders first): ReadMe, *Release Notes Best Practices*;
  Product-on-Purpose, *Writing Style Library: Release Notes*.
