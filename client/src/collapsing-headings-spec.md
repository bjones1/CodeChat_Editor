The CodeChat Editor, a word processor for software developers.<br>Copyright (C)
2024-2026 Bryan A. Jones.

This file is part of the CodeChat Editor.

The CodeChat Editor is free software: you can redistribute it and/or modify it
under the terms of the GNU General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version.

The CodeChat Editor is distributed in the hope that it will be useful, but
WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more
details.

You should have received a copy of the GNU General Public License along with the
CodeChat Editor. If not, see
[http://www.gnu.org/licenses](http://www.gnu.org/licenses).

Collapsing headings spec
========================

Each heading in a document gets a disclosure marker (▾) before its text that
collapses its section: all content after the heading and before the next heading
of the same or a higher level, including subheadings, doc blocks and code
blocks. The heading itself stays visible. The marker then changes to ▸, which
shows the section again. This lets a reader fold away the parts of a long
document or source file they aren't working on.

Collapsing changes only what the Client shows. Document content sent to the
Server or IDE, and the saved file, contains no collapse controls or state.
Normal cursor and scroll synchronization may still occur.

Definitions
-----------

* **Heading:** an `<h1>`–`<h6>` element that is a direct child of the contents
  of a Markdown document (`.CodeChat-doc-contents` in
  [CodeChatEditor.mts](CodeChatEditor.mts)) or of a doc block (the
  `.CodeChat-doc-contents` of a `DocBlockWidget` in
  [CodeMirror-integration.mts](CodeMirror-integration.mts)). A heading inside a
  list, block quote or table isn't one. A heading rendered from a Rust comment
  such as `/// # Examples` qualifies on the same basis.
* **Doc block:** documentation that the Server renders as editable HTML in a
  source file. Code between doc blocks stays in CodeMirror; heading-like text
  in that code isn't a heading.
* **Level:** the heading's number: `<h1>` is level 1, the highest.
* **Document order:** in Markdown, the order of the document's contents; in a
  source file, the order of code and doc blocks, including the order of
  elements inside each doc block.
* **Section:** everything after a heading in document order, up to but not
  including the next heading at the same or a higher level (a lower or equal
  number), or to the end of the document. The heading itself isn't part of its
  section. A section may be empty.
* **Heading key:** the tuple of a heading's level, its text, and its 1-based
  occurrence among headings with that same level and text in document order.
  The text is the heading's `textContent` in the Client's current content, as
  the Client would send it to the Server (no collapse controls, math not yet
  rendered), with each run of whitespace, including non-breaking spaces,
  collapsed to one space. This key is used only to restore collapsed state
  after a content update from the Server (rule 9); it is not a saved id.

Rules
-----

1. **Disclosure:** each heading is followed by a view-only `<details>` element
   which holds the rest of the heading's section in the same Markdown document
   or doc block, including any subheadings and their own `<details>`. Its
   `<summary>` holds only the marker, shown before the heading text: ▾ when
   open, ▸ when closed. The heading itself stays outside, so it remains editable
   and remains a heading for screen readers. In a source file, the same summary
   also controls the rest of the section (rule 5); the part of the section that
   starts a later doc block is hidden without a summary of its own.
   Visible summaries, including those in inactive doc blocks, can be reached
   and left with the keyboard; focusing one leaves TinyMCE in its current block.
   A click, Enter or Space on a summary toggles it without editing the document.
   Its accessible name identifies the heading, and its state is exposed through
   the native disclosure semantics.
2. **Collapse:** closing the disclosure hides the heading's section and shows
   the collapsed marker ▸. The heading and its summary stay visible. Before
   closing, if the Client's text cursor or either end of its selection is in
   the section being hidden, move that cursor to the end of the heading and
   clear the selection, without taking focus from the activating summary.
   This avoids reopening the section under rule 7. Hidden content cannot
   receive keyboard focus; an edit affecting it first reveals it (rule 8).
3. **Expand:** activating ▸ shows the section again. A subheading that was
   collapsed before stays collapsed and keeps its section hidden, including code
   which both sections contain, unless it must open to reveal an edit (rule 8).
4. **Markdown documents:** the whole section is in the heading's `<details>`.
5. **Source files:** the same section boundary applies across code and doc
   blocks. A section may start and end in the same doc block. Otherwise it
   contains the rest of the heading's doc block, all intervening code and doc
   blocks, and the content before the ending heading in its doc block. If
   there is no ending heading, it contains everything through the end of the
   file. Hiding part of a doc block leaves its other content visible. Code in
   a collapsed section is hidden, not deleted. The code and whole doc blocks
   in a section are folded with CodeMirror's own folding, so they show as
   CodeMirror's fold placeholder (…). Clicking a placeholder expands the
   outermost collapsed section that hides its content, like that section's ▸,
   and no other section. CodeMirror's Unfold All expands every section.
6. **Never saved:** collapsing and expanding change only the Client's view; they
   do not mark the document as edited, send document content or add undo
   entries. The generated `<details>` and `<summary>` elements, their state and
   any other collapse-only markup are absent from content sent to the Server.
   Original markup and attributes, including heading ids and any author-written
   disclosure elements, are preserved. Cursor paths and offsets describe the
   document without the generated elements. Moving the cursor under rule 2 may
   send a normal cursor update.
7. **Cursor in hidden content:** the cursor never stays in hidden content. When
   it moves there, every collapsed section hiding it opens. This is a design
   decision; the alternative was to keep the section collapsed and move the
   cursor past the fold. Opening it matches how CodeMirror's folding already
   treats code, so collapsed sections and code folds behave the same across the
   Client's UI. This covers the cursor the IDE sends, a search or go-to-line
   that selects hidden content (including TinyMCE's search in Markdown
   documents), following a link or cross-reference, and a Client edit or Server
   update that leaves the cursor in a collapsed section, such as changing a
   heading's level so that a collapsed section now holds the cursor. A line in a
   doc block that is only partly hidden points to that doc block, which is
   visible, so it opens nothing. A scroll position alone never opens a section.
   Two of these cases, the IDE's cursor in Markdown documents and same-file
   links in source files, need fixes in the Client first; this spec assumes they
   will be made (see Implementation).
8. **Edits:** before a Client edit that would change hidden content, expand
   every section needed to reveal the affected content, then apply the edit
   with the same result as if that content had been shown. This includes
   Backspace or Delete merging across a collapsed section and replacing or
   deleting a selection that crosses one, in Markdown and source files. Undo
   and redo are edits too.
   A section follows its heading through Client edits. Editing the heading's
   text preserves its collapsed state; changing its level recomputes its end.
   Deleting a heading or turning it into ordinary text removes its collapsed
   state and recomputes visibility. Other collapsed headings retain their own
   state, so this does not necessarily reveal every former descendant.
9. **Lifetime:** collapsed state lasts only while the file is open in the
   Client. On each content update from the Server, retain the keys of
   collapsed headings before applying the update and restore collapsed state
   to the headings with matching keys afterwards. This covers edits made in
   the IDE and the re-translations the Server sends on its own (after some
   saves, or when a cross-referenced target changes). It applies to both
   incremental updates and full content replacements that rebuild the view,
   before resolving cursor and scroll targets (rule 7). Headings with no
   matching key start expanded, though a collapsed ancestor may still hide
   them. Identical headings may therefore swap state, and a heading which is
   renamed, changes level or takes its text from a changed cross-reference may
   lose it. Opening another file, closing and reopening this file, or reloading
   the Client starts with all sections expanded. An automatic full content
   update of the open file is not a reload.

Out of scope
------------

* Remembering collapsed sections after the file is closed or the Client reloads.
* New commands to collapse or expand every section at once.
* Changing CodeMirror's folding by syntax, which keeps working alongside the
  folds that collapsed sections add.
* Finding hidden text with the browser's own find; the Client's search covers
  it (rule 7).

Examples
--------

`H1 A` is a level-1 heading with text `A`; `p1` is a paragraph; `code1` is a
code block. Examples whose Document cell starts with "Source file:" describe a
source file; every other example is a Markdown document. Each example starts
with every section shown unless its Document cell specifies otherwise. Results
describe visible content and any observable save or synchronization behavior;
`…` is CodeMirror's fold placeholder (rule 5).

These examples show the main behavior. Unusual cases, such as the cursor move in
rule 2, saves and dirty state in source files, new headings, undo and redo, and
TinyMCE's search, aren't listed here. The implementation must add tests for
them, and for the examples, to the Client tests in
[CodeChatEditor-test.mts](CodeChatEditor-test.mts) or, where a test needs the
Server, to the browser tests in [overall](../../server/tests/overall/).

| # | Document | Action | Expected result |
| -- | -- | -- | -- |
| 1 | `H1 A`, `p1`, `H2 B`, `p2`, `H1 C`, `p3` | Collapse A | `H1 A`, `H1 C`, `p3` |
| 2 | Same as 1 | Collapse B, collapse A, expand A | `H1 A`, `p1`, `H2 B`, `H1 C`, `p3` (B stays collapsed) |
| 3 | Source file: doc block [`H1 A`, `p1`], `code1`, doc block [`H2 B`], `code2`, doc block [`H1 C`] | Collapse A | Doc block [`H1 A`], `…`, doc block [`H1 C`] |
| 4 | Source file: doc block [`H2 A`, `p1`], `code1`, doc block [`p2`, `H2 B`, `p3`] | Collapse A | Doc block [`H2 A`], `…`, doc block [`H2 B`, `p3`] |
| 5 | Same as 1, initially clean | Collapse A, then expand A without editing | No document content sent; no dirty state |
| 6 | Same as 1 | Collapse A, edit p3, wait for autosave | Outgoing document HTML and the saved file equal those from the same edit with A shown; p1, B and p2 remain in the document |
| 7 | Same as 3, A collapsed | The IDE moves the cursor into `code1` | A opens; the cursor is in `code1` |
| 8 | Same as 1, A collapsed | Backspace at the start of C in the Client | A opens before C merges into p2; result equals the same edit with A shown |
| 9 | Same as 1, A collapsed | The IDE inserts a paragraph above A | New paragraph, `H1 A`, `H1 C`, `p3`; A remains collapsed |
| 10 | Same as 1, A collapsed | Edit p3 so that the Server's reply to the autosave changes the content (for example, a line it re-wraps), and wait for that update | The update replaces the content; A remains collapsed and p3 shows the Server's version |
| 11 | Source file: doc block [`H1 A`], `code1`, doc block [`H1 B`], `code2`, doc block [`H1 C`]; A and B collapsed | Click the placeholder after B | Doc block [`H1 A`], `…`, doc block [`H1 B`], `code2`, doc block [`H1 C`] |

Implementation
--------------

These constraints come from reading the Client and from running CodeMirror
(`@codemirror/language` 6.13.1) and TinyMCE 8.10.1.

* **`<details>` in TinyMCE** ([CodeChatEditor.mts](CodeChatEditor.mts) for
  Markdown documents; doc blocks behave the same):
  * TinyMCE cancels every click inside a `<details>`, and treats Enter or Space
    in a `<summary>` as typing. The Client must handle these events on its own
    summaries before TinyMCE does, and set `open` itself.
  * TinyMCE doesn't let Backspace or Delete cross the edge of a `<details>`,
    even an open one. Before such an edit, remove the generated elements,
    keeping the content; add them again afterwards (rule 8).
  * Raw saves and `innerHTML` reads both include the generated elements, so
    remove them from each copy of the content the Client extracts (rule 6).
  * TinyMCE's `searchreplace` selects text in a closed `<details>` without
    opening it. Open the section (rule 7); its Replace All is an edit (rule 8).
* **Folds in source files**
  ([CodeMirror-integration.mts](CodeMirror-integration.mts)): use the folding in
  `@codemirror/language`, which `basicSetup` already includes; see its
  [reference](https://codemirror.net/docs/ref/#language.foldEffect). A fold
  covers code and whole doc blocks only.
  * Compute the folds from the set of collapsed headings. Two headings can need
    the same fold, which `foldState` stores once, and a fold mapped through a
    diff can go stale. So after a toggle or an update, remove all section folds
    with `unfoldEffect`, then add the recomputed ones with `foldEffect`.
  * The default placeholder opens the first fold in its line block, and adjacent
    sections share a line block. Give each placeholder its own section, using
    `codeFolding`'s `preparePlaceholder` and `placeholderDOM` (rule 5).
  * `foldState` opens a fold when the selection's head moves strictly inside it.
    It doesn't for the fold's first position, which is where `scrollToLine` puts
    the cursor for the first hidden line, or for the end of a file whose last
    section is collapsed; the Client must open the section there (rule 7).
  * `foldState` opens a touched fold for deletions only. Open it for every other
    Client edit too, including typing, paste, undo, redo and Replace All
    (rule 8). Updates from the Server are exempt.
* **Hidden parts of doc blocks:** redraw a doc block after a toggle and after
  TinyMCE moves into or out of it, without marking the file dirty (an
  unannotated `updateDocBlock` effect does).
* **Updates from the Server:** Markdown content is reset with `setContent`; a
  full source update recreates the CodeMirror view; a source diff uses
  transactions. Re-translations (`is_re_translation`) take the same paths.
  After each one, restore collapsed state by heading key (rule 9), leaving out
  every section that would hide the cursor (rule 7).
* **Links and the IDE's cursor:** TODO: apply rule 7 to the IDE's cursor in
  Markdown documents once the Client follows it there (`scrollToLine` in
  [CodeChatEditor.mts](CodeChatEditor.mts) is a `TODO`). TODO: once same-file
  links work in source files (the ignored tests in
  [overall_5.rs](../../server/tests/overall/overall_5.rs)), find a link's target
  in the doc-block contents held in CodeMirror's state, since `followLink`'s
  `document.querySelector` can't see folded content, and open the sections
  hiding it. In Markdown documents, `followLink` must open them too.
