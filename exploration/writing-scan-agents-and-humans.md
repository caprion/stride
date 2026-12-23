# Writing scan: how agents write vs how humans read

Research notes gathered before changing any rules. Three questions:

1. How do expert humans actually write? (Is the hypothesis — outline,
   draft, several review rounds — supported?)
2. What does an agent do by default, and why?
3. What does the evidence say about "keep it brief, put details on
   demand"?

The first memo (`writing-for-humans.md`) covered how humans read and what
AI prose looks like at the surface. This one looks at production.

## 1. How expert humans write

### The hypothesis is half right, and the correction matters

The popular account is a pipeline: outline → draft → review. Process
research finds the same ingredients but not the pipeline.

- **Flower & Hayes (1981)**, *A Cognitive Process Theory of Writing*:
  writing is goal-directed and made of planning, translating and
  reviewing — but writers move among them recursively, and any process
  can be embedded in another. Goals change while drafting. There is no
  clean first-draft stage.
- **Sommers (1980)**, *Revision Strategies of Student Writers and
  Experienced Adult Writers*: 20 students and 20 experienced writers.
  Students revised at the word and sentence level. Experienced writers
  revised globally — reorganising, cutting, reshaping — and treated
  revision as the place where meaning is discovered, not where errors
  are fixed.
- **Bereiter & Scardamalia (1987)**: *knowledge-telling* vs
  *knowledge-transforming*. Novices retrieve content and place it in
  text. Skilled writers treat a rhetorical problem (purpose, audience,
  form) as a constraint that reorganises what they know.

So "outline, draft, review" is a fair description of the visible output,
but the mechanism that separates good writers is not having three
stages. It is:

1. **Selection and transformation**, not retrieval. The rhetorical
   problem drives what gets left out.
2. **Global revision**, not line-editing. The review pass is allowed to
   reorder, delete and restart.
3. **A concrete reader.** Sommers's experienced writers imagined one;
   King opens the door to a reader in the second draft; McPhee reads
   aloud to his wife.

### Practitioner accounts agree on the shape

| Writer | Practice | What it shows |
|---|---|---|
| **John McPhee** (*Draft No. 4*; the "structure" essay) | Types his notes, selects, writes the structure on index cards — two or three words per section — lays them out, reorders them, numbers them, then writes each section; reads the second draft aloud. | The outline is a skeleton of the argument, not prose. Structure is a separate act of selection and ordering. Reading aloud is a review instrument. |
| **William Zinsser** (*On Writing Well*) | "Rewriting is the essence of writing." Clear thinking → clear writing; clutter is the symptom of unfinished thinking; ask "what am I trying to say?" after each pass. | Clutter is not a style offence; it is an unfinished-thought offence. |
| **Stephen King** (*On Writing*) | Write the first draft with the door closed; let it sit; rewrite with the door open, with a reader in mind. "2nd Draft = 1st Draft − 10%." Two drafts and a polish. | A gap in time and a change of stance (author → reader). A fixed cut target. |
| **Ernest Hemingway** (Paris Review interview, 1958) | "I rewrote the ending to *A Farewell to Arms*, the last page of it, thirty-nine times before I was satisfied." | The number of passes is not two; "getting the words right" is the work. |
| **Anne Lamott** (*Bird by Bird*) | "Shitty first drafts" — the first draft is for discovery, not delivery. | The draft's first reader is the author. Do not confuse a discovery draft with a finished text. |
| **Joan Didion** (*Why I Write*, 1976) | "I write entirely to find out what I'm thinking." | The outline is a hypothesis; drafting changes it. Review is where the thesis gets revised, not only the sentences. |

Orwell's *Politics and the English Language* belongs on a list of style
rules (cut dead metaphors, prefer the concrete, cut words), not on a
list of process evidence.

### Confidence

High on "experts revise globally and recursively, and the review pass is
where audience and structure enter." High on "many passes, ruthless
cutting." Low on any specific stage order — writers differ, and some
discover their structure in the draft. The hypothesis should be kept as
a loop, not a pipeline.

## 2. How agents write, and why it looks like knowledge-telling

### One pass is the default; revision is a scaffold, not a habit

An autoregressive model produces text left to right, each token chosen
for local fit. Long-form coherence is a known weakness: outline-first
and reflection scaffolds improve it (Yao et al., *Plan-and-Write*,
AAAI 2019; Yang et al., *DOC*, ACL 2022; Wu et al., *SuperWriter*,
Findings of ACL 2026, whose abstract notes that current LLMs generate
long text in a single pass while human writers think, outline, write
and refine). That is the useful point: the planning-and-refining loop
is not native; it has to be part of the task.

Reasoning models can plan in a scratchpad before answering, so "the
model cannot plan" is no longer true as a blanket claim. The default
output path is still single-pass, and a scratchpad plan is often a plan
for coverage ("cover these eleven points") rather than for a reader.

### Selection pressure: preference training rewards thoroughness

