Project 2 submission
====================

Repeat the following block for each team member.

Team member: Arsen Zhexenbiyev (GitHub: Arsen-kbtu)
---------------------------------------------------

### Contribution (5 points)

TODO: one-sentence summary of Arsen's contribution.

### Build and run check (5 points)

Prompt: "Verify that you can build and run the project in the current git repo."

Summary of the LLM's output (Claude Opus 5.5, Windows 10, Rust/cargo 1.100.0,
Node.js 20.11.1):

* `./bt install` installed pnpm and the Client and VSCode extension npm
  packages, and fetched all crates. It then failed at installing cargo-binstall,
  since that step requires `pwsh` (PowerShell 7), which isn't installed.
  `cargo-nextest`, which the build requires, was installed instead with `cargo
  install cargo-nextest --locked`; the other tools (cargo-dist, cargo-audit, and
  so on) aren't needed to build.
* `./bt build` built the Rust workspace (server and standalone binary; one
  `unreachable_code` warning and two unused-dependency warnings), passed the 13
  `export_bindings` tests, and bundled the Client with esbuild. It then failed
  at `node HashReader.js`: Node 20 can't read `package.json5`, so it didn't
  treat the ES module as one. Rerunning with
  `NODE_OPTIONS=--experimental-detect-module` built the Client and passed `tsc
  -noEmit`.
* The VSCode extension build (`npx napi build`) still failed: `@inquirer/core`
  imports `util.styleText`, which Node 20.11 lacks. CI uses Node 26; upgrading
  Node is required to build the extension.
* Running `target/debug/codechat-editor-standalone --port 8080 serve` started
  the server: `/ping` returned `pong`, `/` redirected to the file browser
  `/fw/fsb/`, and opening `README.md` through it returned the Client page (HTTP
  200). The standalone server and Client build and run; the VSCode extension
  does not build with Node 20.

### Review rounds (10 points)

TODO: describe the review rounds.

### Last review (10 points)

TODO: paste the model, effort, prompt, and output of the last review.


Team member: Aruzhan Matzhan (GitHub: ar_matzhan)
-------------------------------------------------

### Contribution (5 points)

Wrote and revised the "Fragments in Markdown documents" section of
`server/src/processing/cache-spec.md`, implemented it in
`server/src/processing.rs` with Markdown fragment tests, and ran its two review
rounds.

### Build and run check (5 points)

Prompt: "finish todo in this branch which is from main branch", answering "Yes,
run it and summarize" when asked whether to run `./bt install` and `./bt build`
and start the standalone server on this Mac.

Summary of the LLM's output (Claude Opus 5.5, macOS 26.4 on Apple Silicon,
Rust/cargo 1.99.1, Node.js 26.4.0, npm 12.11.2):

* `./bt install` succeeded. It fetched all crates, installed cargo-binstall
  and cargo-dist 0.34.0, then installed cargo-audit, cargo-llvm-cov,
  cargo-machete, cargo-nextest, cargo-outdated, and cargo-sort through
  cargo-binstall, added `llvm-tools-preview`, and installed pnpm 12.25.1 and
  the npm packages (427 packages).
* `./bt build` succeeded with exit code 0. It built the Rust workspace and
  passed the 13 `export_bindings` tests on both runs (198 skipped). It bundled
  the Client with esbuild and passed `tsc -noEmit`. It also built the VSCode
  extension's native module with napi
  (`codechat-editor-client.darwin-arm64.node`), bundled `extension.js`, and
  passed `tsc -noEmit` there. The only warnings were cargo's notes that it
  ignores the `min-publish-age` settings.
* `cargo nextest run --lib` in `server/`: 160 tests passed, 1 skipped,
  including the new Markdown fragment tests.
* `target/debug/codechat-editor-standalone --port 8085 serve` started the
  server. `/ping` returned `pong`, `/` redirected (307) to the file browser
  `/fw/fsb/`, and opening `README.md` through it returned the CodeChat Editor
  page (HTTP 200). `stop` shut the server down cleanly.

### Review rounds (10 points)

