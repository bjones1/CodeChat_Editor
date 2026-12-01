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

Wrote the first draft of the spec, ran the four spec review rounds and split
their findings among the team, simplified rules 7 and 9 after round 2, rewrote
rules 5, 7 and 9 and the Implementation section around CodeMirror's folding
after round 3, applied round 4, and wrote this file and the pull request.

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
| 3     | 6248335 | 11       | With the instructor's advice: CodeMirror's own folding for source files; view-only `<details>` with an accessible summary (Daniil); tests moved out of the spec and examples cut to 10 (Zhan); heading keys from the Client's current content; a section opens when the cursor enters it, as CodeMirror's folds do; parts that depend on Client bugs say so |
| 4     | 59cabf5 | 18       | Heading kept outside its `<details>`; TinyMCE's handling of clicks, keys and deletions around `<details>` described, after checking it with real key presses in headless Chrome; folds recomputed from the collapsed headings; placeholders open their own section; edges of folds and edits other than deletions covered; rules 4, 6, 7, 8 and 9 shortened; one example added |

#### Last specification review

Prompting Claude Opus 5.5, extra high effort (Claude Code 2.1.330), with the
prompt below produced the output after it. Strikethrough marks output that we
deemed incorrect or irrelevant: we keep `<details>`, as the instructor advised,
and a placeholder opens only the outermost section, so that rule 3 holds.

> Review the spec in client/src/collapsing-headings-spec.md. It relies on
> CodeMirror's own folding: read that code in
> client/node_modules/@codemirror/language (foldState, foldEffect,
> unfoldEffect, clearTouchedFolds, codeFolding, the fold placeholder) and the
> Client code that the spec names, and run code to check what the spec claims
> about them. The instructor penalises overspecification, so also say where
> the spec can be simplified. Don't edit the spec. Give a numbered list of
> findings, most serious first, each with its location, the problem, and a
> suggested fix.

I'm writing up the review now. I haven't edited the spec.

I ran `foldState`, the height map and search's Replace All from the installed packages (language 6.13.1, view 6.43.15) in Node. Chrome and installing jsdom were refused here, so the **TinyMCE and DOM points (1 and 8) come from reading the code**. CodeMirror positions below use example 3 with doc block A at 0–3, the fold at 3–16, and C at 16.

##### Would cause wrong behaviour

1. **Rule 1 (66–78), rule 8, example 8: `<details>` wrappers conflict with TinyMCE 8.10.1.**
   - **Deleting:** TinyMCE blocks Backspace across a `<details>` edge, even an open one (`tinymce.js:32831`, `:32880`). This check runs before block merging (`:32986` vs `:33002`). Backspace at the start of C therefore can't merge into p2, even with everything expanded.
   - **Toggling:** TinyMCE cancels every click inside a `<details>` (`:35543`), so native toggling doesn't work in Markdown documents.
   - **Saving:** raw saves strip only temporary attributes and `bogus="all"` elements (`:15154`, `:15258`), so wrappers leak into them.
   - **Structure:** the spec never says whether the heading is inside `<summary>`. If it is, `focusin` refuses to move TinyMCE there (`CodeMirror-integration.mts:1340`), so clicking the heading can't edit it.
   - **Example 4:** hidden p2 has no heading in its block, so its `<details>` would show the browser's default "Details" label.
   - **Fix:** ~~specify behaviour only: a keyboard-reachable control that names the heading, exposes its state and isn't content. Suggest hiding elements with an attribute registered through `serializer.addTempAttr`, plus a `bogus="all"` button.~~

2. **Rule 7, example 7, Implementation (218–221, 242–243): the IDE's cursor doesn't always open the fold.**
   - **Cause:** `clearTouchedFolds` tests strictly inside (`a < head && b > head`). A doc block's `to` is the next line's `from`, and `scrollToLine` uses `line.from`.
   - **Run:** the cursor on the first hidden line (3) leaves the fold at 3–16; lines at 9 and 10 clear it. Example 7 fails if `code1` is one line.
   - **End of file:** with the last section folded, a cursor at the end doesn't open it, and text typed there appears outside the fold. An anchor or secondary cursor inside also leaves it folded.
   - **Fix:** say that `scrollToLine` opens every section containing the cursor's line, first and last lines included. Don't apply that to all selections, because position 3 also means "end of doc block A" (`selectDocBlockEdge`).

