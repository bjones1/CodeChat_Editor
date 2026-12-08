Project 2 submission
====================

Team name: `<filetoc>` support 1

The specification consists of the section "Filetocs" (with the related
updates to the sections it builds on) in
[server/src/processing/cache-spec.md](server/src/processing/cache-spec.md).

Draft submission
----------------

### Baisangur Yunussov

GitHub userid: baisangur1

#### Contributions

Wrote the "Filetocs" section of `cache-spec.md`, ran the LLM review rounds on it
and fixed their findings, and set up the team's fork, branch, and this
submission file.

#### Build and run test

The first `./bt build` failed because `cargo-nextest` was missing; `./bt
install` then failed on `npm install -g pnpm` (no write access to the system npm
prefix), and succeeded when rerun with `NPM_CONFIG_PREFIX=$HOME/.local`,
installing pnpm, cargo-binstall, cargo-nextest, and the other tools. After that,
`./bt build` completed: it built the Rust server and builder, generated the
TypeScript bindings, bundled the Client with esbuild, and type-checked the
VSCode extension, with only warnings (unused dependencies `test_utils` and
`tracing-subscriber`, one unreachable call). Running the standalone server with
`cargo run -- --port 8765 serve` in `extensions/standalone` started the Actix
webserver, and a request for `/fw/fsb/<repo>/toc.md` returned HTTP 200 with the
rendered page.

#### Specification review rounds

