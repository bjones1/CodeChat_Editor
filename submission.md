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

Wrote the first draft of the spec, ran the five spec review rounds and split
their findings among the team, simplified rules 7 and 9 after round 2, rewrote
rules 5, 7 and 9 and the Implementation section around CodeMirror's folding
after round 3, applied rounds 4 and 5, and wrote this file and the pull request.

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
| 5     | fc58624 | 15, plus 8 simplifications | Folds start at a section's first code, and only the outermost collapsed sections are folded; one rule that the generated elements don't change any key or edit, with the TinyMCE cases that break it; undo, copied content, links, search and new or split headings covered; the cursor defined; example 9 corrected and example 11 extended; rules 2, 5, 8 and 9 shortened |

#### Last specification review

Prompting Claude Opus 5.5, extra high effort (Claude Code 2.1.330), with the
prompt below produced the output after it. We reran its scripts and checked the
other findings in headless Chrome, with the installed CodeMirror and TinyMCE, or
by reading the Client's code. Strikethrough marks output that we deemed
incorrect or irrelevant: in Chrome, finding 1's fold draws no placeholder at
all; rule 4 stays so that the rule numbers in all our reviews stay valid; the
instructor asked for rule 7's rationale; the Out of scope bullet also covers a
reload; and `<details>` in rule 1 is the instructor's advice.

> Review the spec in client/src/collapsing-headings-spec.md. It relies on
> CodeMirror's own folding and on a view-only \<details> inside TinyMCE: read
> that code in client/node_modules/@codemirror/language and
> client/node_modules/tinymce, and the Client code that the spec names, and run
> code to check what the spec claims about them. Look for rules, examples and
> Implementation notes that contradict each other, and for behaviour that two
> readers would implement differently. The spec must not overspecify, so also
> say where it can be simplified. Don't edit the spec. Give a numbered list of
> findings, most serious first, each with its location, the problem, and a
> suggested fix.

I found 15 issues in the spec and 8 places to simplify it. I haven't edited the spec.

I ran CodeMirror's fold state, decoration spans, height map and search from the installed packages (language 6.13.1, view 6.43.15) in Node. Chrome needed approval I didn't have, and `node_modules` has no DOM library. Findings marked **[run]** were executed; the others come from reading TinyMCE 8.10.1 and the Client, so confirm them in a browser.

CodeMirror positions use example 3: doc block A is 0–3, the fold is 3–16 and C is 16–17.

##### Wrong behaviour or contradictions

1. **[run] Rule 5 (95–97), Implementation (212–213): a fold doesn't hide a whole doc block at its start.**
   - **Problem:** The doc block's `block: true` decoration sorts before the fold, so CodeMirror draws the doc block first and folds only what follows.
     - With a `//` heading block 0–6, a `///` block 6–8 and a fold of 6–20, CodeMirror draws `[heading] [/// doc]` ~~`…`~~ `[next]`.
     - If the section is exactly one doc block, nothing is hidden and no `…` appears.
     - This layout is common. `builder/src/main.rs:149–155` is one case, and an approximate scan of the repo's line comments found 55. The Server leaves no gap between such blocks (`processing.rs:1148–1152`).
   - **Fix:** Say that a whole doc block at the start of a fold must also be hidden, the same way as a hidden part, and add an example. Starting the fold one position earlier hides it, but then a cursor at the end of the heading's block (6) opens the fold.

2. **Implementation (197–208), rule 6: TinyMCE has more `<details>` behaviour than the note lists.**
   - **ArrowDown:** On the last line of a `<details>` that is the body's last child, TinyMCE inserts a paragraph and fires `input` (`tinymce.js:31630–31635`, `39650–39659`).
     - In example 1, ArrowDown in p3 edits the document, even with everything open.
     - In example 3, ArrowDown in p1 does the same instead of moving to `code1`, which `CodeMirror-integration.mts:978–981` requires.
   - **Enter:** In an empty last paragraph, Enter moves that paragraph out of the `<details>` instead of adding another (`33282–33297`).
   - **Outline:** A cursor anywhere in a section sets `data-mce-selected` on the `<details>` (`13925–13941`). `content.inline.css:949` then draws a 3px outline around the section.
   - **Other edits:** "Before such an edit" covers only Backspace and Delete. Cut and typing over a selection also cross the edges.
   - **Fix:** State one invariant: "With the generated elements present, every key and edit has the same effect as without them." List these cases as hints.

