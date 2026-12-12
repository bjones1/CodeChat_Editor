Filetoc specification reviews
=============================

Each round prompted an LLM with `Review the section named "Filetoc" in server/src/processing/cache-spec.md`. Strikethrough indicates LLM output that I deemed incorrect or irrelevant. The LLM did not edit the specification in the same step as the review.

Round 1 used Grok 4.6. Round 2 used Grok 4.6. Final rounds F1-F2 used Claude Sonnet 4.6. Rounds 3–5 used Grok 4.7.

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 4        | Clean TOC labels like Target inner HTML (strip nested filetoc/fragment/xref); specify parent/child nesting by heading number; mention filetoc in cache layers, dependents, and HTML cleaning |
| 2     | 4        | Tree bound uses every h1–h6 (id or not); omitted headings are not list items but still end the tree; cache stores all headings, not only Targets; mention filetocs in “Links in hydrated content” |
| 3     | 4        | Same href form as xref (including `#id` in the same file); error keeps `ref` and dehydration still restores the empty tag; a filetoc in the defining file is outdated only on layer-1 heading data |
| 4     | 3        | Empty `ref` is an error; a gather heading is one TOC entry whose label is inner HTML, not the fragment list; drop the empty Implementation heading |
| 5     | 1        | Non-goals sentence points at the literate heading added when the tag is coded |
| F1    | 3        | Example 1 shows source heading explicitly; HeadingEntry::id says None; dependency bullet says the `ref` id |
| F2    | 0        | No actionable findings |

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

Final Round F1 (Alinur, final submission)
------------------------------------------

Model: **Claude Sonnet 4.6**. Prompt: `Review the section named "Filetoc" in server/src/processing/cache-spec.md`.

Numbered findings:

1. Example 1 showed <filetoc ref="sec"> without showing what heading defines sec, leaving the source context implicit. **Applied:** example description now reads "when sec is defined as <h2 id="sec">Section title</h2>".

2. HeadingEntry::id described as "absent otherwise" — imprecise for a Rust field that is Option<String>. **Applied:** changed to "None otherwise".

3. Dependency bullet used bare "id" ("is a dependent of the `ref` id"), which could be confused with the HTML id attribute rather than the value of the `ref` attribute. **Applied:** changed to "is a dependent of the `ref` id".

~~4. Nesting bullet "closes that ancestor's nested list before being placed" is ambiguous.~~ The example immediately below clarifies this; the wording is acceptable.

~~5. Non-goal placeholder "literate implementation heading added when coded" should now be replaced with an <xref>.~~ Requires running CodeChat Editor to auto-assign fragment ids; acceptable as-is.

Final Round F2 (Alinur, final submission)
------------------------------------------

Model: **Claude Sonnet 4.6**. Prompt: `Review the section named "Filetoc" in server/src/processing/cache-spec.md`.

Numbered findings:

~~1. Nesting prose still says "closes that ancestor's nested list before being placed" which could imply placement outside everything.~~ The adjacent example (<h1> -> <h3> -> <h2>) makes the behaviour unambiguous; no change needed.

~~2. "all layer 1" in the HeadingEntry paragraph is unexplained for a first-time reader of this section.~~ The phrase is used consistently across the full spec; acceptable.

~~3. The non-goal note about literate heading still present.~~ Intentional; requires CodeChat Editor to generate fragment ids.

No actionable findings. Section is consistent with Jones' five Dec 10 comments.

Implementation review rounds (Yerassyl)
========================================

Each round used prompt: ``Review the <filetoc> implementation against the Filetoc section in server/src/processing/cache-spec.md``.

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| I-1   | 1        | Added `filetoc` to `hoist_fragment_content` so user-authored content inside `<filetoc>` survives a first save, matching the spec bullet "any content is moved after the closing tag" |
| I-2   | 0        | No actionable findings; all aspects of the implementation match the spec |

Implementation Round I-1 (Yerassyl, final submission)
------------------------------------------------------

