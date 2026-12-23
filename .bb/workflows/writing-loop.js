export const meta = {
  name: "writing-loop",
  description: "One draft for a named reader, then a code-verified fact check",
  phases: [
    { title: "Draft", detail: "One draft from the reader contract, questions and full source" },
    { title: "Fact check", detail: "Another model reports unsupported, changed and dropped facts; code verifies every quote" },
    { title: "Repair", detail: "Optional: fix only verified unsupported or changed facts" },
  ],
};

const A = (typeof args !== "undefined" && args) || {};
const items = A.items || [];
const repairs = A.repairs === true;

const draftSchema = {
  type: "object",
  required: ["text"],
  properties: { text: { type: "string" } },
};

const checkSchema = {
  type: "object",
  required: ["unsupported", "changed", "dropped"],
  properties: {
    unsupported: {
      type: "array",
      items: {
        type: "object",
        required: ["quote", "why"],
        properties: { quote: { type: "string" }, why: { type: "string" } },
      },
    },
    changed: {
      type: "array",
      items: {
        type: "object",
        required: ["quote", "source_quote", "why"],
        properties: {
          quote: { type: "string" },
          source_quote: { type: "string" },
          why: { type: "string" },
        },
      },
    },
    dropped: {
      type: "array",
      items: {
        type: "object",
        required: ["source_quote", "why"],
        properties: { source_quote: { type: "string" }, why: { type: "string" } },
      },
    },
  },
};