3. **Rules 6 and 8, heading key (59–61), example 5: undo isn't covered, and "only" contradicts rule 8.**
   - **Problem:** Undo levels are snapshots of the body's HTML, including the generated elements (`24128–24132`). The comparison ignores `open` only in read-only mode (`24156–24163`).
     - After a toggle, an arrow key adds an undo level and sets dirty (`28034–28035`, `24246`), so content is sent. Example 5 then fails.
     - Undo replaces every node, so a heading's identity is lost. The heading key could restore it, but line 60 allows the key "only" after a Server update.
   - **Fix:** Add a bullet: keep the generated elements out of the undo comparison, and rebuild them after Undo and Redo. Let the key be used whenever content is rebuilt.

4. **[run] Example 9 contradicts rules 7 and 9.**
   - **Problem:** `restoreSelection` uses child indices. With the cursor in C at path [4,0], inserting a paragraph above A moves the cursor into p2, which is hidden. Rule 7 then opens A, but the example says A stays collapsed. With the cursor in A or p3 the example holds. I replayed this on a model of the index paths.
   - **Also unclear:** "Every section that would hide the cursor" (235) doesn't say whether that is the Client's old cursor or the update's new one. Re-translations carry none (`translation.rs:1242`).
   - **Fix:** Say "the update's cursor if it has one, otherwise the Client's". Put the cursor in A in example 9.

5. **[run] Rule 2 against Implementation (221–224): position 3 has two meanings.**
   - **Problem:** It is both the first hidden line and the end of the heading's doc block, where `selectDocBlockEdge` puts the cursor. `foldState` leaves the fold closed there.
     - If rule 2's "end of the heading" becomes that position, "the Client must open the section there" reopens the section at once.
     - Two readers will also differ on a click beside `…`.
     - "The end of a file" makes Select All open the last section.
   - **Fix:** Limit the requirement to cursors set by line (`scrollToLine`, go-to-line, search). In source files, have rule 2 leave CodeMirror's selection at the heading block's `from`.

6. **[run] Rule 5 (97–99) against Implementation (214–220): nested and shared folds.**
   - **Problem:** "Outermost section" and "its own section" disagree.
     - For [`H1 A`, `H2 B`], `code1`, [`H2 D`], `code2`, [`H1 C`] with A and B collapsed, CodeMirror draws two placeholders, 2–8 and 8–15. The first is B's own fold, but A is the outermost section.
     - "`foldState` stores once" is also false within one transaction. Two equal effects are stored twice, and one unfold removes both.
   - **Fix:** Fold only the outermost collapsed sections. I checked that this draws one `…`. Each fold then has exactly one section, and most of 214–220 can go.

7. **[run] Rule 5 (99–100), Out of scope (155–156): the other ways to unfold.**
   - **Problem:** The fold gutter and Unfold Code also remove section folds, and the spec doesn't say what happens to the heading.
     - Unfold All does nothing if no fold exists, so it can't expand sections that lie inside one doc block.
     - Syntax folding doesn't simply "keep working". A collapsed section's line block runs on into the next visible code line. With B collapsed and `code3 {…}` folded by syntax, the default handler for `code3`'s placeholder opens B.
   - **Fix:** Write one rule: "When CodeMirror removes a section's fold for any reason, that section expands." Give every placeholder its own fold, including syntax folds. Drop "every section".

8. **Rules 1, 6 and 7: "the cursor" is undefined in source files, and focusing a summary reports a wrong one.**
   - **Problem:** Focusing a summary starts the update timer (`CodeMirror-integration.mts:1332`). `setCodeMirrorPositions` then takes the doc block from `document.activeElement` (2045), which is the summary's block. It takes the path from the selection, which is still in TinyMCE's block or in code. Tabbing through markers therefore moves the IDE's cursor.
   - **Fix:** Define the cursor as TinyMCE's if the text cursor is in a doc block, otherwise CodeMirror's main selection head. Say that focusing a summary doesn't change or report it.