Model: **Claude Sonnet 4.6**. Prompt: ``Review the <filetoc> implementation against the Filetoc section in server/src/processing/cache-spec.md``.

Numbered findings:

1. The spec says "No content is allowed inside `<filetoc>`. Any content is moved after the closing tag, as with `<fragment>`." `hoist_fragment_content` handled `fragment` but not `filetoc`. If a file already contained `<filetoc ref="x">old content</filetoc>`, the first hydration would overwrite the old content instead of moving it. **Applied:** added `filetoc` to the `matches!` arm in `hoist_fragment_content`.

~~2. `walk_skips_descendants` did not include `is_filetoc_list_ul`.~~ Already included after checking the implementation.

~~3. Duplicate `<filetoc ref="x">` entries could register the same dep id twice via `register_filetoc_tree_deps`.~~ This is harmless since `dependents` is a `HashSet`; inserting the same path twice is a no-op.

~~4. `hydrate_filetoc` should handle the case where `source_path == path` (filetoc references a heading in its own file).~~ `relative_url` already returns `#id` for same-file references, which is correct.

Implementation Round I-2 (Yerassyl, final submission)
------------------------------------------------------

Model: **Claude Sonnet 4.6**. Prompt: ``Review the <filetoc> implementation against the Filetoc section in server/src/processing/cache-spec.md``.

Numbered findings:

~~1. `FileFacts` new fields `headings` and `filetocs` might not have `Default` implementations.~~ `FileFacts` has `#[derive(Default)]` and both fields are `Vec`, which implement `Default` as empty vec. No change needed.

~~2. The `cc-filetoc-list` class is not in `AMMONIA_OPTIONS`' second builder (used by `CLEAN_LINK_CONTENT_HTML`).~~ Filetoc lists are server-generated and never pass through Ammonia cleaning. No change needed.

~~3. Heading entries inside a hydrated filetoc list could be re-collected on the next hydration pass.~~ `walk_skips_descendants` returns `true` for `<filetoc>` and `is_filetoc_list_ul`, so the hydrating walk never recurses into either. No change needed.

No actionable findings. Implementation is consistent with the spec.

Implementation review round K-1 (Kurmanbek, final submission)
--------------------------------------------------------------

Model: **Claude Sonnet 4.6**. Prompt: ``Review the <filetoc> implementation against the Filetoc section in server/src/processing/cache-spec.md``.

Checked every spec bullet against the implementation in `server/src/processing.rs` and `server/src/processing/cache.rs`:

- ``ref`` is the only kept attribute: ``attrs.retain(|a| a.name.local == "ref")`` ✓
- Content moved after closing tag: ``hoist_fragment_content`` handles ``filetoc`` ✓
- ``ref`` must name an ``h1``–``h6`` Target: ``hydrate_filetoc`` checks ``heading_level`` ✓
- Tree boundary: ``take_while(|h| h.level > ref_level)`` ✓
- All headings in list, plain text for no-id: implemented ✓
- Stack-based nesting with skipped-level handling: stack pops while ``stack.last().level >= entry.level`` ✓
- Link text from cleaned inner_html: ``CLEAN_LINK_CONTENT_HTML.clean(inner_html)`` at collection time ✓
- All error cases (missing ref, invalid CSS id, not found, duplicate, fragment, not heading): implemented ✓
- Dehydration: removes ``contenteditable``, clears children, removes hoisted ``<ul class=cc-filetoc-list>`` ✓
- HeadingEntry sequence stored per file: ``FileEntry::headings`` ✓
- Heading-change outdates filetoc dependents: logic in ``commit_file`` ✓

~~Finding: duplicate ids in HeadingEntry could produce broken links.~~ ``hydrate_filetoc`` calls ``resolve_id`` which returns ``Multiple`` for duplicate ids and renders an error span instead of a link, so no broken links are produced. No change needed.

No actionable findings.
