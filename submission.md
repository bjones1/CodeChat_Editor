Project 2 submission
====================

Team name: `<filetoc>` support 1

The specification consists of the section "Filetocs" (with the related
updates to the sections it builds on) in
[server/src/processing/cache-spec.md](server/src/processing/cache-spec.md); its
test cases are in
[server/src/processing/cache-spec-filetoc-tests.md](server/src/processing/cache-spec-filetoc-tests.md).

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
| 1     | 12       | The cache stores each target's heading level, so a `ref` to a non-heading is detected; ancestors, not only the parent, decide where a list may be placed. |
| 2     | 9        | Outlines are built from a flat list of headings after the walk; `<filetoc>` dependents move to a set of their own. |
| 3     | 12       | The separate dependents set of round 2 is dropped again, since it contradicted the rest of `cache-spec.md`; a paragraph of `<filetoc>`s becomes a marked `<div>` so that it round-trips exactly. |
| 4     | 11       | The marker class joins the sanitizer's allowlist; layer 2 admits that hydration reads each listed id's `IdState`; empty and `*` ids are defined. |
| 5     | 5        | The `remove_tinymce_data` change is restored; headings in sectioning roots are excluded from outlines; one finding is struck for contradicting round 4. |
| 6     | 11       | The sectioning-root exclusion of round 5 is reverted; the paragraph `<div>` becomes non-editable; findings contradicting rounds 4-5 are struck. |
| 7     | 6        | Heading HTML is captured before math hydration; four of the six findings are struck, since they repeat alternatives which rounds 4-6 rejected. |
| 8     | 10       | First review of the simplified design: a heading's id is stored only when it makes a link, so a duplicate anywhere in the file re-renders the list; goal 3 no longer promises an unchanged file; a test case which contradicted the blank-content rule is fixed. Three findings are struck for reopening questions which earlier rounds settled. |
| 9     | 7        | Wording only: table 2 counts the same definitions as `IdState` (targets and fragments); a gather list removes each generated list before hydrating a `<filetoc>` afresh; sibling items share one `<ul>`; requirement 5 names the link-to-plain-text change. The reviewer found no flaw needing a design change. |

Rounds 2-3 and 5-6 each undid a change of the round before, and by round 7 most
findings contradicted earlier rounds: the reviews had stopped converging on this
design. After round 7 the team therefore simplified it, following the
instructor's spec template: the list moved to a generated sibling `<div>`, as
for a gather list, which removed the paragraph `<div>` and its placement rules;
the cache stores one list of headings per file, not an outline per target; and a
link names the file which defines its heading, which removed the dependency on
listed ids. Rounds 8 and 9 review the result.

#### Last specification review

Prompting Claude Fable 5.2, default effort, running as a Claude Code subagent
with a fresh context, with

> Review the section named "Filetocs" in server/src/processing/cache-spec.md,
> writing findings to review.md.

(preceded only by a line naming the working directory, asking it not to modify
any other file or commit, and asking for the review in English) produced the
following output for round 9; strikethrough indicates LLM output that I deemed
incorrect or irrelevant. Rounds 1-7 used Claude Opus 5.5 in the same way, and
round 8 used Claude Fable 5.2. The reviewer also read this file, and reported
that it didn't reopen the three findings struck in round 8; the context was
otherwise fresh. Finding 7 concerns a `<filetoc>` inside a gather paragraph,
which no author is expected to write; the first struck nit is incorrect, since
`headings` also stores the `ref` heading's inner HTML, and the second is a
matter of taste. All other findings were applied; none needed a design change.
Finding 4 was struck at first for the same reason as finding 7; when CodeRabbit
then showed that a hand-written `cc-filetoc-items` `<div>` would be deleted on
save, it was applied in another way: requirement 2 removes that class from every
`<div>` of the source, so a hand-written one is ordinary content which the walk
visits and dehydration keeps.