- **Dubois et al. (2024)**, *Length-Controlled AlpacaEval*: LLM judges
  preferred longer outputs; the original AlpacaEval could be gamed just
  by prompting for verbosity. Their baseline's win rate moved from
  22.9% to 64.3% purely on a verbosity prompt. Correcting for length
  raised correlation with human Arena ratings from 0.94 to 0.98.
- The same paper cites the known effect in RLHF reward models: length
  is a strong correlate of reward, so models trained on human preference
  drift toward more words for the same content.
- This is what "for agents, brevity is not a virtue" means in
  mechanism terms: the agent is not the reader, and the gradient an
  instruction-tuned model was trained on points toward comprehensive,
  helpful-sounding answers. Brevity is not a default virtue in its
  objective. It has to be an explicit constraint.

### The context advantage becomes the reader's problem

- An agent can load the whole repo, and models are getting better at
  long context — though **Liu et al. (2023)**, *Lost in the Middle*,
  shows models do not use long contexts robustly: performance drops
  when the needed information sits in the middle. So "load the whole
  context" is not a free fidelity guarantee even on the agent's side.
- The asymmetry is the point. The agent's context is not the reader's
  context. The reader has ~4 chunks, scans 20–28% of words, reads
  headings and first lines, and stops once the task is answered.
- So the agent's default is exactly Bereiter & Scardamalia's
  knowledge-telling at high fidelity: it has everything, so it writes
  everything down, in the order it retrieved it. The transformation
  step — deciding what the reader needs now and what belongs in a
  detail page — has no natural force behind it.

### Self-review is weak without an external signal

- **Madaan et al. (2023)**, *Self-Refine*: generate → critique → revise
  iteratively improves outputs across several tasks with a single
  model.
- **Huang et al. (2024)**, *Large Language Models Cannot Self-Correct
  Reasoning Yet* (ICLR 2024): without external feedback, intrinsic
  self-correction does not improve reasoning and can make it worse.
- The practical reading for writing: a review loop helps when the
  critique is anchored to something outside the draft — the reader's
  questions, a checklist, a rubric, another model, an actual reader. "Review
  this and improve it" is the weak form.

### Why the v2.0.0 notes are a knowledge-telling draft

The model had read `PLAN.md`, the schema, the PRs and the tests. It
wrote a faithful, compressed inventory of what it knew, in the repo's
vocabulary. Nothing in its instructions gave it a reader whose question
was "will I lose my runs?" — so it answered the question it had:
"what did we change in the code?" That is not a model error; it is the
missing rhetorical constraint.

## 3. How humans read vs how agents write: the working contrast

| | Agent (writer) | Human (reader) |
|---|---|---|
| memory | whole context window; can hold the repo | ~4 chunks; working memory, not disk |
| time | cheap tokens; can afford many passes | 30 seconds for a release note; scans |
| default objective | cover the input; be complete and helpful | finish a task; stop at "good enough" |
| what "brief" means | losing information | removing work for the reader |
| where detail lives | in the same generated block | wherever search can find it, if named well |
| where the value is | fidelity to context | selection and ordering for a task |

The conclusion I would draw: **brevity is not the virtue — selection
plus recoverability is.** The main text makes a small number of
decisions for the reader; the full detail stays available, under names
the reader (or a search box, or a later agent) can find.

## 4. Detail on demand: what the evidence says

Four bodies of practice, one design rule each.

- **Progressive disclosure** (Nielsen): show the few things most users
  need first; put the rest behind one clearly labelled secondary level.
  Two things must be right: the split between primary and secondary,
  and that the route to the secondary level is obvious. Nielsen also
  warns that more than two levels has low usability. "Details on search"
  must not become "five links deep."
- **Information scent** (information-foraging theory; Pirolli & Card;
  Budiu/NN/g): a reader decides what to click from the label and the
  surrounding context. Jargon and internal names have low scent — they
  are invisible to the reader searching for a screen name or a task.
  This cuts against moving detail away under an internal name like
  `the compression reading`. The link must say what is behind it in the
  reader's words.
- **Every Page is Page One** (Mark Baker, 2013): readers arrive from
  search mid-task. A page must work as the first page: state its
  context, prerequisites and scope, and link to what it assumes. A
  detail page that starts "as described above" fails the reader who
  landed on it from search.
- **Diátaxis** (Procida): documentation has four postures — tutorial,
  how-to, reference, explanation — and one page should not mix them.
  Release notes currently try to be reference (what changed), how-to
  (how to upgrade) and explanation (why the schema moved) in one
  bullet. Split by posture.
- **Google developer documentation style guide**, for the sentence-level
  version of the same advice: write for scanning, put important
  information first, put actions before explanations, under 26
  words a sentence. (Our own measure: 16 of 65 sentences over 25
  words.)

One caution from the same reading: detail on demand only works if the
detail has an entry point in the reader's vocabulary. Search matches
the words a reader types ("workout steps", "backup", "missing data"),
not the words we use internally (`training_block`, `measure engine`,
`shape`). Moving a fact to a detail page under an internal name
effectively deletes it.