These rounds review the "Filetocs" section as rewritten after the lecture
clarified that `<filetoc>` lists a heading's outline; three earlier rounds
reviewed a superseded design (a list of files) and are not counted here.

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 12       | Cache stores each target's heading level so non-heading refs and heading-to-paragraph edits are detected; consecutive `<filetoc>` lines unwrapped together and re-wrapped in a `<p>` on dehydration; ancestors, not only the parent, decide the block-placement error; gather re-hydration skips errors; outdating scope and TODOs stated accurately; missing code locations added |
| 2     | 9        | Positive block-placement rule (no phrasing-only ancestor) and re-wrapping only of rendered lists, so saving never inserts a `<p>` inside inline markup; outlines built from a flat heading list after the walk; `<filetoc>` dependents kept in a separate set so heading edits don't re-render plain `<xref>`s; layer 5 and fragment sections updated; `toc.md` usage, first-save normalization, and tests stated |
| 3     | 12       | Separate `<filetoc>` dependents dropped in favor of the existing set, removing contradictions with the rest of `cache-spec.md`; unwrapped paragraphs become a marked `<div>` so dehydration restores them exactly; outline keeps ids as written and the reading of id states is stated honestly; walk order, per-position outlines, and a TinyMCE test added |
| 4     | 11       | Marker class added to the ammonia allowlist so the `<p>` round trip survives `minify`; TinyMCE fallback changed to `valid_children` with a broader Client test; phrasing-ancestor rule made explicit; layer 2 now admits reading listed ids' `IdState`; blank lines between `<filetoc>`s recommended; empty and `*` ids and in-file duplicates defined |
| 5     | 5        | `remove_tinymce_data` change restored so `compare_html` doesn't re-translate every save; headings in sectioning roots excluded from outlines; paragraph conversion skips `<xref>` content; shared-dependents TODO given a measurable condition; inline-declaration suggestion struck as contradicting round 4 |
| 6     | 11       | Paragraph `<div>` made non-editable like its `cc-gather-items` precedent; hard breaks and comments defined; headings in any container simply count (reverting round 5's sectioning-root exclusion, whose rationale is outdated); gather re-hydration detects a list by its `<ul>` child; Cross-references cleaning mentions `<filetoc>`; TODOs widened; findings contradicting rounds 4–5 struck |
| 7     | 6        | Heading inner HTML captured when the walk visits it, so math isn't hydrated twice; duplicate-id TODO no longer proposes an unworkable remedy; wording and wrapping fixed; findings repeating rejected TinyMCE and phrasing-rule alternatives, and opinions on the open questions, struck |

#### Last specification review

Prompting Claude Opus 5.5, running as a Claude Code subagent with a fresh
context for each round, with

> Review the section named "Filetocs" in server/src/processing/cache-spec.md,
> writing findings to review.md.

(preceded only by a line naming the working directory and asking it not to
modify any other file or commit) produced the following output; strikethrough
indicates LLM output that I deemed incorrect or irrelevant. Findings 2 and 3
repeat alternatives rejected in rounds 4-6 (an inline TinyMCE declaration, an
explicit allowlist of parents), so successive reviews contradicted each other;
finding 4 describes a hazard the existing `cc-gather-items` precedent already
accepts; finding 6 gives opinions on questions left for the instructor; the
struck nits concern implementation details beyond a draft specification.

> **Review: "Filetocs" section of `server/src/processing/cache-spec.md`**
>
> Scope: lines 226-455 (the `Filetocs` section), plus the parts of the cross-reference, gather, layering, and HTML-cleaning sections that mention `<filetoc>`. I checked the claims against `processing.rs`, `processing/cache.rs`, `translation.rs`, and `client/src/tinymce-config.mts`. Findings are ordered by severity.
>
> **Medium**
>
> **1. When a listed heading's inner HTML is captured is underspecified, and the obvious reading double-hydrates math**
>
> `The outline` says each entry's content is the heading's inner HTML "taken before cache hydration, cleaned ..., then hydrated for math". `Where to make changes` says the walk collects "every heading ... in a flat list", and that `hydrate_dom` builds the outlines from that list *after the walk*.
>
> Math hydration isn't cache hydration. It runs inside the same walk: `hydrating_walk_node` calls `hydrate_child` on each child before recursing into it. `TargetFact::inner_html` is correct only because it is serialized at visit time, before the heading's descendants are hydrated (see the comment "captured before any hydration of descendants"). Suppose the flat list keeps heading *nodes* and serializes them after the walk, which is the natural reading of "builds ... from that list" after the walk. Then the stored HTML already holds hydrated math (`\(x^2\)` inside a span). `CLEAN_LINK_CONTENT_HTML` strips `mceNonEditable`/`contenteditable`, but it keeps `math math-inline` and the delimiter text. Render-time math hydration (`replace_math_node`) then adds `\(`/`\)` again. The example in the spec (`## Using $x^2$`) would hit this bug.
>
> Suggested fix: say that the flat list records each heading's level, id as written, and cleaned inner HTML *when the walk visits the heading*, as `TargetFact::inner_html` does. Also change "before cache hydration" to "before any hydration" here, matching the code comment.
>
> ~~**2. The TinyMCE default (block `filetoc`) conflicts with the error placements the spec deliberately keeps**~~
>
> ~~`Where to make changes` declares `filetoc` without `~`, which makes it a block element. The reason given is that an inline `filetoc` "would make the list itself invalid". However, the spec keeps a `<filetoc>` inside a `<p>` and inside inline markup in the error state (`Block placement`, bullet 2), and the mandatory Client test exercises exactly those cases. A block custom element inside `<p>`/`<em>`/`<span>` is invalid under TinyMCE's schema, so TinyMCE will most likely split the parent on load. That changes the saved structure, and `compare_html` then triggers re-translation on every save. The fallback (`valid_children` to allow `filetoc` in "those parents") would have to list `p` plus every phrasing element that might hold one.~~
>
> ~~The other choice needs one rule and fits every placement: `~filetoc` (inline, like `xref`) plus `valid_children: "+filetoc[ul]"`. An inline element is valid in a `<p>`, in inline markup, in the `cc-filetoc-paragraph` `<div>`, and in a tight `<li>`. Only its `<ul>` child needs the schema override. Recommendation: make this the primary plan, or at least list both options and let the Client test decide between them, without presetting the block declaration.~~
>
> **Low**
>
> ~~**3. The phrasing-ancestor rule is imprecise in both directions**~~
>
> ~~`Block placement`, bullet 2: "none of its ancestors accepts only phrasing content ... including those with a transparent content model such as `<a>`".~~
>
> * ~~**Over-excludes.** `<ins>`, `<del>`, `<map>`, `<slot>`, and `<noscript>` are in the phrasing list but are transparent. Inside a flow parent, `<del><ul>` is valid HTML, so a `<filetoc>` there would be refused for no reason. `<a>` is invalid for a different reason: the generated `<a>` links would nest inside an `<a>` (interactive content), and the parser's adoption agency algorithm breaks them apart. The spec should say that, not attribute it to the transparent content model.~~
> * ~~**Under-specifies.** Some parents aren't phrasing-only but still forbid a list child: a `<filetoc>` directly inside `<ul>`/`<ol>`/`<menu>` (outside an `<li>`), `<dl>`, `<hgroup>`, `<select>`, `<ruby>`, and `<summary>`. A `<summary>` accepts phrasing content "optionally intermixed with heading content", so it's debatable whether it "accepts only phrasing content". TinyMCE may restructure any of these, too.~~
>
> ~~Suggestion: replace the rule with an explicit allowlist of parents for which a list is rendered: the `cc-filetoc-paragraph` `<div>`, `<li>`, `<body>`/root, `<div>`, `<blockquote>`, `<section>`-like flow containers, `<td>`/`<th>`, `<details>`, `<dd>`, and `<figure>`. Everything else gets the error, and the `<a>` ancestor case is stated separately. That is simpler to implement, it can be checked against the HTML spec once, and it doesn't depend on transparent content-model semantics.~~
>
> ~~**4. A hand-written `<div class="cc-filetoc-paragraph">` is rewritten on save**~~
>
> ~~Dehydration keys on the class: every `cc-filetoc-paragraph` `<div>` becomes a `<p>`, and `AMMONIA_OPTIONS` now lets that class through from source. A user who writes such a `<div>` in source, perhaps by pasting hydrated HTML or by copying from a gather list, gets it silently turned into a `<p>`. If the `<div>` holds block content, the result is invalid HTML. `cc-gather-items` has the same hazard, but there the generated `<div>` is only *removed*. Here the tag is *renamed*, which is more surprising. Options: have hydration strip `cc-filetoc-paragraph` from source `<div>`s before converting `<p>`s, or document this as accepted, as the spec does for `cc-gather-items`.~~
>
> **5. The suggested remedy in the "listed id becomes a duplicate" TODO is harder than it reads**
>
> `Cache`, bullet 4 proposes making "each listed id a dependent as well". The filetoc file's dependents are linked in its own `commit_file`, which runs before the filetoc is patched. The listed ids are known only after `hydrate_dom` reads the `ref` heading's outline from the cache, which happens after that commit. Adding them requires either a second linking step during patching, which would mutate the cache from hydration, against the "determined by commits alone" argument in bullet 4, or a second commit. The TODO should say which is intended, or note that the remedy needs design. The same staleness also affects within-file duplicates whose second definition lies outside the outline, since the outline doesn't change in that case.
>
> ~~**6. The open questions should be closed before implementation**~~
>
> ~~Two of the three change stored data or the example:~~
>
> * ~~*First entry = the named heading.* Keep it. Without it, the motivating `toc.md` use case loses the link to each page, and the spec's example and `Target::heading` layout already assume it.~~
> * ~~*Headings without ids.* Keep them as plain text. Having the cache assign ids would silently modify user content, which the `Missing and duplicate ids` section rejects as a principle. The practical workaround deserves a sentence: the user writes `{#*}` on a Markdown heading. The spec currently says "`{#id}` in Markdown, or `id="*"`", which reads as if `id="*"` were Markdown syntax. Confirm that pulldown-cmark accepts `{#*}`, and that htmd writes the assigned id back as `{#cc-...}` on a setext heading (the wrapper uses `HeadingKind::Setext`).~~
> * ~~*Depth limit.* Deferring it is fine. Note that today's "all other attributes are stripped" rule means a `depth` written before support lands is silently dropped on the next save, so ship `depth` support and documentation together.~~
>
> **Nits**
>
> * **Line 230:** "it also links to every heading nested under it". Headings without ids are listed as plain text, not linked; "lists" is accurate.
> * ~~**Lines 235-261:** the example's prose says the `<filetoc>` is written "in any file of the project", but the hydrated output omits the `<div class="cc-filetoc-paragraph" contenteditable="false">` that a `<filetoc>` on its own Markdown line is wrapped in (per `Block placement`). Either show the wrapper, or say the example shows the `<filetoc>` alone.~~
> * **Line 272:** "Markdown ATX and setext headings are headings" adds nothing after "an `<h1>`-`<h6>` element in the file's HTML". Drop it, or phrase it as "for example, Markdown ATX and setext headings".
> * **Lines 270-272, 340-342, 396-398:** these lines weren't re-wrapped after earlier edits and break well short of 80 columns. Reflow them per the commenting guide.
> * **Dehydration (line 339 and `dehydrating_walk_node` in `Where to make changes`):** state explicitly that the restored `<p>` has no attributes, so the `class` and `contenteditable` are dropped. The current text says only "changes that `<div>` back to a `<p>`".
> * ~~**`CLEAN_FRAGMENT_HTML` (line 435):** it doesn't allow the `cc-filetoc-paragraph` class or a `<div>`'s `contenteditable`, so gathered content holds a plain `<div>`. That's harmless, since the whole gather list is non-editable and removed on dehydration. A clause saying so would stop an implementer from "fixing" it.~~
> * ~~**Gather re-hydration test (line 422):** a `<filetoc>` is detected as rendered by "child is a `<ul>`", while `hydrate_xrefs_within` detects an `<xref>` error by "a `cc-error` child". Both work. Using the same test (no `cc-error` child) for both would keep the function uniform.~~
> * ~~**`Where to make changes`:** it omits the Client test file (`client/src/CodeChatEditor-test.mts`) required by `Block placement`, bullet 4, and a user-facing documentation update.~~
> * ~~**Implementation heading:** per `AGENTS.md`, once code exists, add an `<h3 id="cc-..." data-gather="...">Implementation of Filetocs</h3>` after the section, matching the `Cross-references` and `Fragments and gather elements` sections.~~
>
> **Verified as accurate**
>
> * CommonMark type-7 reasoning: `<filetoc ref="id"></filetoc>` on its own line isn't an HTML block, so it is wrapped in a `<p>`.
> * `<p><filetoc><ul>`: the `<ul>` start tag closes the `<p>`, which pops the `<filetoc>` with it.
> * `commit_file` keeps the first definition of an id duplicated within a file, and removes `path` from the outdated set (so "a commit never outdates its own file" holds).
> * `remove_tinymce_data` / `compare_html`: `contenteditable` is currently kept only on `div`, `span`, `xref`, and `fragment`, so `filetoc` must be added as stated. The `cc-filetoc-paragraph` `<div>` is already covered.
> * `AMMONIA_OPTIONS` currently lacks `filetoc` and the new `div` class, so `minify` would strip them as stated.
> * `hoist_fragment_content` runs before `assign_auto_ids` and the walk, so the proposed ordering (hoist, then convert `<p>`s, then walk) is consistent.
> * Layering and termination: the outline holds only pre-hydration heading HTML. Filetoc lists aren't headings and gather lists aren't walked, so mutual or self-referencing `<filetoc>`s converge.

### Maria Belyavskaya

GitHub userid: m4yb3konig

#### Contributions

Reviewed and refined the Block placement subsection of the Filetocs spec
(Markdown paragraphs, TinyMCE, and the save round trip) over 3 LLM review
rounds.

#### Build and run test

`./bt install` first failed because npm had no permission to install pnpm in
the system prefix, and the user-prefix retry then reached pnpm but failed after
pnpm's postinstall scripts were blocked. I configured pnpm scripts for the local
npm user and reinstalled pnpm, after which `./bt install` completed dependency
installation until `rsync` was missing. `./bt build` was attempted from the
repository root, but Cargo repeatedly timed out while fetching the
`bjones1/htmd` and `bjones1/minify-html` git dependencies. The standalone
server could not be started or tested for the same network timeout while Cargo
retried fetching `bjones1/minify-html`.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 3        | Checked Block placement against the findings and kept it unchanged: none concerned it (they covered listed-id staleness, outline cleaning, and HTML content models in general). |
| 2     | 2        | Found that a user-authored `<div class="cc-filetoc-paragraph">` would be turned into a `<p>` on save, and left the fix to a team design decision; the other finding (invalid heading ids in the cache) was outside Block placement. |
| 3     | 3        | Kept Block placement unchanged, as its findings concerned the missing implementation, duplicate-id staleness, and how a missing or empty `ref` dehydrates (in Details). |

#### Last specification review

Prompting MAI Code 2 Flash, high effort with

> Review the section named "Filetocs" in server/src/processing/cache-spec.md,
> writing findings to review.md.

produced the following output; strikethrough indicates LLM output that I deemed
incorrect or irrelevant. Findings 1 and 2 concern implementation or cache
behavior outside my owned Block placement subsection, and finding 3 concerns
missing and empty `ref` behavior in the Details subsection rather than block
placement.

> **Review findings**
>
> ~~* **High — Filetocs are not implemented in the codebase.** The
> `Filetocs` section specifies cache data, hydration/dehydration walks,
> block-placement handling, TinyMCE configuration, and tests
> (`server/src/processing/cache-spec.md:405-445`), but `server/src`,
> `client/src/tinymce-config.mts`, and their tests contain no `filetoc`
> element support. In particular, `AMMONIA_OPTIONS` has no `filetoc`
> tag or `cc-filetoc-paragraph` class, `Target`/`TargetFact` have no
> heading-outline state, and TinyMCE's custom elements do not include
> `filetoc`. The feature therefore cannot provide the behavior specified
> by this section.~~
>
> ~~* **High — Duplicate-ID changes leave existing Filetocs stale.** The
> cache section says `<filetoc>` output also depends on each listed id's
> `IdState` (`cache-spec.md:391-397`), but it explicitly leaves duplicate
> additions/removals unresolved with a TODO. Creating or removing a
> duplicate changes whether an entry should be linked or replaced by a
> duplicate-ID error even when the defining heading's outline itself is
> unchanged. This is a user-visible caching bug, not an optional
> enhancement.~~
>
> ~~* **Medium — Missing-`ref` dehydration is contradictory.** The section
> says dehydration restores the `filetoc`'s `ref` if present
> (`cache-spec.md:263-264`), while the Details paragraph later says every
> missing/empty/invalid reference is dehydrated back to
> `<filetoc ref="id"></filetoc>` (`cache-spec.md:311-314`). It is unclear
> whether `missing` means an empty attribute, and the latter wording would
> invent an `id` value. The dehydration rule should explicitly state
> that a missing ref remains missing and that an empty ref remains empty.~~

### Arsen Alimzhan

GitHub userid: alimzhan1709-droid

#### Contributions

Reviewed and refined the Cache subsection of the Filetocs spec (outline
storage, dependencies, and stale duplicate-id entries) and reviewed its Open
questions over 7 LLM review rounds.

#### Build and run test

On macOS (arm64), Rust was already installed but Node.js was missing, so I
installed Node.js 26.14.0 and then ran the dependency steps of `./bt install` by
hand: pnpm, `pnpm install` for the Client and the VS Code extension, the TinyMCE
patch and MathJax copy, and `cargo install cargo-nextest`. `./bt build` then
succeeded. `cargo run -- --port 8765 serve` in `extensions/standalone` started
the server, and requesting the repository's `toc.md` returned HTTP 200.
`cargo nextest run --workspace --no-fail-fast` passed 220 tests, failed 1
(`overall_1::test_client_updates`, a browser test which didn't find
`input.cm-textfield`), and skipped 6.

#### Specification review rounds

Between rounds 3 and 4, the duplicate-id TODO was resolved by making a file a
dependent of the ids its `<filetoc>`s list, and the open questions were
answered. Rounds 1-5 reviewed the whole Filetocs section; from round 6 the
prompt names only the Cache subsection, since the assignment asks for a review
of one's own section only.

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 3        | Corrected the reason given in the duplicate-id TODO: `commit_file` could link the listed ids. |
| 2     | 9        | Noted that a listed id's duplicate state also leaves gathered copies stale. |
| 3     | 6        | Said precisely when a stale duplicate-id entry is refreshed. |
| 4     | 15       | Rewrapped two paragraphs which the listed-id dependency edit left over 80 columns; the other findings were outside the Cache subsection, already covered, or incorrect. |
| 5     | 18       | No change: the only Cache finding (what re-renders a `<filetoc>` when another file's headings change) is answered by the Cache subsection and the layer list, which the reviewer didn't read. |
| 6     | 6        | Said that `FileEntry` also remembers `<filetoc>` refs, and that whether a listed id is invalid depends on the id, not its `IdState`. |
| 7     | 7        | No change: every finding repeated an earlier one, contradicted round 6, or concerned text outside the Cache subsection. |

#### Last specification review

Prompting Claude Sonnet 5.5, default effort, running as a Claude Code subagent
with a fresh context, with

> Review the "Cache" subsection of the section named "Filetocs" in
> server/src/processing/cache-spec.md, writing findings to review.md.

(preceded only by a line naming the working directory, asking it not to modify
any other file or commit, and asking for the review in English) produced the
following output; strikethrough indicates LLM output that I deemed incorrect or
irrelevant. Findings 1 and 2 restate what the subsection already says (an
auto-assigned id is recorded as none; a heading edit outdates every dependent);
finding 3 concerns older text outside the Filetocs section; findings 4 and 6
contradict round 6, which questioned the re-render cost and called the "adds no
dependency" claim false; finding 5 describes a case the outline change already
covers; finding 7 is a matter of taste.

> # Review: "Cache" subsection of "Filetocs" (`server/src/processing/cache-spec.md`, lines 366-404)
>
> Scope: the four-bullet "### Cache" subsection under "Filetocs" (`cc-EjfXYS7lnm`). I read it against the rest of the Filetocs section, the "Cache design" section (`cc-P-g5o100jN`), and the current `server/src/processing/cache.rs`. The code has no `<filetoc>` support yet, so this is a spec review. I checked only that the names it cites exist (`FileEntry`, `FileFacts`, `TargetFact`, `IdEntry::dependents`, `commit_file`) and how `commit_file` handles duplicates.
>
> ## Verdict
>
> The subsection is sound and mostly consistent with the rest of the spec. I found no correctness bug. There are a few clarity gaps and one cost concern, listed below.
>
> ## Checked and consistent
>
> * Layering: `Target::heading` as a pure function of the source (layer 1) matches the layer list at line 509. Reading each listed id's `IdState` in hydration (layer 2) matches line 512.
> * Difference check: "heading data" is in the Target/gather difference list at line 549.
> * Dependents: linking the file to the `ref` and to each listed id through `IdEntry::dependents` matches the "any means" wording at line 539.
> * Duplicates: bullet 1 says only the first duplicate's outline is stored. That matches `commit_file` (`cache.rs` ~684-697), which keeps the first definition in document order but counts every definition, so the id becomes `IdState::Multiple`. A listed duplicate therefore does render as plain text plus an error, as the Outline section requires.
> * Stale links: `FileEntry` remembering refs and listed ids so the next commit can unlink them is the right fix. The old outline can no longer be recovered from the cache once it has changed.
> * Own-file listing: the "commit never outdates its own file" argument holds, because the link step runs after this file's definitions are stored.
> * Fragments: the last bullet matches layer 5 and the "Fragment content must preserve each `<filetoc>`" rule in "HTML cleaning".
>
> ## Findings
>
> 1. ~~**Wording, medium: "layer 1" is slightly loose in bullet 1.** `Target::heading` records an id as "none if ... auto-assigned in this pass". That is deterministic only because the walk treats `id="*"` as "no id", never the random value. The claim "pure function of the source" holds, but only through that rule. Suggest adding "(an `id="*"` is recorded as none)".~~
>
> 2. ~~**Clarity, medium: bullet 3 under-describes who gets outdated.** It mentions only files with an `<xref>` to an enclosing heading. A heading edit also outdates:~~
>    * ~~every file with a `<filetoc>` naming any enclosing heading, which is the intended effect;~~
>    * ~~every file listing the edited heading's id, through bullet 4.~~
>
>    ~~Suggest rewording to "each dependent of the `ref` heading or of any enclosing heading with an id", so the reader sees that the one `dependents` set carries both kinds of dependent.~~
>
> 3. ~~**Possible conflict with line 543, low.** Line 543 says "fragments also use their dependents to generate 'See x' links". Lines 180-184 and 513-521 say backlinks come from gather elements, not from `dependents`. Bullet 2 of this subsection adds `<filetoc>` files to `dependents`, including filetocs whose `ref` names a fragment (an error case; Details says the file is still a dependent). If line 543 is taken literally, such a file could be treated as a "See x" source. This is an old inconsistency that the new dependents make easier to hit. Suggest fixing line 543 to say backlinks come from gather elements only, or stating that `<filetoc>` dependents are excluded from backlink generation.~~
>
> 4. ~~**Cost, low-medium: every heading with an id stores its full outline.** Bullet 1 stores an outline on every heading `Target`, whether or not any `<filetoc>` names it. For a flat file of N headings under one `<h1>` this is O(N) for the `<h1>`. For deep nesting the total grows roughly with N times depth. Every difference check and `commit_file` clone then pays for it, and the whole outline is compared on each commit. This is probably acceptable for documentation-sized files, but the spec doesn't say so. Suggest either a one-line note accepting the cost, or storing only the flat list per file and deriving outlines on demand. The second option would keep `Target::heading` to a level only, but it would need the dependents logic rethought, so the note is the lighter fix.~~
>
> 5. ~~**Gap, low: the "listed ids" link step doesn't say what happens to `Missing` entries.** Bullet 4 links the file to "every id in that heading's current outline". Outline ids come from headings that exist, so they should not be `Missing`. They can become `Missing` later when a heading's id is removed. Line 613 removes a `Missing` entry with no dependents, and this file is a dependent until its next commit unlinks it. That is correct behaviour, but it relies on the "outline change outdates this file" step, and the spec doesn't spell out that the `Missing` transition is what triggers it. A one-sentence cross-reference to "Missing and duplicate ids" would close this.~~
>
> 6. ~~**Clarity, low: the last bullet's "adds no dependency" claim needs one more sentence.** It is true, but it works only because the fragment's file is itself a dependent of the `ref` and the listed ids (bullets 3-4), so it gets reprocessed first. This matches the "at most two steps" argument at line 530, and a reader could miss it. Suggest adding "because the fragment's own file is a dependent, as in bullets 3 and 4".~~
>
> 7. ~~**Style, trivial.** The subsection uses `FileFacts`, `FileEntry` and `TargetFact` without saying they are the `cache.rs` structs. "Where to make changes" says so later. Consider a first-use pointer, or leave as is.~~
>
> ## Recommendation
>
> * ~~Apply findings 2 and 3 (wording and the line 543 conflict).~~
> * ~~Add one-line notes for findings 1, 5 and 6.~~
> * ~~Decide on finding 4 (accept the cost, or change the design) before implementation.~~

Final submission
----------------

### Baisangur Yunussov

GitHub userid: baisangur1

#### Contributions

(Contributions)

#### Specification review rounds

(Table showing spec review rounds)

#### Last specification review

(LLM and prompt used)

(LLM output, possibly with strikethrough)

#### Implementation review rounds

(Table showing implementation review rounds)

#### Last implementation review

(LLM and prompt used)

(LLM output, possibly with strikethrough)

### Maria Belyavskaya

GitHub userid: m4yb3konig

(Same sections as Baisangur Yunussov)

### Arsen Alimzhan

GitHub userid: alimzhan1709-droid

(Same sections as Baisangur Yunussov)
