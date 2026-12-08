Project 2 submission
====================

Team members are Armanzhan Onggarbay, Nurlybek Orynbassar, Miras Shaltayev, and
Aidyn Tazhibay. The specification is the "Fragments in Markdown documents"
section of
[server/src/processing/cache-spec.md](server/src/processing/cache-spec.md).
Following instructor feedback, the section was then revised: its "Examples"
subsection was removed, keeping as rules the special cases it revealed, and
rules which repeated the general "Fragments and gather elements" section were
dropped, which merged "Edge cases and errors" into "Details". The reviews below
predate this revision, so some refer to text which no longer exists.

Draft submission
----------------

### Armanzhan Onggarbay

GitHub userid: aronggarbay

#### Contributions

Wrote the "Fragments in Markdown documents" section of `cache-spec.md` and its
rationale, revised the whole section to remove its examples and repeated rules
after instructor feedback, extended the `following` attribute to Markdown
fragments, and added tests for Markdown fragments.

#### Build and run test

Claude Opus 5.5 (Claude Code) found that Rust was not installed, but the Visual
Studio 2022 C++ build tools were, so it installed rustup with
`winget install Rustlang.Rustup`. `./bt build` then compiled the builder and the
Server, but stopped at `cargo nextest run export_bindings`, since
`cargo-nextest` is not installed; Node.js, which the Client build needs, is not
installed either. `cargo build` in `server/` finished with no errors, and the
resulting `codechat-editor-standalone --help` printed its usage and exited with
code 0. `cargo test --lib` in `server/` passed 148 tests, ignored 1, and failed
16: every failure is an `ide::vscode` websocket test which panics because
`server/hashLocations.json` is missing, a file which only the Client build
produces. `cargo fmt --check` passed, and `cargo clippy --all-targets` reported
no warnings in the code this project changed.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 8 | "Every other rule applies" now excludes the layout rule and reads "block" for "code/doc block"; scope limited to Markdown documents, not doc blocks; option 2's Markdown argument made precise and hoisting cited; the heading's inclusion stated (O1, O4 and O5 were dropped when merging with teammates' work, since the "Rendering a fragment's content" and "Edge cases and errors" subsections, written in parallel, already cover them) |
| 2 | 6 | "Every other rule" narrowed to the general section's "Details" list, so its default no longer contradicts the Markdown default; `following` described as counting the blocks after the first; option 2's hoisting argument corrected; "higher level" defined; gather-element advice points to the edge cases |
| 3 | 3 | Lines rewrapped to 80 columns; option 4 starts at the block holding the tag, not at the tag; edits join a fragment automatically only without `following` |

#### Last specification review

Claude Opus 5.5 (Claude Code), with the prompt: "Review the parts of the section
named "Fragments in Markdown documents" in server/src/processing/cache-spec.md
which I wrote -- the introduction, the two rule bullets, "Details", and
"Rationale" -- writing findings to review.md. Check each claim against the code
and against the teammates' subsections. Do not edit cache-spec.md." This was
round 3, run in the same Claude Code session which wrote the section and ran
rounds 1 and 2. Every finding was applied, and all three are minor, so the
reviews stopped here.

> **Review of "Fragments in Markdown documents" in cache-spec.md (round 3)**
>
> This reviews the introduction, the rule bullets, "Details" and "Rationale" as
> of b50428c. Round 2 is applied fully: the inherited rules are limited to the
> general "Details" list, `following` is described as counting the blocks after
> the first, the hoisting argument is corrected, "higher level" is defined, and
> the gather-element advice points to "Edge cases and errors". No claim checked
> against `markdown_fragment_range` or the teammates' subsections is wrong.
>
> **F1. Formatting.** Round 2's edits left the default bullet with a 113-column
> line and the option 2 paragraph with a short line and one over 80 columns.
> Rewrap both.
>
> **F2. Option 4 in the list of definitions starts "from the tag".** The
> fragment starts with the top-level block holding the tag, so text before the
> tag in that paragraph is enclosed (`Kept.` in the "Tag partway through a
> section" example has the tag before it, but `Before <fragment id="f">after`
> encloses `Before`). Say "from the block holding the tag".
>
> **F3. "Paragraphs or subsections added to a section join the fragment
> automatically" holds only without `following`.** With `following`, an
> inserted block pushes the last one out, which the cost paragraph already
> says. Qualify the sentence.
>
> **Verified as stated**
>
> * Every rule bullet agrees with the "Examples" table and the tests named in
>   "Testing".
> * The rationale's claims about hydration (`contenteditable=false`, backlinks),
>   hoisting, and the HTML block a lone `<fragment id="x">` line starts.
> * The cost paragraph's two trade-offs.
>
> Summary: 3 findings, all minor; 3 applied.

### Nurlybek Orynbassar

GitHub userid: noxfurry

#### Contributions

Implemented Markdown fragments in the Server -- accepting a `<fragment>` in a
Markdown document, finding the section it encloses, and rendering that content
for gather elements -- and wrote the "Rendering a fragment's content"
subsection of the specification.

#### Build and run test

In a new context, Claude Opus 5.5 (Claude Code) was given the prompt `Verify
that you can build and run the project in the current git repo.` It found that
Rust, Node.js and pnpm were installed, but the client and extension packages
and `cargo-nextest` were missing. Rather than run `./bt install`, which pipes
remote install scripts into the shell, it ran `pnpm install` in `client/` and
`extensions/VSCode/`, installed `cargo-nextest` with `cargo install
cargo-nextest --locked`, and applied the library fix-ups `./bt install` would
have made. `./bt build` then finished with no errors: the Rust workspace, the
binding-export test, the client bundles and type check, and the VS Code
extension all built. It started the standalone server with `cargo run --
serve` in `extensions/standalone`, which served a rendered `README.md` (HTTP
200) on 127.0.0.1:8080, then stopped it. It noted that `docs/design.md` still
gives an outdated start command (`cargo run -- start` in `server/`, now a
library).

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 8 | No factual errors; `contenteditable` kept only on `<span>` and `<xref>`, comments after the last block come along, the cleaning list marked as not exhaustive, cross-reference re-hydration noted, a repetition of "Details" removed |
| 2 | 6 | No factual errors; pointed to the fragment cleaner itself, since "HTML cleaning" omits most of its rules; said which comments come along; restored the `cc-fragment-*` wrappers; described relative URLs as unsupported, matching "HTML cleaning" |
| 3 | 5 | No factual errors; two wording fixes: only line numbers and indents attributed to "Details", and the cleaner's code, not its comment, named as the complete rules |
| 4 | 3 | No changes: the round 3 fixes were confirmed and no new findings appeared; all 3 findings repeated earlier ones |

After these rounds, the revision following instructor feedback (see the note at
the top) trimmed "Rendering a fragment's content" to what is specific to
Markdown: which blocks and comments the content holds, the absence of a source
file's layout, and headings keeping their level. The review below covers the
longer text from before that revision.

#### Last specification review

Prompting Claude Opus 5.5 (a Claude Code agent started with no prior context)
with `Review only the section named "Rendering a fragment's content" under
"Fragments in Markdown documents" in server/src/processing/cache-spec.md,
writing findings to review.md.` produced the following output. The agent also
received a note that it was reviewing a student's clone for a course
assignment, and should write only `review.md`. Strikethrough indicates output
that I deemed irrelevant: each struck finding repeats one rejected in earlier
rounds, because it asks for a new test rather than a change to the
specification, or describes an internal cache detail (a comment or a trailing
space stored but harmless when displayed).

> Review: "Rendering a fragment's content" (round 4)
> ==================================================
>
> Scope: only the subsection `#### Rendering a fragment's content` under
> "Fragments in Markdown documents" in `server/src/processing/cache-spec.md`
> (lines 248-286 at commit 669e855, which applied round 3). It was checked
> against `server/src/processing.rs` (`render_markdown_fragment_content`,
> `markdown_fragment_range`, `node_outer_html`, `CLEAN_FRAGMENT_HTML`,
> `AMMONIA_OPTIONS`, `minify`) and `server/src/processing/tests.rs`.
>
> How it was verified: by reading the diff of 669e855 (spec only, 10 lines) and
> the code it describes, and by running the existing `markdown_fragment` tests
> (17 passed, built into a scratch target directory). No code or test changed
> since round 3, so the claims verified in rounds 2 and 3 still hold and were not
> re-probed. No file in the repository was changed apart from this one.
>
> Summary
> -------
>
> Round 3's two wording findings (1 and 2) are fixed, and the new text is
> accurate. The section is now correct and internally consistent. What remains is
> unchanged from round 3: one optional consequence (finding 3), the undocumented
> trailing space (finding 4), and the missing test (finding 5).
>
> Round 3 follow-up
> -----------------
>
> | Round 3 finding | Status |
> | --------------- | ------ |
> | 1. "As noted under Details" covers the wrappers, which Details doesn't mention | Fixed: "none of the `cc-fragment-*` wrappers of a source file's fragment, nor the line numbers and indents noted under 'Details' above". Details says the content "carries no line numbers or indents", so the reference now covers exactly what Details states |
> | 2. "Holds the complete rules" is true of the code, not its comment | Fixed: "whose code defines the complete rules". The comment on `CLEAN_FRAGMENT_HTML` still begins "like `AMMONIA_OPTIONS`" and omits the `<span>`/`<xref>` restriction and the class allowlist, but that is outside this subsection and the spec no longer points the reader at it |
> | 3. Optional: a comment before the closing heading is carried into the fragment | Not addressed (optional) |
> | 4. The space a removed tag leaves in a heading is stored | Not addressed |
> | 5. No test covers this section's claims | Not addressed |
>
> Claims verified (changed text)
> ------------------------------
>
> | Claim | Where in the code | Result |
> | ----- | ----------------- | ------ |
> | `CLEAN_FRAGMENT_HTML`'s code defines the complete cleaning rules | `render_markdown_fragment_content` returns `CLEAN_FRAGMENT_HTML.clean(&html)` with no other filtering of the stored content | Correct for the stored content; see finding 4 for display |
> | It keeps a `contenteditable` of `false` only on `<span>` and `<xref>` | `add_tag_attributes` lists `contenteditable` only for `span` and `xref`; `attribute_filter` drops any value but `false` | Correct |
> | No `cc-fragment-*` wrappers, line numbers or indents | The Markdown path concatenates `node_outer_html` of `top_level[range]`; only the source-file path in `store_fragment_contents` emits those wrappers | Correct |
>
> Findings
> --------
>
> ### ~~1. Optional: a comment introducing the next section is carried into the fragment (consequence, from round 3)~~
>
> ~~Unchanged. Step 2 says comments "following the last one, up to the next block~~
> ~~outside the fragment" come along, so in~~
>
> ```markdown
> ## A <fragment id="f"></fragment>
>
> One.
>
> <!-- Notes for section B. -->
>
> ## B
> ```
>
> ~~the comment meant for section B is stored in `f` (`markdown_fragment_range`~~
> ~~ends the range at the index of `## B`, and `CLEAN_FRAGMENT_HTML` sets~~
> ~~`strip_comments(false)`). It is harmless when rendered. If worth a line, add~~
> ~~a consequence: "A comment just before the heading which ends the fragment~~
> ~~belongs to the fragment, not to the next section."~~
>
> ### ~~2. Still undocumented: the space before a tag in a heading is stored (minor, from rounds 1-3)~~
>
> ~~`## Section <fragment id="frag"></fragment>` stores `<h2>Section </h2>`, which~~
> ~~the heading tests expect; the minifier removes the space before display. The~~
> ~~same is true of the new wording in step 3: the "complete rules" are those of the~~
> ~~stored content, while a gathering document's output additionally passes through~~
> ~~`minify` (`AMMONIA_OPTIONS`, then `minify_html`). One sentence after step 3~~
> ~~would cover both: "Display passes the content through the usual minification,~~
> ~~which, for example, drops the space a removed tag leaves at the end of a~~
> ~~heading."~~
>
> ### ~~3. Still no test covers this section's claims (test coverage, from rounds 1-3)~~
>
> ~~Commit 669e855 changed only the spec. Of this section's claims, only~~
> ~~"comments between enclosed blocks come along" is pinned by a test~~
> ~~(`test_markdown_fragment_following_counts_only_elements`).~~
> ~~`test_markdown_fragment_gathered` and `test_markdown_fragment_gather_same_file`~~
> ~~gather plain text only. Untested remain: comments after the last block and not~~
> ~~before the first; math and diagram hydration in stored content; removal of `id`~~
> ~~and of an id-less `data-gather`; removal of another fragment's tag and~~
> ~~backlinks; the `contenteditable` filter (dropped on `<div>`, `true` dropped on~~
> ~~`<span>`); cross-references re-hydrated in a gathering file in another~~
> ~~directory; a relative image URL copied unchanged.~~
>
> ~~A single `test_markdown_fragment_rendering` test that gathers a section of~~
> ~~`b.md` into `sub/dir/a.md` and asserts both the stored content and the~~
> ~~gathering file's output would pin all of them.~~
>
> Verdict
> -------
>
> The prose of this subsection is now done: it is accurate, its pointers say
> what they point to, and round 3's fixes introduced no new problems. Findings 1
> and 2 are optional one-sentence additions. Finding 3, the missing test, is the
> only substantive gap left and has been carried through four rounds; further
> spec-only rounds won't close it.

### Miras Shaltayev

GitHub userid: miras-kbtu

#### Contributions

Rewrote the old test, which expected an error for a fragment in a Markdown
document, to check the new behavior; added 15 edge-case tests for Markdown
fragments; and wrote the "Testing" subsection of the specification.

#### Build and run test

In a new context, Claude Opus 5.5 (Claude Code) was given the prompt `Verify
that you can build and run the project in the current git repo.` It found that
Rust, `cargo-nextest`, Node.js and the client and extension packages were
installed, but that `pnpm` failed with a corepack signing-key error and that
`chromedriver` was missing. It did not run `./bt install`, which pipes remote
install scripts into the shell. `./bt build` then finished with no errors: the
Rust workspace, the 13 binding-export tests, the client bundles and type check,
and the VS Code extension all built. All 197 non-browser tests passed; it did
not run the browser tests, since `chromedriver` is missing. It started the
standalone server with `codechat-editor-standalone --port 8123 serve`, which
answered `/ping` and served a rendered `README.md` (HTTP 200) on
127.0.0.1:8123, then stopped it with `/stop`. It noted that the build leaves an
untracked `extensions/VSCode/src/codechat-editor-client.darwin-arm64.node`,
since `.gitignore` lists only the Windows version of this file.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 11 | Found that `test_markdown_fragment_gathered` translated a document twice, with a wrong comment, and fixed the test; removed a sentence about history and one which repeated the Examples intro; listed the third kind of result the tests check; gave the real reason for no browser test |
| 2 | 10 | No factual errors; four wording fixes: the short-name rule placed before the first short name, the two tests with several documents named, "complete strings" corrected, and the reason the gather list drops a space stated |

#### Last specification review

Prompting Claude Opus 5.5 (a Claude Code agent started with no prior context)
with `Review only the section named "Testing" under "Fragments in Markdown
documents" in server/src/processing/cache-spec.md, writing findings to
review.md.` produced the following output. The agent also received a note that
it was reviewing a student's clone for a course assignment, and should write
only `review.md`. Strikethrough indicates output that I deemed irrelevant.
Findings 1 and 2 ask for tests of, or a test map for, the "Rendering a
fragment's content" and "Examples" subsections, which other team members own;
findings 3, 4, 9 and 10 repeat round 1 findings that I rejected, since they ask
for new tests rather than a change to the specification. Findings 5-8 were
applied.

> Review of "Testing" (cache-spec.md, "Fragments in Markdown documents")
> =====================================================================
>
> Scope: server/src/processing/cache-spec.md, lines 350-398 (the
> `<h4 id="cc-MvsDHHHWVW">Testing</h4>` section). I compared the section with
> the tests in server/src/processing/tests.rs (lines 3243-3840) and with the
> other subsections of "Fragments in Markdown documents".
>
> Checks that passed:
>
> * `cd server && cargo test --lib -- markdown` runs 24 tests. All 24 pass,
>   which includes the edited `test_markdown_fragment_gathered`.
> * Each test name in the table exists in tests.rs.
> * The table has one row for each of the nine bullets in "Edge cases and
>   errors".
> * The id `cc-MvsDHHHWVW` is unique in the project.
> * The paragraph about the shared cache agrees with the order of calls in
>   `_gathered` and `_section_grows`.
>
> Findings
> --------
>
> 1. ~~(Major) The section does not cover "Rendering a fragment's content". The~~
>    ~~table lists tests for the edge cases only, and the last sentence asks for~~
>    ~~test changes only when "the examples or the edge cases" change. Several~~
>    ~~rendering rules have no test:~~
>    * ~~removal of `id` and `data-gather` from an enclosed block (for example, a~~
>      ~~heading with an `id` inside the fragment);~~
>    * ~~re-hydration of a cross-reference inside the fragment;~~
>    * ~~a `contenteditable` of `false` that stays only on `<span>` and `<xref>`;~~
>    * ~~a comment after the last enclosed block that comes along, and a comment~~
>      ~~before the first enclosed block that does not;~~
>    * ~~a relative URL that is copied unchanged.~~
>    ~~Only `_nested_sections` (removal of another fragment's tag) and `_gathered`~~
>    ~~(a heading keeps its level) touch these rules. Add a row or a table for~~
>    ~~the rendering rules. If a rule stays without a test, say so in the section.~~
>
> 2. ~~(Major) The section does not name the tests for the examples. The~~
>    ~~"Examples" subsection says that every row has a matching test, but no~~
>    ~~text names it. Nine tests appear nowhere in the Testing section's table:~~
>    ~~`_section`, `_mid_section`, `_before_first_heading`, `_following`,~~
>    ~~`_section_end`, `_nested_block`, `_nested_sections`,~~
>    ~~`_following_counts_only_elements`, and `_gathered`. Thus "these tests" in~~
>    ~~the last sentence is not clear. Add a table that maps each example row to~~
>    ~~its test, or add a "Tests" column to the examples table.~~
>
> 3. ~~(Medium) The row "Blocks are counted in the rendered HTML" claims too much~~
>    ~~for `test_hydrate_fragment_in_markdown`. That test translates a document~~
>    ~~with only one block (tests.rs:3278). Thus it cannot show that the fragment~~
>    ~~begins with the empty paragraph, or that `following="0"` encloses nothing~~
>    ~~visible. Also, the comment on the test (tests.rs:3272-3274) gives a~~
>    ~~different purpose. Add a test with a tag alone in its paragraph,~~
>    ~~`following="0"`, and a paragraph after it. Change the test comment to~~
>    ~~agree with the spec.~~
>
> 4. ~~(Medium) The reason for "There is no browser test" is incomplete. The~~
>    ~~Client treats the `<fragment>` tag the same in both modes~~
>    ~~(client/src/tinymce-config.mts:151 and 153). But a Markdown document opens~~
>    ~~in doc-only mode, in TinyMCE without CodeMirror. Its gathered content also~~
>    ~~has no `cc-fragment-*` wrappers. The browser suite "Gathered fragment~~
>    ~~layout" (client/src/CodeChatEditor-test.mts:169) checks only a fragment~~
>    ~~from a source file. Thus no test checks how the Client shows a gathered~~
>    ~~Markdown fragment. Write this as a known gap, or change the reason to~~
>    ~~this: the Server makes all fragment HTML, and the unit tests compare it.~~
>
> 5. (Minor) The text uses the short names `_gathered` and `_section_grows` at
>    line 376. The rule that explains the short names comes later, at line 382.
>    Move the sentence "Each name below omits the `test_markdown_fragment`
>    prefix..." before the first short name.
>
> 6. (Minor) "such as `_gathered` and `_section_grows`" tells the reader that
>    other tests use several documents. These two tests are the only ones.
>    Write "The tests `_gathered` and `_section_grows` ...".
>
> 7. (Minor) "Tests compare complete strings, not substrings" is not true for
>    all tests. `_in_code` (tests.rs:3544) and `_invalid_id`
>    (tests.rs:3638-3642) make sure that the fragment map is empty. Write
>    "Tests compare complete strings, or make sure that no fragment is stored,
>    ...".
>
> 8. (Minor) In "a heading which held the tag keeps the space before it", the
>    word "it" can refer to the heading or to the tag. The space is the one
>    that came before the tag, which cleaning removes. Also, the text does not
>    say why the gather list differs: the translated document goes through
>    `minify` (processing.rs:1372), but the stored content does not. Write: "a
>    heading which held the tag keeps the space that preceded the tag, as in
>    `<h2>A </h2>`; the translated document is minified, so its gather list
>    shows `<h2>A</h2>`."
>
> 9. ~~(Minor) The row "`following` values" hides a gap. `_following_error_in_tag`~~
>    ~~checks the tag error only for `"x"` (tests.rs:3799). The values `"-1"`,~~
>    ~~`"1.5"` and `""` are checked only in the stored content. The edge case~~
>    ~~also says that every gather element shows the error, but no test renders a~~
>    ~~gather list for this case. Add the other values to the tag test, or say~~
>    ~~that the stored content stands for the gather element.~~
>
> 10. ~~(Minor) The row "A tag in code is text" names `_in_code`, but that test~~
>     ~~only makes sure that the cache stores no fragment (tests.rs:3544). It~~
>     ~~does not make sure that the tag shows as text in the translated document.~~
>     ~~Add a check of the translated document, or change the row to "no fragment~~
>     ~~is stored".~~
>
> Total: 10 findings (2 major, 2 medium, 6 minor).

### Aidyn Tazhibay

GitHub userid: aidyntazhibai

#### Contributions

Wrote the "Examples" and "Edge cases and errors" subsections of "Fragments in
Markdown documents", taking every example from the team's tests, and revised
them over four LLM review rounds.

#### Build and run test

I did not use the assignment's prompt in a new session. Instead, in a Claude
Code session I was already using, I asked Claude Opus 5.5 to run the build
check. It found that Node.js and `cargo-nextest` were missing. I installed
Node.js 26.13.1; `./bt install` then installed pnpm and the client and extension
packages, but stopped at its PowerShell 7 step, so `cargo-nextest` was installed
with `cargo install cargo-nextest --locked`. After that, `./bt build` finished
with no errors (13 of 13 binding-export tests passed, and the client and VS Code
extension built and type-checked), and the standalone server started with
`serve` and answered HTTP requests on 127.0.0.1.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 10 | `following` cannot exclude a gather element in the tag's own block; the tag notation and a list written as one block clarified; where an invalid id's error shows; a heading inside a block quote or list bounds nothing |
| 2 | 7 | Raw HTML headings bound a section; each error bullet says where the error shows (the tag or the gather element); untested claims marked |
| 3 | 13 | No factual errors; dropped the claim that every bullet has a test; added that a tag alone in its paragraph starts with an empty block; a same-document gather element must lie outside the fragment |
| 4 | 11 | No factual errors; the notation covers tags with `following`; the empty-paragraph reason restated; a paragraph reflowed |

#### Last specification review

Prompting Claude Opus 5.5 (Claude Code, medium effort), in a new session, with
`Review the sections named "Examples" and "Edge cases and errors" under
"Fragments in Markdown documents" in server/src/processing/cache-spec.md,
writing findings to review.md.` produced the following output. The session also
received a short note that it was reviewing a student's clone for a course
assignment and should write only `review.md`. Strikethrough indicates output
that I deemed irrelevant: rows or bullets which would need new tests or repeat
rules already stated. Examples finding 1 and edge-case findings 1, 6 and 7 were
applied; edge-case finding 4 is a follow-up for the code's authors.

> Review: "Examples" and "Edge cases and errors" in `cache-spec.md`
> ================================================================
>
> Scope: the two subsections under "Fragments in Markdown documents" in
> `server/src/processing/cache-spec.md` (lines 248-307 at commit `45137ca`). I
> checked each claim against `markdown_fragment_range`,
> `render_markdown_fragment_content`, `store_fragment_contents`, the fragment walk
> in `server/src/processing.rs`, and the `test_markdown_fragment_*` tests in
> `server/src/processing/tests.rs`.
>
> Summary
> -------
>
> Both sections are accurate. Every row in the Examples table matches a test, and
> every edge-case bullet I traced matches the code. I found no factual errors.
> What remains below is one gap in the explanation, a few coverage and
> completeness points, and some wording and formatting nits.
>
> Examples
> --------
>
> ### Verified
>
> All 14 rows match their tests: `_section`, `_mid_section`, `_section_end` (four
> of its cases), `_before_first_heading`, `_nested_block`, `_following` (three
> values), `_following_counts_only_elements`, and `_nested_sections`. So the claim
> "Every row has a matching `test_markdown_fragment_*` test" holds. The tests use
> the id `frag` where the table uses `f`, and `outer`/`inner` where it uses
> `f`/`g`. That difference doesn't matter.
>
> ### Findings
>
> 1. **The notation explains the tag only in one form.** The intro defines
>    `<fragment id="f">` as shorthand for an empty tag. The `following` rows also
>    use `<fragment id="f" following="0">`, which the reader has to read the same
>    way. Suggest: "`<fragment id="f" …>` stands for an empty tag with those
>    attributes, …".
>
> 2. ~~**The tag leaves a trailing space in the content, and the table doesn't
>    show it.** The table lists the enclosed heading as `## A`. The stored
>    content is actually `<h2>A </h2>` (see `_section` and `_section_end`). The
>    space was written before the tag, and cleaning the tag out leaves it behind.
>    The gathered output drops it (`_gathered` shows `<h2>Section</h2>`), so
>    readers never see it. This is fine as a simplification. A short clause would
>    stop someone comparing the table with the tests from thinking it's a bug.~~
>
> 3. ~~**Missing row: the recommended placement combined with `following`.** The
>    section recommends putting the tag in a heading. The Details tell the reader
>    to add `following` to exclude a gather element. No row shows the two
>    together, for example `## A <fragment id="f" following="1">`, `One.`,
>    `Two.` → `## A`, `One.`. This is the combination a reader is most likely to
>    write. The row needs a matching test. The existing `_contains_gather` test
>    already exercises this shape, so it could serve.~~
>
> 4. ~~**Optional row: a level-1 section holds its level-2 sections.**
>    `_section_end` has this case, but the table doesn't. The "higher heading ends
>    a section" row partly covers it, so this one is optional.~~
>
> Edge cases and errors
> ---------------------
>
> ### Verified against the code
>
> * Counting rendered elements: `markdown_fragment_range` counts only nodes for
>   which `get_node_tag_name` returns a tag, so comments and whitespace are
>   carried along without being counted. A tag alone on its line renders as
>   `<p></p>`, which `test_hydrate_fragment_in_markdown` confirms.
> * A tag in code is text: `_in_code`.
> * An invalid id produces an error and no cache entry: `_invalid_id`, and
>   `cached = false` in the walk.
> * `following` parsing: `following.trim().parse::<usize>()`. When parsing fails,
>   the walk sets `FragmentHydration::error`. The backlink patch then shows that
>   error in the tag, and `store_fragment_contents` caches it as the content. So
>   "both the tag and every gather element" is correct. `_following_values`
>   checks only the cached half.
> * A gather element inside the enclosed blocks: `contains_node` searches every
>   descendant, so a nested gather is caught (`_contains_nested_gather`). This
>   error is not stored in `FragmentHydration::error`, so the tag keeps its
>   backlinks, as the bullet says. The start block is always included, even with
>   `following="0"`, so "cannot be excluded" is correct.
> * Only top-level headings bound a section: `heading_level` is applied only to
>   `top_level` entries. A heading nested in a `<div>`, list, or block quote never
>   matches.
> * Text inside the tag is hoisted after it: `_hoisted_content`.
> * A same-file gather element works: `_gather_same_file`.
> * A growing section outdates the gathering file: `_section_grows`.
>
> ### Findings
>
> 1. **Bullet 1's "therefore" doesn't follow.** "A blank line or a link
>    reference definition is no block" doesn't explain why a tag alone on its
>    line becomes an empty paragraph. The real reason is CommonMark's HTML-block
>    rule 7. That rule starts an HTML block only when a line holds a complete open
>    or closing tag followed only by whitespace. `<fragment id="f"></fragment>`
>    doesn't qualify, so it's inline content in a paragraph. Suggest dropping
>    "therefore", or stating that reason.
>
> 2. ~~**An unclosed tag alone on its line isn't covered (unverified).**
>    `<fragment id="f">` alone on a line *does* satisfy rule 7. It becomes a raw
>    HTML block rather than a paragraph, and html5ever will nest everything after
>    it inside the unclosed element until hoisting moves that content back out.
>    The general rules mention this case ("a user first creates a fragment tag,
>    but hasn't closed it"). For Markdown, though, which top-level block the
>    fragment starts in, and therefore what `following` counts, may differ from
>    the closed-tag case. I didn't run this. Either test it and add a bullet, or
>    say the behaviour is unspecified.~~
>
> 3. ~~**The `following` bullet is not quite exhaustive.** `usize::from_str`
>    accepts a leading `+`, so `"+1"` is valid. A value too large for `usize`,
>    such as `"99999999999999999999"`, is a whole number but gets the "must be a
>    whole number" error. Both are minor. One clause such as "a non-negative
>    integer, optionally signed with `+`, that fits in a `usize`" would make the
>    bullet match the code exactly, or the two cases could be left out on purpose.~~
>
> 4. **No test backs several bullets.** The intro admits that some bullets have
>    no test. The ones I found are:
>    * a raw HTML `<h2>` bounding a section;
>    * a heading inside a `<div>`, list, or block quote *not* bounding one;
>    * a gather element in the tag's own block being impossible to exclude;
>    * the tag keeping its backlinks while its content is a gather error;
>    * the tag (not just the cache) showing the `following` error;
>    * a link reference definition not counting as a block.
>
>    The raw-HTML-heading bullet carries the most risk. Whether
>    `<h2 id="b">B</h2>` ends up top-level depends on how pulldown-cmark and
>    html5ever handle raw HTML blocks, which can only be learned by running the
>    code. It deserves a test. This is a follow-up for the code owner, not a
>    change to this text.
>
> 5. ~~**The gather-in-fragment rule is stated twice.** The bullet beginning "A
>    gather element may list a fragment from its own document" repeats the
>    gather-element bullet two items above it ("inside them, it is the error
>    above"). Consider merging it into that bullet, or putting it right after
>    it.~~
>
> 6. **Wrapping.** Line 296 ("…A raw HTML heading such") breaks at column 66,
>    although "as" from the next line fits within 80. The paragraph wasn't
>    reflowed after an edit. AGENTS.md asks for an 80-column wrap.
>
> 7. **Wording nit.** "not each one has its own test" reads awkwardly. Suggest
>    "not every one has its own test".
>
> Not in scope, noted in passing
> ------------------------------
>
> * A comment in `markdown_fragment_range` (`processing.rs`) says "A heading of
>   this level or lower closes the fragment's section". There, "lower" means a
>   lower *number*, which is a higher level. That contradicts the spec's "same or
>   a higher level". This is code, outside this review's scope, but worth a
>   one-word fix.


Final submission
----------------

### Armanzhan Onggarbay

GitHub userid: aronggarbay

#### Contributions

Brought the introduction, rules and "Rationale" of "Fragments in Markdown
documents" through two more specification review rounds, and reviewed the
`following` attribute's implementation for Markdown fragments over three LLM
review rounds, which made a `following` value too large to parse clamp instead
of being called not a whole number.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 6 | No errors; option 1 defined as the section whose heading holds the tag; the end-of-document rule split from the before-the-first-heading rule; restatements of the general fragment rules replaced with references; edits join a fragment only after its tag; option 2's Markdown failure described precisely; the cost of enclosing an "Implementation of ..." gather subsection added |
| 2 | 4 | No errors or omissions; all round 1 fixes confirmed; a fragment, not a heading, made the subject of the empty-section rule; option 2's text described as hoisted, not replaced; the full condition for option 2's HTML block given; a `following` count "must be updated" rather than "shifts" |

#### Last specification review

Prompting Claude Opus 5.5 (a Claude Code agent started with no prior context,
working in its own git worktree) with `Review only these parts of the section
"Fragments in Markdown documents" in server/src/processing/cache-spec.md: the
introductory paragraph, the two rule bullets after it, and the "Rationale"
subsection, writing findings to spec-review-r2.md.` produced the following
output. The prompt went on to say that this is round 2 and what round 1 changed,
to check those fixes first, to leave "Details", "Rendering a fragment's
content" and "Testing" to the teammates who own them except for contradictions,
not to ask again for material removed after instructor feedback, to check each
claim against the code with throwaway tests and against `AGENTS.md`, to report
only findings which would mislead a reader or an implementer and label smaller
ones trivial, and to give the format of the review. All four findings were
applied, so nothing is struck through.

> Review of the introduction, rules and Rationale of "Fragments in Markdown documents" (round 2)
> ==========================================================================================
>
> Scope
> -----
>
> * Commit reviewed: `f527485` (branch `markdown-fragments`), file
>   `server/src/processing/cache-spec.md`, section `<h3 id="cc-ZszaFgeYb4">`:
>   the introductory paragraph (lines 222-228), the default rule and the
>   `following="n"` rule (lines 230-241), and "#### Rationale" (lines 341-390).
>   "Details", "Rendering a fragment's content" and "Testing" were read only to
>   look for contradictions with these parts.
> * Round 1 fixes: I read `git diff 890bbeb f527485` (it changes only
>   `cache-spec.md`) and checked each of the six changes against the round 1
>   findings, the code and the tests below.
> * Context: the general section "Fragments and gather elements"
>   (`cc-gKXTXIZnFm`) and `AGENTS.md` (the "Implementation of ..." gather
>   convention and the Markdown style rules).
> * Code checked in `server/src/processing.rs`: `markdown_fragment_range`,
>   `render_markdown_fragment_content`, `heading_level`, `contains_node`, the
>   `<fragment>` branch of `hydrating_walk_node`, `hoist_fragment_content`,
>   `hydrate_html` and `hydrate_dom`.
> * Throwaway tests: I appended `zz_r2_rules` (14 Markdown documents, printing
>   `markdown_fragment_content`) and `zz_r2_option2` (5 documents, printing the
>   translation, the saved-back source and the stored content) to
>   `server/src/processing/tests.rs`. Both ran: "test result: ok. 2 passed; 0
>   failed". I restored `tests.rs` with `git checkout --`, then ran the existing
>   tests: `cargo test --lib markdown_fragment` gives "test result: ok. 22
>   passed; 0 failed". `git status` is clean, and nothing was committed or
>   edited.
> * Style: every line of the reviewed parts is 80 columns or fewer (the only
>   longer lines in the section are the Testing table's rows). The Markdown
>   style matches `AGENTS.md`.
>
> Summary
> -------
>
> All six round 1 fixes are in and correct. Option 1 is now identifiable and
> matches what "subsumes option 1" claims. The cost paragraph names the gather
> subsection problem. The Rationale points to the general section rather than
> restating it. I found no errors and no omissions, and no contradiction with
> "Details", "Rendering a fragment's content" or "Testing". Every rule in the two
> bullets matches `markdown_fragment_range` and the test output. The four
> findings are wording slips. Two of them come from wording I suggested in
> round 1: a sentence of the default rule says a heading "encloses", and the
> Option 2 paragraph gives an incomplete condition for the HTML-block failure.
> The other two are in the Option 2 and cost paragraphs.
>
> Round 1 follow-up
> -----------------
>
> | Round 1 finding | Status |
> | --------------- | ------ |
> | 1. Option 1 can't be identified | Fixed. "Everything in the section whose heading contains the tag, subsections included" matches what the default does for a tag in a heading (`R1`), so "subsumes option 1" now holds. |
> | 2. Cost paragraph leaves out the gather convention | Fixed. The new sentence is accurate (`R12`, and `R13` for a tag mid-section) and refers to "Details" for the remedy rather than restating it. |
> | 3. Ambiguous "such heading" | Fixed: the end-of-document rule is now its own sentence and applies to every fragment (`R2`, `R3`). The last sentence, which uses my suggested wording, says a heading encloses; see finding 1. |
> | 4. Rationale restates the general section | Fixed. Both passages are now short references with an `<xref>`. |
> | 5. "added to a section" too broad | Fixed (`R7` excludes `Before.`). Small wording issue: "after the fragment's tag join a fragment" introduces "the fragment" and then "a fragment"; "join it" reads better. Not counted as a finding. |
> | 6. Option 2 "fails in Markdown itself" | Fixed as suggested, and "saving escapes it" holds (`O1`). The suggested condition was incomplete, though; see finding 3. |
>
> Errors
> ------
>
> None found.
>
> Omissions and inaccuracies
> --------------------------
>
> None found.
>
> Trivial
> -------
>
> 1. **Trivial: "A heading ... encloses only itself" makes the heading the
>    subject.**
>    * Location: default-rule bullet, last sentence: "A heading followed
>      directly by one which ends its section encloses only itself."
>    * What's wrong: everywhere else in the bullet, a fragment encloses. The
>      sentence means a fragment whose tag is in such a heading. I suggested this
>      wording in round 1, so the slip is mine. A reader can work it out from
>      "Placing the tag in a heading" three sentences earlier.
>    * Evidence: `R5` (`## A <fragment id="frag"></fragment>` followed directly
>      by `## B`) gives `"<h2>A </h2>\n"`. `R6` (`### A ...` followed by `# B`)
>      gives `"<h3>A </h3>\n"`. The behavior is as described.
>    * Suggested fix: "A fragment in a heading followed directly by one which ends
>      its section encloses only that heading."
>
> 2. **Trivial: Option 2's text is never "replaced by backlinks", and the Client
>    doesn't replace it.**
>    * Location: Rationale, Option 2 paragraph: "the enclosed text would be
>      replaced by backlinks in the Client, or hoisted out of the tag".
>    * What's wrong: `hydrate_dom` calls `hoist_fragment_content(&dom)` first
>      ("Everything below treats a `<fragment>` as empty, so this comes first").
>      So the enclosed text is always moved out of the tag. Backlinks then fill
>      the empty tag, and the text is never replaced. The Server does this, in
>      `hydrate_dom`, not the Client; the Client only shows the result. Because
>      of the "or", a reader may think option 2 loses the text. The general
>      section says it doesn't: "Any content placed here is moved after the
>      fragment's closing tag".
>    * Evidence (`zz_r2_option2`, `O4`):
>      `Inline <fragment id="frag">enclosed *text*</fragment> end.` translates to
>      `<p>Inline <fragment contenteditable=false id=frag></fragment>enclosed <em>text</em> end.`
>      and saves back as
>      `"Inline <fragment id=\"frag\"></fragment>enclosed *text* end.\n"`. The
>      text survives, after the tag.
>    * Suggested fix: "Option 2 contradicts the rule that a fragment has no
>      content (see `<xref ref="cc-gKXTXIZnFm"></xref>`): the enclosed text is
>      hoisted out of the tag, so the tag could never mark where the text ends."
>
> 3. **Trivial: the HTML-block failure in Option 2 also needs a blank line
>    before the tag.**
>    * Location: Rationale, Option 2 paragraph: "unless a blank line follows it,
>      a line holding only `<fragment id="x">` starts an HTML block, so the
>      Markdown after it is left unparsed, and saving escapes it."
>    * What's wrong: an HTML block of this kind can't interrupt a paragraph. If
>      the tag's line directly follows a paragraph line, it is inline HTML in
>      that paragraph. The Markdown after it is then parsed, and nothing is
>      escaped. The paragraph's conclusion, "fragile", still holds, because that
>      form changes the source differently. The stated condition is incomplete;
>      I suggested it in round 1.
>    * Evidence (`zz_r2_option2`):
>      * `O1`: `"Before.\n\n<fragment id=\"frag\">\n*emph* text\n</fragment>\n\nAfter *b*.\n"`
>        translates to
>        `<p>Before.</p><fragment contenteditable=false id=frag></fragment> *emph* text <p>...`
>        and saves as
>        `"Before.\n\n<fragment id=\"frag\"></fragment> \\*emph\\* text\n\nAfter *b*.\n"`.
>        This is the case the Rationale describes, and the claim holds.
>      * `O3`: `"Before.\n<fragment id=\"frag\">\n*emph* text\n</fragment>\n\nAfter *b*.\n"`
>        translates to
>        `<p>Before. <fragment contenteditable=false id=frag></fragment> <em>emph</em> text<p>...`
>        and saves as
>        `"Before. <fragment id=\"frag\"></fragment> *emph* text\n\nAfter *b*.\n"`.
>        The Markdown is parsed and not escaped, but the lines are joined into
>        one.
>    * Suggested fix: "It is also fragile in Markdown: on a line of its own after
>      a blank line, `<fragment id="x">` starts an HTML block, so unless another
>      blank line follows it, the Markdown after it is left unparsed, and saving
>      escapes it."
>
> 4. **Trivial: "a `following` count ... shifts" suggests that the count
>    adjusts.**
>    * Location: Rationale, cost paragraph: "a `following` count, as in a source
>      file, shifts when blocks are inserted in its range."
>    * What's wrong: the count stays the same. The blocks it encloses change: an
>      inserted block pushes the last enclosed block out. "Shifts" can be read as
>      the count adjusting itself, which is the opposite of the cost meant.
>      "Details" says the same thing correctly ("`following` also works, but
>      needs updating as the section grows").
>    * Evidence: `R10`
>      (`P <fragment id="frag" following="1"></fragment>`, `One.`, `Two.`) gives
>      `"<p>P </p>\n<p>One.</p>\n"`. `R11`, the same with `New.` inserted after
>      the tag, gives `"<p>P </p>\n<p>New.</p>\n"`. `One.` drops out.
>    * Suggested fix: "and that a `following` count, as in a source file, must be
>      updated when blocks are inserted in its range."
>
> Verified claims
> ---------------
>
> Each claim below was checked against the code and, where marked, by a test's
> output:
>
> * Intro: a Markdown document's blocks are the top-level elements of its
>   rendered HTML. `hydrate_html` takes `get_dom_root(&dom).children` after
>   `hydrate_dom`, so this is after hoisting and before the gather lists are
>   inserted. The kinds listed are each one block: `R14` (`following="5"`)
>   stores `<p>`, `<blockquote>`, `<pre>`, `<table>`, `<hr>` and `<div>`, and not
>   `Out.`.
> * Default rule: the fragment runs from the block holding the tag to the next
>   heading of the same or a higher level, and subsections join it (`R1`:
>   `"<h2>A </h2>\n<p>One.</p>\n<h3>Sub</h3>\n<p>Two.</p>\n"`, which stops before
>   `## B`). "Current section" is the innermost one (`R8`: a tag under `###`
>   gives `"<p>P1 </p>\n<p>P2.</p>\n"`). Blocks before the tag are excluded
>   (`R7`: `"<p>P </p>\n<p>After.</p>\n<h3>Sub</h3>\n<p>S.</p>\n"`).
> * Default rule: a tag in a heading encloses that heading first, then its
>   section, because `top_level[..=start]` includes the heading, which sets the
>   section level (`R1`, `O5`).
> * Default rule: before the first heading, every heading ends the fragment
>   (`unwrap_or(6)`; `R4` stops at `######`). With no closing heading, the
>   fragment runs to the end of the document (`R2`, `R3`). A heading followed
>   directly by a closing heading encloses only itself (`R5`, `R6`; see
>   finding 1).
> * `following="n"` rule: the tag's block and the next `n` elements, and a heading
>   doesn't stop the count (`R9`:
>   `"<h2>A </h2>\n<h1>H1</h1>\n<h2>H2</h2>\n<p>P.</p>\n"`).
> * Rationale: option 1 (the section with subsections) is what a tag in a heading
>   gets (`R1`). Paragraphs added after the tag join, and those before it don't
>   (`R7`). A gather subsection enclosed by default makes the content an error
>   (`R12`, `R13`: `"<span class=\"cc-error\">a fragment may not contain a gather element</span>"`).
> * Rationale: the empty tag survives the save round trip (`O5`:
>   `"Parsing <fragment id=\"frag\"></fragment>\n----...\n\nText.\n"`). Hoisting
>   moves content out of a tag (`O2`, `O4`). The tight form of option 2 is left
>   unparsed and escaped on save (`O1`).
> * Rationale: source fragments also begin at the tag's block and have no end
>   tag, and `following` counts after that block (`following.unwrap_or(1)` in
>   `hydrating_walk_node`). This matches the general section.
> * Contradictions: none with "Details", "Rendering a fragment's content" or
>   "Testing". The cost paragraph's "'Details' above gives the remedy" matches the
>   last bullet of this section's "Details".
>
> Verdict
> -------
>
> Accept. The rules and the Rationale match the implementation, and the round 1
> fixes are correct. The four trivial findings are optional wording fixes. Two
> of them correct wording I suggested in round 1.
>
> Summary: 4 findings (0 errors, 0 omissions, 4 trivial)

#### Implementation review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 2 | No errors or omissions; the `FragmentHydration::following` doc covers the unused `Some(0)` of an unparsable value; a whole number too large for a `usize` clamps instead of being called not a whole number, with a test |
| 2 | 1 | One error: the overflow arm also clamped values such as `99999999999999999999x`, since the parser reports an overflow before reading the rest; guarded with an all-digits check and tested |
| 3 | 1 | No errors or omissions; the round 2 fix confirmed for signs, non-ASCII digits and source files; the overflow test given spaces and a `+` sign |

#### Last implementation review

Prompting Claude Opus 5.5 (a Claude Code agent started with no prior context,
working in its own git worktree) with `Review the implementation of the
following attribute for fragments in Markdown documents, writing findings to
impl-review-r3.md.` produced the following output. The prompt also named the
code and tests under review, and went on to say that this is round 3 and what
rounds 1 and 2 changed, to verify round 2's fix first (including signs,
non-ASCII digits and source files), to check the code against the "Fragments in
Markdown documents" and "Fragments and gather elements" sections and
`AGENTS.md`, to verify each finding with throwaway tests and edit no other
file, to report only findings which would change behavior, make a test pass or
fail wrongly, or mislead a reader and label smaller ones trivial, and to give
the format of the review. Its one trivial finding was applied, so nothing is
struck through.

> Implementation review, round 3: `following` in Markdown fragments
> =================================================================
>
> Scope
> -----
>
> Commit reviewed: `9a985e2` (branch `markdown-fragments`), in the worktree
> `wt-impl`. That commit applies round 2's one error. The review covers it and
> then the whole scope again.
>
> Checked in `server/src/processing.rs`:
>
> * The parsing of `following` in the `<fragment>` branch of `hydrating_walk_node`
>   (lines 2841-2878). This includes the new binding `count = following.trim()`
>   (line 2850), the guarded `IntErrorKind::PosOverflow` arm and its comment
>   (lines 2853-2868), and the computation of `end` with
>   `saturating_add(following.unwrap_or(1))` (line 2893).
> * The `FragmentHydration::following` field and its doc (line 2794).
> * `markdown_fragment_range`'s `following` branch (line 2352) and its call from
>   `render_markdown_fragment_content` (line 2300). Also its dispatch from
>   `store_fragment_contents`: a fragment with `error` set never reaches either
>   renderer.
> * The removal of `is_markdown`. `hydrate_dom` (line 1717) and `WalkContext`
>   (line 2749) have no such parameter or field. Both callers (lines 1098 and
>   1704) match the signature. The only remaining `is_markdown` is an unrelated
>   local in `translation.rs`.
>
> Checked in `server/src/processing/tests.rs`: `test_markdown_fragment_section`,
> `_mid_section`, `_before_first_heading`, `_following`, `_following_values`
> (with its new error value), `_contains_gather`, `_gathered`, and the helpers
> `markdown_fragment_content` and `markdown_fragment_contents`. I also checked
> `test_hydrate_fragment_following_overflow`, the source-file counterpart.
>
> I compared these against the following:
>
> * `cache-spec.md`, `cc-ZszaFgeYb4`: the default section rule, the
>   `following="n"` rule, Details, and "Rendering a fragment's content".
> * `cache-spec.md`, `cc-gKXTXIZnFm`: "`following` must be a whole number",
>   `following="0"` valid, clamping, and "If the `following` value cannot be
>   parsed to a whole number, an error message replaces the fragment content".
> * The commenting rules in `AGENTS.md`: what to comment, no history, and 80-column
>   wrapping.
>
> Method:
>
> * Read the diff of `9a985e2` and the code in scope.
> * Appended a throwaway test to `tests.rs` and ran it with `--nocapture`. It
>   printed each fragment's cached content for these `following` values:
>   * In Markdown:
>     * Sign cases: `"+"`, `"++1"`, `"++18446744073709551616"`,
>       `"+-18446744073709551616"`, `"-18446744073709551616"`,
>       `"-99999999999999999999"`, `"-0"`, `"+0"`.
>     * Non-ASCII digits: an Arabic-Indic `"٣"`, a full-width `"１"`, and each
>       appended to an overflowing value.
>     * Overflow followed by something else: `"18446744073709551616+"`,
>       `"99999999999999999999.5"`, `"99999999999999999999 1"`, and
>       `"1844674407370955161 6"`.
>     * Valid values: `"18446744073709551616"`, `" +18446744073709551616 "`, 30
>       digits with leading zeros, the overflow wrapped in no-break spaces,
>       `usize::MAX`, and `"2"`.
>   * In a source file: `"1"`, `"18446744073709551616"`,
>     `"99999999999999999999x"`, `"-99999999999999999999"`, `"+"`, and
>     `"++18446744073709551616"`. Also `"+18446744073709551616"` with a gather
>     element in a later block.
>   * Then restored `tests.rs` with `git checkout -- server/src/processing/tests.rs`.
> * `cargo test --lib processing::`: 111 passed, 0 failed.
> * `cargo test --lib fragment_following`: 6 passed.
> * `cargo test --lib test_markdown_fragment`: 22 passed.
> * `cargo fmt --check`: clean.
> * `cargo clippy --all-targets`: none of the warnings is in the scoped code. They
>   are the same as in round 2: `map(_).unwrap_or_default()` at
>   `processing.rs:2421` and `:2934` (the second is the `data-gather` parsing,
>   which moved down 13 lines because the arm grew), plus `webserver.rs:2023` and
>   the unused `tracing-subscriber`.
> * Measured every line in lines 2836-2878: the only lines over 80 columns are
>   code formatted by `rustfmt` (2847, 2865, 2872). No comment exceeds 80 columns.
>
> `git status` is clean.
>
> Summary
> -------
>
> The round 2 fix is correct and complete. An overflowing value is now clamped
> only when the trimmed value is all ASCII digits after one optional `+`. Every
> other value gives the "must be a whole number" error the spec requires. That
> covers a lone `+`, a doubled sign, a `-` sign, non-ASCII digits, and a non-digit
> after an overflow. It holds in Markdown documents and in source files, since
> the parsing is shared. Valid overflows still clamp, and a source-file fragment
> that is clamped this way still reports a gather element at the end of the file.
> The new comment on the arm describes the guard accurately and records the
> parser behavior that makes it necessary, without history. The new test value
> fails on the pre-fix code: round 2 recorded that code clamping
> `"99999999999999999999x"` to the end of the document.
>
> The rest of the scope is unchanged since round 2 and still matches the spec. I
> found one trivial gap in test coverage and nothing else.
>
> Round 2 follow-up
> -----------------
>
> | Round 2 finding | Status |
> | --------------- | ------ |
> | 1. Error: an overflowing value that isn't a whole number is clamped instead of reported as an error | Fixed, as suggested. The guard at lines 2859-2865 requires all ASCII digits after an optional `+`. `"99999999999999999999x"` is in the error list of `test_markdown_fragment_following_values` (line 3666), with a comment saying why it's there. The comment on the arm now matches what the code checks. Every invalid edge case listed under Method gives the error, and the valid overflows still clamp; see the output below. |
>
> Selected output of the throwaway test (the error `<span>` is shortened to
> `ERROR`, and the source-file lines show whether `let b = 2;` and the doc block
> `Mid.` after it were enclosed):
>
> ```
> REVIEW md "-99999999999999999999": ERROR ("-99999999999999999999")
> REVIEW md "18446744073709551616٣": ERROR ("18446744073709551616٣")
> REVIEW md "99999999999999999999１": ERROR ("99999999999999999999１")
> REVIEW md "18446744073709551616+": ERROR ("18446744073709551616+")
> REVIEW md "99999999999999999999 1": ERROR ("99999999999999999999 1")
> REVIEW md "000000000018446744073709551616": "<p>One.</p>\n<p>Two.</p>\n<p>Three.</p>\n"
> REVIEW md "\u{a0}18446744073709551616\u{a0}": "<p>One.</p>\n<p>Two.</p>\n<p>Three.</p>\n"
> REVIEW src "18446744073709551616": ok; has b: true, has Mid: true
> REVIEW src "99999999999999999999x": ERROR ("99999999999999999999x")
> REVIEW src "-99999999999999999999": ERROR ("-99999999999999999999")
> REVIEW src+gather: <span class="cc-error">a fragment may not contain a gather element</span>
> ```
>
> Errors
> ------
>
> None.
>
> Omissions and inaccuracies
> --------------------------
>
> None.
>
> Trivial
> -------
>
> 1. **The `+` branch of the overflow guard is untested.**
>
>    * Location: `processing.rs`, the `.strip_prefix('+').unwrap_or(count)` in the
>      `PosOverflow` guard (lines 2861-2862). Tests:
>      `test_markdown_fragment_following` (line 3384) and
>      `test_markdown_fragment_following_values` (line 3662).
>    * What's wrong: the only overflowing whole number in the tests is
>      `"18446744073709551616"`, which has no sign. If the `strip_prefix('+')`
>      call were dropped, `"+18446744073709551616"` would become an error while
>      `"+5"` still parses. All tests would still pass. The code is correct today,
>      so this only matters for a later regression.
>    * Evidence (throwaway test, current code):
>
>      ```
>      REVIEW md " +18446744073709551616 ": "<p>One.</p>\n<p>Two.</p>\n<p>Three.</p>\n"
>      REVIEW md "+0": "<p>One.</p>\n"
>      REVIEW md "+": "<span class=\"cc-error\">the \"following\" attribute (\"+\") must be a whole number</span>"
>      REVIEW md "++18446744073709551616": "<span class=\"cc-error\">the \"following\" attribute (\"++18446744073709551616\") must be a whole number</span>"
>      ```
>
>    * Suggested fix (optional): change the overflow case in
>      `test_markdown_fragment_following` to `" +18446744073709551616 "`. That
>      one value exercises the trim, the sign, and the clamp.
>
> Verdict
> -------
>
> Approve. The round 2 error is fixed exactly as suggested. The fix gives the
> spec's error for every non-whole-number value tried, and it still clamps
> genuine whole numbers in both Markdown documents and source files. The tests in
> scope pass, and `fmt` and `clippy` report nothing in the scoped code. The
> `following` implementation, its comments, its tests, and the `is_markdown`
> removal match `cc-ZszaFgeYb4`, `cc-gKXTXIZnFm`, and the `AGENTS.md` commenting
> rules. The one trivial item is optional.
>
> Summary: 1 finding (0 errors, 0 omissions, 1 trivial)

### Nurlybek Orynbassar

GitHub userid: noxfurry

#### Contributions

Reviewed the implementation of Markdown fragments in the Server over two LLM
review rounds, fixing two misleading comments and adding a test for the
comments a fragment's content holds, and brought the trimmed "Rendering a
fragment's content" subsection through two more specification review rounds.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 5 | 2 | No errors; every claim of the trimmed subsection confirmed against the code; a short line reflowed to 80 columns; a missing row in the "Testing" table left to that subsection's author |
| 6 | 0 | No findings; the round 5 fix confirmed, and the subsection judged accurate and cohesive with the surrounding sections |

#### Last specification review

Prompting Claude Opus 5.5 (a Claude Code agent started with no prior context)
with `Review only the section named "Rendering a fragment's content" under
"Fragments in Markdown documents" in server/src/processing/cache-spec.md,
writing findings to review.md in the repo root.` produced the following output.
The prompt went on to say that this is round 6, that the section had been cut
down after instructor feedback and the removed material shouldn't be asked for
again, that round 5's finding on the "Testing" table belongs to that
subsection's author, to check each claim against the code with throwaway tests
and the section's cohesion with the surrounding sections and `AGENTS.md`, to
report only findings which would mislead a reader or an implementer and label
smaller ones trivial, and to give the format of the review. It had no findings,
so nothing is struck through.

> Review: "Rendering a fragment's content" (round 6)
> =================================================
>
> Scope
> -----
>
> The subsection "Rendering a fragment's content" (lines 264-277) under
> "Fragments in Markdown documents" in `server/src/processing/cache-spec.md`, on
> branch `markdown-fragments` at commit `ab49071`. Each claim was checked against
> `render_markdown_fragment_content`, `markdown_fragment_range`,
> `node_outer_html`, `CLEAN_FRAGMENT_HTML`, and the source-file path through
> `store_fragment_contents` / `render_fragment_content` in
> `server/src/processing.rs`, and against the Markdown fragment tests in
> `server/src/processing/tests.rs`. The section's fit with the rest of "Fragments
> in Markdown documents", with "Fragments and gather elements", with "HTML
> cleaning", and with `AGENTS.md` was also checked. Material removed after
> instructor feedback is not requested back, and the "Testing" table (round 5's
> finding 1) is left to the teammate who owns that subsection.
>
> Summary
> -------
>
> The section is accurate, keeps only what is specific to Markdown, and now
> wraps cleanly at 80 columns. Every claim holds in the code and in a throwaway
> test. No findings remain.
>
> Round 5 follow-up
> -----------------
>
> | # | Finding | Status |
> | - | ------- | ------ |
> | 1 | The "Testing" table lists no test for this section's rules | Outside this section; passed to the owner of "Testing" |
> | 2 | Line 271 wrapped short | Fixed by `ab49071`: lines 266-273 are reflowed, each line is filled, and none exceeds 80 columns |
>
> Findings
> --------
>
> None.
>
> Claims verified:
>
> * Content is the outer HTML (`node_outer_html`) of each enclosed top-level
>   node, in document order, passed through `CLEAN_FRAGMENT_HTML` -- the same
>   cleaner `render_fragment_content` applies to a source file's doc blocks, so
>   "cleaned as for any fragment" and the link to "HTML cleaning" are correct.
> * Comments and whitespace between and after the enclosed blocks are kept, up
>   to the next block outside the fragment; those before the first enclosed
>   block are not. `markdown_fragment_range` starts at the node holding the tag
>   and ends at the next element (`following`) or closing heading (section), and
>   `CLEAN_FRAGMENT_HTML` sets `strip_comments(false)`. A throwaway test (run
>   with `CARGO_TARGET_DIR` outside the repo, then removed; the tree is clean)
>   stored `<h2>A </h2>\n<p>Text.</p>\n<!-- mid -->\n<h3>Sub</h3>\n<p>P</p>\n<!--
>   tail -->\n` for a section preceded by `<!-- pre -->` and ended by `## B`, and
>   kept a comment at the document's end. `_comments_at_edges` covers the
>   `following` mode.
> * No `cc-fragment-*` wrappers, line numbers, or indents are emitted; those come
>   only from `render_fragment_content`. This agrees with the "Details" list,
>   which excepts the rule on reproducing a source file's layout.
> * A `##` section gathered under an `<h4>` shows an `<h2>`: in the throwaway
>   test, the gather list read `...:<h2>S</h2><p>T.</div>`.
> * Style: Markdown headings and lists follow the surrounding sections, and every
>   line of the section is within 80 columns.
>
> Verdict
> -------
>
> Accurate, cohesive with the surrounding sections, and compliant with
> `AGENTS.md`. Ready for sign-off.

#### Implementation review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 4 | No errors; a stale comment which called Markdown fragments an error rewritten; "this level or lower" corrected to "this level or a higher one"; a test added for comments before the first and after the last enclosed block; a tag written over two lines left as its own block, which the spec allows |
| 2 | 2 | No errors; the round 1 fixes confirmed; the new test given a block after its trailing comment |

#### Last implementation review

Prompting Claude Opus 5.5 (a Claude Code agent started with no prior context)
with `Review the implementation of the "Fragments in Markdown documents" section
of server/src/processing/cache-spec.md in server/src/processing.rs, writing
findings to impl-review-round2.md in the repo root.` produced the following
output. The prompt also named the functions and tests under review, and went on
to say that this is round 2, to check the fixes for round 1, to check the code
against the section and `AGENTS.md`, to verify each finding with throwaway
tests and edit no other file, to report only findings which would change
behavior, make a test pass or fail wrongly, or mislead a reader and label
smaller ones trivial, and to give the format of the review. Strikethrough marks
Trivial 1, which I deemed irrelevant here: the table it names belongs to the
"Testing" subsection, which its author maintains. Trivial 2 was applied.

> Implementation review, round 2: Markdown fragments
> ==================================================
>
> Scope
> -----
>
> The implementation of "Fragments in Markdown documents" (`cc-ZszaFgeYb4`,
> including "Rendering a fragment's content") in `server/src/processing.rs`:
> `enum FragmentSource` and its Markdown branch in `store_fragment_contents`,
> `render_markdown_fragment_content`, `markdown_fragment_range`,
> `heading_level`, `contains_node`, `node_outer_html`, and the call in
> `hydrate_html`; plus the tests `test_markdown_fragment_*` and
> `test_hydrate_fragment_in_markdown` in `server/src/processing/tests.rs`.
> Checked against the spec and `AGENTS.md` (comment style, parameter and return
> comments, 80-column wrapping), and the round 1 fixes in commit 7485d30.
>
> Summary
> -------
>
> The code still does what the section specifies, and the round 1 fixes are
> correct. All 24 tests pass (`cargo test --lib -- markdown_fragment
> test_hydrate_fragment_in_markdown test_hydrate_html`), `cargo fmt --check` is
> clean, and no comment line added on the branch exceeds 80 columns. A throwaway
> probe test (appended to `tests.rs`, run, then removed; `git status` clean)
> confirmed: a comment just before the heading that ends a section is kept; with
> `following="0"`, a comment before the next block is kept and that block isn't;
> cleaning strips explicit and `id="*"` ids from the stored content; a
> cross-reference in a Markdown fragment is re-hydrated to lead from the gathering
> file (`c.md#tgt` stored in `sub/b.md`, `sub/c.md#tgt` in `a.md`); duplicate ids
> store the first fragment; `<h7>` and a heading inside `<hgroup>` bound nothing.
> The only findings are two small gaps around the new test.
>
> Round 1 follow-up
> -----------------
>
> | Round 1 finding | Status |
> | --- | --- |
> | Omission 1: stale comment at the `hydrate_html` call site | Fixed. The comment now says `hydrate_html` hydrates fragments and points to `markdown_fragment_range`; accurate, under 80 columns. |
> | Omission 2: "this level or lower" in `markdown_fragment_range` | Fixed. Now "this level or a higher one (`#` is higher than `##`)", matching the spec, the doc comment, and `level <= section_level`. |
> | Trivial 1: comments at the fragment's edges untested | Partly fixed. `test_markdown_fragment_comments_at_edges` added and passes; the spec's test table wasn't updated (Trivial 1 below). |
> | Trivial 2: a two-line tag is its own block | Left on purpose; not raised again. |
>
> Errors
> ------
>
> None.
>
> Omissions and inaccuracies
> --------------------------
>
> None.
>
> Trivial
> -------
>
> 1. ~~**The spec's test table omits the new test.**
>    *Where:* `cache-spec.md`, "Testing" under `cc-ZszaFgeYb4`, the table
>    introduced by "The tests for each rule are:".
>    *What:* `test_markdown_fragment_comments_at_edges` is in no row, and no row
>    covers "Rendering a fragment's content". The table claims to map every rule
>    to its tests and says a rule change needs a matching test change, so a reader
>    can't find this rule's test from it. Round 1 suggested adding the row.
>    *Verified:* Read the table; `grep` finds the test name only in `tests.rs`.
>    *Fix:* Add a row such as "Rendering a fragment's content |
>    `_comments_at_edges`, `_following_counts_only_elements`".~~
>
> 2. **The new test doesn't exercise "up to the next block outside the
>    fragment".**
>    *Where:* `test_markdown_fragment_comments_at_edges`.
>    *What:* The trailing comment is the last thing in the document, so the test
>    can't tell "up to the next block" from "to the end of the document" for a
>    fragment with `following`. The code is right: the probe
>    `<fragment id="frag" following="0"></fragment>Start.` / `<!-- c -->` /
>    `Next.` stores `<p>Start.</p>\n<!-- c -->\n`.
>    *Fix:* Append a block such as `Excluded.` after `<!-- After. -->` in the
>    test's source; the expected string is unchanged.
>
> Verdict
> -------
>
> The implementation matches the spec, and commit 7485d30 applied the round 1
> findings correctly without introducing new problems: both rewritten comments are
> accurate and wrapped, and the new test passes for the right reason. Section
> bounds, `following` counting and clamping, top-level-only blocks and headings,
> gather-element detection, comment and whitespace handling at the edges, and
> cleaning and cross-reference re-hydration of the stored content all behave as
> specified. The two trivial items are optional polish; the code is ready.

### Miras Shaltayev

GitHub userid: miras-kbtu

#### Contributions

Completed the test table of the "Testing" subsection and brought the subsection
through three more specification review rounds, and reviewed the Markdown
fragment tests over two LLM review rounds, adding cases for rules which no test
could catch and strengthening checks which could pass wrongly.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 3 | 4 | No factual errors; tests added to or moved between the table's rows, "Overlapping" renamed "Nested", and the full path of `tests.rs` given |
| 4 | 4 | No factual errors; `_gathered` now gathers under an `<h4>`, so it shows a heading keeps its level; the shared-rules row no longer claims to be complete; the sentence about translation order narrowed to other documents |
| 5 | 5 | All trivial; `_section_grows` added to "Where a section ends", and "complete strings" corrected to "complete values" |

#### Last specification review

Prompting Claude Opus 5.5 (a Claude Code agent started with no prior context)
with `Review only the section named "Testing" under "Fragments in Markdown
documents" in server/src/processing/cache-spec.md.` produced the following
output. The prompt went on to say that this is round 5, what the earlier rounds
had changed, not to ask for the removed subsections, to check each claim against
the code and the section's cohesion with the surrounding sections and
`AGENTS.md`, and to label smaller findings trivial. Strikethrough marks findings
I deemed irrelevant: 3 repeats the "Details" list, 4 asks for tests of rules
which share their code with tested ones, and 5 concerns the order of
subsections which other team members own.

> **Scope**
>
> I reviewed only the "Testing" subsection, `server/src/processing/cache-spec.md:290-339`. I checked each claim against these sources:
>
> - The 23 tests in `server/src/processing/tests.rs:3243-3897`.
> - `render_markdown_fragment_content` and `markdown_fragment_range` in `server/src/processing.rs:2285-2375`.
> - The Markdown path of `source_to_codechat_for_web` at `server/src/processing.rs:1020-1031`.
> - The surrounding subsections and `AGENTS.md`.
>
> I did not run the tests. The environment required approval for `cargo test`, so I made sure of the claims by reading the code.
>
> **Claims that I verified as correct**
>
> - The section names 22 tests with the `test_markdown_fragment_*` prefix, plus `test_hydrate_fragment_in_markdown`. The table lists each of these tests, and there are no other tests with these names.
> - Each test uses a new `Cache` or `None`. With `None`, the code makes a throwaway cache (`processing.rs:1010-1012`), so no test shares state.
> - The three kinds of result agree with the assertions. "Most tests" check stored content: 17 of the 23 tests do.
> - The note about minification is correct. Stored content keeps `<h2>Section </h2>` (`_section_end`), and `minify` runs on the translated document after hydration (`processing.rs:1027`), so the gather list shows `<h2>Section</h2>` (`_gathered`).
> - The explanation of the translation order in `_gathered` and `_section_grows` agrees with the tests and with their comments.
> - Each table row agrees with what its tests check. For example, `_gathered` shows a `##` section under an `<h4>`, as "Rendering a fragment's content" says.
> - The reason for no browser test is correct. The Client has no code for `<fragment>` tags. `overall_5.rs` already has browser tests for fragment tags in source files. The reason also agrees with the "Testing" section of `AGENTS.md`.
>
> **Findings**
>
> No finding would mislead a reader or an implementer. All five findings below are trivial.
>
> 1. Trivial: the table puts `_section_grows` in the row "Some rules shared with source files". The comment on the test says that it checks a Markdown rule: "a block added to a fragment's section joins the fragment with no change to the tag". The Rationale gives this rule as a Markdown benefit. An implementer who changes the default section rule will look at "Where a section ends" and can miss this test. Add `_section_grows` to that row, or move it there.
>
> 2. Trivial: line 312 says that tests "compare complete strings ... or make sure that no fragment is stored". `_section_grows` also compares `FileStatus` values, which are neither of these. Change the sentence to "compare complete values".
>
> 3. ~~Trivial: line 303 says that stored content "is what a gather element displays". Line 315 then says that the gather list shows a minified form, and the "Details" list says that a gather element re-hydrates cross-reference links. Change line 303 to "which a gather element displays, minified".~~
>
> 4. ~~Trivial: line 339 says "A change to these rules needs a matching change to these tests". This can make a reader think that all of the rules have tests. No test covers these three rules:~~
>    - ~~Overlapping fragments. Line 263 says that fragments "may overlap or nest", but only nesting has a test (`_nested_sections`).~~
>    - ~~A tag paragraph before a thematic break. Only the code-block case has a test (`_in_code`).~~
>    - ~~Save back to source for a tag in a heading, which is the recommended placement. Only `test_hydrate_fragment_in_markdown` calls `codechat_for_web_to_source`, and it uses a tag alone in its paragraph. The Rationale says that the round trip on save works "without change".~~
>
>    ~~Add tests for these rules, or say that the table lists the tests that exist and does not claim full coverage.~~
>
> 5. ~~Trivial: the order of the subsections is Rendering → Testing → Rationale → the "Implementation of ..." gather heading. The Rationale is about the definition, so Testing comes between the definition and its rationale. Move Testing after Rationale, just before the gather heading. Then the order agrees with the `AGENTS.md` rule that the implementation follows the specification.~~
>
> **Verdict**
>
> The section is accurate and agrees with the code, the tests, the surrounding subsections, and `AGENTS.md`. You can accept it as it is. Findings 1 to 5 are optional small edits. Of these, finding 4 (save back for a tag in a heading) is the only gap in the tests themselves.

#### Implementation review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 12 | All tests passed, but some could pass wrongly; added cases for the section level of a fragment outside a heading, a tag in a `<div>`, a tag before a code block, and a gather heading at the section's level; `_gathered` and `_section_grows` strengthened; two comments corrected |
| 2 | 4 | The new `<div>` case couldn't fail, so a block was put before its tag; two long comment lines wrapped |

#### Last implementation review

Prompting Claude Opus 5.5 (a Claude Code agent started with no prior context)
with `Review the tests for the "Fragments in Markdown documents" section of
server/src/processing/cache-spec.md.` produced the following output. The prompt
went on to name the tests, to say that this is round 2 and what round 1 had
fixed, to run the tests, and to check them against the section, the code, and
`AGENTS.md`. Findings 1 and 4 were applied. Strikethrough marks findings I
deemed irrelevant: 2 and 3 are optional hardening of tests which already check
their rules.

> I found one real gap and three trivial items. All 23 tests pass, and they match the section and the code closely.
>
> ## Scope
>
> - **Tests reviewed:** `test_hydrate_fragment_in_markdown` and the 22 `test_markdown_fragment_*` tests in `server/src/processing/tests.rs` (lines 3243–3897).
> - **Checked against:** the "Fragments in Markdown documents" section of `cache-spec.md` (lines 220–339), `markdown_fragment_range` and `render_markdown_fragment_content` in `processing.rs` (lines 2285–2388), `Cache::update_fragment_content`, and the comment rules in `AGENTS.md`.
> - **Test run:** `cargo test --lib markdown_fragment` passed 22 of 22, and `cargo test --lib test_hydrate_fragment_in_markdown` passed 1 of 1.
> - **Not reported again:** the items you left on purpose in round 1 (overlap, comment edges in default mode, whitespace in `following`, shared rules).
> - **Test table:** the table in "Testing" lists all 23 tests, and each test does what its row says.
>
> ## Findings
>
> **1. The `<div>` case in `_nested_block` cannot fail for the rule it covers.** `tests.rs:3547-3550`
>
> - **The rule:** a fragment in an HTML container begins with that entire top-level block.
> - **The problem:** in this case the tag is the first thing in the `<div>`, and the `<div>` holds no other block. The nearest block that holds the tag is therefore the top-level block.
> - **The result:** an implementation that starts at the nearest block, and not at the top-level block, gives the same content, `<div>Boxed</div>\n<p>After.</p>\n`. The case only shows that a tag in a `<div>` is found.
> - **Why the other cases do not have this problem:** the quote case puts `Quote.` before the tag, and the table case puts the header row before the tag.
> - **The round-1 fix:** it added this case to cover the HTML-container rule, so the rule is still not really tested.
> - **Fix:** put a block before the tag inside the container. For example, use the source `"<div>\n<p>Before.</p>\n<p><fragment id=\"frag\"></fragment>Boxed</p>\n</div>\n\nAfter.\n"`. The expected content is then `"<div>\n<p>Before.</p>\n<p>Boxed</p>\n</div>\n<p>After.</p>\n"`. I did not run this variant, so check the exact newlines when you make the change.
>
> ~~**2. Trivial: `_gather_in_own_block` also checks output that has nothing to do with its rule.** `tests.rs:3893`~~
>
> - ~~The expected document has `<span data-gather=frag id=gath>` with no `cc-gather` class. The class is missing because `AMMONIA_OPTIONS` allows `cc-gather` only on `h1`–`h6`, `p` and `div` (`processing.rs:1228-1244`).~~
> - ~~The expected document also ends with a stray `<p>`. The stray `<p>` comes from the gather list `<div>`, which hydration puts inside the paragraph.~~
> - ~~**The result:** a correction to either detail makes this test fail, but the rule under test (the error, and the backlinks that stay) still holds.~~
> - ~~**Fix:** keep the full-string check on the tag's backlinks. Check the error through the stored content: `cache.files[...].fragments["frag"].content`. Alternatively, add a short comment that says the stray `<p>` and the missing class are known artifacts.~~
>
> ~~**3. Trivial: in `_section_grows`, the `Outdated` check has no control.** `tests.rs:3782-3786`~~
>
> - ~~The test does not show that `a.md` becomes outdated because the section grew.~~
> - ~~Suppose a regression made every new translation of `b.md` mark `a.md` outdated, even with no change. The test still passes in that case.~~
> - ~~The last assertion does not catch this regression, because the test translates `a.md` itself.~~
> - ~~**Fix:** before the grown translation, translate `section` again with no change, and make sure that `a.md` stays `UpToDate`.~~
>
> **4. Trivial: two comment lines are longer than the 80 columns that `AGENTS.md` allows.**
>
> - `tests.rs:3273` has 81 columns.
> - `tests.rs:3534` has 90 columns.
> - **Fix:** wrap the two lines again.
>
> ## Verdict
>
> The tests are correct and complete for the specified rules, with one exception: finding 1 leaves the HTML-container part of the rule with no real check. Fix finding 1 and the tests are ready. Findings 2–4 are optional.

### Aidyn Tazhibay

GitHub userid: aidyntazhibai

#### Contributions

After the instructor's feedback removed my "Examples" subsection, I took over
the "Details" list and revised it over four specification review rounds, and
reviewed the code that implements it over two implementation review rounds,
whose main fix was matching heading names exactly (`h1` to `h6`), so that an
element such as `<h01>` no longer ends a section.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 7 | No factual errors; a tag just above a heading encloses an empty paragraph; a nested heading starts no section; an "Implementation of ..." gather subsection inside a fragment is an error |
| 2 | 6 | Corrected round 1's error: a lower-level heading below a lone tag joins the fragment (checked with a throwaway test); a fragment can't enclose one list item; a code block needs a tag paragraph before it; a gather heading at the section's level ends the section |
| 3 | 7 | No contradictions with the code; `following="1"` is only needed to enclose one block; the gather-heading advice notes the `AGENTS.md` convention |
| 4 | 1 | Both round 3 fixes confirmed; one trivial finding applied: a heading counts as top-level in the rendered HTML, so a heading written inline in a paragraph ends the section |

#### Last specification review

Claude Opus 5.5 (Claude Code, medium effort), in a new session, was prompted
with: `Review the "Details" list under "Fragments in Markdown documents" in
server/src/processing/cache-spec.md, writing findings to review.md.` The rest of
the prompt said that this was round 4, asked it to check round 3's two applied
fixes and not to raise round 3's rejected findings again, to check each claim
against the code and tests with throwaway tests, to report only findings that
would mislead a reader and to avoid overspecification, gave the format, and
said that it was reviewing a student's clone and should write only `review.md`.
Its one finding was applied, so nothing is struck through.

> Review, round 4: "Details" of Fragments in Markdown documents
> ==============================================================
>
> Scope
> -----
>
> The five-bullet "Details" list under "Fragments in Markdown documents"
> (`server/src/processing/cache-spec.md`, lines 243-273), checked against
> `markdown_fragment_range`, `heading_level` and `contains_node` in
> `server/src/processing.rs`, `render_markdown_fragment_content` (which applies
> the gather-element rule), and the `test_markdown_fragment_*` and
> `test_hydrate_fragment_in_markdown` tests in `server/src/processing/tests.rs`.
> Five cases not covered by those tests were run in a throwaway test (built with
> `CARGO_TARGET_DIR` outside the repository, then removed; the working tree is
> clean):
>
> | Input                                                                  | Fragment content                          |
> | ---------------------------------------------------------------------- | ----------------------------------------- |
> | `## A <fragment>` / `One <h2>X</h2> two.` / `Three.`                   | `<h2>A </h2><p>One </p>`                  |
> | tag paragraph with `following="1"` / `---` / `After.`                  | `<p></p><hr>`                             |
> | `### S <fragment>` / text / `#### Sub` / text / `<h3 data-gather>`     | `S`, text, `Sub`, text -- no error        |
> | tag paragraph / `### H` (before the first heading)                     | `<p></p>`                                 |
> | `## A` / tag line directly above a fenced code block / `After.`        | `<p></p>`, the code block, `<p>After.</p>` |
>
> Round 3's rejected findings 3-7 are not raised again.
>
> Summary
> -------
>
> Every claim in the list matches the code and is either tested or was confirmed
> by the throwaway test. Both round-3 fixes are correct. One trivial finding
> remains; nothing would mislead an implementer.
>
> Round 3 follow-up
> -----------------
>
> | Round 3 finding | Status | Check |
> | --------------- | ------ | ----- |
> | 1. The gather-heading advice conflicted with the `AGENTS.md` convention | Fixed | The list now says that the default encloses an "Implementation of ..." gather heading placed in a subsection as `AGENTS.md` does (its `<h4>` "subheading"), and recommends writing it at the section's own level for Markdown documents. `markdown_fragment_range` ends the range at a heading of level <= the section's (exclusive), so the gather heading is outside the range. `test_markdown_fragment_contains_gather` covers it (third case), and the throwaway test confirms it when a lower-level subsection comes before the gather heading. The note that `following` also works but needs updating is accurate. |
> | 2. When `following="1"` is needed | Fixed | The text now gives the reason (a code block or thematic break can't hold a tag, so a tag paragraph must come before it) and the purpose (enclose only that block rather than the rest of the section). `test_markdown_fragment_in_code` confirms this for a code block and the throwaway test confirms it for `---`. Without `following`, the fragment runs to the end of the section, as bullet 3 says. |
>
> Findings
> --------
>
> ### 1. A heading written inline in a top-level paragraph does end the section (trivial)
>
> Bullet 2 says only a top-level heading ends a section and that "a heading nested
> in another block ends nothing". A reader may think `One <h2>X</h2> two.` puts
> the heading inside a paragraph. It does not: Markdown passes the inline HTML
> through, and the HTML parser closes the `<p>` at `<h2>`. The heading becomes
> top-level and ends the section, so the fragment's content is
> `<h2>A </h2><p>One </p>`, which cuts the paragraph in two. This follows from
> bullet 1 ("Blocks are counted in the rendered HTML"), so the rule is not wrong.
> At most, add "in the rendered HTML" after "top-level heading" in bullet 2.
> Leaving it as is would also be fine.
>
> Verdict
> -------
>
> The "Details" list is accurate and ready as written. Both round-3 fixes check
> out against the code and tests. The one finding is trivial and optional.


#### Implementation review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 6 | `heading_level` matches the names `h1` to `h6` exactly, so `<h01>` no longer ends a section, with a test which fails on the old code; the doc comment cross-references the spec; a comment on comments between blocks corrected |
| 2 | 2 | No errors or inaccuracies; round 1's fixes confirmed correct; a doc comment reflowed |

#### Last implementation review

Claude Opus 5.5 (Claude Code, medium effort), in a new session, was prompted
with: `Review the implementation of the "Details" list under "Fragments in
Markdown documents" in server/src/processing/cache-spec.md, writing findings to
impl-review-round2.md in the repo root.` The rest of the prompt named the code
and tests, asked it to check round 1's fixes and the code against each rule and
`AGENTS.md` with throwaway tests, to report only findings that would change
behavior, a test's result, or mislead a reader, gave the format, and said that
it was reviewing a student's clone and should write only that file.

Trivial finding 1 was applied. Trivial finding 2 is struck through: an `<xref>`
in a doc comment is the project's convention for linking to the spec (the
review notes that `processing.rs` already does this), the CodeChat Editor
renders it as a link, and `cargo doc` output is not how this project's
documentation is read.

> Implementation review, round 2: Markdown fragment Details
> =========================================================
>
> Scope
> -----
>
> The "Details" list under "Fragments in Markdown documents"
> (`cc-ZszaFgeYb4`) in `server/src/processing/cache-spec.md`, and through its
> last bullet the "Details" list of "Fragments and gather elements", checked
> against `markdown_fragment_range` and `heading_level` in
> `server/src/processing.rs` (with their caller `render_markdown_fragment_content`)
> and the `test_markdown_fragment_*` tests in `server/src/processing/tests.rs`, at
> commit `0bd98b8`. Round 1's fixes (commit `6981506`) were re-checked
> individually. Style was checked against `AGENTS.md`.
>
> Verification:
>
> * All 22 `test_markdown_fragment_*` tests pass.
> * A throwaway test, run in a copy of the repository with `CARGO_TARGET_DIR`
>   outside it, confirmed the following behaviors of the current code:
>   * an uppercase `<H2>` at the top level ends a `##` section;
>   * `<h7>`, `<h0>`, `<h1x>`, `<h001>` and `<h06>` do not end it;
>   * a fragment before the first heading ends at an `<h6>`;
>   * a tag paragraph with `following="1"` before a thematic break encloses
>     `<p></p>\n<hr>\n`;
>   * two overlapping `following` fragments each enclose their own blocks.
> * In the same copy, `heading_level` was reverted to its pre-`6981506` body. The
>   new `<h01>` case in `test_markdown_fragment_heading_bounds` then fails, and so
>   do the `h001` and `h06` throwaway cases. The new test therefore catches the
>   bug it was written for.
> * The copy and the throwaway test were deleted afterwards; the working tree is
>   clean apart from this file.
> * `rustfmt --check` accepts `processing.rs`.
>
> Summary
> -------
>
> Round 1's four actionable items are all fixed correctly, and the fixes
> introduce no new problems. `heading_level` now matches exactly the six heading
> names. html5ever lowercases tag names, so raw HTML such as `<H2>` still counts
> as a heading. The new test discriminates between the old and new code. The xref
> resolves to the spec section, and the reworded comment about whitespace and
> comments matches what the `following` and default branches do. The code still
> does what each Details rule says. Only two trivial items remain.
>
> Round 1 follow-up
> -----------------
>
> | Round 1 item | Status | Notes |
> | --- | --- | --- |
> | Omission 1: `heading_level` accepts `<h01>` etc. | Fixed | Exact `match` on `"h1"`–`"h6"`. A new test case fails under the old code and passes now. |
> | Trivial 1: spec named by title, not xref | Fixed | `<xref ref="cc-ZszaFgeYb4"></xref>` resolves to the `<h3>` at `cache-spec.md` line 220, the same style used at `processing.rs` line 1685. |
> | Trivial 2: "ride along with the elements around them" | Fixed | Now "the element before them", which is exact for both branches (see `test_markdown_fragment_comments_at_edges`). |
> | Trivial 3: a tag split over lines is an HTML block | Not addressed | Optional; still neither in the spec nor tested. |
> | Trivial 4: untested Details (thematic break, overlap, missing id, xref) | Not addressed | Optional. The thematic-break and overlap cases were verified correct by throwaway tests this round. |
> | Trivial 5: code lines over 80 columns | No action needed | Unchanged: line 2373 is 90 columns, which `rustfmt` accepts. The new test lines 3833 and 3838 (91 columns) follow the neighboring cases. |
>
> Errors
> ------
>
> None.
>
> Omissions and inaccuracies
> --------------------------
>
> None.
>
> Trivial
> -------
>
> 1. The rewrap of `markdown_fragment_range`'s doc comment for the xref left a
>    ragged paragraph: line 2328 ("`following` attribute, it encloses that many
>    further top-level") ends at 66 columns, while the lines around it run to
>    73–80. Reflowing the paragraph would restore even wrapping. All lines are
>    within 80 columns.
> 2. ~~rustdoc renders `<xref ...></xref>` as an empty unknown element, so in
>    `cargo doc` that sentence reads "encloses; gives the rationale." This is
>    the project's established convention (`processing.rs` line 1685 does the
>    same), and the CodeChat Editor renders it as intended, so no change is
>    needed. It is noted only because the comment is `///`.~~
>
> Verdict
> -------
>
> Round 1's fixes are correct and complete, and they introduce no new problems.
> The implementation matches every rule in the Details list. The tests check each
> rule with exact expected output and pass, and the new test demonstrably guards
> the fixed bug. The two remaining items are cosmetic. Ready.