function norm(s) {
  return String(s || "")
    .replace(/!\[([^\]]*)\]\([^)]*\)/g, "$1")
    .replace(/\[([^\]]*)\]\([^)]*\)/g, "$1")
    .replace(/[\u2018\u2019\u201a\u201b]/g, "'")
    .replace(/[\u201c\u201d\u201e]/g, '"')
    .replace(/[\u2013\u2014]/g, "-")
    .replace(/[`*_]/g, "")
    .replace(/\s+/g, " ")
    .trim();
}

function verifyFindings(raw, draft, source) {
  const nd = norm(draft);
  const ns = norm(source);
  const shortEnough = (q) => q.length >= 12;
  const out = { unsupported: [], changed: [], dropped: [], rejected: [] };
  const rawCounts = {
    unsupported: ((raw && raw.unsupported) || []).length,
    changed: ((raw && raw.changed) || []).length,
    dropped: ((raw && raw.dropped) || []).length,
  };

  for (const f of (raw && raw.unsupported) || []) {
    const q = norm(f && f.quote);
    if (shortEnough(q) && nd.indexOf(q) !== -1) {
      out.unsupported.push({ quote: f.quote, why: f.why || "" });
    } else {
      out.rejected.push({ kind: "unsupported", quote: f && f.quote, why: f && f.why, reason: "quote not found in draft" });
    }
  }
  for (const f of (raw && raw.changed) || []) {
    const q = norm(f && f.quote);
    const sq = norm(f && f.source_quote);
    if (shortEnough(q) && shortEnough(sq) && nd.indexOf(q) !== -1 && ns.indexOf(sq) !== -1) {
      out.changed.push({ quote: f.quote, source_quote: f.source_quote, why: f.why || "" });
    } else {
      out.rejected.push({ kind: "changed", quote: f && f.quote, source_quote: f && f.source_quote, why: f && f.why, reason: "quote or source quote not found" });
    }
  }
  for (const f of (raw && raw.dropped) || []) {
    const sq = norm(f && f.source_quote);
    if (shortEnough(sq) && ns.indexOf(sq) !== -1 && nd.indexOf(sq) === -1) {
      out.dropped.push({ source_quote: f.source_quote, why: f.why || "" });
    } else if (shortEnough(sq) && ns.indexOf(sq) !== -1 && nd.indexOf(sq) !== -1) {
      out.rejected.push({ kind: "dropped", source_quote: f && f.source_quote, why: f && f.why, reason: "quote already present in draft" });
    } else {
      out.rejected.push({ kind: "dropped", source_quote: f && f.source_quote, why: f && f.why, reason: "source quote not found in source" });
    }
  }
  return { findings: out, rawCounts: rawCounts };
}

function contractBlock(item) {
  const qs = (item.questions || []).map((q) => "- " + q).join("\n");
  return "Reader contract:\n" + item.contract + "\n\nQuestions the reader must be able to answer:\n" + qs;
}

function draftPrompt(item) {
  return (
    "Write the requested text in one pass for the reader described in the contract. Use only the source below. Do not use tools.\n\n" +
    contractBlock(item) + "\n\n" +
    "Source:\n" + item.source + "\n\n" +
    "Return the complete rewritten Markdown document in the text field. Keep exact facts, commands, routes, links and caveats; " +
    "do not add facts the source does not have; answer the reader's job first; label sections and next steps so the reader can scan."
  );
}

function checkPrompt(item, draft) {
  return (
    "You are the fact checker for this reader. Do not use any tools, do not read any files, and do not browse the repository; " +
    "everything you need is below. Return one JSON object now.\n\n" +
    contractBlock(item) + "\n\n" +
    "Source:\n" + item.source + "\n\n" +
    "Draft:\n" + draft + "\n\n" +
    "Check the draft against the sources for this reader. Report only three kinds:\n" +
    "- unsupported: a draft sentence stating a fact the sources don't support. A recommendation is fine if its stated reason comes from the sources.\n" +
    "- changed: a draft sentence that changes what a source says (a number, a condition, a limit, how certain it is).\n" +
    "- dropped: a fact or caveat in the sources that would change what this reader decides or does, and that the draft leaves out.\n" +
    "Quote exactly; a program checks every quote against the draft and the sources. Report nothing else " +
    "(no grammar, style or layout comments). Use \\\"\\\" for any field you have no finding for."
  );
}

function repairPrompt(item, draft, fixable) {
  return (
    "Fix each listed problem in the text. Change only what the problems name and keep everything else, including wording, " +
    "facts and order. Use only the source. Do not add anything to fix dropped caveats. Do not use tools.\n\n" +
    "Problems to fix:\n" + JSON.stringify(fixable, null, 2) + "\n\n" +
    "Source:\n" + item.source + "\n\n" +
    "Draft:\n" + draft + "\n\n" +
    "Return the complete repaired Markdown document in the text field."
  );
}

function finish(prev, text, repaired) {
  return {
    path: prev.item.path,
    text: text,
    repaired: !!repaired,
    warnings: prev.findings,
    rawCounts: prev.rawCounts,
  };
}

const results = await pipeline(
  items,
  (item, _prev, index) =>
    agent(draftPrompt(item), {
      provider: "pi",
      model: "minimax/MiniMax-M4",
      reasoningLevel: "medium",
      phase: "Draft",
      label: "draft:" + item.path,
      schema: draftSchema,
    }).then((r) => ({ item: item, draft: r.text })),
  (prev) =>
    agent(checkPrompt(prev.item, prev.draft), {
      provider: "pi",
      model: "minimax/MiniMax-M3.1-Flash",
      reasoningLevel: "medium",
      phase: "Fact check",
      label: "check:" + prev.item.path,
      schema: checkSchema,
    }).then((raw) => {
      const v = verifyFindings(raw, prev.draft, prev.item.source);
      return {
        item: prev.item,
        draft: prev.draft,
        findings: v.findings,
        rawCounts: v.rawCounts,
      };
    }),
  (prev) => {
    if (!repairs) return finish(prev, prev.draft, false);
    const fixable = (prev.findings.unsupported || []).concat(prev.findings.changed || []);
    if (fixable.length === 0) return finish(prev, prev.draft, false);
    return agent(repairPrompt(prev.item, prev.draft, fixable), {
      provider: "pi",
      model: "minimax/MiniMax-M4",
      reasoningLevel: "medium",
      phase: "Repair",
      label: "repair:" + prev.item.path,
      schema: draftSchema,
    }).then((r) => finish(prev, r.text, true));
  }
);

return results.filter(Boolean);
