Project 2 submission
====================

Team members are Altynay Kishkenebayeva, Aiym Saparkhan,
<span id="author-1794145613557">Daulet Bakytkhanov</span>,
<span id="author-1794145678874">Ali Zhumatayev</span>. The specification
consists of the file [yaml-spec.md](yaml-spec.md); its test cases are in
[yaml-support.tests.md](yaml-support.tests.md); implementation is in
[processing/yaml_tests.rs](processing/yaml_tests.rs)

Responsibilities:
-----------------

* Altynay - responsible for draft, 1 implementation round, last llm spec / implementation reviews and overall project management.
* Aiym - responsible for final specification review rounds 1–5.
* Ali - responsible for final specification review rounds 6–10, using Aiym’s
  revised specification; also ran rounds 11–14 and wrote and reviewed the
  implementation.
* Daulet - responsible for finalizing implementation part.

Draft submission
----------------

### Compiler test

The following statements summarize LLM output on each team member's computer,
based on the prompt "Verify that you can compile and run the project in the
current git repo."

* **Ali** (Claude Opus 5.5, extra high effort; macOS, Rust 1.99.1, Node
  20.17.0): `./bt install` and `./bt client-build` built the project; under
  Node 20, the client build's `HashReader.js` step needs
  `node --experimental-detect-module`. `cargo test --lib` in `server/`: 187
  passed, 0 failed, 1 ignored. The standalone server
  (`codechat-editor-standalone serve`) opened a Markdown document with front
  matter in the browser, and editing and saving it kept the front matter
  (test 30).

* **Altynay** (Copilot / GPT-Luna-6 balanced, Windows, Rust):

  Implemented YAML front-matter round-tripping in `processing.rs`, with focused
  tests in `tests.rs` and TinyMCE configuration updates in `tinymce-config.mts`.
  The behavior follows `yaml-spec.md` and its acceptance tests.

  Verification: all 161 Server unit tests passed (1 ignored); `cargo build
  --workspace`, formatting checks, and `git diff --check` passed. I also ran the
  standalone server and received an HTTP 307 response from `/`.

  The full `bt build` did not return: its NAPI build compiled the VS Code
  extension, then stalled during filesystem reconciliation. I stopped it and
  removed the generated temporary files. The local `htmd copy` was not a
  compatible drop-in, so the project's existing `htmd` integration was retained.

### Altynay

GitHub userid: crimson-w

#### Contributions

* Created first draft version.
* Established strict parsing \& serialization boundaries.
* Completed editor lifecycle \& terminology specifications.

#### LLM Review (Copilot / GPT-Luna-6 balanced)

```
prompt: Audit the provided specification for logical flaws, ambiguities, edge cases, and missing requirements. Output your findings in a file named llm-review.md.
```

The specification clearly identifies the main transformation, uses a focused
scope, and provides a useful draft for recognizing and preserving front matter.
However, it is not yet implementation-ready: several preservation decisions
affect both Markdown parsing and HTML round-tripping, and the draft leaves them
to later implementation.

* The Markdown rules should define the exact byte or character model for line
  boundaries. In particular, state whether CRLF is retained or normalized, how a
  payload with no final newline is reconstructed, and whether the two delimiter
  lines have to have matching line terminators. The HTML-to-Markdown step also
  needs to account for the newline between a payload and the closing delimiter
  so that a round trip does not add or remove characters.
* The handling of `</script>` in a payload is underspecified even though the
  spec correctly identifies the risk. Entity escaping is not sufficient inside a
  script element. The HTML representation must be named and reversible, or the
  specification must explicitly exclude that input; an implementation should not
  silently split, truncate, or alter the payload.
* The behavior for multiple matching YAML elements is not decided. It should say
  whether this is an error or, as a deterministic alternative, which element is
  used and whether the others are preserved or discarded.
* The exact HTML identification rules are incomplete. Define whether `type`
  matching is case-sensitive and whitespace-sensitive, and whether extra
  attributes are allowed. It should also define whether the element must be the
  first HTML element and whether `<script>` in the body or `<head>` is accepted.
* The recognition rules need edge-case decisions for an optional UTF-8 BOM,
  surrounding whitespace on delimiter lines, an empty file, and a payload whose
  final line is not terminated. The first two open questions cannot remain
  implementation-dependent.
* The first closing delimiter is ambiguous for YAML that itself contains a line
  exactly equal to `---`. The spec should recognize this as an inherent
  front-matter limitation and decide whether such a payload is supported or
  rejected with an explicit result.

The current test list is appropriate, but it should also verify exact byte-level
or character-level round trips, multiple YAML elements, script text containing
`</script>`, a final newline in the payload, BOM input, delimiter lines with
surrounding whitespace, and editor save/reopen behavior through the real HTML
serializer and parser rather than only through string operations. These
additions would make the acceptance criteria testable and would avoid
differences between implementations.

#### Spec review rounds

| Round number | Number of findings            | Summary                                                                                                                                                                                                                                                                                                                                       |
| ------------ | ----------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1            | 6                             | Defined exact line-ending and payload boundaries, reversible `</script>` handling, multiple-element behavior, HTML element matching rules, BOM and delimiter edge cases, and the closing-delimiter limitation.                                                                                                                                |
| 2            | 3 severe / 6 medium / 1 small | Closed the remaining severe ambiguity in YAML element counting and strict Base64/UTF-8 decoding, added legacy text rules, bounded element discovery to document or fragment traversal, specified whitespace/comment/doctype handling, removed exactly the recognized element, and completed editor retention and reconstruction requirements. |
| 3            | 3 severe / 9 medium / 2 small | Clarified payload extraction and DOM traversal boundaries, strict duplicate/Base64/UTF-8 handling, exact HTML serialization and legacy emission mode, template/shadow exclusion, editor retention recovery, mixed line terminators, and the remaining terminology and opacity edge cases.                                                     |

#### Last LLM review

**High severity**

1. <strong>HTML whitespace is undefined.</strong> “Whitespace-only” could mean
   HTML ASCII whitespace, JavaScript whitespace, or Unicode whitespace. Define
   the exact character set, since it determines whether an element is first.

2. <strong>Duplicate attribute handling is not
   implementation-independent.</strong> The HTML parser can retain or silently
   merge duplicate attributes, and HTML attribute names are case-insensitive
   during normalization. Define duplicate detection before normalization,
   including ASCII-case rules for `data-codechat-yaml-*`.

3. <strong>Legacy text can lose CR and CRLF terminators.</strong> HTML parsing
   and serialization may normalize CR or CRLF to LF, making exact legacy
   preservation impossible. Restrict legacy compatibility to determinable line
   endings or require Base64 for CR/CRLF payloads.

4. <strong>Lone UTF-16 surrogates are unspecified.</strong> The rules require
   strict UTF-8 but do not say whether Markdown or DOM surrogate code units are
   rejected, preserved, or replaced. Replace neither; define explicit rejection
   and apply it to Markdown, Base64, and legacy text.

5. <strong>The legacy raw-text prohibition is incomplete.</strong> Script end
   tags are recognized case-insensitively and may include whitespace or `/`.
   Define all forbidden parser end-tag forms and validate legacy text after
   parsing, rather than matching only lowercase `</script>`.

**Medium severity**