The section reviewed is "Fragments in Markdown documents" (`cc-JzLRfBr83U`) in
`server/src/processing/cache-spec.md`, checked against the rest of the spec and
`server/src/processing.rs`. Both rounds used Claude Opus 5.5.
These rounds are numbered separately from Dustin's rounds 1-3 below. They
review the section after it was rewritten and implemented on this branch.

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 9 (0 major, 3 medium, 4 minor, 2 nit); see `review.md`. Medium: the opening contradicted the details; it didn't say when blocks are counted relative to hydration; top-level non-element nodes and an unclosed `<fragment>` were undefined. | Named the source-file rules the section replaces and excluded Markdown in source-file doc blocks; computed boundaries before cache hydration; defined top-level text, unclosed tags, and comments; marked the intro and fragments section as source-file only; mentioned table cells; made the section an `h2`; wrote examples with full tags. Implemented Markdown fragments in `processing.rs` (`markdown_fragment_extent`, `render_markdown_fragment_content`). Replaced `test_hydrate_fragment_in_markdown` with Markdown fragment tests, including a round trip through the HTML-to-Markdown conversion. |
| 2     | 7 necessary (0 major, 1 medium, 4 minor, 2 nit), 5 optional; see below. Medium: saving an unclosed top-level `<fragment>` closes it, which may move a `following="0"` extent on reopening (unverified, no test). | Confirmed finding 1 with a test (the extent moved from `Next.` to an empty `<p>`), then fixed it with option (a): a paragraph holding only `<fragment>` tags isn't a block, in the spec and in `markdown_fragment_extent`. Corrected the phase order (after `<xref>` and backlink hydration, before gather lists); added the fragment-content cleaning rules to "HTML cleaning"; replaced "contributes nothing" and "verbatim"; defined a tag with no block after it; rewrote the Tests subsection. Added `test_markdown_fragment_spec_examples` and tests for a closed tag alone on its line, a tag at the end of the document, a gather element in the anchor block, and the round trip of an unclosed tag. Also adopted the optional suggestions: updated stale comments, "ASCII whitespace", examples as separate documents, straight quotes. |

### Last review (10 points)

Model: Claude Opus 5.5, run read-only. Effort: default (no separate effort
setting was chosen). Input:
the working-tree `server/src/processing/cache-spec.md`, `processing.rs`, and
`processing/tests.rs`.

Exact prompt:

```text
Review only the section "Fragments in Markdown documents" (`<h2 id="cc-JzLRfBr83U">`, from that heading up to "Search (future work)") in `server/src/processing/cache-spec.md` (repo root: /Users/kaspi/kbtu/project/CodeChat_Editor), and its direct interactions with the rest of that spec: the "Fragments and gather elements" section (`cc-gKXTXIZnFm`), "Cache design" layers (`cc-P-g5o100jN`), "Gather elements: the reverse edge", and "HTML cleaning" (`cc-2dkkF9YJnL`).

Also check the section against the implementation in `server/src/processing.rs`: `hydrate_html`, `hydrate_dom`, `store_fragment_contents`, `render_markdown_fragment_content`, `markdown_fragment_extent`, `heading_level`, `top_level_index`, `hydrate_gathers`, `CLEAN_FRAGMENT_HTML`, and the Markdown fragment tests in `server/src/processing/tests.rs` (search for "markdown" / "fragment"). You may run read-only commands (grep, reading files, `git diff`). Do NOT edit any file, do not build, and do not run tests; do not claim test results.

Strictly read-only: do not modify, create, or delete any file.

Return, in English Markdown:
1. Necessary findings, numbered, each with a severity (major / medium / minor / nit), the spec line numbers, what is wrong, and a concrete suggested fix. A finding is necessary only if the spec is wrong, self-contradictory, ambiguous in a way that changes behavior, or disagrees with the implementation.
2. Optional suggestions, separately.
3. A short "Verified as correct" list (what you checked and found consistent, including code references).
4. Counts: "Necessary findings: N (x major, y medium, z minor, w nit). Optional: M."
5. One table row summary: | Round | Findings | Main changes recommended |
```

Output, condensed (necessary findings, optional suggestions, and counts; the
"Verified as correct" list is omitted). The reviewer numbered its summary row
"1" because it didn't see round 1; it is round 2 here:

1. **Medium: saving a `<fragment>` tag left unclosed at the top level likely
   changes its extent when the file is reopened** (spec lines 251-253 vs
   353-358; unverified). The spec lets `<fragment id="a">` stand alone on a
   line without its closing tag; it isn't a block and anchors to the next
   block. Dehydration saves it closed (`<fragment following="1"
   id="f"></fragment>`). On reopening, CommonMark wraps that line in a `<p>`,
   which is a block and becomes the anchor, so a `following="0"` extent moves
   from `Next.` to an empty paragraph. `test_markdown_fragment_round_trip`
   doesn't cover the unclosed form. Fix: (a) don't treat a paragraph holding
   only `<fragment>` tags as a block, or (b) document that saving turns the
   unclosed form into a paragraph anchor. Either way, add a round-trip test
   for `<fragment id="f" following="0">\n\nNext.\n`.