> **Review: "Filetocs" section of `server/src/processing/cache-spec.md`**
>
> Scope: lines 226-380 (the `Filetocs` section), the sentences about `<filetoc>` in the other sections (cross-references, fragments, layers, dependents, HTML cleaning, links in hydrated content), and `server/src/processing/cache-spec-filetoc-tests.md`. The code has no `<filetoc>` support yet, so this is a spec review. I checked the spec's claims against `server/src/processing.rs` (`hydrate_dom`, `hydrating_walk_node`, `walk_skips_descendants`, `xref_content`, `is_blank`, `hydrate_gathers`, `hydrate_xrefs_within`, `dehydrating_walk_node`, `remove_tinymce_data`, the three Ammonia builders), `server/src/processing/cache.rs` (`commit_file`, `IdState`, `FileEntry`, `FileFacts`) and `client/src/tinymce-config.mts`. Nothing was run.
>
> Verdict: the design is consistent with the rest of the cache spec, and I found no flaw which needs a design change. The findings below are gaps in wording which two implementers could fill differently. Line numbers refer to `cache-spec.md`.
>
> **Medium**
>
> **1. Table 2's "element" isn't the set which `IdState` counts, so a heading can be both a valid `ref` and "not a heading"**
>
> Table 2 (lines 355-358) makes an item a link when its id is "on no other element of this file", and `headings` stores the id only in that case (lines 323-326). Table 1 row 5 vs. row 6 (is the `ref` a heading?) can only be decided by finding the `ref` in `headings` by id.
>
> The cache's own duplicate test is narrower than "element": `commit_file` counts targets and fragments only. An `<xref id="guide" ref="z">` or `<filetoc id="guide" ...>` (id stripped by hydration), and an element inside an `<xref>`'s optional content or a hand-written `cc-gather-items` `<div>` (skipped by `walk_skips_descendants`), are elements with that id which the cache never sees.
>
> Example: `page.md` holds `# User guide {#guide}` and, anywhere, `<xref id="guide" ref="z"></xref>`. `IdState` of `guide` is `Single`, so `<xref ref="guide">` works. Read literally, table 2 stores no id for the heading, so `<filetoc ref="guide">` finds no heading named `guide` and shows the row 5 error.
>
> Minimal fix: in table 2, replace "element" with "`Target` or fragment of this file" (the definitions `commit_file` counts). Then `IdState::Single` guarantees that a `ref` heading has its id in `headings`.
>
> **2. How a gather list replaces a `<filetoc>`'s list isn't defined**
>
> Line 170-171 says a gather element re-hydrates "each `<filetoc>` which hydrated to a link, replacing its list", and `HTML cleaning` (lines 555-556) keeps the `<filetoc>` and its `cc-filetoc-items` `<div>` in `Fragment` content. Nothing says how a `<div>` in that content is matched to its `<filetoc>`. By requirement 2 the `<div>` is not adjacent to the `<filetoc>` (it follows the `<p>`), a `<filetoc>` with an empty outline has no `<div>`, and several `<filetoc>`s share one paragraph.
>
> Example: the fragment's content holds `<p>F(a) F(b)</p>D[a]`, because `b` had no outline when the fragment's file was rendered. `b` then gains a sub-heading. The gathering file may be rendered before the fragment's file is rescanned (it isn't a dependent of `b`). Re-hydrating `F(b)` now yields a list, and "its list" to replace doesn't exist; matching by position would replace `D[a]`.
>
> Minimal fix: state the rule as "remove every `cc-filetoc-items` `<div>` from the fragment's content, then hydrate each `<filetoc>` which holds a link per requirements 1-3". Also say in the Filetocs section why the `<div>` is kept in `Fragment` content at all (so that an outline change alters that content, which is what the layer 5 argument at lines 441-444 relies on); today a reader has to infer it.
>
> **Low**
>
> **3. Requirement 3 doesn't say that sibling items share a `<ul>`**
>
> "Each item is nested, in a `<ul>` of its own, under the nearest preceding heading" (lines 267-269) can be read as one `<ul>` per item. For `## A`, `### B`, `#### C`, `#### D` that reading gives two `<ul>`s under B. The example and the tests never show two nested siblings, so neither settles it. Suggested wording: "the items which share a parent form one `<ul>` inside that parent's `<li>`". Add a test case with two siblings at the second level.
>
> **4. The fact walk's treatment of a hand-written `cc-filetoc-items` `<div>` is given for headings only**
>
> The glossary (lines 242-243) says generated content holds no heading. Dehydration deletes every such `<div>` (requirement 4), so an `id`, `<xref>`, `<fragment>`, `data-gather` or `<filetoc>` inside a hand-written one must not enter the cache either; otherwise the cache holds a definition which the next save erases. `walk_skips_descendants` does this for a gather list. Add one sentence: the fact walk doesn't descend into a `cc-filetoc-items` `<div>`, as for a `cc-gather-items` `<div>`, and a `<filetoc>` inside either, or inside an `<xref>`, isn't hydrated.
>
> **5. Requirement 5 omits a change which the Cache subsection handles**
>
> Requirement 5 lists changes to a heading of the outline. An item also changes from a link to plain text when its id appears on another `Target` or fragment *outside* the outline (test cases 31 and 33 cite requirement 5 for exactly this). The Cache subsection covers it, because the stored id changes to none, but the requirement doesn't. Add "or a change in whether an item is a link (table 2)".
>
> **6. The blank-item fallback names "id", but two different ids are in play**
>
> Lines 364-367: a blank item "shows the heading's `id` instead, or an error message if it has no id". A blank heading with an invalid id, `id="*"`, or an id duplicated in its file *has* an id, but `headings` stores none. State which applies: "if table 2 makes it plain text, an error message".
>
> ~~**7. A `<filetoc>` in a paragraph which is itself a gather element**~~
>
> ~~For `<p id="g" data-gather="f"><filetoc ref="a"></filetoc></p>`, both generated `<div>`s go "directly after" the `<p>`. The gather list is inserted in a later phase (`hydrate_gathers`), so it ends up between the paragraph and the filetoc list unless the spec says otherwise. One sentence fixing the order (or calling the combination unsupported) avoids an implementation-defined result.~~
>
> **Nits**
>
> * ~~Line 335-336: "`<filetoc>` hydration reads only the `ref`'s `IdEntry` and the `headings`". Requirement 1 takes the link's text as an `<xref>` does, from `Target::inner_html`. Name it, or say the text comes from the `headings` entry.~~
> * Lines 265-267: the paragraph break after "document order." is left over from an edit; reflow.
> * Lines 315-316 of the example split a `class` attribute value across two lines, which puts a newline inside the value. Break the line between attributes.
> * ~~Line 370: "the sanitizer" is singular, but three cleaners are involved (`AMMONIA_OPTIONS`, `CLEAN_FRAGMENT_HTML`, and `CLEAN_LINK_CONTENT_HTML`, which must drop a `<filetoc>`). `HTML cleaning` says what each keeps; a pointer to it from this bullet is enough.~~
> * Tests: no case for a source (code) file, where the glossary says the outline runs through all doc blocks; none for the glossary's exclusions (a heading inside an `<xref>`'s optional content or a gather list doesn't end an outline); none for the last two bullets of `Detailed design` (the Client/Server comparison keeps `contenteditable`; the Client treats `<filetoc>` as inline). Case 23 covers cases 1-10 but not case 32. Case 4 cites requirement 3; the rule it checks is in the glossary.
>
> **Verified as accurate**
>
> * CommonMark: `<filetoc ref="id"></filetoc>` alone on a line meets no HTML block start condition (the closing tag follows the opening tag on the same line), so it arrives in a `<p>`; in a tight list item it has no `<p>`, as test case 5 expects.
> * `{#id}` on a Markdown heading: `processing.rs` enables all pulldown-cmark options except smart punctuation, so heading attributes are on.
> * The example's math `<span>` matches what `replace_math_node` produces (`mceNonEditable` plus `contenteditable="false"`).
> * Table 1: each error row has a matching `IdResolution` in `xref_content`; the "becomes, or stops being, a heading" rule (lines 332-333) covers the one row which `IdState` and inner HTML can't see (test case 28).
> * Change detection: since a heading's stored id is none unless table 2 makes it a link, a duplicate added anywhere in the file changes the outline entry and outdates dependents; no dependency on listed ids is needed (test cases 14, 31, 33 follow).
> * Convergence: generated lists hold no ids and no headings, so a `<filetoc>` under the heading it names doesn't alter that heading's outline. A change travels heading file → fragment file → gathering file, which fits the "at most two steps" claim at line 447.
> * `Detailed design`, last three bullets: `AMMONIA_OPTIONS`, `keeps_contenteditable` in `remove_tinymce_data`, and `custom_elements` in `client/src/tinymce-config.mts` lack `filetoc` today, as the bullets imply.
> * Section text is within 80 columns except table rows and one URL.

