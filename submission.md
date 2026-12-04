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

After the instructor's feedback removed my "Examples" subsection and merged my
"Edge cases and errors" into "Details", I took over "Details" and revised it
over three LLM review rounds, checking its new claims about lone tags with a
throwaway test.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 7 | No factual errors; a tag just above a heading encloses an empty paragraph; a nested heading starts no section; an "Implementation of ..." gather subsection inside a fragment is an error |
| 2 | 6 | Corrected round 1's error: a lower-level heading below a lone tag joins the fragment (checked with a throwaway test); a fragment can't enclose one list item; a code block needs a tag paragraph before it; a gather heading at the section's level ends the section |
| 3 | 7 | No contradictions with the code; `following="1"` is only needed to enclose one block; the gather-heading advice notes the `AGENTS.md` convention |

#### Last specification review

Prompting Claude Opus 5.5 (Claude Code, medium effort), in a new session, with
`Review the "Details" list under "Fragments in Markdown documents" in
server/src/processing/cache-spec.md, writing findings to review.md.` produced
the following output. The session also received a short note that it was
reviewing a student's clone for a course assignment and should write only
`review.md`. Findings 1 and 2 were applied. A struck-through heading marks a
finding I deemed irrelevant: findings 3 and 4 are about style, 5 asks for tests
in code other team members own, 6 repeats the Rationale, and 7 concerns the
general rules for all fragments, not Markdown ones.

