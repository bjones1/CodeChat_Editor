Project 2 submission
====================

Team name: Collapsing headings 1

The specification consists of the file
[client/src/collapsing-headings-spec.md](client/src/collapsing-headings-spec.md).

Draft submission
----------------

### Askar Oralkhan

GitHub userid: askaroralkhan

#### Contributions

Wrote the first draft of the spec, ran the three spec review rounds and split
their findings among the team, simplified rules 7 and 9 after round 2, and
wrote this file and the pull request.

#### Build and run test

Prompting Claude Opus 5.5, high effort (Claude Code 2.1.330), started in the
repo root at 8d47bd5, with "Verify that you can build and run the project in
the current git repo." reported that the project builds and runs:

* **Build:** `./bt build` finished without errors (cargo and rustc 1.100.0,
  node 25.9.0, pnpm 12.21.0). It built the Server, the Client, the TypeScript
  bindings (13 of 13 binding-export tests passed) and the VSCode extension
  (esbuild bundle and a clean `tsc -noEmit`).
* **Run:** it started the standalone Server with
  `cargo run --bin codechat-editor-standalone -- --port 18080 serve`.
  `GET /ping` returned 200, and requesting the project's `toc.md` returned 200
  with the rendered HTML. It then stopped the Server.
* It didn't run `./bt test`, whose browser integration tests are slow. It
  noted one compiler warning (`server/src/webserver.rs:2023`) and that the
  build leaves an untracked native module in `extensions/VSCode/src/`.

#### Specification review rounds

Each round was a fresh, headless Claude Code session in a throwaway worktree
of the reviewed commit, so the reviewer could run `cargo`, `node` and
`pnpm exec` to check its findings.

| Round | Commit  | Findings | Main changes made |
| ----- | ------- | -------- | ----------------- |
| 1     | cc05f2f | 13       | Collapse state kept out of raw saves, `innerHTML` reads and cursor paths; collapsed headings found again after updates by a heading key; an edit touching hidden content opens it first; examples added for these (applied by Daniil) |
| 2     | d1e4650 | 14       | Simplified instead of adding rules: the IDE's cursor and scroll never open a section; rule 9 covers the Server's own re-translations; the cursor moves to the heading when its section collapses; the exact Tab order dropped; examples trimmed from 28 to 24 with a test layer each |
| 3     | 6248335 | 11       | Not applied yet; next: take heading keys from the Client's current content, keep the cursor out of content hidden by a Client edit or a Server update, limit link-following to Markdown until source-file links work, and cover TinyMCE's search and a keyboard route to doc-block buttons |

#### Last specification review

Prompting Claude Opus 5.5, extra high effort (Claude Code 2.1.330), with
`Review the spec in client/src/collapsing-headings-spec.md.` produced the
following output. Strikethrough would mark output that we deemed incorrect or
irrelevant; we struck none.

I found three problems that would cause wrong behaviour if the spec is implemented as written, and some areas the spec doesn't cover. The rules and examples agree with each other: examples 1–3, 6–8, 17 and 18 come out right under the section definition.

##### Would cause wrong behaviour

**1. The heading key breaks for headings edited in the Client.**
- **The problem:** the key uses the heading text "in the HTML the Server sends". In example 11 (collapse A, edit its text, autosave), the Server's last HTML still has A's old text. If a re-translation follows, as it does in example 24, the old key won't match the new content and A expands. In source files it's worse: the active doc block's current text is held in TinyMCE, not in `DocBlockWidget.contents`, until autosave.
- **"Text" is ambiguous:** it could mean `textContent` or the inner HTML. The Server writes attributes unquoted (`ref=foo`, `server/src/ide/vscode/tests.rs:2171`); TinyMCE doesn't, so inner HTML won't match between them.
- **Cross-references:** an empty `<xref>` inside a heading takes its text from its target. A cross-reference re-translation, one of the cases rule 9 lists, can then change the heading's key.
- **Fix:** take the "before" keys from the Client's current content as it would be sent (no controls, math not rendered). Compare `textContent` with whitespace and `&nbsp;` normalised. List the xref case beside the duplicate-heading limitation.

