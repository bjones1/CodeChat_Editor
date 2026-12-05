Project 2 submission
====================

Team name: markdown-fragments-1

The specification consists of the file
[markdown-fragments-spec.md](markdown-fragments-spec.md), which defines what a
`<fragment>` encloses in a Markdown document.

Draft submission
----------------

### Azamat Ayapbergenov

GitHub userid: azaayapbergenov

#### Contributions

Wrote the Markdown fragment specification (default extent, `following="N"`,
cached content, errors, edge cases, and the design alternatives) and prepared
this submission.

#### Build and run test

Prompting Copilot Fusion (standard effort) with "Verify that you can build and
run the project in the current git repo." gave a partial verification:

* `cargo build --workspace` succeeded with warnings only. The documented build
  then stopped at `cargo nextest run export_bindings` because `cargo-nextest` is
  not installed; Node.js and pnpm are also missing, so the client and extension
  builds could not run.
* The standalone server started and answered `/ping` with HTTP 200 `pong` when
  given a temporary placeholder asset map. This verifies HTTP startup but not
  the full UI, whose generated assets are missing.
* The worktree stayed clean; the smoke-test process and temporary files were
  removed.

Conclusion: the backend builds and the server starts; a complete build and UI
run are unverified until the missing tools are installed.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 2        | Replaced the `cache-spec.md` rule banning Markdown fragments with a link to `markdown-fragments-spec.md` |
| 2     | 2        | Only top-level headings count as section boundaries (new rule and edge case); `cache-spec.md` now says `following` counts top-level blocks in Markdown |
| 3     | 2        | `cache-spec.md` now describes source-file and Markdown fragment behavior (default extent and `following`) in separate sentences |
| 4     | **TODO** | **TODO**          |

#### Last specification review

Prompting Copilot Fusion, standard effort, with
`Review the section named "Fragments in Markdown documents" in markdown-fragments-spec.md, writing findings to review.md`
produced the following output; strikethrough indicates LLM output that I deemed
incorrect or irrelevant.

> **TODO: replace with the output of your final round once more rounds are
> done. The text below is round 3.**
>
> ### Findings
>
> #### High
>
> 1. ~~**The Markdown fragment rules are not implemented.**
>    `server/src/processing.rs` (line 2711) explicitly replaces every fragment
>    in a Markdown document with "fragments are not allowed in Markdown
>    documents". The `server/src/processing/tests.rs` (line 2897) also asserts
>    this obsolete behavior.~~
>
>    ~~This directly contradicts the section, which says Markdown fragments are
>    valid and defines their default and `following` extents. The implementation
>    also has no Markdown top-level-block walk or cleaned HTML cache storage for
>    this feature.~~
>
> #### Medium
>
> 2. **The cache specification still describes source-file fragment behavior as
>    the general default.** `server/src/processing/cache-spec.md` (line 138)
>    says that fragment content normally includes the current doc block and the
>    next code/doc block, and that `following` counts code/doc blocks even
>    though the following paragraph links Markdown readers to the new section.
>
>    That wording is ambiguous for Markdown: the general default is
>    section-based there, not current-doc-block-plus-next-block. It should
>    explicitly separate source-file and Markdown behavior so the cache
>    specification does not retain two incompatible `following` and default
>    models.

### (Team member 2 name)

GitHub userid: Crazy24-x

#### Contributions

#### Build and run test

#### Specification review rounds

#### Last specification review

### Alisher Toxanbayev

GitHub userid: AlisherToxanbayev

#### Contributions

* Wrote the "Test cases" section of the specification: 28 cases, grouped into
  default extent, top-level blocks, `following`, stored content, errors, and
  keeping the cache current. Each gives a short Markdown document and the
  blocks the fragment encloses, or the expected error. The section explains its
  placeholder text (`## A`, `Para 1.`, ...) and refers to no other project
  files.
* Added the rule that a gather element ends a fragment's default extent, so
  that a fragment in a section which ends with its own `<h4
  data-gather="...">Implementation of ...</h4>` is no longer an error; updated
  "Errors" and "Edge cases" to match.
* Made a gather element in the tag's own block an error with any extent, so
  that this rule takes precedence over the default extent, which always
  encloses the tag's block.
* Defined what counts as a heading: any top-level `h1` to `h6`, whether written
  as an ATX heading, a setext heading, or raw HTML.
* Wrote this section of the submission.

#### Build and run test

Prompting Claude Code (Opus 5.5) to check the build tools in the current git
repo gave this result:

* `cargo`, `cargo-nextest`, and `pnpm` are not installed, and there is no Rust
  toolchain (`~/.cargo`, `~/.rustup`); only Node.js is present.
* `./bt` runs the build tool through `cargo run`, so `./bt build` cannot start.

Conclusion: the build and run are unverified on my machine until the Rust
toolchain and pnpm are installed.

#### Specification review rounds

Rounds 1 and 2 used Claude Code (Opus 5.5); round 3 used a different LLM. All
rounds reviewed `markdown-fragments-spec.md`.

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 9        | Added the "Test cases" section; replaced file paths in the cases with prose and explained the placeholder text |
| 2     | 13       | A gather element ends the default extent; defined what counts as a heading (ATX, setext, raw HTML); added 3 test cases for these rules |
| 3     | 1        | A gather element in the tag's own block is an error with any extent, taking precedence over the default extent; added a test case |

#### Last specification review

Round 3, a review of `markdown-fragments-spec.md` by a different LLM, produced
the following output (translated from Russian); strikethrough would indicate
LLM output that I deemed incorrect or irrelevant, but I accepted its only
finding.

> I found one significant gap in the specification.
>
> * It doesn't define what happens when a `<fragment>` tag lies in a block
>   which is, or contains, a gather element. For example, the tag may be
>   inside a heading with `data-gather`, or inside a block quote holding such
>   a heading. By the boundary rule, a gather block must not be part of the
>   fragment, but the default rule also requires enclosing the block holding
>   the tag. The errors section resolves this conflict only for `following`,
>   although it can also arise with the default extent. The precedence should
>   be stated explicitly: for example, that a fragment with a gather element in
>   its own block is an error, regardless of how its extent is specified.