### Maria Belyavskaya

GitHub userid: m4yb3konig

#### Contributions

Ran 3 LLM review rounds on the Block placement subsection of the Filetocs spec
(Markdown paragraphs, TinyMCE, and the save round trip), whose findings on a
user-written `<div>` and on a missing `ref` led the team to replace that
subsection and to fix the dehydration rule.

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
| 2     | 2        | Found that a user-authored `<div class="cc-filetoc-paragraph">` would be turned into a `<p>` on save; the team later removed that `<div>`, placing the list in a generated sibling `<div>` as a gather list is. The other finding (invalid heading ids in the cache) was outside Block placement. |
| 3     | 3        | Found that the rule for dehydrating a missing `ref` contradicted itself, now fixed by requirement 4 (a missing `ref` stays missing); the duplicate-id staleness finding was resolved by the team's later change to links, and the missing-implementation finding doesn't apply to a draft. |

#### Last specification review

Prompting MAI Code 2 Flash, high effort with

> Review the section named "Filetocs" in server/src/processing/cache-spec.md,
> writing findings to review.md.

produced the following output; strikethrough indicates LLM output that I deemed
incorrect or irrelevant. Finding 1 is irrelevant: a draft submission has no
implementation. Findings 2 and 3 are correct, and the spec has since changed to
resolve both: a list item's link no longer depends on the state of its id in
other files, and requirement 4 says that a missing `ref` stays missing.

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
> * **High — Duplicate-ID changes leave existing Filetocs stale.** The
> cache section says `<filetoc>` output also depends on each listed id's
> `IdState` (`cache-spec.md:391-397`), but it explicitly leaves duplicate
> additions/removals unresolved with a TODO. Creating or removing a
> duplicate changes whether an entry should be linked or replaced by a
> duplicate-ID error even when the defining heading's outline itself is
> unchanged. This is a user-visible caching bug, not an optional
> enhancement.
>
> * **Medium — Missing-`ref` dehydration is contradictory.** The section
> says dehydration restores the `filetoc`'s `ref` if present
> (`cache-spec.md:263-264`), while the Details paragraph later says every
> missing/empty/invalid reference is dehydrated back to
> `<filetoc ref="id"></filetoc>` (`cache-spec.md:311-314`). It is unclear
> whether `missing` means an empty attribute, and the latter wording would
> invent an `id` value. The dehydration rule should explicitly state
> that a missing ref remains missing and that an empty ref remains empty.

