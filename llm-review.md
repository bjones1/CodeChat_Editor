Filetoc specification reviews
=============================

Each round prompted an LLM with `Review the section named "Filetoc" in server/src/processing/cache-spec.md`. Strikethrough indicates LLM output that I deemed incorrect or irrelevant. The LLM did not edit the specification in the same step as the review.

Round 1 used Grok 4.6. Round 2 used Grok 4.6.

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 4        | Clean TOC labels like Target inner HTML (strip nested filetoc/fragment/xref); specify parent/child nesting by heading number; mention filetoc in cache layers, dependents, and HTML cleaning |
| 2     | 4        | Tree bound uses every h1–h6 (id or not); omitted headings are not list items but still end the tree; cache stores all headings, not only Targets; mention filetocs in “Links in hydrated content” |

Round 1
-------

Model: **Grok 4.6**. Prompt: `Review the section named "Filetoc" in server/src/processing/cache-spec.md`.

Numbered findings:

1. Link text taken “before cache hydration” still includes a `<filetoc>` that sits inside the heading it names, so labels can embed the tag. **Applied:** clean labels as Target inner HTML.

2. An `<h2>` then `<h4>` then `<h3>` had no nesting rule. **Applied:** child of the nearest previous heading with a smaller number.

3. Cache design layers and `IdEntry::dependents` still described only xref and gather. **Applied:** filetoc hydration is layer 1 only; dependents include `<filetoc ref="id">`.

4. HTML cleaning stripped fragments and unwrapped xrefs but not filetocs, so a heading copied into an xref or TOC label could keep a nested filetoc. **Applied:** strip `<filetoc>` with `<fragment>`.

~~5. Require CSS class names on the hydrated `<ul>` / `<li>`.~~ Hydrated markup is already shown; class names are an implementation choice.

Round 2
-------

Model: **Grok 4.6**. Prompt: `Review the section named "Filetoc" in server/src/processing/cache-spec.md`.

Numbered findings:

1. “Omitted from the list and from nesting” conflicted with “stop at the next `<h1>` or `<h2>`”: a same-level heading without an id would not end the tree. **Applied:** the bound uses every `<h1>`–`<h6>`; non-Targets are omitted from the list only.

2. “Links in hydrated content” listed xref, fragment, and gather as `contenteditable=false` but not filetoc, so TinyMCE link handling would be unspecified. **Applied:** include filetocs.

3. Several filetocs to one heading and a one-item list when there are no nested Targets were implied but not stated. **Applied** in the Filetoc details (round 1 text, kept).

4. The cache bullet stored only heading Targets, which cannot apply the bound that uses headings without ids. **Applied:** store every `<h1>`–`<h6>`.

~~4. Auto-assign ids to headings that lack them so every heading appears.~~ Non-goal; `id="*"` already exists for authors who want an id.

~~5. Replace the project sidebar `toc.md` with `<filetoc>`.~~ The section already says it is not the sidebar TOC.