3. **Rule 5 (99–101): clicking a placeholder can open the wrong section.**
   - **Cause:** the click handler calls `findFold` over `lineBlockAt`, which takes the first fold in the line block. Folds that end at doc-block boundaries join consecutive collapsed sections into one line block.
   - **Run:** with folds 1–7, 8–14 and 15–20, the line block is 0–20, and all three placeholders resolve to 1–7. The fold gutter and `unfoldCode` use the same lookup.
   - **Fix:** require that a placeholder opens its own section, using `codeFolding({ preparePlaceholder, placeholderDOM })`. Limit the command promise to Unfold All, and add an example with two adjacent collapsed sections.

4. **Rules 3 and 5: two headings can share one fold.**
   - **Case:** with doc block [`H1 A`, `H2 B`], code, [`H1 C`], A and B have the same range. This is common: AGENTS.md's template puts `Imports` and `### Standard library` together.
   - **Run:** `foldExists` drops the second fold, and one `unfoldEffect` removes the only one. Expanding A also reveals collapsed B's code, against rule 3. It is also unclear which section the placeholder expands.
   - **Fix:** derive folds from the set of collapsed headings, and keep a fold while any heading needs it. ~~Clicking a placeholder opens every section hiding that content.~~

5. **Implementation (234–237): "include `unfoldEffect` … in the same transaction" fails on a full update.**
   - **Run:** `foldState` adds folds after processing unfolds, so `[fold, unfold]` and `[unfold, fold]` both leave 3–16 folded. When the fold already exists (a diff), only `[fold, unfold]` opens it.
   - **Fix:** don't restore a section that hides the cursor. That also removes most of lines 234–240.

6. **Implementation (231–234): a mapped fold can be stale.**
   - **Run:** inserting a line at 3 moves the fold to 7–20, leaving the new line visible. Restoring adds 3–20 beside it, and expanding A then leaves 7–20 hidden. A Server test sends such an insert (`vscode/tests.rs:766`).
   - **Fix:** after each update, remove all section folds and add recomputed ones.

7. **Rule 8, Implementation (218–221): "gives rules 7 and 8 for code" is too strong.**
   - **Run:** only `delete` events clear a touched fold. With no selection change, type, paste, move, undo and redo events don't. Replace All changed hidden text to `ZZZZ1` and `ZZZZ2` with the fold still closed.
   - **Fix:** drop the claim. Require any Client edit touching a fold to open it, for example through a transaction extender. Server diffs are exempt.

8. **Implementation (224–226, 237–239): the `DocBlockWidget.eq` recipe isn't enough.**
   - Moving TinyMCE between blocks doesn't use `eq`, `toDOM` or `updateDOM`; `focusin` rebuilds the DOM itself (`:1516–1551`).
   - `updateDOM` returns early for a user-edited TinyMCE block (`:516`). Otherwise it calls `setContent`, which produces spurious `Dirty` events according to the comment at `:1540`.
   - An unannotated `updateDocBlock` marks the file dirty (`:1649`), against rule 6.
   - **Fix:** replace it with "redraw after a toggle and after TinyMCE moves, without marking the file dirty".

##### Smaller errors

9. **Line 68:** "replaces the button" refers to an old draft. **Fix:** delete it.
10. **Lines 235–236:** "only when a transaction sets the selection" contradicts 218–220 (deletions clear folds too). **Fix:** delete it with finding 5.
11. **Line 247:** it says "the ignored test", but there are three. **Fix:** use the plural, as line 126 does.
12. **Line 211:** this is true for `innerHTML` reads and cursor paths, but raw saves do strip `bogus="all"`. **Fix:** say so, or delete it.

##### Where to simplify

13. **Rule 7:** keep the first two sentences, the partly hidden doc block and the scroll sentence. Move the two unfixed Client cases to the Implementation TODOs, which already repeat them.
14. **Rule 8:** delete the example 1 walkthrough (132–135); example 8 covers it.
15. **Rule 9:** state the key rule and that unmatched headings start expanded. Cut lines 152–156 to "identical or renamed headings may lose or swap state".
16. **Rule 6:** remove its overlap with lines 30–32, 209–214 and 234; state "never saved" once.
17. **Rule 4:** delete it; the Section definition already says this.
18. **Implementation:** keep the constraints found by testing (2–8) and leave the mechanism to the implementer. Out of scope can drop lines 165–168, which repeat the definitions and rule 9.

##### Claims that hold

- `basicSetup` includes folding and shares the Client's `@codemirror/language` instance.
- Cursors strictly inside a fold clear it, and nested folds unfold separately.
- The Markdown `setContent` path and the full and diff source paths match the code.
- `scrollToLine` is a `TODO` for Markdown, and `followLink` uses `document.querySelector`.

The scripts are in `/private/tmp/ch-review`; run each from the worktree root as `node <script> client/node_modules`.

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