6. <strong>Supplied-root traversal is ambiguous.</strong> It is unclear whether
   an element supplied as the traversal root is itself visited before its
   descendants. This changes recognition when that root is a YAML script. Define
   root inclusion and pre-order for documents, elements, fragments, templates,
   and shadow roots.

7. <strong>Pre-order boundaries need a formal definition.</strong> Foreign
   namespaces, template content, shadow roots, and nested elements have
   interacting rules, but the relative position of a supplied root and its
   descendants is not explicit. Define first-element position unambiguously for
   every root type.

8. <strong>Non-first-element behavior is contradictory.</strong> The text says
   such an element is passed to the normal converter and that recognized YAML
   elements are excluded. Clarify that exactly one non-first match is neither
   decoded nor excluded, and is converted normally.

9. <strong>EOF delimiter semantics are incomplete.</strong> It is unclear
   whether `---` at EOF can close a block or only an opening delimiter. Define
   EOF as an empty terminator and test closing delimiters without a trailing
   newline.

10. <strong>Source-file UTF-8 and NUL handling are unspecified.</strong> Invalid
    or replacement-decoded source bytes, embedded NULs, and overlong sequences
    have no rule. Define the accepted text model and explicit error behavior
    while keeping the Base64 path strict.

11. <strong>Editor survival lacks measurable copy/paste and sanitization
    tests.</strong> Opening and saving are insufficient. Test DOM
    clones/fragments, copy/paste, undo/redo, external sanitizers, and imports
    that remove or strip the YAML element or attributes.

**Missing acceptance coverage**

12. <strong>Legacy and parser edge cases need tests.</strong> Add coverage for
    character references and non-ASCII legacy text, all forbidden end-tag forms,
    noncanonical line endings, a second match outside the first subtree,
    matching supplied element roots, CR/CRLF legacy payloads, and duplicate or
    case-variant Base64 attributes.<br>

<!-- ================================ -->

---

Final submission
----------------

### Aiym

GitHub userid: aiymsaparkhan

#### Contributions

I completed the first five specification review rounds with Codex, clarified how
YAML front matter is preserved during Markdown-to-HTML and HTML-to-Markdown
conversion, corrected the example so it retains both metadata fields, and
verified six line-ending examples.

#### Spec review rounds

| Round | Findings | Main changes made                                                                                                                                                                                                                |
| ----- | -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1     | 3        | Reconciled the two extraction rules, defined one reconstruction separator for each payload ending, and allowed a closing delimiter at end of file.                                                                               |
| 2     | 4        | Clarified the Markdown-to-HTML and HTML-to-Markdown paths in CodeChat Editor, restored direct script text for ordinary input, fixed the example that lost the author field, and corrected the remaining LF-only cross-reference. |
| 3     | 5        | Defined traversal and leading whitespace, distinguished source and DOM duplicate handling, scoped metadata-loss detection to observable editor operations, and specified an error for decoded delimiter lines.                   |
| 4     | 3        | Added exact newline examples, direct-text and encoded HTML fixtures, and concrete discovery and rejection cases.                                                                                                                 |
| 5     | 2        | Fixed the broken representation link and removed draft-editing residue from the normative document.                                                                                                                              |

#### Last LLM spec review

Model: OpenAI Codex (GPT-6). Review instruction for round 5: “Check the revised
YAML specification for broken references and stale editorial material before
handing it to the next reviewer.”

1. Markdown-to-HTML rule 8 uses escaped square brackets, so the reference to the
   representation rules displays as text. Link it to the section heading.
2. The opening separator and the closing change notes are editing residue. The
   notes describe an earlier compression pass and say that no contradictions
   were resolved, which no longer describes this revision. Remove them from the
   normative document.

Both findings were addressed. The Base64 fallback for text that cannot safely be
emitted verbatim is a team design choice inherited in part from the draft. The
course example establishes the direct-text form; it does not prescribe this
fallback. Editor and converter implementation tests belong to the implementation
review.

<p><br></p>

### Ali

GitHub userid: AliZhumatayev

#### Contributions

I ran final specification review rounds 6–14 with Claude Opus 5.5, then took
over the implementation, implementing, testing, and reviewing YAML front matter
support in the CodeChat Editor server and client.

#### Spec review rounds