**2. The cursor can end up in hidden content without anyone collapsing.** Rule 2 only moves the cursor when a section is collapsed. Two other things can hide it:
- **Editing a different heading:** take `H1 A`, p1, `H1 C`, p3 with A collapsed and the cursor in C. Making C an `H2` or a paragraph pulls C and p3 into A's hidden section, cursor included. Example 17 only covers the reverse.
- **Server updates:** Markdown restores the selection as a list of child indexes (`client/src/CodeChatEditor.mts:400-412`, and `client/src/CodeMirror-integration.mts:539-545`). In example 19, a cursor in C (index 4) is put back at index 4, which is now p2, and p2 is hidden.
- **The examples avoid it:** the intro text says Server updates leave the cursor outside hidden content, so this case is never specified.
- **Fix:** a Client edit should never hide what it's editing; expand the section that would swallow it, as rule 8 does. After a Server update, move a hidden cursor to the end of the outermost collapsed heading without opening anything, as rule 7 does.

**3. Following a link into a collapsed section of a source file depends on an existing bug being fixed.**
- **Why it fails:** `followLink` finds its target with `document.querySelector` (`client/src/CodeChatEditor.mts:734`). CodeMirror only renders content near the viewport, and doesn't render replaced (folded) ranges at all. A collapsed target is never in the page, so the Client can't tell which sections to open.
- **It's already broken:** the same-file link tests are marked `ignore` for this reason (`server/tests/overall/overall_5.rs:1290-1333`). Example 14 is Markdown only, so nothing tests the source-file case.
- **Fix:** either limit the link part of rule 7 to Markdown, with a `TODO:` saying when that limit can go, or require looking up ids in the doc-block contents held in CodeMirror's state.

##### Not covered by the spec

**4. TinyMCE's search.** The `searchreplace` plugin is enabled (`client/src/tinymce-config.mts:92`), and it's the only in-editor search in Markdown documents. The Implementation section only names CodeMirror's search and go-to-line. TinyMCE's search needs to open sections, and its Replace All edits hidden content. The spec should also say whether the browser's own find counts.

**5. Keyboard access.**
- **Tab:** rule 1 deliberately doesn't promise a Tab order, but example 5 says "Tab to A's button". In source files, Tab indents code (`indentWithTab`, `client/src/CodeMirror-integration.mts:1846`) and doc-block contents can't be tabbed to. So there's no stated keyboard route to a doc-block heading's button.
- **Space and Enter:** pressed on a button inside a TinyMCE editor, they also reach TinyMCE's own key handling. Example 5 should check that the content is unchanged and the document isn't marked dirty.
- **Screen readers:** the button's only accessible name is the ▾/▸ symbol. Give it an `aria-label`, and add a collapsed heading to the fixtures used by `overall_a11y.rs`.

**6. Cases no example covers:**
- **Rule 2's cursor move:** not covered in either document type.
- **Source-file saves and dirty state:** no example covers either, yet the riskiest content-leak paths are source-file only: reading inactive blocks' `innerHTML` (`:826`), TinyMCE→div via `save()` (`:1527`), and div→TinyMCE via `resetContent(contentsDiv.innerHTML)` (`:1547`). The Tests bullet asks for save checks in both document types, but there's no example to give the source-file checks an expected result.
- **New headings:** a heading created in the Client, by changing a paragraph or pasting, getting its button.
- **Undo and redo:** TinyMCE undo replaces the editor's content, so the display-only buttons must be put back afterwards, as after `setContent`.

**7. The Tests bullet doesn't describe how Client tests run.**
- **Not just `test.py`:** the suite runs on any page loaded with `?test` (`client/src/CodeChatEditor-test.mts:21-24`), once per page load, and then deletes itself.
- **Markdown fixture:** the `test_client` test in `server/tests/overall/overall_1.rs:681-746` loads `test.py` and runs the suite. A Markdown fixture placed beside it won't run until it gets its own test like that.
- **Cheaper layer:** example 12 and the outgoing-HTML part of example 10 check Client-side behaviour (the cursor path and the raw save). They could be Client tests, which AGENTS.md prefers to the slow browser tests.

