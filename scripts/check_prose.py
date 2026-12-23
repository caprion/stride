#!/usr/bin/env python3
"""Measure prose against the writing rules in docs/writing.md.

This is a smoke alarm, not a judge. It reports sentence lengths, bullet
lengths and a short list of terms that are signals to inspect; it cannot
tell whether the reader's question is answered. The writing loop
(`.bb/workflows/writing-loop.js`) runs it on a draft and gives the report
to the reviewer. Run it with --strict to make the mechanical limits fail.

    python3 scripts/check_prose.py FILE...
    python3 scripts/check_prose.py --json docs/release-notes-v2.0.0.md
    python3 scripts/check_prose.py --strict --audience user README.md
"""
import json
import re
import sys
from pathlib import Path

AI_WORDS = [
    "delve",
    "tapestry",
    "seamless",
    "leveraging",
    "leverage",
    "robust",
    "showcasing",
    "underscore",
    "underscores",
]
INTERNAL_TERMS = [
    "the athlete",
    "the core",
    "the store",
    "the surface",
    "the surfaces",
    "week_phase",
    "training_block",
]


def strip_markdown(text: str) -> tuple[list[str], list[str], list[str]]:
    """Return (paragraph blocks, headings, bullets) with code, links and tables removed."""
    headings = []
    bullets = []
    blocks = []
    current = []
    text = re.sub(r"^---\n.*?\n---\n", "", text, flags=re.S)
    in_code = False

    def clean(s: str) -> str:
        s = re.sub(r"!\[[^\]]*\]\([^)]*\)", " ", s)
        s = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", s)
        s = re.sub(r"https?://\S+", " ", s)
        s = re.sub(r"`[^`]*`", " ", s)
        s = re.sub(r"<[^>]+>", " ", s)
        s = re.sub(r"[*_>#]", " ", s)
        return re.sub(r"\s+", " ", s).strip()

    def flush():
        if current:
            block = clean(" ".join(current))
            if block:
                blocks.append(block)
            current.clear()

    for raw in text.splitlines():
        if raw.strip().startswith("```"):
            in_code = not in_code
            flush()
            continue
        if in_code:
            continue
        if re.match(r"^\s*#{1,6}\s+", raw):
            flush()
            headings.append(raw.strip())
            continue
        if raw.strip().startswith("|"):
            flush()
            continue
        m = re.match(r"^\s*[-*]\s+(.*)$", raw)
        if m:
            flush()
            bullets.append(m.group(1))
            block = clean(m.group(1))
            if block:
                blocks.append(block)
            continue
        if not raw.strip():
            flush()
            continue
        current.append(raw.strip())
    flush()
    return blocks, headings, bullets


def split_sentences(prose: str) -> list[str]:
    protected = prose
    for abbr in ("e.g", "i.e", "vs", "etc", "Mr", "Mrs", "Dr", "St"):
        protected = re.sub(rf"\b{abbr}\.", abbr.replace(".", "") + "&#46;", protected)
    protected = re.sub(r"(\d)\.(\d)", r"\1&#46;\2", protected)
    protected = re.sub(r"\b([A-Z])\.(?=\s+[A-Z])", r"\1&#46;", protected)
    parts = re.split(r"(?<=[.!?])\s+", protected)
    return [p.replace("&#46;", ".").strip() for p in parts if len(p.split()) > 1]


def word_count(s: str) -> int:
    return len(re.findall(r"[A-Za-z0-9][A-Za-z0-9'’.\-]*", s))


def measure(text: str) -> dict:
    blocks, headings, bullets = strip_markdown(text)
    sentences = []
    for block in blocks:
        sentences.extend(split_sentences(block))
    lengths = sorted(word_count(s) for s in sentences)
    n = len(lengths)
    mean = round(sum(lengths) / n, 1) if n else 0
    p90 = lengths[max(0, int(n * 0.9) - 1)] if n else 0
    long_sentences = [
        {"words": word_count(s), "excerpt": " ".join(s.split()[:18])}
        for s in sentences
        if word_count(s) > 25
    ]
    bullet_lengths = sorted(word_count(b) for b in bullets)
    term_hits = {}
    for term in AI_WORDS + INTERNAL_TERMS + ["own"]:
        hits = re.findall(rf"\b{re.escape(term)}\b", text, flags=re.I)
        if hits:
            term_hits[term] = len(hits)
    return {
        "words": sum(word_count(s) for s in sentences),
        "sentences": n,
        "mean_sentence_words": mean,
        "p90_sentence_words": p90,
        "max_sentence_words": max(lengths) if lengths else 0,
        "sentences_over_25": len(long_sentences),
        "longest_sentences": long_sentences[:5],
        "bullets": len(bullets),
        "max_bullet_words": max(bullet_lengths) if bullet_lengths else 0,
        "headings": len(headings),
        "term_hits": term_hits,
    }


def main(argv: list[str]) -> int:
    args = [a for a in argv[1:]]
    as_json = "--json" in args
    strict = "--strict" in args
    audience = "internal"
    rest = []
    i = 0
    while i < len(args):
        if args[i] == "--audience" and i + 1 < len(args):
            audience = args[i + 1]
            i += 2
        elif args[i] in ("--json", "--strict"):
            i += 1
        else:
            rest.append(args[i])
            i += 1
    if not rest:
        print("usage: check_prose.py [--json] [--strict] [--audience user|internal] FILE...", file=sys.stderr)
        return 2
    out = {}
    failed = False
    for name in rest:
        path = Path(name)
        if not path.exists():
            print(f"check_prose: missing file: {name}", file=sys.stderr)
            failed = True
            continue
        m = measure(path.read_text())
        m["path"] = str(path)
        out[str(path)] = m
        if strict:
            reasons = []
            if m["max_sentence_words"] > 30:
                reasons.append(f"sentence of {m['max_sentence_words']} words (limit 30)")
            if m["max_bullet_words"] > 60:
                reasons.append(f"bullet of {m['max_bullet_words']} words (limit 60)")
            if audience == "user" and m["term_hits"].get("the athlete"):
                reasons.append("user-facing text says 'the athlete'")
            if m["term_hits"].get("own", 0) > max(2, m["words"] // 500):
                reasons.append(f"'own' used {m['term_hits']['own']} times")
            ai_hits = {k: v for k, v in m["term_hits"].items() if k in AI_WORDS}
            if ai_hits:
                reasons.append("AI vocabulary: " + ", ".join(f"{k} x{v}" for k, v in ai_hits.items()))
            if reasons:
                failed = True
                m["strict_failures"] = reasons
    if as_json:
        print(json.dumps(out if len(out) > 1 else next(iter(out.values())), indent=2))
    else:
        for name, m in out.items():
            print(f"{name}: {m['words']} words, {m['sentences']} sentences, "
                  f"mean {m['mean_sentence_words']}, p90 {m['p90_sentence_words']}, "
                  f"max {m['max_sentence_words']}, >25w {m['sentences_over_25']}, "
                  f"bullets {m['bullets']} (max {m['max_bullet_words']}w)")
            if m["term_hits"]:
                print("  terms: " + ", ".join(f"{k} x{v}" for k, v in sorted(m["term_hits"].items())))
            for s in m["longest_sentences"][:3]:
                print(f"  {s['words']}w: {s['excerpt']}...")
            for r in m.get("strict_failures", []):
                print(f"  STRICT: {r}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