### Arsen Alimzhan

GitHub userid: alimzhan1709-droid

#### Contributions

Reviewed and refined the Cache subsection of the Filetocs spec (outline
storage, dependencies, and stale duplicate-id entries) over 7 LLM review
rounds.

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
dependent of the ids its `<filetoc>`s list. Rounds 1-5 reviewed the whole
Filetocs section; from round 6 the prompt names only the Cache subsection, since
the assignment asks for a review of one's own section only. The findings didn't
converge: rounds 4 and 5 produced more findings than any before them, almost
all outside the Cache subsection, and round 7 contradicted round 6. After round
7 the team therefore simplified the design instead of reviewing further: a link
names the file which defines the heading, so the listed-id dependency is gone,
and outlines are derived from one per-file list of headings, as finding 4 of the
last review suggested.

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 3        | Corrected the reason given in the duplicate-id TODO: `commit_file` could link the listed ids. |
| 2     | 9        | Noted that a listed id's duplicate state also leaves gathered copies stale. |
| 3     | 6        | Said precisely when a stale duplicate-id entry is refreshed. |
| 4     | 15       | Rewrapped two paragraphs which the listed-id dependency edit left over 80 columns; the other findings were outside the Cache subsection, already covered, or incorrect. |
| 5     | 18       | No change: the only Cache finding (what re-renders a `<filetoc>` when another file's headings change) is answered by the Cache subsection and the layer list, which the reviewer didn't read. |
| 6     | 6        | Said that `FileEntry` also remembers `<filetoc>` refs, and that whether a listed id is invalid depends on the id, not its `IdState`. |
| 7     | 7        | No change at the time: six findings repeated an earlier one, contradicted round 6, or concerned text outside the Cache subsection; finding 4 (each heading stores its whole outline) was adopted afterwards. |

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
finding 3 concerns older text outside the Filetocs section; finding 6
contradicts round 6, which called the "adds no dependency" claim false; finding
5 describes a case the outline change already covers; finding 7 is a matter of
taste. Finding 4 is correct, and the team adopted its second option: the cache
now stores one list of headings per file.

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
> 4. **Cost, low-medium: every heading with an id stores its full outline.** Bullet 1 stores an outline on every heading `Target`, whether or not any `<filetoc>` names it. For a flat file of N headings under one `<h1>` this is O(N) for the `<h1>`. For deep nesting the total grows roughly with N times depth. Every difference check and `commit_file` clone then pays for it, and the whole outline is compared on each commit. This is probably acceptable for documentation-sized files, but the spec doesn't say so. Suggest either a one-line note accepting the cost, or storing only the flat list per file and deriving outlines on demand. The second option would keep `Target::heading` to a level only, but it would need the dependents logic rethought, so the note is the lighter fix.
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
> * Decide on finding 4 (accept the cost, or change the design) before implementation.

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
