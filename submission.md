# Final project draft submission

Team name: Enhanced Cross-References 1

Specification: [Cross-references in the cache specification](server/src/processing/cache-spec.md#cc-HZyE2Bv-eI)

## Draft submission

### Jacob Timmons

GitHub userid: `jacobtimmons03-cyber`

#### Contributions

I wrote the initial specification for backlinks to each referring occurrence,
including how they update after reprocessing and how generated navigation stays
out of the authored source.

#### Build and run test

Prompt: “Verify that you can build and run the project in the current git repo.”

After missing dependencies and DNS resolution blocked the initial Codex attempts,
I verified the build in Windows PowerShell. Both `.\bt.ps1 install` and
`.\bt.ps1 build` exited with code 0. The binding-generation filter ran 13 tests,
all of which passed, and excluded 196. From `server/`, I started the application
with `cargo run --locked -p codechat-editor-standalone -- start ../README.md`.
A GET request to `http://127.0.0.1:8080/ping` returned HTTP 200 with body
`pong`. The corresponding `stop` command completed without reported errors.

#### Specification review rounds

| Round | Findings | Main changes made |
| --- | --- | --- |
| 1 | 0 critical, 0 major, 0 minor | None. The reviewer marked the draft READY. |
| 2 | 0 critical, 0 major, 0 minor | No corrections. READY. |

#### Last specification review

Review model: GPT-6.2 Astra High

**Exact review prompt**

```text
# Enhanced Cross-References 1 — Independent Specification Review, Round 2

Independently review my committed final-project draft specification.

## Context

- Project: Enhanced Cross-References 1
- Submission: Draft
- Repository: `C:\Users\jacob\OneDrive\Desktop\Literate Programming\CodeChat_Editor`
- Branch: `enhanced-cross-references-1`
- Baseline: `061a0a1d1adec084b949bfa204ac0f67e7cc3cdb`
- Current commit: `d42d7db`
- Specification: `server/src/processing/cache-spec.md`

Official assignment:\
[https://github.com/bjones1/literate-programming-book/blob/main/class_notes-MSU.md#week-13](https://github.com/bjones1/literate-programming-book/blob/main/class_notes-MSU.md#week-13)



The instructor requires cross-reference targets to include links back to each referring cross-reference.

## Review

Review only the newly added specification paragraphs against the baseline. Inspect surrounding specifications and directly relevant source code as necessary.



Evaluate:

- Assignment coverage.
- Technical correctness and feasibility.
- Individual backlink navigation.
- Cache and reprocessing consistency.
- Hydration and dehydration compatibility.
- Preservation of existing functionality and authored source.
- Essential missing behavior or contradictions.
- Specification simplicity and conciseness.

## Engineering constraints

I want this work to be clean, efficient, and concise.



Prefer the smallest functionally and structurally safe solution. Avoid bloated specifications, unnecessary implementation details, speculative requirements, new abstractions, and architectural changes.



Report only genuine, evidence-supported defects. Distinguish actual defects from optional implementation decisions.



Do not manufacture findings or recommend changes merely to produce a different review result.

## Restrictions

Strictly read-only.



Do not modify files, implement code, execute builds, install dependencies, fetch, switch branches, stage, commit, push, or create pull requests.



Do not review unrelated existing defects or another team's specification.

## Output

Return:

1. Overall assessment: READY or NEEDS REVISION.
2. Critical, Major, and Minor finding counts.
3. Evidence and the smallest necessary correction for each genuine finding.
4. Brief assessment of correctness, completeness, feasibility, and conciseness.
5. Confirmation that no files or Git state were modified.

If no genuine defects exist, report zero findings and READY.



Keep the review concise. Stop after completing the review.
```

**Complete review response**

```text
**Round 2 assessment — READY**\
Critical findings: **0** · Major: **0** · Minor: **0**. No corrections needed.



The two paragraphs added in `d42d7db` satisfy the assignment. The `guide.md` example makes individual navigation testable: two references in one paragraph produce two backlinks, each returns to its own occurrence, and removing one removes only its backlink.



The strategy is feasible. The server records authored cross-references in document order, and the client can navigate to individual anchors. The draft preserves existing resolution rules, requires affected targets to update on reprocessing, and confines generated navigation to the hydrated view. It gives an implementer enough guidance while leaving anchor naming and cache bookkeeping open.



I reviewed the committed specification against baseline `061a0a1`. The working tree was clean. No files or Git state were modified.
```

### Amir Adilov

GitHub userid: `amir-kbtu-pge`

Pending Amir’s contribution, build-and-run summary, review table, and last review evidence.

### Anuar Kurmanov

GitHub userid: `FIFSAK`

Pending Anuar’s contribution, build-and-run summary, review table, and last review evidence.

### Dias Lesbay

GitHub userid: `diaslesbay2003kbtu`

#### Contributions

I added the backlink details to the cross-references specification: which references count as occurrences, how a changed reference outdates the target's file, and how each backlink returns to its own occurrence.

#### Build and run test

Goal: “Verify that you can build and run the project in the current git repo.” I ran the commands myself on macOS (Apple silicon) in the repository root, with Claude Code assisting.

`./bt install` finished without errors. `./bt build` compiled the workspace, ran the binding-generation filter (13 tests run, 13 passed, 194 skipped), bundled the client with esbuild, passed `tsc` for the client and the VS Code extension, and built the extension's native module. The only warnings were an unreachable-code warning in `server/src/webserver.rs` and two unused-dependency warnings in `server/Cargo.toml`. A second run, `./bt build; echo $?`, ended with exit code 0.

From `server/`, I started the application with `cargo run --locked -p codechat-editor-standalone -- start ../README.md`. A GET request to `http://127.0.0.1:8080/ping` returned HTTP 200 with body `pong`. The corresponding `stop` command completed without reported errors.

#### Specification review rounds

| Round | Findings | Main changes made |
| --- | --- | --- |
| 1 | 2 (0 critical, 1 major, 1 minor) | Added the rule that `commit_file` diffs referring occurrences, since `dependents` cannot show what a file referred to before; defined the generated return anchor and its removal by dehydration. |
| 2 | 2 (0 critical, 1 major, 1 minor) | The id-set diff missed adding or removing a second reference to the same id, so the cache now records and diffs each file's occurrences (id and anchor); the anchor is derived from the source. |
| 3 | 1 (0 critical, 0 major, 1 minor) | The anchor is excluded from `Fragment::content` and from re-hydrated gather-element copies. |

#### Last specification review

Review model: Claude Sonnet 5.5 (`claude-sonnet-5-5`), selected through the `sonnet` model alias in Claude Code and run as a read-only subagent with a fresh context. Claude Code did not report the resolved model ID for the subagent, so the version is the current Sonnet release that the alias selects.

**Exact review prompt**

```text
# Enhanced Cross-References 1 — Independent Specification Review, Round 3

Independently review one section of a draft specification.

## Context

- Project: Enhanced Cross-References 1 (assignment: "Enhance the CodeChat Editor cross-reference system, so that the target of cross-references includes links back to each referring cross-reference.")
- Repository: /Users/kaspi/Desktop/Paradigms/CodeChat_Editor, branch `enhanced-cross-references-1`
- Specification file: `server/src/processing/cache-spec.md`
- Review ONLY the backlink paragraphs in the "Cross-references" section: the text that begins "During hydration, each target displays one backlink" through the end of the "Backlink details:" bullet list (just before the heading "Implementation of Cross-references"). Read the rest of the file only as needed to check consistency (hydration/dehydration, cache layers, fragment backlinks, HTML cleaning, outdating rules).
- This is round 3: the section was revised after earlier reviews. Review it fresh; do not assume earlier findings were right or wrong.

## Evaluate

- Assignment coverage; technical correctness and feasibility.
- Individual backlink navigation (each referring occurrence gets its own backlink).
- Cache and reprocessing consistency; hydration and dehydration compatibility.
- Contradictions with existing text; essential missing behavior.
- Conciseness: avoid bloat, speculative requirements, new abstractions.

Report only genuine, evidence-supported defects (quote the conflicting text). Distinguish defects from optional implementation choices. Do not manufacture findings.

## Restrictions

Strictly read-only: do not modify files, run builds, or change git state.

## Output

1. Overall assessment: READY or NEEDS REVISION.
2. Counts of Critical, Major, Minor findings.
3. For each genuine finding: evidence and the smallest necessary correction.
4. A brief assessment of correctness, completeness, feasibility, conciseness.
5. Confirmation that no files or Git state were modified.

Keep it concise.
```

**Complete review response**

```text
1. Overall assessment: READY. No defects that block implementation; one Minor gap.

2. Counts: Critical 0, Major 0, Minor 1.

3. Findings

Minor: generated anchors can leak into fragment content and gather-element copies.
- Evidence: the spec says "Generated backlinks and their return destinations exist only in the hydrated view and are excluded from cached target content" and "hydration adds a generated anchor to every authored `<xref>`".
- Gap: Fragment content (layer 3) is stored after `<xref>` hydration (layer 2). A gather element then "re-hydrates each [xref] which hydrated to a link" from that content.
- Consequence: Unless the anchor is added after the fragment content is cached, or stripped when a gather element re-hydrates its copies, the stored fragment content will contain it. Because the anchor derives from the occurrence's order in the file, adding an `<xref>` earlier in the file would then change fragment content and outdate gathering files for no reason.
- Correction: in the third bullet (gather-element copies), add "carries no anchor, and the anchor is excluded from `Fragment::content`". This is a one-clause change to the existing wording.

Optional implementation choices, not defects:
- Where the backlinks appear inside or after a target.
- The order of backlinks.
- Which attribute carries the anchor, and ensuring it is unique and doesn't collide with authored ids. The spec only requires that it not replace an authored attribute and that it survive TinyMCE's sanitizer.
- The record keeps only "resolved occurrences". Storing every authored occurrence and filtering by `IdState` at render time would be simpler and avoid a dependency on resolution at commit time. The current wording still converges eventually through `dependents`, so this is not a defect.
- The new backlink layer is described as "a layer above layer 1" but is not added to the numbered list under "Cache design". The sentence "Only layers 1 and 3 are cached" also doesn't mention the new per-file record. Implementers can infer the intent, so I would not change it.

4. Assessment
- Correctness: Sound. Individual backlinks come from per-occurrence anchors. The record diff handles added, removed, deleted and moved referring files, including a second reference to the same id. Excluding backlinks from `Target::inner_html` and cached content means rebuilding a target's file outdates nothing further. A cycle (A refers to B, B refers to A) still terminates, because anchors depend only on the source.
- Completeness: Covers the assignment, error references, cleaning-unwrapped references, gather-element copies, and dehydration, which removes the anchors. It does not contradict existing text, apart from the minor fragment gap above.
- Feasibility: Good. It adds one per-file record and reuses the `commit_file` diff pattern already used for `gather_ids`.
- Conciseness: Good. No new abstractions, and there are no speculative requirements.

5. Confirmation: I only read files. I did not modify any files or Git state, and I ran no builds.
```

After this review I applied its one-clause correction to the third bullet; I did not run a fourth round. I judged no part of the response incorrect or irrelevant, so nothing is struck through. The optional choices it lists were left open on purpose.
