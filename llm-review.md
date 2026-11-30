Filetoc specification reviews
=============================

Each round prompted an LLM with `Review the section named "Filetoc" in server/src/processing/cache-spec.md`. Strikethrough indicates LLM output that I deemed incorrect or irrelevant. The LLM did not edit the specification in the same step as the review.

Round 1 used Grok 4.6. Round 2 used Grok 4.6. Rounds 3–5 used Grok 4.7.

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 4        | Clean TOC labels like Target inner HTML (strip nested filetoc/fragment/xref); specify parent/child nesting by heading number; mention filetoc in cache layers, dependents, and HTML cleaning |
| 2     | 4        | Tree bound uses every h1–h6 (id or not); omitted headings are not list items but still end the tree; cache stores all headings, not only Targets; mention filetocs in “Links in hydrated content” |
| 3     | 4        | Same href form as xref (including `#id` in the same file); error keeps `ref` and dehydration still restores the empty tag; a filetoc in the defining file is outdated only on layer-1 heading data |
| 4     | 3        | Empty `ref` is an error; a gather heading is one TOC entry whose label is inner HTML, not the fragment list; drop the empty Implementation heading |
| 5     | 1        | Non-goals sentence points at the literate heading added when the tag is coded |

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

Round 3
-------

Model: **Grok 4.7**. Prompt: `Review the section named "Filetoc" in server/src/processing/cache-spec.md`.

Numbered findings:

1. The example always used `path/to/file#id`, so a filetoc in the same file as the heading had no URL rule. **Applied:** each `href` matches an `<xref>` from the file that contains the `<filetoc>`, including `#id` in that same file.

2. An error replaced the list but did not say whether `ref` survives or dehydration still emits the empty tag. **Applied:** keep `ref`; dehydration still restores `<filetoc ref="id"></filetoc>`.

3. A file that both defines `id` and contains `<filetoc ref="id">` could look like it outdates itself because hydration wrote the list. **Applied:** the list is not an input; outdated only when the stored heading sequence or a listed heading's pre-hydration inner HTML changed.

4. “Not a valid CSS identifier” did not name an empty `ref`. **Applied** in round 4 (empty `ref` is an error).

~~5. Give a fixed English string for every error.~~ The rest of this spec says “an error message” and does not fix the wording.

Round 4
-------

Model: **Grok 4.7**. Prompt: `Review the section named "Filetoc" in server/src/processing/cache-spec.md`.

Numbered findings:

1. `ref=""` was easy to read as “present” rather than invalid. **Applied:** missing or empty `ref` is an error.

2. An `<h1>`–`<h6>` that is also a gather element could be read as listing fragments inside the TOC. **Applied:** it is one entry; the label is the heading's inner HTML.

3. `<h3>Implementation of Filetoc</h3>` had no body and sat between Filetoc and Cross-references. **Applied:** remove it; non-goals say the literate heading is added when the tag is coded.

~~4. Hydrate filetoc from the Client's unsaved buffer.~~ The cache intro already says the Client does not update the cache until the file is written.

Round 5
-------

Model: **Grok 4.7**. Prompt: `Review the section named "Filetoc" in server/src/processing/cache-spec.md`.

Numbered findings:

1. After removing the empty implementation heading, a reader could think the tag has no later code home. **Applied:** one non-goals sentence: the literate implementation heading is added when the tag is coded.

~~2. Nest skipped non-Target headings by their level anyway.~~ They already end the tree by level and are omitted from the list; entries nest by the previous list entry.

~~3. Make `<filetoc>` a Target when it has an id.~~ It is never a Target; an `id` on it is stripped.
