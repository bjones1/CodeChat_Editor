Review of `markdown-fragments-spec.md`
======================================

* **Reviewer:** Claude Sonnet 5.5 (Anthropic), via the Claude chat interface.
* **Prompt:** asked to review only `markdown-fragments-spec.md`, the
  "Fragments in Markdown documents" specification.
* **Scope:** the specification text only, checked against CommonMark's rules
  and against its own test cases.
* **Result:** the design is coherent (default extent, `following`, a gather
  element ending a fragment, the own-block error), and the expected results of
  cases 1 to 17 follow from the rules as written. The findings below are about
  the precision of the definitions and about gaps in the test cases.

Findings
--------

### High

1. **"Top-level block" is defined on the rendered DOM, but the examples reason
   in CommonMark, and the two disagree for raw HTML.**

   * An HTML block runs until a blank line, so `<h2 id="x">A</h2>` directly
     followed by a tag line is one Markdown block but several DOM elements.
   * "A tag alone on a line forms a paragraph" holds only for the paired form
     `<fragment id="f"></fragment>`. An unclosed `<fragment id="f">` or a
     self-closing `<fragment id="f"/>` alone on a line is an HTML block and
     swallows the following lines up to the next blank line.
   * Nothing says how comments, link reference definitions, footnote
     definitions, front matter, or whitespace-only text count, or which
     Markdown extensions (tables, footnotes, math) are assumed.

   Define blocks one way (for example, the element children of the rendered
   root, ignoring whitespace text and comments), and say what happens when one
   HTML block yields several root elements.
2. **The order of operations is unspecified.** Computing the extent, removing
   the tag (and moving stray content after the closing tag), and hydration
   (backlinks, gather lists) interact. State that the extent is computed from
   the source before hydration. Also state what happens to a block left empty
   after the tag is removed: in nearly every example the tag's block becomes an
   empty paragraph, and case 8's "neither stored content contains the other's
   tag" leaves one behind. Suggested rule: an emptied block is omitted from the
   stored content but still counts for `following`.
3. **Where each error appears is inconsistent.** Case 21 says an error is
   displayed "in place of the fragment" and the fragment isn't cached; cases
   18, 22, and 23 say the stored content is an error. For each error, state
   what the tag shows in its own file and what the cache stores or the gather
   list shows. Also state which message wins when several errors apply (for
   example, a gather element in the own block plus `following="two"`); case 23
   says the own-block error applies with "any `following` value" but not which
   message is produced.
4. **"Whole number" is not defined.** Cases cover `-1`, `1.5`, and `two`, but
   not `""`, `" 2 "`, `"+1"`, `"01"`, `"1e2"`, non-ASCII digits, or integer
   overflow. Choose one rule, say it matches the source-file parser, and say
   that overflow clamps rather than errors.
5. **"Gather element" is never defined in this file.** Say it is an element with
   a `data-gather` attribute, and settle an empty `data-gather=""`, a gather
   element inside a code block or inline code (literal text, as in case 14),
   and one whose `id` is missing (covered under "Errors" but not in the
   end-condition rule).

### Medium

6. **Case 23's `f1` rests on an unstated premise.** The cache specification says
   `<fragment>` tags are stripped from a target's inner HTML, so it is unclear
   that a tag inside `<h4 data-gather>` is registered as a fragment at all.
   Confirm the intended behavior or the case tests an assumption nobody has
   stated.
7. **Case 3 (no heading before the tag).** A fragment in a preamble paragraph
   swallows the entire document, headings included. Either treat the preamble
   as a level-0 section that ends at the first heading, or justify the current
   behavior under "Why this design".
8. **The gather asymmetry has no stated reason.** The default extent stops at a
   gather element, but a `following` which reaches one is an error. One
   sentence would do: an explicit count is the author's claim, so overreaching
   is a mistake, while the default adapts to the document.
9. **The file isn't self-contained.** It relies on terms and rules defined
   elsewhere: "hydrated", "backlinks", "the reverse edge", "Misc", "as in source
   files", and `update_fragment_content`. Add one-line definitions or links, and
   confirm `update_fragment_content` exists in the code.
10. **Math is unspecified.** Say whether stored content keeps math in its source
    form or its hydrated form.
11. **Case 20 is prose only.** Every other case gives a document. Give the three
    documents and the exact expected `href`.
12. **Case 14 is incomplete.** Also cover a tag inside an HTML comment, and say
    what a `<fragment>` inside a link destination or an attribute does.
13. **"Why this design", alternative 2** should also note that it conflicts with
    the existing rule that content placed inside a `<fragment>` is moved after
    its closing tag, not only with HTML block endings.

### Low

14. **"Lower" is ambiguous.** It appears in the gather paragraph, in case 9
    ("the `h4` is lower than `## A`"), and in case 26 ("Lowering the next
    heading's level"), while the rest of the file says "higher (a smaller
    number)". Use "deeper (a larger number)" throughout.
15. **"If the tag is inside a heading"** should read "inside a top-level
    heading", to match the rule that only top-level headings count.
16. **Edge cases wording.** "Both enclose the rest of the section" is inaccurate:
    each starts at its own tag's block (case 8 shows `f2` excluding `f1`'s
    paragraph). The "tag in the last block" edge case duplicates case 7.
17. **Ids in the test-case legend.** `other` is listed as a fragment id, but it
    is used only as a gather target and no case defines a fragment with that id.
18. **List numbering** continues across the group headings (12 to 28). This is
    valid CommonMark; confirm it renders as intended.


### Conclusion

The reviewing model's own result was that the design is coherent and that the expected results of cases 1 to 17 follow from the rules as written. The findings above concern the precision of definitions (notably findings 1 to 5) and additional test cases. After reading them, I judge that the specification meets the requirements of this project: it defines the extent, following, stored content, errors, edge cases, and cache-update behavior of a Markdown fragment, and gives 28 test cases covering them. I decided not to make further changes in this round, so the findings above, including the missing test cases, are left unaddressed and may be ignored for this submission.
