Project 2 submission
====================

Repeat the following block for each team member.

Team member: Arsen Zhexenbiyev (GitHub: Arsen-kbtu)
---------------------------------------------------

### Contribution (5 points)

Reviewed the "Inline inclusion of fragments" section of
`server/src/processing/cache-spec.md` against the spec and the implementation,
and revised it to fix the findings, including support for `<include>` in
Markdown documents.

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

The section reviewed is "Inline inclusion of fragments" in
`server/src/processing/cache-spec.md`.

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 10 (4 major, 2 medium, 3 minor, 1 nit); see `review.md`. Major: the hydrated form lost `ref`; block inclusion was unreachable and produced a `div` inside a `p`; `<xref>`s in included content linked from the wrong file; Markdown support was left open. | Kept `<include ref>` in every hydrated form and defined dehydration for each; redefined block inclusion as a top-level `<p>` replaced by a `div`; required `<xref>` re-hydration as in gather lists; allowed `<include>` in Markdown documents; added TinyMCE and sanitizer requirements; completed the flattening rules; fixed the example; added layer 6 and `<include>` to the cache-design section. |

### Last review (10 points)

Prompting Claude Opus 5.5 (Claude Code), high effort, with `Review the spec
and make the changes` (the original prompt was in Russian: "сделай ревью
спеки и внеси изменения") produced the following findings, also saved in
`review.md`, for the section "Inline inclusion of fragments" in
`server/src/processing/cache-spec.md`; strikethrough indicates LLM output
that I deemed incorrect or irrelevant.

1. **Major: the hydrated form loses `ref`.** The example hydrates `<include
   ref="id1"></include>` to a bare `<span class="cc-include">`, and dehydration
   is said to leave `<include ref="id"></include>`. With the `<include>`
   element gone, dehydration has no way to recover the `ref`; the first save
   would erase the include. `<xref>` avoids this by keeping its element in the
   hydrated form.

2. **Major: block inclusion (case 2) can never occur, and its output is invalid
   HTML.** Doc blocks and Markdown documents are Markdown, so an `<include>`
   alone on a line parses as `<p><include ...></include></p>` (see
   `test_hydrate_fragment_in_markdown` for `<fragment>`). The include is never
   "the only content of its doc block"; its host is always a `<p>`. Inserting
   the proposed `<div>` inside that `<p>` is invalid, and the HTML parser would
   split the paragraph.

3. **Major: cross-references in included content link from the wrong file.**
   `Fragment::content` hydrates each `<xref>` relative to the fragment's file.
   A gather list re-hydrates them from `data-content` (layer 5); the include
   section doesn't, so relative links break whenever the including file is in
   a different directory.

4. **Major: Markdown is left as an open question.** The branch is "<fragment>
   for Markdown", yet whether `<include>` works in Markdown documents is left
   open. Markdown documents can't define fragments, so including fragments
   from source files is the main way a Markdown document can use them. The
   spec should allow it and describe the round trip through the
   HTML-to-Markdown conversion.

5. **Medium: the Client and sanitizer requirements are missing.** `include` is
   in neither the TinyMCE `custom_elements` and `extended_valid_elements` lists
   nor the Server's Ammonia allowlist (`AMMONIA_OPTIONS`), so the element would
   be stripped before hydration or dropped by the Client.

6. **Medium: the flattening rules (case 1) are incomplete.**
   * They say nothing about elements that are neither block wrappers nor the
     listed inline formatting (diagrams, `iframe`, images, display math).
   * They don't cover an `<include>` inside a link, which would produce nested
     `<a>` elements.
   * They don't cover an `<include>` inside `<xref>` optional content.
   * Empty blocks aren't dropped. In the spec's own example, the fragment's
     doc block also holds the `<fragment>` tag, whose paragraph is empty after
     cleaning. Without trimming, this adds a stray space.

7. **Minor: the example is ambiguous.** A fragment includes the *following*
   code/doc block by default. The example doesn't say what follows the `<h4>`,
   so if a doc block follows, its text would be included too. Use
   `following="0"` or say that a code block follows.

8. **Minor: the rest of the spec isn't updated.**
   * The cache-design layer list stops at 5, even though this section
     introduces "layer 6".
   * The definition of `IdEntry::dependents` lists only `<xref>` and
     `data-gather` as ways to depend on an id.
   * The fragments section still says only that fragments aren't allowed in
     Markdown.
   * The new `h2` has no `id`, unlike the other `h2`s, so it can't be
     cross-referenced.

9. **Minor: same-file ordering is asserted, not explained.** "Including a
   fragment from the same file needs no special case" holds only if include
   hydration runs after the file's own fragments are committed, as gather-list
   hydration does. The case of a fragment including itself isn't mentioned.

10. **Nit: the error rules don't match the fragment rules.** A `ref` that is
    empty should be treated like a missing one, matching the rule for a
    fragment's `id`.


Team member: Aruzhan Matzhan (GitHub: TODO username)
----------------------------------------------------

### Contribution (5 points)

Wrote the first draft of the "Inline inclusion of fragments" section of
`server/src/processing/cache-spec.md` (commit `6be1387`, branch
`feature-markdown-2`): the `<include ref="id"></include>` syntax for inserting
the text of a fragment into the surrounding content; the rules for choosing the
included content (flattening to inline content when the include shares its host
with other text, and inserting the doc content unchanged when it is the only
content of its doc block); the error cases; the dependency and cache-layer
rules (layer 6, removal of includes from `Fragment::content` and
`Target::inner_html`); and the open questions.

### Build and run check (5 points)

TODO: paste a summary of the LLM's output.

### Review rounds (10 points)

TODO: describe the review rounds.

### Last review (10 points)

TODO: paste the model, effort, prompt, and output of the last review.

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
Round numbering continues the team's round 1 recorded above; Dustin requested
rounds 2-4. The earlier reviews and contributions above are historical records
of the superseded inline-inclusion proposal and have been preserved.

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 2 | 7 necessary (3 major, 2 medium, 2 minor); 5 optional | Replaced the out-of-scope inline-inclusion proposal with Markdown fragment definitions, section and block-count boundaries, gather interactions, layout, save/reopen rules, and examples; removed the Markdown-fragment ban and include-specific cache rules. |
| 3 | 3 necessary (1 medium, 2 minor); 4 optional | Defined boundaries on HTML before hydration, explicitly listed the source-file rules being replaced, and corrected the formatted example and overlap statement. |
| 4 | 0 necessary; 6 optional (4 carried over, 2 new) | Confirmed N1-N3 were resolved; made no further changes and left the optional suggestions unadopted. |

ChatGPT prepared the targeted patch for the round 3 corrections; Dustin applied
it locally before requesting round 4. These were specification reviews, not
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

Exact response:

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