##### Nits
- **Paragraph breaks:** the second paragraph in rules 6, 8 and 9 has no blank line before it, so each renders merged into the first.
- **Rule 6:** "Check both raw TinyMCE saves…" is test guidance that repeats the Implementation section. It belongs under Tests.
- **"Every update":** "the IDE sends a line number with every update" isn't accurate. `cursor_position` is optional.
- **Review notes:** `collapsing-headings-daniil-reviews.md` still says rule 7 reflects the older cursor-expansion behaviour, but rule 7 has been rewritten since.

##### Confirmed correct
- **Heading definition:** `.CodeChat-doc-contents` is the right container in both document types.
- **Rust headings:** `///` is a doc-block delimiter for Rust (`server/src/lexer/supported_languages.rs:372`).
- **Update paths:** the three update paths are as described (`setContent`; destroying and recreating the view; diff transactions).
- **Markdown cursor:** `scrollToLine` really is a `TODO` for Markdown.
- **Gather lists:** they're inserted after their heading, not inside it (`server/src/processing.rs:2329`), so they don't affect heading keys.
- **Line width:** no prose line is longer than 80 characters.

### Daniil Chegodayev

GitHub userid: Daniil-Chegodayev

#### Contributions

Applied review fixes with OpenAI Codex, simplified rules 1–4 and 6 after round
2, and rewrote rules 1, 2 and 6 for view-only disclosures and keyboard and
screen-reader access in round 4.

#### Build and run test

OpenAI Codex (GPT-6), prompted with "Verify that you can build and run the
project in the current git repo.", verified a complete build and Server startup
on Windows at ef09677 on 1 December 2026.

* **Environment:** Rust/Cargo 1.100.1 installed with official rustup, Visual C++
  Build Tools 2022 and Windows SDK, cargo-nextest 0.9.152, pnpm 11.25.0, Node
  26.14.0 and the existing npm/npx 11.6.2. Client and extension dependencies
  were installed with `pnpm install --frozen-lockfile`; no source or lock files
  were changed. The build shell's PATH included the portable Node 26 binary
  directory (`%TEMP%\codechat-node-bin`) and `%USERPROFILE%\.cargo\bin`.
* **Build:** `.\bt.ps1 build` completed with exit code **0**. It built the Rust
  workspace, exported bindings (13/13 selected tests passed), bundled the
  Client and PDF viewer, generated `hashLocations.json`, built and packaged the
  VSCode native module and extension, and passed both TypeScript checks.
  Compiler/manifest warnings remained, including the unreachable-code warning
  at `server/src/webserver.rs:2023`; they did not fail the build.
* **Run:** started `target\debug\codechat-editor-standalone.exe --port 18080
  serve`; `GET http://127.0.0.1:18080/ping` returned HTTP **200** with **pong**.
  The test Server was then stopped. This is a startup smoke test; the full test
  suite and an interactive UI test were not run.

The initial missing-Cargo result is superseded by this verified build. A later
attempt with Node 22.14.0 stalled during NAPI packaging because its file-handle
and path stat calls returned different device ids; the same probe with Node
26.14.0 returned matching ids, and the complete build succeeded using Node 26
with the existing npm. No `bt install` or project-code workaround was needed.

#### Specification review rounds

OpenAI Codex reviews of Daniil's changes; finding counts below are local review
counts, separate from Askar's full-spec rounds.

| Round | Reviewed version | Findings | Main changes made |
| ----- | ---------------- | -------- | ----------------- |
| 1 | fc02540 | 8 | Document order, Rust doc headings, empty sections and sections ending inside one doc block; raw saves, `innerHTML` reads and cursor mapping; heading matching across updates; preserved heading ids; new acceptance examples (applied in d1e4650) |
| Follow-up 1 | d1e4650 | 0 blocking | Text checks only, not a build or feasibility check; Askar's round 2 then found 14 issues |
| 2 (rules 1–4 and 6) | Changes after round 2 | 3, plus 2 consistency issues | Cursor and selection moved to the heading on collapse; exact keyboard navigation promises removed; "left" replaced by "before"; rule 3's cursor-driven expansion removed; rule 6 allows a normal cursor update (applied in bb34d61) |
| Follow-up 2 | bb34d61 | 0 | Wording and cross-references checked |
| 4 (rules 1, 2 and 6) | 0833262 plus Daniil's working changes | 3 | Replace the button contract with an accessible native disclosure; relocate the text cursor before closing so rule 7 does not immediately reopen it; exclude generated disclosure wrappers and state from saved content and remove test instructions from rule 6 |
| Follow-up 4 (same scope) | Round 4 working changes | 0 | Checked against rules 3, 5 and 7, the doc-block focus handler, and MDN's disclosure reference; implementation and runtime accessibility remain unverified |