| Round | Findings | Main changes made                                                                                                                                                                                                                                                                                                                                                                                          |
| ----- | -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 6     | 18       | Checked the spec against the editor code and pulldown-cmark (`Options::all()` already enables YAML metadata blocks; Ammonia removes `<script>`); together with instructor feedback, delegated Markdown to HTML to pulldown-cmark, limited front matter to the start of a document, removed the CRLF, duplicate-attribute, strict Base64, and DOM-traversal rules, and moved test cases to a separate file. |
| 7     | 8        | Aligned Scope and Terms with pulldown-cmark's delimiters, made YAML elements in source doc blocks an error, added the blank line only when content follows, and fixed a stale separator reference and test case 14.                                                                                                                                                                                        |
| 8     | 3        | Applied payload checks to both direct text and Base64, merged the duplicate YAML element definition, and removed a duplicated reconstruction formula.                                                                                                                                                                                                                                                      |
| 9     | 3        | Extended the sanitization rule to minify-html and made the "payload read from HTML" wording consistent.                                                                                                                                                                                                                                                                                                    |
| 10    | 3        | Removed one unclear sentence; rejected the other two findings as optional or contradicting round 6 decisions. A final check also restored the rule that a Base64 element must have no text content, which round 6 had dropped by mistake.                                                                                                                                                                  |
| 11    | 5        | On Altynay's revision (commit `5cc752b`): limited front matter to the first metadata event of a Markdown document (test 12 contradicted the spec), made `</script` and NUL payloads an explicit error, made test 28 deterministic, defined ASCII whitespace, and made test 30 open a Markdown file.                                                                                                        |
| 12    | 4        | Scoped `HtmlToMarkdownWrappedError` to HTML-to-Markdown errors, made closing-delimiter lines in HTML payloads an error, defined a blank first line, and linked the `</script` and NUL rule from Markdown to HTML.                                                                                                                                                                                          |
| 13    | 1        | Fixed test 13's expected output, which dropped the comment that htmd keeps in Faithful mode.                                                                                                                                                                                                                                                                                                               |
| 14    | 2        | Stated that the Markdown-to-HTML tests compare HTML before minification; rejected one trivial finding.                                                                                                                                                                                                                                                                                                     |
| 15 (PR #166) | 7 comments | Addressed the PR review comments in the specification: made YAML MIME matching case-insensitive, linked the relevant HTML/Jekyll/Hugo sources, clarified conversion-error reporting, removed duplicated wording, simplified the Markdown-to-HTML rule, and documented script filtering and editor round-tripping. |

#### Last LLM spec review

Model: Claude Opus 5.5, extra high effort (Claude Code). Review instruction for
round 14: “Review `YAML team 2 specification/yaml-spec.md` against the CodeChat
Editor code. List only contradictions, ambiguities that would let two
implementations behave differently, and rules that cannot be implemented. Do not
propose new features.” Strikethrough marks findings I rejected.

1. Tests 9–12 give the HTML that pulldown-cmark produces (`<hr />\n<h2>a</h2>\n`),
   but the editor then minifies it (`<hr>`), and the tests don't say which stage
   they compare. State that they compare HTML before minification.
2. <del>Test 21 says “Apply `eol_convert`”, but `eol_convert` applies only when
   saving a CRLF file, while the converter outputs LF.</del> Rejected: line
   endings are delegated to the existing `eol_convert` (round 6), and the
   expected output is already correct.

Finding 1 was applied.

#### Implementation review rounds

| Round | Findings | Main changes made                                                                                                                                                                                                                                                                                 |
| ----- | -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1     | 3        | Aligned the spec and tests with the implementation (`markdown_document_to_html`, the YAML element added after sanitization, the Client keeping it outside TinyMCE) and rejected `<!--` payloads, which keep the script element from ending; rejected a request for a websocket-level cursor test. |
| 2     | 3        | All trivial and rejected: the split rule duplicated in TypeScript and Rust, an off-by-one cursor line in a document with only front matter, and `+++` blocks, which are out of scope.                                                                                                             |

Before these rounds, the browser test (test 30) showed that TinyMCE's sanitizer
removes the YAML element, so the Client now keeps it outside TinyMCE.

#### Last LLM implementation review

Model: Claude Opus 5.5, extra high effort (Claude Code). Review instruction for
implementation round 2: “Review the YAML front matter implementation (`git diff`
of `server/src/processing.rs`, `server/src/translation.rs`,
`server/src/processing/yaml_tests.rs`, `client/src/CodeChatEditor.mts`) against
`yaml-spec.md` and `yaml-support.tests.md`. List only bugs, deviations from the
specification, and missing tests. Do not propose new features.” Strikethrough
marks findings I rejected.

1. <del>The rule that strips a leading `<script type="application/yaml">`
   exists twice: a regular expression in the Client and `split_yaml_element` in
   the Server.</del> Rejected: TypeScript and Rust can't share this code, and
   both are tested.
2. <del>In a document with only front matter, the cursor line sent to the IDE
   counts a blank line that doesn't exist.</del> Rejected: the cursor is then at
   the end of an empty document.
3. <del>`+++` metadata blocks are still discarded.</del> Rejected: the
   specification puts them out of scope.

No findings were applied; the review ended with trivial findings.

<br><!-- ================================ -->

### Daulet

GitHub userid: DauletBakytkhanov

#### Contributions

I finalized the implementation part. I reviewed the team's YAML front matter
implementation (commit `00fad4c`) in `server/src/processing.rs`,
`server/src/translation.rs`, `server/src/processing/yaml_tests.rs`, and
`client/src/CodeChatEditor.mts` against the final `yaml-spec.md` and the 30
cases in `yaml-support.tests.md`.
The work comprised two implementation review rounds. The first mapped every
normative rule to the code and recorded two low-severity candidates plus the
coverage gaps. The second reproduced the candidates on the library versions
fixed by `Cargo.lock` and on the unchanged server crate; it confirmed one
namespace bug and rejected the CRLF concern. A final LLM implementation review
rechecked the result, confirmed the bug and the required regression test, and
rejected the optional findings. I subsequently fixed the confirmed bug and
added the regression test.

#### Implementation review rounds

| Round | Findings | Summary |
| ----- | -------- | ------- |
| 1 | 2 candidate low deviations; coverage gaps F3.1–F3.4 | Read the final specification, all 30 acceptance cases, and the implementation. `processing.rs` matched every normative rule except two low-severity candidates: `is_yaml_element` checked only the local name `script` and the `type` value, so an SVG or MathML `<script type="application/yaml">` could be treated as a YAML element; and `markdown_document_to_html` removed only `\n`, so a CRLF source might leave a `\r` in the payload. Recorded four coverage items: the browser case 30 was manual only, there was no CRLF Markdown-source test, no foreign-namespace test, and no cursor-position test. The 31 YAML tests passed. The combined test run had 19 failures caused by a missing `hashLocations.json`, not by YAML. |
| 2 | F1 confirmed (Low); F2 rejected; F3 rejected as a defect; F3.3 confirmed as a regression test | Reproduced both candidates independently, using a minimal crate with the exact `Cargo.lock` versions (`pulldown-cmark 0.13.6`, `html5ever 0.40.1`) and a separate binary linked to the unchanged `codechat-editor-server`. F1 was confirmed: `<svg><script type="application/yaml">a</script></svg>` and the MathML equivalent returned `YamlFrontMatter("a YAML element must begin the document")` instead of ordinary conversion; the doc-block path returned `YamlFrontMatter("a doc block can't contain a YAML element")`. The payload was not extracted or replaced, and no data was lost. F2 was rejected: pulldown-cmark normalizes CRLF to LF before the metadata event is collected, so no stray `\r` reaches the payload. F3 was rejected as an independent defect; only F3.3, a regression test for F1, was required. F3.1 remained an evidence gap for undo/redo and copy/paste; F3.2 and F3.4 were optional or outside the specification. The 31 YAML tests passed. |

#### Last LLM implementation review

The Last LLM Implementation Review was conducted with DeepSeek V4.1 Flash Free.
It confirmed F1 as the only deviation from the specification and retained its
Low severity. The earlier hypothesis that a foreign script could become front
matter was not supported.

1. **F1, confirmed, Low.** `is_yaml_element` checked `name.local == "script"`
   and the `type` value but not `name.ns`. `<svg>`, `<math>`, and a foreign
   script after ordinary content therefore failed with
   `YamlFrontMatter("a YAML element must begin the document")` instead of an
   ordinary conversion. The payload was not extracted, substituted, or lost;
   the first document node was the `<svg>` or `<math>` element, so the nested
   script could not be chosen as front matter. The review recommended
   `name.ns == ns!(html)` and a regression test for SVG, MathML, and the
   doc-block path. It also found that the ordinary editor flow was unaffected,
   because `minify` removes inline SVG/MathML before the Client receives it.

2. **O1, needs clarification, not a defect.** `contains_yaml_element` does not
   traverse `template_contents`, so a YAML script inside `<template>` is
   silently dropped. The specification does not say whether template contents
   count as part of the document, and forward sanitization removes the template
   in the ordinary flow. The review left this as an observation rather than a
   confirmed defect.

3. <del>**F2, CRLF.**</del> Rejected: `pulldown-cmark 0.13.6` normalizes CRLF
   in `append_code_text` before the metadata text is collected. A CRLF source
   produced `<script type="application/yaml">a: 1</script>` with no `\r`, and
   the multiline and missing-final-newline variants behaved the same way. A
   Markdown-source CRLF test is an optional guard, not a requirement.

4. **F3.3, confirmed as a regression test.** The missing SVG/foreign-namespace
   test leaves the confirmed F1 behavior unchecked, so it was required together
   with the fix. The review also noted that F3.1 (undo/redo and copy/paste in
   the manual case 30 evidence) was an evidence gap, not a code defect, while
   F3.2 and F3.4 were rejected as mandatory tests. I1 and I2 had already been
   rejected in earlier rounds and were not reopened.

No blocking defects were found. The implementation otherwise matched the final
specification, and all 31 YAML tests passed before the fix. The full server
test run was not repeated in that review.

#### Fix after review

The confirmed finding was fixed in `server/src/processing.rs`: `is_yaml_element`
now requires `name.ns == ns!(html)` before matching the local name `script` and
the `type` value.

I added `test_yaml_foreign_namespace_script` to
`server/src/processing/yaml_tests.rs`. It keeps an HTML
`<script type="application/yaml">` at the start as front matter, checks that SVG
and MathML scripts convert as ordinary HTML with no front matter, checks that
ordinary `<svg><text>` and `<math><mi>` content still converts, and checks that
`doc_block_html_to_markdown` accepts a doc block containing an SVG script.

Verification after the fix:

* 32 YAML tests passed (`cargo test -p codechat-editor-server --lib yaml`).
* 52 processing tests passed
  (`cargo test -p codechat-editor-server --lib processing::tests`).
* `cargo check --workspace` completed; `cargo fmt --check` and
  `git diff --check` reported no problems.
* The full suite did not pass: the server library run reported 174 passed, 16
  failed, and 1 ignored, while the standalone run reported 9 passed and 2
  failed. The server failures are websocket tests that fail because
  `target/debug/build/server/hashLocations.json` is not generated in this
  environment; the standalone failures are file-watcher tests. These failures
  are unrelated to the YAML change, and I do not claim that the whole project
  test suite passes.


<p><br></p>

### Altynay

GitHub userid: crimson-w

#### Contributions

Deeply reviewed the implementation review and resolved the highest-priority findings.
Added HTML namespace and empty-namespace attribute checks so SVG scripts are
not recognized as YAML. Normalized leading BOM handling across comments,
doctypes, and whitespace, and replaced textual YAML splitting with DOM-based
recognition in the server and client. Updated the YAML specification,
implemented BOM and line-ending rules, documented touched Rust signatures,
corrected exact test expectations, and recorded implementation review round 1
in this table.

#### Spec review rounds

| Round number | Number of findings                 | Summary                                                                                                                                                                                                                                                                                                                                                              |
| ------------ | ---------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1            | 4 high / 7 medium / 2 low / 1 info | Clarified closing delimiters and payload line endings, duplicate and extra attributes, DOM first-element rules, ampersand and line-ending fixtures, ellipsis reconstruction, test IDs, baseline conversion, and the remaining test/spec duplication.                                                                                                                 |
| 2            | 1 high / 5 medium / 8 low          | Corrected raw-payload and round-trip expectations; specified final-line-ending removal, blank-first-line and closing-delimiter rules, and the `</script>` limitation. Reorganized and renumbered test cases with concrete inputs and outputs, removed duplicate or unimplementable rules and redundant prose, and covered BOM, doctype, control characters, and NUL. |

#### Last LLM spec review (updated 2026/12/5)
```
prompt (Copilot / GPT-Luna-6 balanced):
Perform a deep implementation-oriented review of yaml-spec.md, with yaml-support.tests.md and yaml_tests.rs as supporting acceptance evidence.

Audit the specification for:

- Logical contradictions or undefined behavior.
- Ambiguous parsing, recognition, normalization, or reconstruction rules.
- Markdown, HTML DOM, namespace, line-ending, BOM, and character-encoding edge cases.
- Conflicts between normative requirements and acceptance-test examples.
- Missing requirements needed for an implementation to be unambiguous.
- Cases where the expected result is nondeterministic or depends on library behavior.
- Preservation, escaping, sanitization, and front-matter exclusion errors.
- Round-trip failures involving payloads, delimiters, comments, scripts, NUL, entities, CRLF, and bare CR.
- Client/editor implications for visibility, undo/redo, copy/paste, saving, and doc blocks.
- Excessive or insufficient constraints that could block or incorrectly permit implementations.
- Compilation or test gaps that prevent verifying normative requirements.

Do not merely summarize the design or list pros and cons. For every finding:

- State the exact ambiguous or defective requirement.
- Explain the concrete implementation interpretation or failure it permits.
- Provide a decisive replacement or clarification.
- Reference the relevant file and line or section.
- Assign severity: critical, important, or suggestion.
- Check whether the specification is self-contained and implementation-ready.

Also identify missing acceptance tests and note whether yaml_support.tests.md needs revised examples.

Conclude with:

- Critical requirements to clarify before implementation.
- Important ambiguities or test gaps.
- Optional wording improvements.
- A final verdict: ready, needs revision, or unsuitable for implementation.
```

#### Deep specification review findings

##### Important

1. **Repeated and misplaced BOM behavior is not completely closed by an
   acceptance test.** The HTML-to-Markdown rule allows at most one leading
   BOM, but it does not explicitly say whether a repeated BOM or a BOM after
   substantive text must produce `HtmlToMarkdownWrappedError::YamlFrontMatter`
   or ordinary conversion.
   [yaml-spec.md](yaml-spec.md): HTML-to-Markdown rule 2 and rule 3.
   Add a definitive requirement: a matching YAML element is not recognized
   when the leading prefix contains two or more BOM characters, and this is an
   explicit conversion error because the element is not at the valid start.
   Add tests for two BOM characters and a BOM after text or a comment.

2. **Duplicate and namespaced `type` attributes need a DOM-level definition.**
   The specification says the attribute equals `application/yaml`, but it
   does not say how a duplicate `type="application/yaml"` attribute,
   `type="other"`, or an XML-namespaced attribute is resolved. DOM parsing
   may otherwise make implementations depend on the HTML parser's duplicate-
   attribute or namespace behavior.
   [yaml-spec.md](yaml-spec.md): HTML-to-Markdown rule 1 and the YAML element
   term. State that recognition is based on the parsed DOM's type attribute
   in the null namespace, with exactly one effective attribute and no
   surrounding whitespace; the HTML parser determines whether duplicate
   attributes survive. Alternatively require duplicate `type` attributes to
   be an explicit error. Add corresponding acceptance tests.

3. **The `<!--` HTML-payload rule is not scoped consistently.** The
   preservation section prohibits `<!--` in a payload because it would be
   impossible to represent in a script element, but HTML-to-Markdown may
   receive external HTML containing this sequence inside a script element.
   [yaml-spec.md](yaml-spec.md): Preservation and error cases, `<!--` bullet.
   State separately whether HTML-to-Markdown accepts or rejects an actual
   `<!--` sequence in a parsed script payload and whether a successful result
   is expected to round-trip through Markdown-to-HTML. Add a deterministic
   HTML test, while retaining the Markdown-to-HTML explicit error.

4. **Tag-case and unquoted HTML fixtures are required by the rule but missing
   from the acceptance table.** The DOM rule mentions tag-name case, quoted
   and unquoted attributes, and extra attributes, yet the acceptance tests
   cover extra attributes only.
   [yaml-spec.md](yaml-spec.md): HTML-to-Markdown rule 4.
   [yaml-support.tests.md](yaml-support.tests.md): HTML-to-Markdown tests
   19–20. Add `<SCRIPT TYPE=application/yaml>`, mixed-case tag and attribute
   names, quoted and unquoted values, and a duplicate `type` case.

5. **The closing-delimiter character test is narrower in implementation than
   in the prose.** The prose permits a closing-delimiter line to contain
   `---` or `...` followed by spaces, but it does not define tabs or other
   whitespace. The implementation and test currently treat only trailing ASCII
   spaces as closing delimiter lines.
   [yaml-spec.md](yaml-spec.md): Preservation and error cases, delimiter
   bullet. [yaml-support.tests.md](yaml-support.tests.md): test 25.
   Define “spaces” unambiguously as ASCII U+0020 characters or explicitly
   include spaces and tabs. Add fixtures for tabs and mixed trailing
   whitespace.

6. **Markdown line-ending coverage does not demonstrate the complete
   normalization rule.** The specification defines LF, CRLF, bare CR, and
   mixed line-ending normalization, but the acceptance table has CRLF and
   bare-CR/mixed HTML fixtures and no equivalent Markdown-source fixture.
   [yaml-spec.md](yaml-spec.md): Preservation and error cases, line-ending
   bullet. [yaml-support.tests.md](yaml-support.tests.md): tests 21 and 21a.
   Add Markdown front-matter round trips for CRLF, bare CR, and mixed endings,
   including a missing final newline. Compare the payload and delimiters after
   `eol_convert` rather than assuming parser output.

7. **Test 30 is a manual requirement, not an executable acceptance test.**
   The table requires undo/redo, copy/paste, save, minification, and visibility
   behavior, but the Rust suite has no implementation of test 30.
   [yaml-support.tests.md](yaml-support.tests.md): test 30.
   [yaml_tests.rs](../server/src/processing/yaml_tests.rs): no test named 30
   and no editor round-trip test. Preserve test 30 as an automated browser or
   integration test, or split it into a clearly labeled manual test. If it remains
   manual, it cannot support an implementation-ready automated acceptance claim.

##### Suggestions

1. **Make test 13's expected conversion fully fixed.** Its expected Markdown is
   partly derived by running the ordinary converter during the test.
   [yaml_tests.rs](../server/src/processing/yaml_tests.rs): test 13.
   Establish the exact ordinary-converter result once in a baseline test, then
   assert that literal result after the YAML element is excluded. This prevents
   YAML logic from drifting silently together with the baseline converter.

2. **Strengthen test 19.** It currently asserts only that output does not start
   with front matter. [yaml_tests.rs](../server/src/processing/yaml_tests.rs):
   test 19. Compare each non-matching script against the exact ordinary
   conversion of the same HTML.

3. **Clarify payload text nodes after HTML parsing.** The rules say preserve
   script text and do not remove adjacent text nodes, but they do not state
   whether an HTML parser's reordering or text-node merging is observable.
   Add an explicit statement that only the parsed YAML element node is
   removed, and that comments/text nodes elsewhere retain the ordinary
   converter's existing behavior; do not promise exact source spelling outside
   the payload.

4. **Document the `HtmlToMarkdownWrappedError` boundary for repeated BOM,
   duplicate attributes, and invalid leading prefixes.** The error rule is
   clear at a high level, but exact diagnostic text is not part of the
   acceptance contract. State only that conversion is an explicit error and
   that no Markdown is returned.

##### Positive observations

- The scope is explicit and the YAML payload is consistently defined as opaque
  text; no YAML validation requirement is introduced.
- The DOM recognition rules, canonical reconstructed delimiters, alternate
  `...` closing delimiter, and blank-line rules are implementable.
- The spec and tests now distinguish Markdown metadata recognition from
  ordinary `---` blocks in the middle of a document and in source doc blocks.
- The targeted Rust suite is useful: 31 YAML tests pass with no compilation or
  runtime failures.

##### Critical requirements before implementation

- Define duplicate/namespaced `type` attributes and repeated-BOM behavior.
- Define the exact HTML-payload behavior for `<!--`.
- Make the CRLF, bare-CR, mixed-ending, tab-whitespace, and namespace acceptance
  cases executable.

##### Important ambiguities or test gaps

- Add the DOM parser fixtures listed above.
- Turn test 30 into an automated editor integration test or label it as a manual
  acceptance procedure.
- Tighten tests 13 and 19 so they assert exact ordinary Markdown behavior.

##### Optional wording improvements

- Consolidate the YAML element definition and HTML namespace statement in the
  Terms section to avoid repeating it across recognition rules.
- State that the first matching element is selected only after comments,
  doctypes, ASCII whitespace, and a single BOM are skipped; repeated BOM is
  invalid leading content.

##### Final verdict

**Needs revision.** The main design is coherent and the server implementation
and 31 focused tests cover much of it, but the specification still leaves
duplicate/namespaced attributes, repeated BOM handling, and `<!--` HTML payload
behavior partly parser-dependent. Adding the listed acceptance tests and
decisive wording will make the document self-contained and implementation-ready.

#### Implementing from the last spec review:

The actionable findings were fixed in the specification and Rust
implementation:

* Defined YAML elements as HTML elements with a null-namespace `type`
  attribute and documented duplicate-attribute resolution through the HTML
  DOM. Added unquoted, mixed-case, duplicate, extra-attribute, and SVG
  namespace coverage.
* Clarified repeated and misplaced BOM behavior and added a misplaced-BOM
  conversion-error test.
* Clarified the Markdown-to-HTML and HTML-to-Markdown treatment of `<!--`;
  no HTML escape fallback was added.
* Limited closing-delimiter suffixes to ASCII spaces and added a tab-suffix
  preservation test.
* Normalized CRLF, bare CR, and mixed Markdown line endings before
  pulldown-cmark parsing. Added CRLF, bare-CR, mixed-ending, and trailing-
  newline round-trip coverage.
* Made test 13 compare a fixed ordinary-conversion result and removed the
  dynamic comment-conversion assertion.
* Labeled test 30 as a browser/editor acceptance procedure instead of
  presenting it as a server unit test.

The following suggestions were not adopted as separate implementation
requirements:

* ~~Proposing a new Base64 or escape fallback for unsupported script payload
  characters~~: prohibited by the existing specification and already covered
  by explicit Markdown-to-HTML errors.
* ~~A namespaced-attribute implementation distinct from HTML parser DOM
  semantics~~: the effective null-namespace attribute is sufficient and avoids
  inventing parser behavior.
* ~~Mandatory automated browser execution for test 30 in every unit-test
  runner~~: test 30 already describes the real-editor acceptance procedure;
  server unit tests cover the adjacent extraction and sanitization behavior.

Validation: `cargo test -p codechat-editor-server test_yaml_ -- --nocapture`
passes 34 YAML tests with 0 failures.


#### Implementation review rounds

| Round number | Number of findings      | Summary |
| ------------ | ----------------------- | ------- |
| 1            | 2 high / 6 medium / 1 low | Fixed HTML/SVG namespace and BOM recognition, moved YAML splitting to DOM-based parsing, normalized mixed line endings, and expanded exact HTML, payload, namespace, attribute, and BOM tests. Updated the specification and Rust signature comments for the changed YAML implementation. |
| 2 (PR #166) | 7 comments and 1 editing bug | Fixed YAML loss and verified test 30 in Chrome. Updated MIME matching, error reporting and references. Converted Markdown in one pass and left later scripts to htmd. Kept script filtering after both allowlist trials failed. |

#### Last LLM implementation review (2026/12/5)

```
prompt (Copilot / GPT-Luna-6 balanced):
You are a senior specification reviewer and implementation architect. Perform a rigorous, adversarial review of `yaml-spec.md` (normative specification) and `yaml-support.tests.md` (behavioral acceptance tests) prior to pull request submission. Assume engineers will implement the documents literally as written. Do not praise the work or invent missing context; mark unknowns explicitly.

### CORE TASKS
1. **Audit every clause and test:** Verify every normative requirement has test coverage and every test is grounded in a normative rule.
2. **Enforce RFC 2119 precision:** Flag obligations stated without RFC 2119 keywords (`MUST`/`SHOULD`/`MAY`), ambiguous "explicit error" requirements, and broken cross-reference anchors.
3. **Check round-trip symmetry:** Audit asymmetries between Markdown→HTML and HTML→Markdown transformations (blank first payload lines, empty payloads, `<!--`, NUL bytes, line endings).

### REVIEW DOMAINS
1. **Recognition Boundaries & DOM Parsing:** Leading comments, doctypes, ASCII whitespace, BOM handling (initial, repeated, mid-document), XML declarations, DOM tree-order vs. source order, and whitespace text nodes.
2. **YAML Element Matching:** HTML vs. SVG/foreign namespaces, null-namespace `type` attributes, duplicate/unquoted attributes, case sensitivity, character references, and `src` attribute handling.
3. **Markdown → HTML Pipeline:** `pulldown-cmark` "first event" assumptions, final line-ending stripping, secondary metadata blocks, post-sanitization insertion, minification, and rejection rules (`</script`, `<!--`, NUL).
4. **HTML → Markdown Pipeline:** Start-of-document recognition, single-node exclusion, adjacent text/comments, canonical front matter formatting, blank-line separation before body, `dprint` formatting interactions, and `CRLF`/`eol_convert` payload effects.
5. **Payload Preservation & Error Semantics:** Blank first lines, empty payloads, delimiter-like lines (`---`, `...`, trailing whitespace, EOF), line-ending normalization, NUL→U+FFFD replacement, acceptance of syntactically invalid YAML, and distinct error types.
6. **Security & Sanitization:** Ammonia sanitization bypasses, script execution/fetching via `src` or tag breakout, and control character smuggling.
7. **Editor & Implementation Feasibility:** TinyMCE behavior (undo/redo, copy/paste, invisibility), automated vs. manual test boundaries, `minify-html`/`dprint`/`pulldown-cmark` version assumptions, and accuracy of referenced code symbols.

### OUTPUT FORMAT
1. **Executive Summary:** 3–5 sentences on PR readiness and systemic risks.
2. **Findings (Grouped by Severity: Blocker, Major, Minor):** For each finding, provide:
   - **Location:** Section, table row, and verbatim quote.
   - **Problem & Assumption:** Technical risk, ambiguity, or parser/library assumption.
   - **Fix:** Concrete replacement wording or test adjustment.
3. **Contradiction Log:** Conflicting quotes (Spec vs. Spec or Spec vs. Test), locations, and proposed resolutions.
4. **Test Coverage Matrix:** Map normative rules to test IDs, highlighting uncovered rules and unanchored tests.
5. **Open Questions & Suggested PR Description:** Unresolved author/domain decisions followed by a concise, accurate PR description.

### DOCUMENTS
[Paste yaml-spec.md here]
[Paste yaml-support.tests.md here]
```

#### Implementation findings

High-severity findings are fixed: YAML recognition now excludes SVG scripts,
and leading-BOM handling allows one BOM across permitted prefix nodes while
rejecting repeats. Medium-severity fixes use DOM-based splitting, assert exact
ordinary conversion for non-matching scripts, cover blank HTML payload lines,
define mixed line-ending normalization, and test parser boundaries including
adjacent text preservation.

~~Automated browser coverage for Test 30 was not added~~ because it is a
real-editor acceptance procedure, not a required server test. ~~Extra Markdown
whitespace cases were not added~~ because front-matter parsing is delegated to
pulldown-cmark; ~~exhaustive malformed-script cases were not added~~ because
HTML recovery follows the parsed DOM and is not a separate YAML rule. The low-
severity signature-comment finding remains unchanged as out of scope.

Validation: `cargo test test_yaml_` passed 34 tests; `cargo fmt --all -- --check`
and `git diff --check` passed. Test 30 still requires real-editor acceptance.

#### Adversarial specification review

##### Executive Summary

The documents are not PR-ready for a literal implementation: RFC 2119
obligations are not applied consistently, several normative branches have no
acceptance fixture, and HTML/DOM edge areas remain implementation-dependent or
unspecified. The largest systemic risk is that “the parsed DOM” is used as the
normative boundary without fixing parser behavior for templates, namespaced
attributes, duplicate attributes, and library recovery states. The HTML and
Markdown payload rules are largely symmetric, but the specification needs
decisive HTML-payload wording for comment and control-character sequences and
executable coverage for those branches. The existing 30-table suite plus Test
30 is still partial acceptance evidence, not complete proof of the
specification.

##### Findings

##### Blocker

##### B1. RFC 2119 obligations are not mechanically enforceable

**Location:** [yaml-spec.md](yaml-spec.md), Scope and `Markdown to HTML`,
particularly “Pulldown-cmark does all the parsing” and “Remove the final line
ending from the metadata event's text”.

**Problem & Assumption:** The document says “The rules below are normative,”
but many normative statements are bare declarative or imperative sentences.
The RFC 2119 terms also have mixed force: `must` appears for opaque text, but
pipeline paragraphs use plain “Remove,” “Retain,” “Prepend,” “Append,”
“Allow,” and “Never.” An implementer can omit or strengthen a requirement
while remaining textually compliant.

**Fix:** Convert every implementation requirement to `MUST`, `MUST NOT`,
`SHOULD`, or `MAY`. For example replace “Remove the final line ending” with
“Remove exactly the final line ending, if present, from the metadata event
text.” Keep design context and rationale in non-normative prose.

##### B2. The `<!--` HTML-payload case is not closed

**Location:** [yaml-spec.md](yaml-spec.md), “Preservation and error cases,”
bullet beginning “A front matter payload containing ... `<!--`";
[yaml-support.tests.md](yaml-support.tests.md), Test 8.

**Problem & Assumption:** Test 8 proves that Markdown-to-HTML rejects
`<!--`, but no HTML-to-Markdown fixture establishes whether an external script
payload containing `<!--` is accepted, rejected, or parser-dependent. The
general HTML rule says to preserve text “where the HTML parser makes it
available,” while the same bullet describes `<!--` as impossible to represent.
This permits a parser-dependent omission or error instead of one result.

**Fix:** Add separate clauses: “Markdown-to-HTML MUST reject a literal
`<!--` sequence in the payload with `SourceToCodeChatForWebError`.”
“HTML-to-Markdown MUST preserve `<!--` only if it is present as parsed text in
the YAML script element; otherwise it MUST report
`HtmlToMarkdownWrappedError`. The result MUST NOT silently omit or escape the
sequence.” Add an external-HTML fixture for the chosen outcome.

##### B3. Namespaced and duplicate `type` attributes are not fully test-covered

**Location:** [yaml-spec.md](yaml-spec.md), Terms and HTML-to-Markdown rule 1;
[yaml-support.tests.md](yaml-support.tests.md), Tests 19 and 20a.

**Problem & Assumption:** The spec requires the effective null-namespace
attribute and delegates duplicate attributes to parsed DOM behavior, but the
test table has no XML-namespaced `type`, no `x:type`, and no duplicate whose
effective value is not the first. Test 20a does not prove namespaced-attribute
exclusion.

**Fix:** Add fixtures for duplicate `type="application/yaml"` values, a
namespaced `x:type="application/yaml"`, and `xmlns:x` plus `x:type`.
State whether duplicate names are parser-determined or explicitly rejected.

##### B4. The DOM-recognition boundary leaves template subtrees unspecified

**Location:** [yaml-spec.md](yaml-spec.md), HTML-to-Markdown rules 3–4;
[yaml-support.tests.md](yaml-support.tests.md), Tests 17–18.

**Problem & Assumption:** A nested `<div>` script and a second root script
are covered, but the specification does not define `<template>` contents or
other DOM subtrees outside ordinary element children. `template_contents` is
not represented as an ordinary child in all implementations, so a traversal
can silently miss a nested YAML script. This conflicts with “a matching element
in any other position” being an error.

**Fix:** Define recognition over the complete parsed document tree:
“A matching script in any element or template DocumentFragment other than the
single recognized leading document element MUST produce
`HtmlToMarkdownWrappedError::YamlFrontMatter`.” Alternatively, explicitly
exclude template DocumentFragments and define ordinary-converter behavior.
Add template and `<svg><foreignObject>` fixtures.

#### Major

##### M1. Leading-BOM branch coverage is absent for repeated and misplaced BOM

**Location:** [yaml-spec.md](yaml-spec.md), HTML-to-Markdown rules 2–3;
[yaml-support.tests.md](yaml-support.tests.md), Test 14.

**Problem & Assumption:** The normative text closes repeated-BOM and
post-substantive-text BOM behavior, but Test 14 covers only one BOM before a
doctype. There are no repeated-BOM, BOM-after-comment, BOM-after-text, or
BOM-after-whitespace-then-element cases.

**Fix:** Add explicit fixtures for two BOM characters, a BOM in two text nodes,
a BOM after `<p>x</p>`, a BOM after text, and a BOM after a comment. Every
invalid form MUST be `HtmlToMarkdownWrappedError::YamlFrontMatter`.

##### M2. Blank and empty HTML payload tests do not cover the full blank-line rule

**Location:** [yaml-spec.md](yaml-spec.md), “An HTML payload whose first line
is blank”; [yaml-support.tests.md](yaml-support.tests.md), Tests 23–24.

**Problem & Assumption:** Test 23 has only an empty first line followed by LF.
It does not cover spaces-only, tabs-only, mixed space/tab, or CR-normalized
first lines. Test 24 covers empty text but not only-whitespace payload text.

**Fix:** Split Test 23 into fixtures for `"\n"`, `" \n"`, `"\t\n"`,
`" \t\n"`, and parsed-CRLF equivalents, and require
`HtmlToMarkdownWrappedError::YamlFrontMatter` for all. Keep empty payload as
the separate fixture.

##### M3. Invalid YAML and unsupported payload characters lack exhaustive coverage

**Location:** [yaml-spec.md](yaml-spec.md), “Do not reject a payload because it
is invalid YAML”; [yaml-support.tests.md](yaml-support.tests.md), no dedicated
invalid-YAML case.

**Problem & Assumption:** The suite does not prove that arbitrary YAML syntax,
including a scalar, unmatched mapping, or duplicate keys, is accepted when no
structural delimiter rule is violated. Test 28 distinguishes U+0001 but gives
no general C0 policy for Markdown-to-HTML.

**Fix:** Add an invalid-YAML round-trip fixture such as
`key: [unterminated`. State that only listed structural and representability
conditions reject it. Define and test C0 controls other than NUL.

##### M4. Closing-delimiter coverage omits tabs, EOF, and trailing whitespace variants

**Location:** [yaml-spec.md](yaml-spec.md), closing-delimiter bullet;
[yaml-support.tests.md](yaml-support.tests.md), Test 25.

**Problem & Assumption:** Test 25 verifies ASCII spaces after `---` and
`...`, but not tabs, an EOF-ending delimiter line, or `---x`, `...x`, or
mixed trailing whitespace.

**Fix:** Add fixtures for `a\n---` at EOF, `a\n---  ` at EOF,
`a\n---\tb`, `a\n... \tb`, `a\n---x`, and `a\n... # comment`. Require
rejection only for complete delimiter lines followed only by ASCII U+0020
characters.

##### M5. `dprint` is normative but not verifiable

**Location:** [yaml-spec.md](yaml-spec.md), HTML-to-Markdown rule 5;
[yaml-support.tests.md](yaml-support.tests.md), no dedicated wrapped-output
fixture.

**Problem & Assumption:** The spec requires front matter to remain unchanged
through `dprint`, but the suite never invokes `HtmlToMarkdownWrapped`, so a
formatter can wrap or alter delimiters and still pass examples.

**Fix:** Add a server test that calls `HtmlToMarkdownWrapped` with indentation
and long lines and asserts exact LF front matter plus formatted body. Pin
dprint behavior by pinned dependency versions if formatting output is a
conformance requirement.

##### M6. Extra attributes and `src` create an unspecified security/preservation branch

**Location:** [yaml-spec.md](yaml-spec.md), Terms and HTML-to-Markdown rule 1;
[yaml-support.tests.md](yaml-support.tests.md), extra-attribute rows.

**Problem & Assumption:** Extra attributes are permitted, but `src`,
event-handler attributes, foreign namespace attributes, and browser control
characters are not separated from recognition. External HTML recognition and
editor preservation could retain browser-active attributes even though the
Markdown-to-HTML path has no `src`.

**Fix:** State that only the null-namespace `type` attribute affects
recognition. HTML-to-Markdown MUST discard every attribute in reconstructed
front matter. Generated editor YAML scripts MUST contain only `type` and payload
text. Add external-HTML fixtures for `src`, `onload`, and namespaced attributes.

##### M7. Markdown-to-HTML round-trip coverage is incomplete

**Location:** [yaml-spec.md](yaml-spec.md), line-ending bullet;
[yaml-support.tests.md](yaml-support.tests.md), Tests 5 and 21b.

**Problem & Assumption:** Test 21b is a Markdown mixed-ending round trip, but
the suite does not demonstrate normalized payload HTML for bare CR and mixed
endings and does not combine missing final newline with CRLF/EolType::Crlf
selection.

**Fix:** Add Markdown-source fixtures for CRLF, bare CR, mixed line endings,
missing final newline, and CRLF output selection. Assert normalized payload at
`markdown_document_to_html`, not only after final Markdown reconstruction.

##### M8. Test 30 is outside executable coverage

**Location:** [yaml-spec.md](yaml-spec.md), sanitization/editor paragraph;
[yaml-support.tests.md](yaml-support.tests.md), Test 30.

**Problem & Assumption:** Undo, redo, copy/paste, save, TinyMCE invisibility,
and DOM stability are not established by Rust server tests. A manual procedure
cannot detect automated pull-request regressions.

**Fix:** Split Test 30 into browser integration assertions for DOM presence,
invisibility, save restoration, and copy/paste where deterministic. Keep undo
and redo manual only if browser automation cannot reliably observe them.

#### Minor

##### m1. Baseline ordinary conversion is not fixed in Test 13

**Location:** [yaml-support.tests.md](yaml-support.tests.md), Test 13.

**Problem & Assumption:** Test 13 derives the retained comment and body by
ordinary conversion rather than recording a literal expected body. YAML and
baseline converter changes can therefore move together.

**Fix:** Add a baseline test for `<!-- c --> <p>x</p>` and assert that exact
existing converter result before combining it with YAML exclusion.

##### m2. Non-matching script tests are weaker than exact ordinary conversion

**Location:** [yaml-support.tests.md](yaml-support.tests.md), Test 19.

**Problem & Assumption:** Test 19 checks only that no front matter is emitted.
It does not assert exact ordinary output for uppercase or whitespace-padded
types.

**Fix:** For each input, require equality to the ordinary conversion of the
same HTML with no YAML-specific processing.

##### m3. Review counts and environment failures are not durable acceptance evidence

**Location:** [submission.md](submission.md), implementation and review-round
sections.

**Problem & Assumption:** Review counts and environment-specific failure
claims become stale and can be mistaken for normative behavior.

**Fix:** Keep historical evidence separate from normative documents, or label
counts and environment failures as historical. Link the PR acceptance gate to
reproducible commands.

### Contradiction Log

| Location | Conflicting text | Proposed resolution |
| --- | --- | --- |
| [yaml-spec.md](yaml-spec.md), `HTML payloads containing <!--` vs. Test 8 | The spec leaves external HTML `<!--` handling implicit while Test 8 rejects only Markdown-to-HTML `<!--`. | Add separate Markdown-to-HTML rejection and HTML-to-Markdown preserve/reject clauses. |
| [yaml-spec.md](yaml-spec.md), rules 2–3 vs. Test 14 | Rules require one-BOM and repeated/misplaced-BOM behavior; Test 14 has only one BOM/doctype. | Add invalid-BOM fixtures and require `HtmlToMarkdownWrappedError::YamlFrontMatter`. |
| [yaml-spec.md](yaml-spec.md), Terms vs. Test 20a | Terms delegate duplicate attributes to the parsed DOM, but Test 20a omits namespaced and effective-value fixtures. | State effective null-namespace behavior and test namespace and duplicate variants. |
| [yaml-spec.md](yaml-spec.md), invalid-YAML rule vs. no test | Normatively invalid syntax is accepted, but no acceptance case demonstrates it. | Add a syntactically invalid but structurally permissible round-trip fixture. |
| [yaml-spec.md](yaml-spec.md), dprint rule vs. Test 30 | Dprint stability is normative; Test 30 is manual and omits direct wrapped conversion. | Add server-level `HtmlToMarkdownWrapped` assertions and keep browser evidence separate. |
| [yaml-support.tests.md](yaml-support.tests.md), Tests 9–12 vs. ordinary conversion | Tests give exact pulldown-cmark HTML rather than one pinned project baseline. | Pin ordinary-converter baseline once and record dependency versions. |

No broken cross-reference anchors were found in the two normative documents:
`preservation-and-error-cases`, `terms`, and `acceptance-tests` resolve to their
corresponding generated heading anchors.

### Test Coverage Matrix

| Normative rule | Test IDs | Coverage status |
| --- | --- | --- |
| Opaque payload, preserve characters and ordering | 1, 3, 6, 7, 27 | Covered |
| Metadata only when first event | 9, 10, 11, 12 | Covered for invalid/secondary shapes |
| Canonical `---` and LF front matter | 1, 4, 5, 21, 21b | Covered |
| Blank line before retained body | 2 | Covered |
| Alternate `...` closing delimiter | 4 | Covered |
| Missing final source newline | 5 | Covered |
| `<`, ampersand, entity-like text | 6, 7, 27 | Covered |
| Reject `</script`, `<!--`, NUL in Markdown-to-HTML | 8 | Covered as a group, not independently |
| Empty and blank HTML payload | 23, 24 | Partial |
| Closing-delimiter lines in HTML payload | 25 | Partial |
| LF, CRLF, bare CR, mixed normalization | 21, 21a, 21b | Covered across HTML/Markdown cases |
| Null-namespace exact `type` | 19, 20, 20a | Covered |
| HTML/SVG/MathML namespace matching | None | **Uncovered** |
| Namespaced `type` | None | **Uncovered** |
| Duplicate `type` effective value | 20a | Partial |
| Leading comment and doctype | 13, 14 | Covered |
| Leading BOM, repeated/misplaced BOM | 14 | **Uncovered for variants** |
| Non-ASCII whitespace and substantive boundary | 15, 16 | Covered |
| Nested and second YAML element | 17, 18 | Covered |
| Extra attributes and DOM split | 20, 20a | Covered |
| Adjacent text/comment preservation | 13 | Partial |
| Internal/trailing payload blank lines | 3, 22 | Covered |
| NUL replacement and C0 controls | 28 | Partial |
| Invalid YAML accepted | None | **Uncovered** |
| `src`, event-handler, namespace security | None | **Uncovered** |
| Ammonia and minify preserve/sanitize | 29, 30 | Partial |
| Dprint unchanged front matter | None | **Uncovered** |
| TinyMCE undo/redo/copy/paste/save/invisibility | 30 | Manual only |
| Standalone HTML with no YAML | 26 | Covered |
| Doc-block YAML element explicit error | None | **Uncovered** |
| Template nested YAML element | None | **Uncovered** |

Unanchored tests:

* Test 30 is correctly unanchored to server automation but is not an executable
  normative test.
* Foreign-namespace cases in `server/src/processing/yaml_tests.rs` are
  implementation evidence, not `yaml-support.tests.md` rows.
* Repeated-BOM, namespaced-type, invalid-YAML, control-character, and Dprint
  branches have implementation assumptions or code evidence but no
  `yaml-support.tests.md` row.

### Open Questions & Suggested PR Description

**Open Questions**

1. Are `<template>` contents part of document recognition?
2. May external HTML contain a YAML script with `src` or event attributes?
3. Is `<!--` inside an external script payload accepted or rejected?
4. Does duplicate `type` use parser-effective behavior or explicit rejection?
5. Are C0 controls other than NUL accepted by Markdown-to-HTML?
6. Should repeated and misplaced BOM have distinct diagnostics?
7. Is Test 30 required as a browser-automated merge gate?
8. Should pulldown-cmark, html5ever, Ammonia, minify-html, and dprint versions
   be part of the conformance contract?

**Suggested PR Description**

Adds YAML front-matter preservation for Markdown documents by extracting
pulldown-cmark metadata into a hidden
`<script type="application/yaml">` element and reconstructing canonical front
matter from the parsed HTML DOM. It covers namespace-aware element matching,
leading-comment/doctype/BOM recognition, opaque payload normalization,
explicit conversion errors, and post-sanitization YAML reinsertion.

Remaining reviewer-requested fixtures and implementation decisions for repeated
BOM, namespaced/duplicate attributes, template subtrees, control characters,
HTML `src` attributes, Dprint, and browser undo/copy behavior must be resolved
before this PR is ready for an unqualified acceptance claim.

#### Implementing from the last implementation review:

- Fixed YAML-element detection to include HTML `<template>` DocumentFragments,
  so nested YAML scripts now produce explicit front-matter errors in documents
  and doc blocks.
- Added focused template and doc-block regression tests.
- ~~Added exhaustive browser automation for Test 30~~ because it is still a
  real-editor acceptance procedure without a reliable browser-test harness.
- ~~Expanded every advisory specification-review edge case~~ because it would
  add no implementation value until the normative documents choose a behavior.

Validation: `cargo test test_yaml_` passed 36 YAML tests; YAML support remains
working. Template recognition was the only implementation fix applied from the
adversarial review.
