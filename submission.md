# Final project draft submission

Team name: Enhanced Cross-References 1

Specification: [Cross-references in the cache specification](server/src/processing/cache-spec.md#cc-HZyE2Bv-eI)

## Draft submission

### Jacob Timmons

GitHub userid: `jacobtimmons03-cyber`

#### Contributions

I wrote the initial specification for backlinks to individual referring
occurrences, coordinated independent reviews of the combined team draft, and
corrected the requirements for off-screen navigation, authored-content
preservation, and layer-2 dependencies.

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

Rounds 1 and 2 covered my initial specification. Rounds 3–7 covered the branch
as team contributions were combined. Counts include only technical findings.

| Round | Findings | Main changes made |
| --- | --- | --- |
| 1 | 0 critical, 0 major, 0 minor | None. The reviewer marked the draft READY. |
| 2 | 0 critical, 0 major, 0 minor | No corrections. READY. |
| 3 | 0 critical, 0 major, 0 minor | No technical corrections required. Teammate documentation was pending. |
| 4 | 0 critical, 0 major, 3 minor | Amir resolved inconsistencies in outdating, anchor scope, and backlink labels. |
| 5 | 0 critical, 2 major, 1 minor | Corrected off-screen navigation, authored-content preservation, and layer-2 dependencies. Also removed trailing whitespace. |
| 6 | 0 critical, 0 major, 0 minor | Independent review verified all previous technical corrections. |
| 7 | 0 critical, 0 major, 0 minor | Final combined technical assessment was READY. No further changes required. |

#### Last specification review

Review model: GPT-6.2 Astra High

**Exact review prompt**

```text
# Enhanced Cross-References 1 — Final Independent Combined Branch Review, Round 7

Perform a final independent, read-only review of the complete team draft specification and submission branch.

## Repository

- Path: `C:\Users\jacob\OneDrive\Desktop\Literate Programming\CodeChat_Editor`
- Branch: `enhanced-cross-references-1`
- Instructor baseline: `061a0a1d1adec084b949bfa204ac0f67e7cc3cdb`
- Current committed checkpoint: `581403ce757a2a6934a427155cc4361e48db6fd0`
- Working tree: Unstaged specification corrections in `server/src/processing/cache-spec.md`

## Official assignment

- [https://github.com/bjones1/literate-programming-book/blob/main/class_notes-MSU.md#week-13](https://github.com/bjones1/literate-programming-book/blob/main/class_notes-MSU.md#week-13)
- [https://github.com/bjones1/literate-programming-book/blob/main/project_2.md](https://github.com/bjones1/literate-programming-book/blob/main/project_2.md)
- [https://github.com/bjones1/literate-programming-book/blob/main/project_2_submission_template.md](https://github.com/bjones1/literate-programming-book/blob/main/project_2_submission_template.md)

The assignment requires enhancing the CodeChat Editor cross-reference system so that cross-reference targets include links back to each referring cross-reference.



This is the draft specification submission, not the final implementation.

## Review scope

Inspect the complete working-tree diff against the instructor baseline, including all four teammates' contributions and the unstaged specification corrections.



Examine directly relevant source code, existing specifications, and tests as necessary.



Independently assess the combined specification rather than relying on previous review verdicts.

## Technical review

Evaluate:

- Assignment coverage and technical correctness.
- Consistency across all four teammates' contributions.
- One backlink per resolving authored reference occurrence.
- Same-file, cross-file, and off-screen navigation.
- Reference removal, modification, relocation, and retargeting.
- Cache dependencies, occurrence records, outdating, and cache-layer consistency.
- Anchor generation and collision handling.
- Hydration, dehydration, and authored-content preservation.
- Compatibility with existing cross-reference and fragment-backlink behavior.
- Internal contradictions and essential missing behavior.
- Implementation feasibility within the existing architecture.
- Specification necessity, clarity, and conciseness.

Verify that the previous corrections concerning outdating, anchor scope, backlink labels, off-screen navigation, authored-content preservation, and layer-2 dependencies remain intact.

## Submission and repository review

Separately verify:

- All four members' contribution records and authored commits.
- Individual build-and-run summaries.
- Review history tables and last-review evidence.
- Recorded model names and any disclosed attribution limitations.
- Consistency with the official draft rubric.
- Absence of unrelated or unintended repository changes.
- Whitespace integrity across the complete baseline diff.

Jacob's Rounds 3–7 have not yet been added to submission.md. This is a known pending documentation update.



Amir has been notified of previously identified documentation issues. Report their current status separately.



The final team pull request remains pending.

## Engineering constraints

The specification must remain clean, efficient, concise, and functionally and structurally safe.



Prefer the smallest correct solution.



Do not recommend unnecessary implementation details, architectural changes, abstractions, dependencies, speculative requirements, or specification bloat.



Preserve all four teammates' legitimate contributions.



Report only genuine, evidence-supported defects. Distinguish actual defects from optional improvements.



Do not manufacture findings or recommend changes merely to produce a different review result.

## Restrictions

Strictly read-only.



Do not modify files, implement code, execute builds, install dependencies, fetch, switch branches, stage, commit, push, or create pull requests.



Do not review unrelated pre-existing defects or treat the absence of implementation as a defect.

## Output

Return:

1. Final combined technical assessment: READY or NEEDS REVISION.
2. Critical, Major, and Minor technical finding counts.
3. Evidence, file locations, and smallest necessary corrections for any genuine findings.
4. Assessment of assignment coverage, technical correctness, feasibility, and conciseness.
5. Confirmation that previous technical corrections remain intact.
6. Separate documentation and repository findings.
7. Individual and team submission readiness.
8. Exact reviewed HEAD and working-tree state
9. Confirmation that no files or Git state were modified.
If no genuine technical defects exist, report zero findings and READY.
Keep the response concise. Stop after completing the review.
```

**Complete review response**

```text
Round 7 combined technical assessment — READY.
Critical 0 · Major 0 · Minor 0. No further specification corrections are needed. The team submission remains pending.
The draft meets the assignment with a testable example: two resolving <xref> elements in one paragraph produce two backlinks, each returning to its own occurrence. The per-file occurrence records also cover cross-file references, removal, relocation, and retargeting. Rendering backlinks after fragment capture keeps generated navigation out of gathered copies. The added detail is justified by these behaviors, and the strategy is feasible within the existing cache and hydration architecture.
All six previous technical corrections remain intact. cache-spec.md:140–214 preserves authored elements with identical markup, limits anchors to resolving authored occurrences, distinguishes backlink labels from fragment labels, requires exact navigation to off-screen occurrences, and updates same-file targets in the current pass. It also requires deterministic handling of anchor collisions. Lines 357–358 include local reference order and document IDs among the layer-2 inputs.
Individual submission readiness
All four members have authored commits, contribution records, build-and-run summaries, review tables, and last-review prompt and response blocks.
MemberCommitsDocumentation statusJacob2Update pending. submission.md:35–40 ends at Round 2 and records GPT-6.2 Astra High for that review. Add Rounds 3–7 and replace the last-review evidence with Round 7’s prompt, response, and confirmed model.Amir1Corrections pending. His recorded model is Claude Opus 5 (1M context). Remove the generalization about teammates’ models at line 200. Correct line 206’s deletion claim: cache.rs:880 commits empty facts when removing a file. Condense the multi-sentence summaries at lines 206–211 to the rubric’s one sentence per round, preserving the quoted review.Anuar2READY. Two rounds and Claude Sonnet 5.5 are documented.Dias2READY. Four rounds are documented. Line 459 discloses that Claude Sonnet 5.5 was inferred from the sonnet alias because the subagent did not report its resolved model ID.
Repository and team status. Reviewed enhanced-cross-references-1 at HEAD 581403ce757a2a6934a427155cc4361e48db6fd0, including the unstaged corrections to server/src/processing/cache-spec.md. That was the only working-tree change, and nothing was staged. The complete diff against baseline 061a0a1 contains only the specification and submission.md and passes the whitespace check. The reviewed corrections still need to be committed, the two documentation updates remain open, and the draft PR to the instructor’s fork is pending.
No files or Git state were modified during this review.
```

### Amir Adilov

GitHub userid: `amir-kbtu-pge`

#### Contributions

I ran six independent review rounds on the backlink specification and fixed
every defect they found — 46 in all, including a mislabelled analogy to
fragment backlinks, an outdating rule that never fired when a reference and its
target shared a file, a return anchor that could not be navigated to, an anchor
derivation that would have outdated nearly every referenced file on a single
edit, nondeterministic backlink order, and a backlink container that leaked
into every gather list rendering a fragment.

#### Build and run test

Prompt: “Verify that you can build and run the project in the current git repo.
Actually run every command; do not infer success from reading files. Use the bt
script (./bt install, ./bt build). Start the standalone server from server/
with cargo run --locked -p codechat-editor-standalone -- start ../README.md,
request http://127.0.0.1:8080/ping, then stop it with the stop command.”

Run on macOS (Apple silicon) with Claude Code assisting. Every command was run;
the two failures below are real, not inferred.

| Command | Exit | Key output |
| --- | --- | --- |
| `./bt install` | 1 | fails on its first step, `npm install -g pnpm`: `npm error EEXIST … File exists: /opt/homebrew/bin/pnpm` |
| `pnpm install` (`client/`) | 0 | `Done in 8.9s using pnpm v11.25.0` |
| `pnpm install` (`extensions/VSCode/`) | 0 | `Done in 4.3s` |
| `cargo fetch`, and `--manifest-path=builder/Cargo.toml` | 0 | needed `CARGO_NET_GIT_FETCH_WITH_CLI=true` |
| `cargo install cargo-nextest --locked` | 0 | `cargo-nextest 0.9.152` |
| `./bt build` (first attempt) | 1 | `error: no such command: nextest` |
| `./bt build` (after installing it) | 0 | `13 tests run: 13 passed, 194 skipped` |
| `cargo run --locked -p codechat-editor-standalone -- start ../README.md` | 0 | server started |
| `GET http://127.0.0.1:8080/ping` | — | `HTTP/1.1 200 OK`, `content-length: 4`, body `pong` |
| `cargo run … -- stop` | 0 | stopped; `/ping` then refused the connection (curl exit 7) |

Both failures have one cause: `./bt install` dies on its first line, so none of
its later steps run — including the `cargo binstall` that provides
`cargo-nextest`, which is why `./bt build` failed too. Homebrew already
provides pnpm 11.25.0, and npm won't overwrite it; rather than force npm over a
Homebrew-managed binary, I ran the install steps after that line directly. Note
that Anuar hit a *different* first-step failure (cargo's git authentication to
the `htmd` dependency), so two of us could not run the documented install path
as written. Separately, the build leaves an untracked 91.8 MB
`extensions/VSCode/src/codechat-editor-client.darwin-arm64.node`, which is not
in `.gitignore`; I staged my two files by path so it stays out of the commit.

#### Specification review rounds

Review model: Claude Opus 5, 1M-context variant (`claude-opus-5[1m]`), default
effort, run as a read-only subagent of Claude Code with a fresh context each
round. Each teammate reports the model they used in their own section. Each
round was told what the previous round had found and fixed, and was asked to
judge the new wording as critically as the old.

| Round | Findings | Main changes made |
| --- | --- | --- |
| 1 | 8 (0 critical, 3 major, 5 minor) | Fixed a backwards analogy to fragment backlinks, a record diff which never outdated a same-file target (the only case non-project files have), container placement left unspecified although a target may be void, the anchor missing from the canonical hydrated form, a missing collision rule, an unsupported layer-1 dependency claim, ~~a deletion case with no mechanism behind it~~ (struck below), and two redundancies. |
| 2 | 7 (0, 3, 4) | Fixed two defects my round-1 corrections had introduced — the anchor stored in a `data-backlink` attribute, which a URL fragment cannot address, and a `<div>` sibling which the HTML parser moves for inline, list and table targets — plus a layer rationale contradicting "Cache design", backlinks from one file being indistinguishable, a container claiming the position the gather list already occupies, and anchors on non-resolving references. |
| 3 | 7 (0, 2, 5) | Rewrote my own placement sentence again, because a displaced container identified nothing (two `<li>` targets share one `<ul>`) and "nearest ancestor which can accept it" read literally puts the container after `<body>`, and corrected the link-text rationale (`<xref>` does have content), the record's unstated but load-bearing source ordering, two wrongly named elements, and a redundancy. |
| 4 | 9 (0, 3, 6) | Derived the anchor from the occurrence's ordinal among that file's references to the same id, since "the occurrence's order in the file" would shift every anchor below an insertion and so outdate the defining file of nearly every id referenced there, and made backlink order deterministic (`IdEntry::dependents` is a `HashSet`, which is why `gathers_referencing` sorts), alongside the reverse-edge claim, container wording, `data-target`, numbering scope, a termination reason and a redundancy. |
| 5 | 8 (0, 3, 5) | Excluded backlink containers from `Fragment::content`, since a target inside a fragment otherwise carried its container into every gather list rendering that fragment, and fixed a termination sentence which denied the section's own indirection example, layer 5's "and nothing else" dependency claim, the displacement rationale, the diff's silence on duplicated and undefined ids, and the anchor's unstated resolution path. |
| 6 | 7 (0, 2, 5) | Removed my false round-2 claim that dehydration already strips an `<xref>`'s `id` — `dehydrating_walk_node` removes only `contenteditable` and `data-content`, so the anchor would have been saved into the author's source — renumbered backlink hydration as layer 6 so that it renders last (the cleaner removes content by tag and cannot drop a `<div>` by class), extended the existing `FileEntry::xrefs` rather than duplicating it, and dropped `data-target`, which had no consumer. |

One finding is struck through. Round 1's minor 4 argued that the draft's
sentence "A deleted or moved referring file is covered the same way, since its
new record is empty" had no mechanism, because "A deleted file is never
committed ... with no commit or diff". That premise is false:
`Cache::remove_file` calls `commit_file(path, None, FileFacts::default())`
(`server/src/processing/cache.rs:874-883`), which is exactly a commit with an
empty record, so the sentence was sound as written. The wording the finding
asked for is accurate and more explicit, and is what the spec says today, but
the reason it gave for the change was wrong — and I repeated that wrong reason
here until Jacob's round-7 review caught it.

Every other finding was supported by quoted text or by the code, and I verified
each one against the spec or `server/src/processing/` before applying it. Three
of the six rounds found defects introduced by the previous round's corrections,
which is the main thing I would report about this process — a single review
round would have left the section worse than it started in at least two places.

#### Last specification review

Round 6 is the last review I ran. Its seven findings were applied after it ran,
so the text now in this branch differs from the text it read in those seven
places; the layer list in "Cache design" was renumbered as its Major 2 asks,
with `<xref>` backlink hydration now layer 6, rendering last.

This text was reviewed twice more as part of the combined branch, by Jacob and
with a different model. Those rounds found three further defects in it, which he
corrected in `3b59c7b`: off-screen backlink navigation was unspecified,
dehydration as worded could have removed an authored element with the same
markup as a generated container, and layer 2 omitted the local reference order
and document ids its anchors are derived from. His section records those rounds;
this one records mine.

**Exact review prompt**

```text
# Enhanced Cross-References 1 — Independent Specification Review, Round 6

Review one section of a draft specification.

- Assignment: "Enhance the CodeChat Editor cross-reference system, so that the target of cross-references includes links back to each referring cross-reference."
- File: <repo>/server/src/processing/cache-spec.md
- Review ONLY the backlink text in the "Cross-references" section: from "Generated backlinks and the anchors they return to appear only" through the end of the "Backlink details:" list, just before the heading "Implementation of Cross-references". Read other parts only to check consistency (hydration/dehydration, cache layers, fragment backlinks, HTML cleaning, outdating rules). Three other passages were changed to match the reviewed text and are in scope for consistency only: layer 5 of the "Cache design" list, the termination sentence after that list, and the opening of "Gather elements: the reverse edge" with its `commit_file` pointer.

This is a sixth round. Rounds 1-5 reported 3+5, 3+4, 2+5, 3+6 and 3+5 major+minor defects; in each round some findings were defects the previous round's corrections had introduced. Round 5's are all addressed in the text you are reading: backlink containers are now excluded from `Fragment::content` as well as cached target content and saved source, the displacement rationale cites HTML re-parsing rather than cleaning, the Client resolves a backlink anchor in the rendered document rather than through the cache's `Target`s, the record diff covers duplicated and undefined ids, the termination sentence no longer denies the indirection example, layer 5 admits its layer-1 read for a displaced container's lead link, and the `commit_file` pointer notes the premise this feature replaces.

Judge the new wording as critically as the old, and say plainly if a correction has introduced another defect. Where a claim can be checked against the implementation in server/src/processing/, check it.

Evaluate: assignment coverage; technical correctness and feasibility; one backlink per referring occurrence; cache and reprocessing consistency; hydration/dehydration compatibility; contradictions with existing text; conciseness.

Report only genuine, evidence-supported defects, quoting the conflicting text. Separate defects from optional implementation choices. Do not manufacture findings.

Read-only: do not edit files, run builds, or change git state.

Output: 1) READY or NEEDS REVISION; 2) counts of Critical/Major/Minor; 3) for each finding, evidence and the smallest correction; 4) a brief assessment; 5) confirmation that nothing was modified.
```

**Complete response**

```text
NEEDS REVISION

Counts: Critical 0 — Major 2 — Minor 5

Major 1. "dehydration strips an `id` from an `<xref>` already" is false; anchors would be written back to source

Reviewed text (Backlink details, anchor bullet):

> "...which the Client resolves in the rendered document rather than through the cache's `Target`s, which it doesn't enter: targets are collected from the source before hydration, and dehydration strips an `id` from an `<xref>` already."

Evidence. In server/src/processing.rs, the `<xref>` arm of `dehydrating_walk_node` is the whole of dehydration's `<xref>` handling:

    Some("xref") => {
        remove_attr(&child, "contenteditable");
        let restored_content = optional_content(&child).unwrap_or_default();
        remove_attr(&child, "data-content");
        set_element_children(&child, parse_html_fragment(&restored_content)?);
    }

No `id` is removed there or anywhere else on the save path (`remove_tinymce_data` strips only `data-mce-*`, `mce-*` classes and stray `contenteditable`). The only place an `<xref>`'s `id` is discarded is *hydration*: `hydrate_source_xref` does `attrs.borrow_mut().retain(|attr| &*attr.name.local == "ref")`. Dehydration has never needed an id-stripping step precisely because, before this feature, no hydrated `<xref>` ever carried one.

Consequence: as written, an implementer is told no dehydration change is needed, and the anchor is saved into the source file — contradicting the same section's "Generated backlinks and the anchors they return to ... are excluded from cached target content, `Fragment::content` and saved source", and contradicting the `<xref>` details bullet, which does require the change ("While hydration temporarily adds the `data-content` and `contenteditable` attributes and the backlink anchor (see below), dehydration removes them"). A saved anchor also turns the `<xref>` into a hand-written `id` that the next hydration silently strips, so the leak is invisible in the Client.

Smallest correction: replace the final clause with one that states the requirement rather than an existing property, e.g. "and dehydration removes the anchor along with `data-content`, as hydration already strips every attribute but `ref`."

Major 2. Layer 5 reads layer 6's output, and the `Fragment::content` exclusion has no mechanism at the stated layer

Reviewed text:

> "The container is placed after the target, and after any container the target's own hydration adds (a gather element's `cc-gather-items`)."

> "Generated backlinks ... are excluded from cached target content, `Fragment::content` and saved source"

Layer 5 (in scope for consistency):

> "5. `<xref>` backlink hydration depends on the per-file record of resolved occurrences, an output of layer 2, and -- for the label of a displaced container's lead link -- on layer 1; its own output is cached nowhere"

against the list's own premise: "Each layer depends only on lower-numbered layers." `cc-gather-items` is layer 6 ("Gather-list hydration depends on layers 1 and 3"), so layer 5 both reads and must be sequenced after layer 6. Two concrete consequences:

1. Ordering. In processing.rs::source_to_codechat_for_web, gather lists are inserted in step 6 (`hydrate_gathers`), deliberately after `hydrate_dom` ("Gather lists are *not* inserted here; they depend on fragment contents"). A layer-5 pass placed where its number says it belongs — in `hydrate_dom`, beside the layer-2 and layer-4 patch phases, right after `commit_file` — cannot place a container "after ... `cc-gather-items`", because that container does not exist yet.
2. `Fragment::content`. Fragment contents are captured in step 4/5, from the serialized output of `hydrate_dom`. A backlink container emitted in `hydrate_dom` is inside a doc block's hydrated HTML and so lands in `Fragment::content`: `CLEAN_FRAGMENT_HTML` strips the `<div>`'s `class`/`data-target`/`contenteditable` (none are in its allowlists) but keeps the `<div>` and its `<a>` children. Ammonia's content-removal API is tag-based (`add_clean_content_tags(&["fragment"])`), so the cleaner cannot do for `div.cc-backlinks` what it does for `<fragment>` — the exclusion can only come from ordering (or from using a custom element tag instead of a `<div>`). This is the only mechanism for the clause "a target inside a fragment therefore carries no backlink container into the gather lists which render that fragment", and the spec does not state it.

Smallest correction: move `<xref>` backlink hydration to the end of the layer list (after gather-list hydration) and add, as layer 6 already does for its layer-2 read, one clause saying it renders after fragment contents are stored and after gather lists are inserted — which is what keeps it out of `Fragment::content` — and that its layer-1 read needs no dependency of its own, since the target is in the same file.

Minor 1. The displacement rationale is wrong for list items (correction introduced in round 5)

> "...it is placed after the target's nearest ancestor whose parent can accept a `<div>`, since a `<div>` emitted there would be moved out when the Client re-parses the hydrated HTML."

Of the three enumerated cases the re-parsing claim holds only partly. Inside a table, a `<div>` is foster-parented out of the table — "moved out" is right. In a paragraph, the parser *closes* the `<p>` and splits it, leaving following inline text outside any `<p>` — a different failure. For "a target which is a list item", the HTML tree builder in "in body" mode inserts a `<div>` as a child of the `<ul>`/`<ol>` unchanged; nothing is moved out. The design rule is correct, but its stated reason does not cover the case it is invoked for.

Smallest correction: justify by the parent's content model instead, e.g. "...whose parent can accept a `<div>`, since the parent's content model forbids one there -- the Client's re-parse closes a `<p>` or fosters the `<div>` out of a table, and a `<div>` in a `<ul>` is simply invalid."

Minor 2. The occurrence record ignores (and must not replace) the existing `FileEntry::xrefs`

> "`IdEntry::dependents` records only which files refer to an id, which can't show what a changed file referred to before. The cache therefore also records, per file, its resolved occurrences in source order: each one's id and anchor."

The cache already keeps exactly this list minus the anchor: cache.rs has `FileEntry::xrefs: Vec<Xref>` ("All cross references on this page"), fed from `FileFacts::xrefs` ("The destination id of every cross-reference, in document order"), and `commit_file` already lifts the old one out for diffing (`let old_xrefs = mem::take(&mut entry.xrefs);`). As written, an implementer adds a second parallel vector. Worse, a record restricted to *resolved* occurrences cannot replace `xrefs`: the unlink round trip needs every referenced id, including ones whose `IdEntry` is `Missing`, or `dependents` loses its waiters.

Smallest correction: "The cache therefore extends its per-file list of cross-references (`FileEntry::xrefs`, already in source order) with each occurrence's anchor and whether it resolved; backlinks read the resolved ones."

Minor 3. `data-target` is required without a stated purpose

> "`data-target` names the target the container belongs to, which the Client uses to pair the two."

Nothing in the spec — including "Links in hydrated content", which is where Client behavior for non-editable hydrated content is specified — depends on that pairing, and a displaced container already "begins with a link to it", which identifies the target. As written the attribute cannot be verified as necessary. Smallest correction: state the Client behavior that needs it, or drop the attribute from the container.

Minor 4. The lead link's label is a third site where cached inner HTML is re-hydrated, and the earlier enumeration is now closed at two

The reviewed text makes `Target::inner_html` link text again: "begins with a link to it, labeled with the target's inner HTML, or with its id where that is empty." But the `<xref>` bullet above says: "Math hydration depends on nothing in the cache, so the inner HTML is hydrated like optional content each time it's rendered, both here and in fragment backlinks" — an exhaustive two-item list that now omits the lead link, leaving it unspecified whether that label's math renders.

Smallest correction: extend that enumeration to "...here, in fragment backlinks, and in a displaced backlink container's lead link."

Minor 5. Two restatements that can be dropped

- "When a gather element re-hydrates an `<xref>` from a fragment's content, that copy is not an occurrence and carries no anchor, which is also excluded from `Fragment::content`" — the opening paragraph already states that anchors "are excluded from cached target content, `Fragment::content` and saved source".
- "Neither does an `<xref>` nested in another `<xref>`'s optional content, which cleaning unwraps, nor a copy of one in cleaned content" — `CLEAN_LINK_CONTENT_HTML` unwraps every `<xref>`, so no copy survives in cleaned link content; the only surviving copies are the ones in `Fragment::content`, covered by the bullet above. The clause adds nothing.

Optional implementation choices (not defects)

- Rendering layer 5 as a final pipeline phase versus emitting a custom `<cc-backlinks>` element that `CLEAN_FRAGMENT_HTML` could remove by tag. Either resolves Major 2; the spec need not pick one, but it must state that one is required.
- `minify` re-cleans all hydrated HTML through `AMMONIA_OPTIONS`, which today allows `contenteditable` on `<div>` and the classes `cc-gather`/`cc-gather-items`/`cc-fragment-*` but not `cc-backlinks` or `data-target`; adding them is an allowlist edit, consistent with how `cc-gather-items` is already handled, and needs no spec text.
- Whether the anchor's ordinal is omitted for a file's first reference to an id (`cc-xref-setup` vs `cc-xref-setup-1`). The example gives only `cc-xref-setup-2`; either is fine, since the stated "must not collide with an id in the document ... resolved deterministically from the source" already covers the anchor-vs-anchor case it creates.

Assessment

Round 5's fixes hold up where they were aimed: the `Fragment::content` exclusion, the record diff's duplicated/undefined-id cases, the termination sentence, and the "commit never outdates its own file" claim all check out against the code — `commit_file` runs before the patch phases under the same lock, `remove_file` really does commit empty facts, and `gathers_referencing` really does sort for the reason given. The assignment is covered: one backlink per resolved authored occurrence, ordered deterministically, with a derived per-(id, ordinal) anchor whose stability rationale is sound.

The two Majors are both corrections biting back. The round-5 move from "through the cache's `Target`s" to "the Client resolves ... in the rendered document" added a justification clause that asserts a dehydration behavior the code does not have, and the round-5 exclusion of containers from `Fragment::content` is now stated as a fact with no mechanism at the layer where the text places the work — a layer that, per the same paragraph, also has to see gather-list output. Both are fixable with a sentence each; neither threatens the design.

Nothing was modified: I only read cache-spec.md, cache.rs and processing.rs, ran no builds, and made no git changes.
```

### Anuar Kurmanov

GitHub userid: `FIFSAK`

#### Contributions

I reviewed the backlink specification and fixed the two gaps my review found:
how dehydration removes the rendered backlinks, and why the new
occurrence-record edge still lets cache propagation terminate.

#### Build and run test

Prompt: “Verify that you can build and run the project in the current git repo.”
I ran the commands on macOS (Apple silicon) with Claude Code assisting.

The first `./bt install` failed at `cargo fetch`, because cargo's built-in git
could not authenticate to the `htmd` dependency's SSH URL
(`git@github.com:bjones1/htmd.git`); with `CARGO_NET_GIT_FETCH_WITH_CLI=true`,
as cargo suggests, `./bt install` exited with code 0. `./bt build` exited with
code 0; the binding-generation filter ran 13 tests, all of which passed, and
skipped 194. From `server/`, `cargo run --locked -p codechat-editor-standalone
-- start ../README.md` started the server, a GET request to
`http://127.0.0.1:8080/ping` returned HTTP 200 with body `pong`, and the `stop`
command exited with code 0, after which `/ping` no longer answered.

#### Specification review rounds

| Round | Findings | Main changes made |
| --- | --- | --- |
| 1 | 2 (0 critical, 0 major, 2 minor) | Backlinks render in a non-editable, marked container which dehydration removes; the cache-design convergence argument now covers the occurrence-record edge, which ends after one step. |
| 2 | 0 (0 critical, 0 major, 0 minor) | None. READY. |

#### Last specification review

Review model: Claude Sonnet 5.5 (`claude-sonnet-5-5`), default effort, run as a
read-only subagent of Claude Code with a fresh context.

**Exact review prompt**

```text
# Enhanced Cross-References 1 — Independent Specification Review, Round 2

Review one section of a draft specification.

- Assignment: "Enhance the CodeChat Editor cross-reference system, so that the target of cross-references includes links back to each referring cross-reference."
- File: <repo>/server/src/processing/cache-spec.md
- Review ONLY the backlink text in the "Cross-references" section: from "During hydration, each target displays one backlink" through the end of the "Backlink details:" list, just before the heading "Implementation of Cross-references". Read other parts only to check consistency (hydration/dehydration, cache layers, fragment backlinks, HTML cleaning, outdating rules).

Evaluate: assignment coverage; technical correctness and feasibility; one backlink per referring occurrence; cache and reprocessing consistency; hydration/dehydration compatibility; contradictions with existing text; conciseness.

Report only genuine, evidence-supported defects, quoting the conflicting text. Separate defects from optional implementation choices. Do not manufacture findings.

Read-only: do not edit files, run builds, or change git state.

Output: 1) READY or NEEDS REVISION; 2) counts of Critical/Major/Minor; 3) for each finding, evidence and the smallest correction; 4) a brief assessment; 5) confirmation that nothing was modified.
```

**Complete response**

No finding was judged wrong, so nothing is struck through; the optional
implementation choices were left to the implementation.

```text
1) Verdict: READY

2) Counts: Critical 0, Major 0, Minor 0.

3) Findings: no defects supported by the text. Checks performed against surrounding sections:
- Assignment coverage: "each target displays one backlink for each authored <xref> that resolves to it. Following a backlink returns to that occurrence in its source file" covers the assignment; the guide.md/setup example shows two references giving two backlinks. Gather elements count as targets (they are a Target with data-gather).
- One backlink per occurrence: the bullets exclude error references, references nested in optional content (which cleaning unwraps), copies in cleaned content, and gather re-hydrated copies. They count the authored <xref> in a target's own inner HTML. This matches the HTML-cleaning rules ("unwraps <xref>s") and the fragment rule that a gather element re-hydrates <xref>s "so that it leads from the gather element's file".
- Cache/reprocessing: the per-file record of resolved occurrences correctly addresses the real gap in IdEntry::dependents (the unlink-all/relink-all round trip loses old state, as the gather-element section also notes). Diffing old vs new in commit_file handles a reference added or removed, a referring file deleted or moved, and an id moving from Missing/Duplicate to resolved (the dependents are outdated, the referrer is reprocessed, its record changes). Termination is supported by "excluded from Target::inner_html and cached content" and "rebuilding the target's file changes no layer-1 state"; the mutual-reference example a<->b converges. The "Cache design" layer text was updated consistently ("Only layers 1 and 3 are cached, along with the per-file record").
- Hydration/dehydration: the anchor does not conflict with "allows no attribute except for ref", because the existing Details bullet already lists "the backlink anchor" among things hydration adds and dehydration removes. "must not make the <xref> a Target" is consistent with the id-stripping rule. The container is removed by dehydration; data-content is untouched.
- Contradictions: none. The only ambiguous phrase is "carries no anchor, which is also excluded from Fragment::content". The antecedent is the anchor, and HTML cleaning confirms the <xref> itself stays in fragment content, but a reader could misread it. This is a wording choice, not a defect.

Optional implementation choices (not defects):
- Anchors derived from "the occurrence's order" renumber every later <xref> in a file when one is inserted earlier, outdating more target files than necessary. A content-based or hashed scheme would avoid this; the text says "for example", so it is not binding.
- Placement of the backlink container for inline or in-paragraph targets is unspecified (after the element or in a sibling block). Gather elements already have a sibling-div precedent.
- No statement that the anchor must avoid colliding with authored ids in the same page.
- Conciseness: three restatements could be trimmed. The exclusion from cached content and saved source appears in both paragraph 2 and the last bullet. The anchor appears there and in the earlier Details bullet. "Several references from one file produce several backlinks" repeats paragraph 1.
- The backlink layer is described as "a layer above layer 1" but is not added to the numbered 1-5 list. This is acceptable since it is not cached.

4) Assessment: the backlink text meets the assignment and is internally consistent. It handles resolution state, gather copies, moves/deletes and termination. It is compatible with hydration, dehydration, cleaning and the existing layer model. It is slightly redundant but not wrong.

5) Nothing modified: I only read the file (sed/grep). No edits, builds, or git changes.
```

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
| 4 | 1 (0 critical, 0 major, 1 minor) | The per-file occurrence record is now named in the cache design's list of cached state; clarified which nested or copied `<xref>`s are not occurrences and listed the anchor among the temporary attributes. |

#### Last specification review

Review model: Claude Sonnet 5.5 (`claude-sonnet-5-5`), selected through the `sonnet` model alias in Claude Code and run as a read-only subagent with a fresh context. Claude Code did not report the resolved model ID for the subagent, so the version is the current Sonnet release that the alias selects.

**Exact review prompt**

```text
# Enhanced Cross-References 1 — Independent Specification Review, Round 4

Review one section of a draft specification.

- Assignment: "Enhance the CodeChat Editor cross-reference system, so that the target of cross-references includes links back to each referring cross-reference."
- File: /Users/kaspi/Desktop/Paradigms/CodeChat_Editor/server/src/processing/cache-spec.md
- Review ONLY the backlink text in the "Cross-references" section: from "During hydration, each target displays one backlink" through the end of the "Backlink details:" list, just before the heading "Implementation of Cross-references". Read other parts only to check consistency (hydration/dehydration, cache layers, fragment backlinks, HTML cleaning, outdating rules).

Evaluate: assignment coverage; technical correctness and feasibility; one backlink per referring occurrence; cache and reprocessing consistency; hydration/dehydration compatibility; contradictions with existing text; conciseness.

Report only genuine, evidence-supported defects, quoting the conflicting text. Separate defects from optional implementation choices. Do not manufacture findings.

Read-only: do not edit files, run builds, or change git state.

Output: 1) READY or NEEDS REVISION; 2) counts of Critical/Major/Minor; 3) for each finding, evidence and the smallest correction; 4) a brief assessment; 5) confirmation that nothing was modified.
```

**Complete review response**

```text
1) READY

2) Critical 0, Major 0, Minor 1

3) Findings

Minor 1: the new cached record sits outside the stated layer and cache model.
- Evidence: the backlink text says "The cache therefore also records, per file, its resolved occurrences" and "Backlinks are a layer above layer 1". Cache design, however, says "Each layer depends only on lower-numbered layers" and "Only layers 1 and 3 are cached".
- Why it matters: the record is cached state, and "resolved" depends on other files' `IdState` (missing, duplicate, or fragment). The backlink layer is never numbered, so the layer list and the "only layers 1 and 3 are cached" sentence no longer describe everything the cache holds.
- No convergence defect follows from this. A change in `IdState` already outdates the referring file through `dependents`, and `commit_file` then re-diffs the record.
- Smallest correction: make the cache-design text consistent with the record. Either add the backlink layer as a numbered layer, or amend "Only layers 1 and 3 are cached" to also name the per-file occurrence record.

Optional implementation choices (not defects):
- The spec doesn't say where backlinks render. Examples are inside the target element, or after it as a sibling block like the gather items. An inline or table-cell target may constrain this. Dehydration must remove them either way, and the intro's "dehydration routes are responsible for removing all cache hydration artifacts" already covers that.
- The anchor scheme ("for example, from the file and the occurrence's order in it") is left open. Inserting an earlier `<xref>` shifts later anchors and outdates their targets. That is correct and convergent, only chattier.
- Self-references, where the referring file also defines the target, outdate the file itself. This converges, because a second pass produces an identical record.

The other checks found no problems:
- Assignment coverage: each target gets one backlink per authored, resolving `<xref>`.
- Hydration and dehydration: the added anchor is removed on dehydration (line 62-63), and the generated backlinks are excluded from saved source (line 140-141).
- Cleaning: the cleaning rules (`<xref>` unwrapped in optional content and target inner HTML) agree with the exclusion of nested and copied `<xref>`s.
- Gather and fragment copies: a gather element's re-hydrated copy is excluded, which matches layer 5 and the HTML cleaning rule that keeps `data-content` in `Fragment::content`.
- Outdating: the record diff in `commit_file` is consistent with the reverse-edge rule, and deleted or moved referring files are covered.
- Termination: backlinks sit outside `Target::inner_html` and `Fragment::content`, so propagation still terminates.

4) Assessment: the backlink text is concise and internally consistent with hydration, cleaning, the cache layers and the outdating rules. The only gap is that the new record is not reflected in the layer list in Cache design.

5) Nothing was modified. I only read /Users/kaspi/Desktop/Paradigms/CodeChat_Editor/server/src/processing/cache-spec.md, and ran one grep and one Read on it.
```

After this review I amended the cache design sentence "Only layers 1 and 3 are cached" to name the per-file occurrence record, as its smallest correction suggested; I did not run a fifth round. I judged no part of the response incorrect or irrelevant, so nothing is struck through. The optional choices it lists were left open on purpose.