2. **Minor: the phase order in the spec disagrees with the code** (lines
   238-240, 300-302). "Before cache hydration" contradicts "after `<xref>`
   hydration (layer 2)". `hydrate_html` runs `hydrate_dom` (`<xref>`s and
   backlinks) before `store_fragment_contents`; only gather lists come later.
   Fix: say boundaries are computed after `<xref>` and backlink hydration but
   before gather lists are inserted, and that the content doesn't depend on
   backlinks because cleaning removes them.
3. **Minor: the spec points to "HTML cleaning" for rules that section doesn't
   state** (lines 254-256, 286-288, 291-292 vs 598-612). Fix: add a bullet
   saying that fragment content removes each `<fragment>` with its contents
   (its backlinks), keeps comments, strips `data-gather`, and keeps
   `contenteditable` only when `false`.
4. **Minor: "contributes nothing" isn't literally true** (lines 287-288,
   340-342; unverified). A paragraph that held only the tag is stored as
   `<p></p>`. Fix: say it remains as an empty paragraph, which displays
   nothing.
5. **Minor: the Tests subsection is stale** (lines 432-442).
   `test_hydrate_fragment_in_markdown` no longer exists in the working tree.
   The spec's examples aren't tested literally, and no test puts a gather
   element in the anchor block. Fix: name the new tests and add the missing
   cases.
6. **Nit: the tag isn't kept "verbatim"** (line 350). The round trip reorders
   attributes. Fix: "keeps the tag as inline raw HTML (attribute order may
   change)".
7. **Nit: the spec doesn't define a top-level tag with no block after it**
   (lines 251-253). The code stores empty content with no error. Fix: "If no
   block follows it, the fragment encloses nothing; this is not an error."

Optional suggestions: update the stale comments at `processing.rs:2833-2835`
and `cache.rs:931`; add "other than `<fragment>`" to the definition of a
top-level block; say "ASCII whitespace-only" to match `trim_ascii`; note that
the examples are separate documents; qualify the Rationale's "need no change"
if finding 1 is resolved by option (b).

Necessary findings: 7 (0 major, 1 medium, 4 minor, 2 nit). Optional: 5.

| Round | Findings | Main changes recommended |
| ----- | -------- | ------------------------ |
| 1     | 7 necessary (0 major, 1 medium, 4 minor, 2 nit), 5 optional | Fix or document the round trip of an unclosed top-level tag and test it; correct the phase order; add fragment-content cleaning to HTML cleaning; replace "contributes nothing" with "empty paragraph"; update the Tests subsection and add the missing tests; "verbatim" → attributes may be reordered; define a tag with no following block. |

Team member: Dustin Johnson (GitHub: drj228)
------------------------------------------

### Contribution (5 points)

Fixed and verified the Windows build and standalone editor, and used Claude reviews to correct the specification to define Markdown fragments, address boundary and consistency findings, and reach zero necessary corrections.

### Build and run check (5 points)

ChatGPT assisted with troubleshooting and reviewed the terminal output and screenshots; Dustin executed the commands on Windows.

Environment: Rust 1.99.1, Cargo 1.99.1, Node.js v26.14.0, npm 11.21.3.

The initial installation was blocked at the cargo-binstall bootstrap by antivirus protection. Installed cargo-nextest directly using `cargo install cargo-nextest --locked`.

The build then failed when npx invoked the NAPI launcher. Switching the build helper to `pnpm exec napi build` resolved the failure (commit `6a8cbc2`).

`cargo run --manifest-path .\builder\Cargo.toml -- build` completed successfully, including the Rust workspace, client bundles, VS Code native extension, and TypeScript checks. All 13 export_bindings tests passed on both invocations; the other 196 tests were filtered out.

Started `.\target\debug\codechat-editor-standalone.exe --port 8080 serve` and verified that the browser displayed the file browser and rendered README.md in the CodeChat editor. The full test suite was not run.

### Review rounds (10 points)

