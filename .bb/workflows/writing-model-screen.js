export const meta = {
  name: "writing-model-screen",
  description: "Screen MiniMax writer and reviewer models on the Stride 2.0.0 release note",
  phases: [
    { title: "Writer", detail: "Each candidate rewrites the release note from a fixed reader brief" },
    { title: "Reviewer", detail: "Each candidate reviews the current note for defects" },
  ],
};

const REPO = "/home/sumit/stride-v2";
const OUT = "/tmp/stride-writing-loop/screen-minimax";

const BRIEF = {
  reader: "someone on 1.1.0 deciding whether to install the Android update",
  task: "decide whether to upgrade, what is new, and what still does not work",
  posture: "release-note",
  questions: [
    "Is my data safe if I install this? Will anything be lost?",
    "What do I need to do before upgrading?",
    "What is new for me in the app?",
    "What are the known limits?",
    "Where can I find details?",
  ],
  keepInMain: [
    "install over the existing app; do not uninstall",
    "the database migrates and no history is lost or re-downloaded",
    "the data stays on the phone",
    "the headline user-visible changes and the known limits",
  ],
  moveToDetail: [
    "schema version and migration mechanics",
    "method-rule names and internal tables",
    "training.json block ids and the Block column",
  ],
  lengthBudgetWords: 650,
  doNotLose: [
    "package app.stride.running and the existing signing certificate",
    "installs over 1.1.0",
    "database moves to version 11 (week_phase, training_block)",
    "all eleven feature areas in the original",
    "the known limits list",
  ],
};

function writerPrompt(name) {
  return (
    "Model screen, writer candidate " + name + ". You are working in " + REPO + ". " +
    "Read docs/writing.md and docs/release-notes-v2.0.0.md. " +
    "Rewrite docs/release-notes-v2.0.0.md for the reader in this brief, following docs/writing.md:\n" +
    JSON.stringify(BRIEF, null, 2) + "\n\n" +
    "Preserve every fact, route, command, number and link in the original; move detail to a named section if needed, " +
    "never delete it. Do not add facts not in the original. Draft it, then cut 10-20% of padding and write the final to " +
    OUT + "/" + name + ".md with the write tool. Do not modify the tracked file. Return the staged path and a one-line note."
  );
}

function reviewerPrompt(name) {
  return (
    "Model screen, reviewer candidate " + name + ". You are working in " + REPO + ". " +
    "Read docs/writing.md and docs/release-notes-v2.0.0.md. " +
    "You are the reader's advocate for this brief:\n" + JSON.stringify(BRIEF, null, 2) + "\n\n" +
    "Review the current release note for defects. Check: does the first screen answer each reader question; " +
    "are facts, routes, commands, numbers, links and known limits preserved and correct; does it break a hard rule " +
    "(long sentences, internal jargon for a user-facing reader, 'the athlete', 'own', slogans)? " +
    "Run python3 scripts/check_prose.py --json docs/release-notes-v2.0.0.md. " +
    "Return verdict (pass or revise), specific blocking issues with exact quotes, and what is non-blocking. " +
    "Do not demand content the original never had."
  );
}

const schemaOut = {
  type: "object",
  required: ["stagedPath", "notes"],
  properties: { stagedPath: { type: "string" }, notes: { type: "string" } },
};

const schemaReview = {
  type: "object",
  required: ["verdict", "blocking", "nonBlocking", "readerAnswers"],
  properties: {
    verdict: { enum: ["pass", "revise"] },
    readerAnswers: { type: "array", items: { type: "string" } },
    blocking: { type: "array", items: { type: "string" } },
    nonBlocking: { type: "array", items: { type: "string" } },
  },
};

const writers = await parallel([
  () =>
    agent(writerPrompt("w1-m3.1-flash"), {
      provider: "pi",
      model: "minimax/MiniMax-M3.1-Flash",
      reasoningLevel: "medium",
      phase: "Writer",
      label: "writer:m3.1-flash",
      schema: schemaOut,
    }).then((r) => ({ candidate: "w1-m3.1-flash", ...r })),
  () =>
    agent(writerPrompt("w2-m4"), {
      provider: "pi",
      model: "minimax/MiniMax-M4",
      reasoningLevel: "high",
      phase: "Writer",
      label: "writer:m4",
      schema: schemaOut,
    }).then((r) => ({ candidate: "w2-m4", ...r })),
  () =>
    agent(writerPrompt("w3-m3"), {
      provider: "pi",
      model: "minimax/MiniMax-M3",
      reasoningLevel: "high",
      phase: "Writer",
      label: "writer:m3",
      schema: schemaOut,
    }).then((r) => ({ candidate: "w3-m3", ...r })),
]);

const reviewers = await parallel([
  () =>
    agent(reviewerPrompt("r1-m4"), {
      provider: "pi",
      model: "minimax/MiniMax-M4",
      reasoningLevel: "high",
      phase: "Reviewer",
      label: "reviewer:m4",
      schema: schemaReview,
    }).then((r) => ({ candidate: "r1-m4", ...r })),
  () =>
    agent(reviewerPrompt("r2-m3.1-flash"), {
      provider: "pi",
      model: "minimax/MiniMax-M3.1-Flash",
      reasoningLevel: "medium",
      phase: "Reviewer",
      label: "reviewer:m3.1-flash",
      schema: schemaReview,
    }).then((r) => ({ candidate: "r2-m3.1-flash", ...r })),
  () =>
    agent(reviewerPrompt("r3-m3"), {
      provider: "pi",
      model: "minimax/MiniMax-M3",
      reasoningLevel: "high",
      phase: "Reviewer",
      label: "reviewer:m3",
      schema: schemaReview,
    }).then((r) => ({ candidate: "r3-m3", ...r })),
]);

return { writers: writers.filter(Boolean), reviewers: reviewers.filter(Boolean) };