## 5. What this suggests, held as a hypothesis

Not baked into rules yet.

**H1. The unit of care is the selection, not the length.** The first
screen answers the deciding question (for release notes: what changed
for me, is my data safe, what do I do). Everything else is detail.

**H2. Expert process is a loop with roles, not a pipeline.** Sketch
structure (McPhee's cards) → discovery draft → global restructure →
cut for the reader (King's −10%, Zinsser's clutter) → read as a reader
(away from the draft, aloud, with a checklist). The roles could be
played by the same agent in separate passes, or by a separate critic
with a reader rubric; the evidence says self-review is weak without an
external anchor.

**H3. The agent's superpower is context; the agent's job is to spend it
on selection, not to display it.** Use the full context to be accurate
and to decide what to leave out. Put the residue in a findable place,
named in the reader's terms, with a one-step route from the main text.

**H4. "Detail on demand" needs a medium and a budget.** For a release
note the medium is probably: main text (one screen) → docs page per
feature or `docs/release-notes-vX` detail → the code and PRs. Two
levels, not five. Facts that change the decision (data safety, known
limits, upgrade steps) stay on the main text even if they are details.

**H5. The measure of success is the reader's decision, not the
document's completeness.** Test it: show the page to someone and ask
them to decide whether to install, or to find "does upgrading keep my
plans?" Time them. A checklist of AI tells would not have caught this
failure; a reader task will.

## Open questions to settle before baking

1. Do we want a loop of separate agent passes with a fixed brief, or a
   single prompt with a hard reader contract? The research supports a
   loop, but the cost of a per-document scaffolding has to be worth it.
2. Where does detail live for this repo: GitHub release body + a long
   `docs/` page, or release body + existing docs sections? The
   "Every Page is Page One" rule means whichever page we point at must
   stand alone.
3. Do we enforce any of this in `gate.sh` (word/sentence/banned-term
   checks), or keep it a review rule? A lint catches the mechanical
   failures (27-word sentences, "own", "the athlete"); it cannot catch a
   wrong reader model.
4. Do we let agents draft in internal vocabulary when the audience is
   agents (e.g. `AGENTS.md`, design notes)? Probably yes: the
   "reader" there can load context. The rules should be audience-scoped,
   not global bans.

## Sources

- Flower, L., & Hayes, J. R. (1981). A cognitive process theory of
  writing. *College Composition and Communication*, 32(4), 365–387.
- Sommers, N. (1980). Revision strategies of student writers and
  experienced adult writers. *College Composition and Communication*,
  31(4), 378–388.
- Bereiter, C., & Scardamalia, M. (1987). *The Psychology of Written
  Composition*.
- McPhee, J. (2017). *Draft No. 4: On the Writing Process*; the
  "structure" method as described in J. L. Howarth's introduction to
  *The John McPhee Reader* (1982) and in McPhee's interviews.
- King, S. (2000). *On Writing: A Memoir of the Craft*
  ("2nd Draft = 1st Draft − 10%"; door closed / door open).
- Zinsser, W. (1976). *On Writing Well*.
- Hemingway, E. (1958). Interview with George Plimpton, *The Paris
  Review*.
- Lamott, A. (1994). *Bird by Bird*.
- Didion, J. (1976). *Why I Write*.
- Dubois, Y., Galambosi, B., Liang, P., & Hashimoto, T. B. (2024).
  Length-controlled AlpacaEval: a simple way to debias automatic
  evaluators. <https://arxiv.org/abs/2404.04475>
- Liu, N. F., et al. (2023). Lost in the middle: how language models use
  long contexts. <https://arxiv.org/abs/2307.03172>
- Madaan, A., et al. (2023). Self-Refine: iterative refinement with
  self-feedback. NeurIPS 2023.
- Huang, J., et al. (2024). Large language models cannot self-correct
  reasoning yet. ICLR 2024. <https://arxiv.org/abs/2310.01798>
- Yao, L., et al. (2019). Plan-and-Write: towards better automatic
  storytelling. AAAI.
- Yang, K., et al. (2022). DOC: improving long story coherence with
  detailed outline control. ACL.
- Wu, Y., et al. (2026). SuperWriter: reflection-driven long-form
  generation with large language models. Findings of ACL 2026.
  <https://aclanthology.org/2026.findings-acl.428/>
- Nielsen, J. Progressive disclosure.
  <https://www.nngroup.com/articles/progressive-disclosure/>
- Budiu, R. (2020). Information scent: how users decide where to go
  next. <https://www.nngroup.com/articles/information-scent/>
- Baker, M. (2013). *Every Page is Page One: Topic-Based Writing for
  Technical Communication and the Web*.
- Procida, D. Diátaxis. <https://diataxis.fr/>
- Google developer documentation style guide: write accessible
  documentation. <https://developers.google.com/style/accessibility>