> Review: "Details" of "Fragments in Markdown documents"
> =====================================================
>
> Scope: the five-bullet "Details" list under
> `<h3 id="cc-ZszaFgeYb4">Fragments in Markdown documents</h3>` in
> `server/src/processing/cache-spec.md` (lines 243-272). I read each bullet against
> the implementation it describes (`markdown_fragment_range`,
> `render_markdown_fragment_content`, `heading_level`, and `contains_node` in
> `server/src/processing.rs`, lines 2285-2404) and against the
> `test_markdown_fragment_*` tests in `server/src/processing/tests.rs`.
>
> Summary
> -------
>
> I found **no place where the Details contradict the code.** Each rule I checked
> matches `markdown_fragment_range` and is exercised by a test:
>
> * Only elements count as blocks, so comments, whitespace, and link reference
>   definitions don't (`.filter(|(_, node)| get_node_tag_name(node).is_some())`).
> * Only top-level headings set or end a section (`heading_level` is applied only
>   to members of `top_level`).
> * A fragment starts at the top-level block that contains it
>   (`position(|node| contains_node(node, fragment))`).
> * A gather element anywhere in the range, including the tag's own block, makes
>   the content an error.
>
> The findings below are about clarity, scope, and test coverage. They are ordered
> by importance. None of them blocks the section.
>
> Findings
> --------
>
> ### 1. Bullet 5's advice conflicts with the project's own gather convention (medium)
>
> Bullet 5 says to write an "Implementation of ..." gather heading **at the
> section's own level** so that it ends the section. `AGENTS.md` ("When
> implementing a specification", step 2) tells authors to put that gather heading
> in a **subheading** following the specification. This spec file does that
> itself: `<h4 ... id="cc-tyu1UonAwj">` sits under the `<h3>` section, and
> `<h3 ... id="cc-sOVPXHcva8">` sits under the `<h2>`. If an author follows
> `AGENTS.md` and places a fragment in a Markdown section's heading, the fragment
> encloses the gather heading. Every gather element that lists the fragment then
> shows "a fragment may not contain a gather element".
>
> The advice is technically correct. A reader following the project convention
> will still run into the error, and the spec doesn't mention the conflict.
> Suggestions:
>
> * Point out the conflict with the `AGENTS.md` convention in this bullet, or
> * Update `AGENTS.md` (and `docs/style_guide.cpp` if it has the same rule) to say
>   that in a Markdown document whose section holds a fragment, the gather heading
>   goes at the section's level.
>
> ### 2. Bullet 3 overstates when `following="1"` is needed (low)
>
> > A code block or a thematic break can't hold a tag, so a fragment starting at
> > one needs a tag paragraph just before it, with `following="1"`.
>
> A tag paragraph before a code block is needed. `following="1"` is not. Without
> it, the fragment encloses the code block plus the rest of the section, which the
> same bullet says two sentences earlier. `following="1"` is only needed to
> enclose the code block **alone**. Suggested wording: "...needs a tag paragraph
> just before it; add `following="1"` to enclose only that block."
>
> "Can't hold a tag" is also true only of Markdown code blocks (fenced or
> indented). A raw-HTML `<pre>` block can hold a `<fragment>`. Consider writing "A
> Markdown code block".
>
> ### ~~3. Bullets 3 and 5 mix rules with authoring advice (low)~~
>
> Bullets 1, 2, and 4 state rules. Bullet 3 states a rule (a tag paragraph is a
> block, and it is empty in the gathered content), then gives advice ("Place the
> tag in the heading..."). Bullet 5 packs in three unrelated items:
>
> 1. The inheritance of the source-file rules.
> 2. The gather element that can't be excluded from the tag's own block.
> 3. The gather-heading placement advice.
>
> These are hard to scan, and it is hard to tell which sentences are normative.
> Suggestions:
>
> * Split bullet 5 into three bullets: inherited rules, gather element in the
>   tag's own block, gather-heading placement.
> * Or move the advice sentences into a short "Placing a tag" note after the list.
>   That fits the Rationale's recommendation to put the tag in a heading.
>
> ### ~~4. The rule inheritance in bullet 5 is loose (low)~~
>
> The instruction is to read "block" for "code/doc block" and "doc block". The
> inherited list also uses other wordings, such as "code and doc blocks" (the
> storage bullet) and "the current doc block" (`following="0"`). The intent is
> clear, but a list of the rules that apply would be more precise. The `Testing`
> table's "Rules shared with source files" row is effectively that list: invalid
> `id`, `following` parsing and clamping, hoisting, backlinks, the gather
> exclusion, and outdating. Consider naming those rules here, or linking to that
> row.
>
> ### ~~5. Untested claims (low)~~
>
> The `Testing` table under the section maps rules to tests. These statements in
> the Details have no test behind them:
>
> * **Bullet 3, a tag alone in its paragraph:** "a heading just below it of the
>   same or a higher level ends it at once, while a lower-level heading and its
>   subsection join it." `test_hydrate_fragment_in_markdown`, the test the table
>   lists for this rule, translates a document that holds only the tag. It checks
>   the empty `<p></p>` but never puts a heading after the tag. The code handles
>   this correctly, since `section_level` comes from the nearest preceding
>   top-level heading, but nothing pins it down.
> * **Bullet 2, setext headings:** `_heading_bounds` covers ATX and raw-HTML
>   headings, but not setext ones. A setext heading renders to `<h1>`/`<h2>`, so it
>   works trivially. One more case in `_heading_bounds` would back the explicit
>   claim.
> * **Bullet 4, overlapping fragments:** `_nested_sections` covers **nesting**. No
>   test covers a partial **overlap**, such as a `following` count that runs past
>   the start of another fragment's section.
>
> ### ~~6. Unspecified case: a tag that Markdown makes its own HTML block (low, unverified)~~
>
> Bullet 3 covers the tag written as `<fragment id="x"></fragment>` on its own
> line, which becomes `<p><fragment ...></fragment></p>`, as
> `test_hydrate_fragment_in_markdown` confirms. A line holding only
> `<fragment id="x">` or `<fragment id="x"/>` meets CommonMark's type-7 HTML-block
> start condition. It produces no `<p>`, so the `<fragment>` element would itself
> be a top-level block. The Rationale already notes this for option 2. The
> general rules probably still give a sensible result: hoisting applies, the
> block is empty in the gathered content, and the section default applies.
> However, the Details don't say so. I haven't run this case. A sentence or a
> test would settle it.
>
> ### ~~7. Gather elements with a missing or invalid `id` (nit, also true for source files)~~
>
> The "may not contain a gather element" check uses `walk_context.gathers`. That
> list leaves out elements recorded in `gathers_error`, which have `data-gather`
> but no usable `id`. So a fragment can enclose such an element without error.
> This matches source files, where only `gather_block_indices` is checked, so it
> isn't specific to Markdown. Still, bullet 5 inherits a rule that says "gather
> element" without defining whether an element without an `id` counts as one.
> Consider adding "(one with a valid `id`)" to the inherited rule in the "Fragments
> and gather elements" Details.
>
> Checked and correct
> -------------------
>
> * **Bullet 1:** blocks are top-level elements. Comments, link reference
>   definitions, and blank lines aren't blocks (`_following_counts_only_elements`,
>   `_following_skips_link_definitions`). A tag in a list, block quote, table, or
>   `<div>` starts with the whole top-level block (`_before_first_heading`,
>   `_nested_block`, `_heading_bounds`).
> * **Bullet 2:** only top-level headings bound sections, including raw-HTML ones.
>   A tag in a nested heading belongs to the section of its top-level block
>   (`_heading_bounds`, last case).
> * **Bullet 3:** a tag paragraph is a block and is empty in the stored content
>   (`"<p></p>\n"` in `test_hydrate_fragment_in_markdown`).
> * **Bullet 4:** nested fragments each enclose their own blocks, and the inner tag
>   is cleaned out of the outer content (`_nested_sections`).
> * **Bullet 5:** the gather element in the tag's own block can't be excluded,
>   even with `following="0"` (`_gather_in_own_block`), and a gather element
>   further down the range is an error (`_contains_gather`,
>   `_contains_nested_gather`). The inherited rules are covered by the "Rules
>   shared with source files" tests.
> * The section's ids (`cc-ZszaFgeYb4`, `cc-gKXTXIZnFm`) and the implementation
>   gather (`cc-ESj0YpSZci`, `cc-4vz03vBRfB`) point at the right places.


#### Implementation review rounds

None: I wrote no code for this project. The implementation was written and
reviewed by other team members.

#### Last implementation review

None, as above.