9. **[run] Implementation (228–230): the redraw advice doesn't work and conflicts with rule 2.**
   - **Problem:** `DocBlockWidget.eq` ignores collapsed state. An annotated `updateDocBlock` on a loaded block causes no redraw, and neither does an unannotated one on an edited block. `updateDOM` also returns early for a user edit in TinyMCE (516). A real redraw replaces the activated summary, so it loses the focus that rule 2 protects. Line 202 already says to set `open`.
   - **Fix:** "Change the shown block in place. Add the generated elements again wherever the Client rebuilds a block's contents."

10. **Definition of Heading (37–43) against rule 1.**
    - **Problem:** Subheadings now sit inside generated `<details>`, so they aren't direct children and stop being headings. Round 4 removed the sentence that covered this.
    - **Fix:** Add "ignoring generated elements".

11. **Rule 7 (115–120): links.**
    - **Problem:** Following a link only scrolls (`followLink` calls `scrollIntoView`), but "a scroll position alone never opens a section".
    - **Fix:** Say "Following a link opens every section hiding its target" as a separate sentence.

12. **Rule 7 (116–117), Implementation (207–208), Out of scope (157–158): search.**
    - **Problem:** `searchreplace` marks matches and scrolls on Find and Next. It selects only when the dialog closes (`plugin.js:894–921`, `1048–1053`). A reader who hooks the selection leaves Next showing nothing. Single Replace is an edit too, not just Replace All. "The Client's search covers it" is false in source files, because no Client search reads inactive doc blocks.
    - **Fix:** Say "opens the section holding the current match", drop "in Markdown documents", and remove the claim.

13. **Out of scope (157): the browser can open a `<details>` itself.**
    - **Problem:** By the HTML standard (not run), find-in-page and fragment navigation open a closed `<details>`. In a source file that shows the doc block's text while the fold stays closed.
    - **Fix:** "If the browser opens a generated `<details>`, the section expands."

14. **Rule 6: the clipboard.**
    - **Problem:** Copy serializes the selection (`35288`), so it can include the generated elements. Pasted ones could then be saved as author-written. Rule 6 covers only content sent to the Server.
    - **Fix:** Add copied content to rule 6.

15. **Unspecified cases.**
    - **New headings:** Lines 170–173 require tests for them, but no rule covers them. *Fix:* "Start expanded; if a heading is split, its first part keeps the state."
    - **Summary editing:** "View-only" doesn't say whether the cursor can enter the summary, or who handles mousedown. *Fix:* "The summary can't hold the cursor."
    - **Read-only Client:** The spec doesn't say whether toggling still works. *Fix:* "Toggling works in a read-only Client."

##### Where to simplify

16. ~~**Rule 4:** delete it; rule 1 says it.~~
17. **Rule 5 (90–95):** delete the restated section boundary; the Section and Document order definitions cover it.
18. **Rule 6, 30–32 and 205–206:** state "never saved" once.
19. **Rule 7:** cut ~~the rationale (111–115) and~~ 121–123, which repeats 236–243.
20. **Rule 9:** cut 145–148 ~~and the first Out of scope bullet~~; "only while the file is open" already says this.
21. **Rule 2 (84–85):** cut the last two sentences; they repeat rules 7 and 8.
22. ~~**Rule 1 (66–69, 73):** keep the behaviour and move the DOM structure to Implementation.~~
23. **Implementation (231–233):** keep only the last sentence; the rest describes existing code. Also drop "1-based" (56).

##### Claims that hold

- **[run]** Only a head strictly inside a fold clears it.
- **[run]** Only deletions clear a touched fold.
- **[run]** A fold mapped through an insert at its start goes stale (3–16 becomes 7–20).
- **[run]** Adjacent collapsed sections share a line block.
- **[run]** Unfolding then folding in one transaction works, in that order.
- **[run]** Examples 3 and 11 draw as stated.
- **By reading:** `basicSetup` includes folding. The click, Enter/Space, Backspace/Delete and raw-save notes match TinyMCE. The Server update paths and the two TODOs match the Client.

The scripts are in `/private/tmp/ch-review-r5`; run them from the worktree root with `node`.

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
  globally; I allowed it), the second `./bt build` finished without an Error
  line.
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