#### Last specification review

OpenAI Codex (GPT-6), 1 December 2026. Review prompt: "Review rules 1, 2 and 6
against the round 4 advice, round 3 finding 5, the current Client code and the
native details/summary behaviour. Check consistency with rules 3, 5 and 7;
report remaining issues only in Daniil's scope." Earlier local reviews' exact
prompts and model variants were not retained.

No remaining findings in this scope after the corrections. Rule 1 uses native
view-only disclosures, identifies each summary by its heading, exposes its
state, and requires keyboard access in inactive doc blocks without moving
TinyMCE. It preserves heading semantics rather than assuming that nesting a
heading inside a summary guarantees screen-reader heading navigation. Rule 2
moves a hidden text selection before closing without stealing summary focus,
consistent with rule 7. Rule 6 removes generated wrappers from outgoing and
saved content while preserving original markup and cursor mapping. Test
instructions were removed from rule 6. No findings were rejected, so no review
items are struck through. This is a specification review, not a claim that the
feature has been implemented or tested with a screen reader.

References: MDN's [details reference](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/details)
and [summary reference](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/summary),
and the `focusin` handler in
[CodeMirror-integration.mts](client/src/CodeMirror-integration.mts).

### Zhan Dzholdybayev

GitHub userid: zhanapan

#### Contributions

Trimmed the examples from 28 to 24 and added the example for the Server's
update after an autosave (round 2), then reduced them to the 10 that show the
main behavior and moved the tests out of the spec (round 4).

#### Build and run test

Prompting Gemini 3.5 Flash-Lite (Gemini CLI 0.71.1, no sandbox), started at
0b85d60, with "Verify that you can build and run the project in the current
git repo." reported the following. The first model, gemini-3.8-flash, returned
only quota errors, so I switched models; the free tier's token limit also
interrupted the agent several times.

* **Build:** the first `./bt build` failed at `export_bindings` ("no such
  command: nextest"). After the agent ran `./bt install` (installs tools
  globally; I allowed it), the second `./bt build` <finished without an Error
  line>.
* **Tests:** `./bt test` stopped after the `test_vscode_ide_websocket*` tests
  failed (190 of 221 not run). I did not investigate.
* **Run:** it started the standalone Server on port 18080, `GET /ping` returned
  200 ("pong"), and it stopped the Server.

#### Specification review rounds

Gemini 3.5 Flash-Lite reviewed only the Examples table, against the text of the
rules (not the code).

| Round | Reviewed version | Findings | Main changes made |
| ----- | ---------------- | -------- | ----------------- |
| 1 | 0b85d60 | 2 (0 correct) | None: one item said no problems were found; the other misquoted example 10 |
| 2 | 0b85d60 | 0 | None: all 10 examples were found consistent with their rules |

#### Last specification review

Prompting Gemini 3.5 Flash-Lite with `Read client/src/collapsing-headings-spec.md
in full. Then for each example in the Examples table, say which rule it tests
and whether its expected result follows from that rule and the Definitions. List
only real inconsistencies, each with its location. Do not edit any files.` gave,
for each of the 10 examples, the rule it tests and "Follows correctly: Yes"
(omitted here for length), and then this conclusion. Strikethrough marks output
that we deemed incorrect: the quoted phrase is not in the spec.

Real Inconsistencies
- Location: client/src/collapsing-headings-spec.md, Examples table.
- Finding: None. All 10 examples follow logically from their respective rules
  and definitions without contradiction. ~~(Note: Example 10 contains a minor
  typographical agreement error in its description text—"The updates
  replaces"—which does not affect logical consistency.)~~

Final submission
----------------

Not required for this project, which has only a draft submission.
