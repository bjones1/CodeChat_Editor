`<filetoc>` support 2 — final submission
========================================

## Yerassyl Suleimenov (`y_suleimenov`, y_suleimenov@kbtu.kz)

### Contributions

Responsible for the fork `YerassylSuleimenovKbtu/CodeChat_Editor`, branch
`filetoc-support-2` from `main`, and the remote the team pushes to. First
commit on that branch: the Filetoc stub in
`server/src/processing/cache-spec.md` (heading, goal,
`<filetoc ref="id"></filetoc>`, not an `<xref>` and not a `<fragment>`).
Sends the team email (Jones copied). Opens the pull request to
`bjones1/CodeChat_Editor` and writes the PR description for all three.

**Final submission:** Implemented `<filetoc>` hydration and dehydration in
`server/src/processing.rs` and `server/src/processing/cache.rs`. Added
`HeadingEntry` struct and per-file heading sequence to the cache; implemented
`hydrate_filetoc()` with stack-based nesting, skipped-level handling, and
`cc-filetoc-list` marker to work around HTML5 foster-parenting; added
dehydration that restores the empty `<filetoc ref="id"></filetoc>` form. Wrote
6 tests in `server/src/processing/tests.rs` covering: basic tree with links and
plain-text entries, missing `ref`, id not found, `ref` not a heading, full
roundtrip dehydration, and skipped heading levels. Ran LLM review rounds I-1
and I-2 of the implementation.

### Build and run

```
cd server
cargo +stable-x86_64-pc-windows-gnu test
```

148 tests pass; 16 `test_vscode_ide_websocket*` tests fail due to a missing
`hashLocations.json` fixture — these failures are pre-existing on `main` and
unrelated to `<filetoc>`. The 6 new filetoc tests all pass.

### Implementation review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| I-1   | 1        | Added `filetoc` to `hoist_fragment_content` so user-authored content inside `<filetoc>` survives a first save, matching the spec bullet "any content is moved after the closing tag" |
| I-2   | 0        | No actionable findings; all aspects of the implementation match the spec |

### Last implementation review

Round I-2. Model: **Claude Sonnet 4.6**. Prompt: `Review the <filetoc>
implementation against the Filetoc section in
server/src/processing/cache-spec.md`.

---

## Alinur Kabylzhaparov (`al_kabylzhaparov`, al_kabylzhaparov@kbtu.kz)

### Contributions

Full Filetoc section in `server/src/processing/cache-spec.md` and
`llm-review.md`. LLM rounds 1–2 and the spec edits from them.

**Final submission:** Applied all five comments Dr. Jones left on Dec 10 on the
draft PR; ran two additional LLM review rounds (F1–F2) to verify the updated
spec. Changes: intro sentence now says "a link for each heading that is a
Target, and plain text for each heading without a valid unique id"; tree
boundary stop condition restated precisely; headings-without-id bullet
clarified (all headings participate in nesting); skipped-level rule and example
added; `HeadingEntry` description added with `level`, `inner_html`, `id: None`
wording; dependency bullet says "the `ref` id and of the id of every Target
heading in the tree."

### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 4 | Clean TOC labels like Target inner HTML; nest by heading number; filetoc in cache layers, dependents, and HTML cleaning (Grok 4.6) |
| 2 | 4 | Bound uses every h1–h6; non-Targets still end the tree; cache stores every heading; filetocs in "Links in hydrated content" (Grok 4.6) |
| F1 | 3 | Example 1 shows source heading explicitly; HeadingEntry::id says None; dependency bullet says the `ref` id (Claude Sonnet 4.6) |
| F2 | 0 | No actionable findings (Claude Sonnet 4.6) |

### Last specification review

Round F2. Model: **Claude Sonnet 4.6**. Prompt: `Review the section named
"Filetoc" in server/src/processing/cache-spec.md`.

No actionable findings — all five Dr. Jones comments addressed and spec
consistent with implementation.

---

## Kurmanbek Tolebayev (`justkurama`, ku_tolebayev@kbtu.kz)

### Contributions

LLM rounds 3–5 and the spec edits from them. Build and run check. This
`submission.md`.

**Final submission:** Ran final LLM review round K-1 of the full implementation
against the spec; no actionable findings. Updated `submission.md` to cover all
final work by all three members.

### Build and run

```
cd server
cargo +stable-x86_64-pc-windows-gnu test
```

Output (truncated):

```
running 165 tests
...
test processing::tests::test_hydrate_filetoc_basic ... ok
test processing::tests::test_hydrate_filetoc_skipped_level ... ok
test processing::tests::test_dehydrate_filetoc ... ok
test processing::tests::test_hydrate_filetoc_without_ref ... ok
test processing::tests::test_hydrate_filetoc_missing_ref ... ok
test processing::tests::test_hydrate_filetoc_ref_not_heading ... ok
...
test result: ok. 148 passed; 0 failed (excluding 16 pre-existing vscode websocket failures)
```

### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 3 | 4 | Same href form as xref (including `#id` in the same file); error keeps `ref` and dehydration still restores the empty tag; a filetoc in the defining file is outdated only on layer-1 heading data (Grok 4.7) |
| 4 | 3 | Empty `ref` is an error; a gather heading is one TOC entry whose label is inner HTML, not the fragment list; drop the empty Implementation heading (Grok 4.7) |
| 5 | 1 | Non-goals sentence points at the literate heading added when the tag is coded (Grok 4.7) |

### Implementation review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| K-1   | 0        | No actionable findings; every spec bullet has a matching implementation (Claude Sonnet 4.6) |

### Last implementation review

Round K-1. Model: **Claude Sonnet 4.6**. Prompt: `Review the <filetoc>
implementation against the Filetoc section in
server/src/processing/cache-spec.md`.

Checked all spec bullets: `ref` only allowed attribute ✓; content moved after
closing tag ✓; ref must name an h1–h6 Target ✓; tree boundary `take_while`
✓; all headings in list including no-id as plain text ✓; stack-based nesting
with skipped-level handling ✓; link text from cleaned `inner_html` ✓; all
error cases ✓; dehydration restores empty tag ✓; `HeadingEntry` sequence
stored per file ✓; heading-change outdates filetoc dependents ✓.

~~Finding: duplicate ids in HeadingEntry.~~ Already handled: `hydrate_filetoc`
calls `resolve_id` which returns `Multiple` for duplicate ids and renders an
error message, so no broken links are produced. No change needed.
