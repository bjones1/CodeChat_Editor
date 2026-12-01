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

### (Team member 3 name)

GitHub userid: AlisherToxanbayev

#### Contributions

#### Build and run test

#### Specification review rounds

#### Last specification review
