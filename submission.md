Project 2 submission
====================

Team name: Enhanced cross-references 2

Team: Pavel Shegay, Viacheslav Sokolov, Arsen Zhanserkenov. Arsen Sailau did
not take part in this submission.

The specification is the new and changed sections of
[cache-spec.md](server/src/processing/cache-spec.md) which let an `<xref>`
carry an optional `id` that produces a backlink at its target.

Draft submission
----------------

### Viacheslav Sokolov

GitHub userid: SokolovVD-IT

#### Contributions

The core approach (the "Bidirectional cross-references" subsection of
Cross-references), the attribute rule allowing `id` on an `<xref>`, `id="*"`
for an `<xref>`, the error rules for an invalid, duplicate, or nested `id` and
for `ref` errors, what the Server's sanitizer and TinyMCE must allow, the
dehydration of the backlink markup and of the `<xref>`, and the rationale for
this design with the alternatives it rejects.

#### Build and run test

Prompting Claude Code (Claude Opus 5.5) in VS Code with `Verify that you can
compile and run the project in the current git repo.` produced:

> Rust 1.99.1 was installed, but Node.js was not, so at first only the server
> could be checked: `cargo build` in `server/` passed, and `cargo test --lib`
> passed 142 tests with 16 failures, all in `ide::vscode::tests`, because
> `server/hashLocations.json`, which the client build produces, was missing.
>
> After installing Node.js LTS 26.13.1 and PowerShell 7.7.0 (which `./bt
> install` uses to fetch `cargo-binstall`):
>
> - `./bt install` -- passed (one retry of `pnpm install` in
>   `extensions/VSCode` after a Windows file lock, os error 32).
> - `./bt build` -- passed.
> - `./bt test` -- passed: 223 tests run, 223 passed, 6 skipped, including
>   the browser-based integration tests in `server/tests/overall.rs`; the
>   builder's own test also passed.
>
> No source files were changed.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 10 (3 accepted, 4 deferred to later sections, 3 rejected) | Core approach: the `<xref>`'s `id` counts as a definition for `IdState`, a reference to it renders an error, the term "backlink text" is introduced with the constraint that it never includes the target's inner HTML (its full definition is left to the backlink markup section), and a `ref` change outdates both target files. |
| 2 | 5 (2 deferred to later sections, 3 rejected) | No changes; the findings concerned implementation details or sections not yet written. |
| 3 | 5 (2 accepted into the error rules, 3 rejected) | Syntax: allowed `id` on `<xref>`, kept by hydration and dehydration; `id="*"` works on an `<xref>`. The accepted findings became the rules for an empty `id` and for `id` versus `ref` errors. |
| 4 | 5 (2 accepted as one change, 3 rejected) | Error rules: an `<xref>` with an `id` nested in another `<xref>`'s optional content defines no id and produces no backlink. |
| 5 | 3 (1 accepted, 2 rejected) | TinyMCE and dehydration: the Server's sanitizer of hydrated HTML (`minify`) must also allow the `cc-backlinks` class and `contenteditable` on the backlink markup. |
| 6 | 2 (1 deferred to a later section, 1 rejected) | No changes; which elements carry `cc-backlinks` is decided with the backlink markup. |
| 7 | 1 (accepted) | Rationale: the rejection of source-written backlinks now rests on the hydration model and distinguishes the user-selected `SaveOnScan` writes. |
| 8 | 0 | No changes. |

#### Last specification review

Prompting Copilot Fusion, Standard, in VS Code with `Review round 8: only the
staged rewrite of the "Writing backlinks into the target's source" bullet in
the "Bidirectional cross-references" subsection of
server/src/processing/cache-spec.md. Check it against the Consumer section
(SaveOnScan) and "Missing and duplicate ids". Do not edit files. List numbered
findings, or say that there are none.` produced:

> No findings.

### Pavel Shegay

GitHub userid: pashegay

#### Contributions

Specified backlink text and markup: source-only link text with a `ref` fallback,
backlink placement for inline, block, and gather targets, the elements carrying
`cc-backlinks`, deterministic ordering, and links from gathered fragment copies
back to the original `<xref>` anchor.

#### Build and run test

Prompting Copilot Fusion, Standard in VS Code with `For this documentation-only change, run the shortest
relevant check for the xref behavior. Report the exact command and result and don't run the full project or browser integration suite.` produced:

> The focused command `cargo test -p codechat-editor-server --lib
> test_hydrate_xref` compiled the server test target in 3m 52s and passed all 8
> matching tests (151 filtered out). The tests themselves took 0.15s. I skipped
> `./bt build` and `./bt test`: this change is documentation-only, and the full
> suite includes slow browser integration tests.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 1 accepted | Made the per-tag sanitizer requirement explicit: `cc-backlinks` must be allowed on `<span>`, `<div>`, and `<a>`. |
| 2 | 0 | Checked that backlink text uses source `<xref>` content or its literal `ref`, never target inner HTML. No further changes. |
| 3 | 0 | Checked inline/block placement, gather-list adjacency, markup classes, and file-then-`id` order. No further changes. |
| 4 | 0 | Checked that gathered fragment copies link back to the original `<xref>` anchor and that dehydration removes the generated markup. No further changes. |

#### Last specification review

Prompting Copilot Fusion, Standard in VS Code with `Final review of the "Backlink text and markup"
subsection in server/src/processing/cache-spec.md. Check it against the
cross-reference cleaning, gather, sanitizer, and dehydration rules. Verify
source-only backlink text and its fallback, inline/block/gather placement, all
elements carrying cc-backlinks, file-then-id ordering, and fragment-copy links
to the original xref id. Do not edit files. List numbered findings, or say
there are none.` produced:

> No findings.

### Arsen Zhanserkenov

GitHub userid: Zhanserkenov

#### Contributions

TODO (Arsen Zh.).

#### Build and run test

TODO (Arsen Zh.).

#### Specification review rounds

TODO (Arsen Zh.).

#### Last specification review

TODO (Arsen Zh.).
