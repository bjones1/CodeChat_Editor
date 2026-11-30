`<filetoc>` support 2
====================

## Yerassyl Suleimenov (`y_suleimenov`, y_suleimenov@kbtu.kz)

### Contributions

Responsible for the fork `YerassylSuleimenovKbtu/CodeChat_Editor`, branch `filetoc-support-2` from `main`, and the remote the team pushes to. First commit on that branch: the Filetoc stub in `server/src/processing/cache-spec.md` (heading, goal, `<filetoc ref="id"></filetoc>`, not an `<xref>` and not a `<fragment>`). Sends the team email (Jones copied). Opens the pull request to `bjones1/CodeChat_Editor` and writes the PR description for all three.

### Build and run

See the build check under Kurmanbek Tolebayev.

### Specification review rounds

Yerassyl did not run an LLM review. Rounds 1–2 are under Alinur Kabylzhaparov. Rounds 3–5 are under Kurmanbek Tolebayev. The full log is [`llm-review.md`](llm-review.md).

### Last specification review

The last review of this draft is round 5, under Kurmanbek Tolebayev.

## Alinur Kabylzhaparov (`al_kabylzhaparov`, al_kabylzhaparov@kbtu.kz)

### Contributions

Full Filetoc section in `server/src/processing/cache-spec.md` and `llm-review.md`. LLM rounds 1 and 2 and the spec edits from them.

### Build and run

See the build check under Kurmanbek Tolebayev.

### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 4 | Clean TOC labels like Target inner HTML; nest by heading number; filetoc in cache layers, dependents, and HTML cleaning (Grok 4.6) |
| 2 | 4 | Bound uses every h1–h6; non-Targets stay out of the list but still end the tree; cache stores every heading; filetocs in “Links in hydrated content” (Grok 4.6) |

### Last specification review

Round 2. Model: **Grok 4.6**. Prompt: `Review the section named "Filetoc" in server/src/processing/cache-spec.md`.

## Kurmanbek Tolebayev (`justkurama`, ku_tolebayev@kbtu.kz)

### Contributions

LLM rounds 3–5 and the spec edits from them. Build and run check. This `submission.md`.

### Build and run

Prompt: `Verify that you can build and run the project in the current git repo.`

From `server/`: `cargo check`. Dependencies downloaded. Compile stopped because `link.exe` is not installed. The server did not start.

### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 3 | 4 | Href matches an xref, including `#id` in the same file; an error keeps `ref`; a filetoc in the defining file is outdated only from layer-1 heading data (Grok 4.7) |
| 4 | 3 | Empty `ref` is an error; a gather heading is one TOC entry (inner HTML, not the fragment list); drop the empty Implementation heading (Grok 4.7) |
| 5 | 1 | Non-goals: the literate implementation heading is added when the tag is coded (Grok 4.7) |

### Last specification review

Model: **Grok 4.7**. Prompt: `Review the section named "Filetoc" in server/src/processing/cache-spec.md` (round 5).

1. After the empty implementation heading was removed, the spec did not say where the code will live. **Applied:** one sentence in non-goals.

~~2. Nest skipped non-Target headings by their level anyway.~~ They are omitted from the list and still end the tree by level.

~~3. Make `<filetoc>` a Target when it has an id.~~ It is never a Target; an `id` on it is stripped.