Reviewed with Claude Opus 5.5, Medium effort, in a separate browser session.

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 7 necessary (3 major, 2 medium, 2 minor); 5 optional | Defined Markdown fragments: section and block-count boundaries, gather interactions, layout, save/reopen rules, and examples; removed the Markdown-fragment ban. |
| 2 | 3 necessary (1 medium, 2 minor); 4 optional | Defined boundaries on HTML before hydration, explicitly listed the source-file rules being replaced, and corrected the formatted example and overlap statement. |
| 3 | 0 necessary; 6 optional (4 carried over, 2 new) | Confirmed N1-N3 were resolved; made no further changes and left the optional suggestions unadopted. |

ChatGPT prepared the targeted patch for the round 2 corrections; Dustin applied
it locally before requesting round 3. These were specification reviews, not
implementation verification of the proposed Markdown fragment feature.

### Last review (10 points)

Model: Claude Opus 5.5. Effort: Medium. Tool: Claude in a separate browser
session. Input: the corrected `server/src/processing/cache-spec.md`.

Exact prompt:

```text
Review only the corrected "Fragments in Markdown documents" section and its direct interactions with existing rules. Do not edit anything.

Confirm whether N1, N2, and N3 are resolved. Report any remaining necessary corrections together. Keep optional suggestions separate and do not expand the scope.

Do not claim implementation or test results. Finish with finding counts and a concise review-table summary.
```

Exact response (the reviewer numbers the rounds from 2, so its "round 3" and
"round 4" are rounds 2 and 3 here):

> N1, N2 and N3 are all resolved, and I found no new necessary corrections. This is a review only: I didn't edit anything and made no claims about implementation or tests.
>
> ### Status of the previous findings
>
> | Finding                                                                                | Status   | Where                                                                                                                                                                                                                                                                                                                                                                                                                  |
> | -------------------------------------------------------------------------------------- | -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
> | **N1:** blocks and headings were defined partly on the Markdown and partly on the HTML | Resolved | Lines 234–243 now compute boundaries on the HTML translated from the Markdown, before cache hydration. Blocks are the root's element children, whitespace between them is ignored, and a heading is any top-level `<h1>`–`<h6>`. That settles `following` counts and HTML gather headings. It also matches "depends only on the document's own source" (line 266) and "recomputed from the saved Markdown" (line 294). |
> | **N2:** the section didn't list every existing rule it replaces                        | Resolved | Lines 227–230 name all five: extent, what `following` counts, what `following="0"` contains, clamping, and gather-list layout.                                                                                                                                                                                                                                                                                         |
> | **N3:** two statements were wrong                                                      | Resolved | The `bt` example keeps its code formatting (line 333). The overlap statement now applies only to fragments without `following` (lines 280–281).                                                                                                                                                                                                                                                                        |
>
> I rechecked the examples under the new HTML-based definition and they still hold:
>
> - A tag written alone on its own line stays a paragraph.
> - `<h3 id="notes" …>` is a top-level heading, so `design` contains a gather element.
> - `following="1"` gives the heading plus `Rationale.`.
> - `win` anchors to the whole list.
>
> ### Remaining necessary corrections
>
> None.
>
> ### Optional suggestions
>
> These four from the last review haven't been adopted and are still optional:
>
> - **O1:** End a default section just before a gather element as well. This avoids errors in the common layout of a section with a nested "Implementation of …" gather heading.
> - **O2:** Add one sentence on why "text inside the tag" and "an end tag" weren't chosen.
> - **O3:** Pin down the line number shown in a gather list (line 264) as the source line where the extent begins, even if that block is empty after cleaning.
> - **O4:** Add an example showing that a nested heading such as `> ## Note` doesn't end a section.
>
> Two new ones:
>
> - **O5:** Line 237 covers whitespace-only text at the top level but not other stray text. A raw HTML block such as `<div>a</div> tail` leaves the text "tail" directly under the root, outside any block. One clause would close the gap, for example: "non-whitespace top-level text belongs to the preceding block."
> - **O6:** Line 333 uses curly quotes (“…”). The rest of the spec uses straight quotes or backticks.
>
> **Necessary findings: 0. Optional findings: 6 (4 carried over, 2 new).**
>
> | Round | Findings                                                                         | Main changes recommended                                                                                                                                                                                                    |
> | ----- | -------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
> | 4     | N1–N3 from round 3 resolved; 0 necessary and 6 optional (4 carried over, 2 new). | No necessary changes. Optional: end sections before gather elements; explain why the other options weren't chosen; pin down the line number; add a nested-heading example; cover stray top-level text; use straight quotes. |
