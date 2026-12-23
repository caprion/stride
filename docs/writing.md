# Writing for humans

Writing for a reader who is not the writer. The research behind these
rules is in [writing-for-humans.md](../exploration/writing-for-humans.md)
and [writing-scan-agents-and-humans.md](../exploration/writing-scan-agents-and-humans.md).

1. **Name the reader and the task first.** Say who opens the page and what
   they are trying to do. Write for that person, not for the record.
2. **Answer first.** The opening says what this is, what changes for the
   reader, and what to do next. Put facts that change the decision at the
   top.
3. **Use plain, concrete names.** Write "you" and the app's words; name the
   screen, file, button or number. Keep internal vocabulary out of
   user-facing text. Internal design notes may use the repository's words.
4. **Labelled sections and next steps matter more than word count.** A
   reader should find the answer by scanning headings and the first words
   of bullets. Short is good, scannable is better.
5. **Put detail one step away, in the reader's words.** The main text
   answers the task; deeper reference sits behind one clearly labelled
   link or in a named section below. Label it with the words a reader
   would search for, not our internal name.
6. **Never change facts to improve prose.** Preserve every route, command,
   number, link, schema field and caveat. Do not add facts the source does
   not have.
7. **One idea per sentence.** Aim for a median around 15–18 words. Fix
   sentences over 25 words unless they are lists.

## The harness

`.bb/workflows/writing-loop.js` gives a writer one pass from a 2–3 sentence
reader contract, the reader's questions and the full source. A different
model then checks the draft against the source and reports unsupported,
changed or dropped facts; code verifies every quote against the draft and
the source before the warnings are shown. Repairs are off by default and
fix only unsupported or changed facts, never omissions.

For a quick check of a file, run `python3 scripts/check_prose.py FILE`.
