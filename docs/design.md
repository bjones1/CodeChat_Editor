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

You should have received a [copy](LICENSE.html) of the GNU General Public
License along with the CodeChat Editor. If not, see
[https://www.gnu.org/licenses/](https://www.gnu.org/licenses/).

CodeChat Editor design
======================

To build from source
--------------------

1. Clone or download the repository.
2. [Install the Rust language](https://www.rust-lang.org/tools/install). I
   recommend the 64-bit toolset for Windows.
3. [Install NPM](https://docs.npmjs.com/downloading-and-installing-node-js-and-npm)
   (the Node.js package manager).
4. In the root directory of the project:
   1. Run `./bt install`.
   2. Run `./bt build`.
5. In the `server/` directory, run `cargo run -- start ../README.md`.

Use the [`bt`](#cc-1s8bUScadp) tool's options to update all libraries
(`update`), run all tests (`test`), and more.

<a id="vision"></a>Vision
-------------------------

These form a set of high-level requirements to guide the project.

* View source code as
  <a id="vision-code-blocks-and-doc-blocks"></a>[code blocks and doc blocks](index.md#code-blocks-and-doc-blocks).
  Doc blocks are lines of source which contain only correctly-formatted
  comments.
* Provide support for a
  <a id="vision-programming-language-support"></a>[wide variety of programming languages](index.md#programming-language-support).
* Provide integration with a
  <a id="vision-ide-integration"></a>[wide variety of IDEs/text editors](index.md#ide-integration).
* Load a document from source code, allow edits in a GUI, then save it back to
  source code.
  * Provide word processor GUI tools (insert hyperlink, images, headings, change
    font, etc.) for doc blocks.
  * Provide text editor/IDE tools (syntax highlighting, line numbers, show
    linter feedback) for code blocks.
* Zero build: eliminate the traditional project build process -- make it almost
  instantaneous.
* Doc block markup should be readable and well-known: markdown.
* Support both a single-file mode and a project mode.
  * A project is a specific directory tree, identified by the presence of a TOC.
    A TOC is just a plain Markdown file with a specific name. A better term: not
    a TOC, but a navigation pane, since the TOC can contain anything (see
    below).
  * A page in a project build is a single-file page plus:
    * A TOC, along with previous/next/up navigation. The TOC is synchronized to
      the current page.
    * Numbering comes from the current page's location within the TOC. Pages not
      in the TOC aren't numbered.
* <a id="authoring-support"></a>Provide
  [authoring support](index.md#authoring-support), which allows authors to
  easily create book/project-like features. In particular:
  * Counters for numbering figures, tables, equations, etc. All counters are
    page-local (no global counters).

  * Auto-titled links: the link text is automatically derived from the link's
    destination (the heading text at the link's destination; a figure/table
    caption, etc.).

  * Auto-generated back links: anchors support auto-generated links back to all
    their referents, which can be used for footnotes, endnotes, citations, and
    indices. To enable this, all forward links must include an anchor and
    optionally the text to display at the target.

  * TOC support which:

    * Given some file(s), expands to a nested list of headings in the file(s).
      Authors may specify the depth of headings to include.
    * Show the filesystem, optionally not including files that are linked in th
      TOC.
    * Show a list of all links.
    * Since it's a plain Markdown file, this could include pretty much anything:
      a list of index entires; a temporally-sorted list of pages; an image with
      links based on a map/diagram; etc.
    * Tracking support: auto-scrolls the TOC to the first instance of a link to
      the currently viewed file, and tracks headings within the current file.
  * A gathering element: given an anchor, it shows the context of all hyperlinks
    to this anchor.

    * With no other parameters, a hyperlink to a gathering element includes the
      current doc block and the next block if the next block is a code block.
      The link may also include start and end query parameters to define a
      multi-block span.
    * The gather element can include presentation options: specify the order of
      gathered blocks as a list or graph; links may be numbered, or include
      prev/next links.
  * A report view: an extended gathering element that operates more like a
    query, producing nested, hierarchical results from the codebase.

  * Headings can be collapsed, hiding all content, including nested headings, code blocks, and doc blocks, until the next heading of the same or a higher level.

  * A graph view: shows the entire document as a directed graph of hyperlinks.

  * An inlined output mode, like Jupyter: includes graphs and console output
    produced by executing the code.

  * Graphical code views:

    * Present a case statement as a state machine.
    * Present if/else statements as a truth table.
    * Visualize data structures.
    * More?
  * Interactive learning support: multiple choice, fill-in-th-blank, short/long
    answer, coding problem, etc. from Runestone or similar.

  * Lazily autogenerated ids for all targets (headings, hyperlinks, etc.); these
    are generated when the target is referenced.

  * Hyperlinks to identifiers in code (use
    [ctags](https://github.com/universal-ctags/ctags)); perhaps auto-generate
    headings for these identifiers? Use a language server?

  * An API view; show only parts of the code that's
    exported/publicly-accessible.

  * Substitutions.

  * Files/anchors can be freely moved without breaking links. This requires all
    anchors to be globally unique. HTML allows upper/lowercase ASCII plus the
    hyphen and underscore for IDs, meaning that a 5-character string provides >
    250 million unique anchors.
* Make picking a file/anchor easy: provide a searchable, expanded TOC listing
  every anchor.
* Provide edit and view options. (Rely on an IDE to edit raw source.)

### Nice to have features

* Simple to install locally; provide a template CodeSpaces repo for web-based
  editing.
* Support a static build: producing a set of view-only HTML files which don't
  need a server for a project, or a single HTML file outside a project.
* An API-only view (Doxygen/Javadoc like feature).

<a id="specification"></a>Requirements
--------------------------------------

The requirements expand on the vision by providing additional details.
### Collapsible headings

The CodeChat Editor shall allow users to collapse and expand sections of a document by interacting with a control displayed next to each heading.
All headings shall initially be displayed in the expanded state when a document is first opened.

#### 1. Collapse and expand controls

- Each rendered Markdown heading, from level 1 to level 6, shall display a collapse/expand control.
- The control shall indicate whether the corresponding section is currently expanded or collapsed.
- Clicking an expanded heading's control shall collapse its section.
- Clicking a collapsed heading's control shall expand its section.
- The heading itself shall remain visible in both states.

#### 2. Section boundaries

A heading's section consists of all content following that heading, up to but not including the next heading of the same or a higher level.

For example, collapsing a level 2 heading shall hide its paragraphs, code blocks, and nested level 3 through level 6 headings. It shall not hide the next level 2 or level 1 heading.

If no subsequent heading of the same or a higher level exists, the section continues to the end of the document.
Only headings recognized by the Markdown parser shall define collapsible sections. Heading-like text inside fenced code blocks shall not be treated as a heading.

A heading with no content before the next heading of the same or a higher level shall still display a collapse/expand control. Collapsing an empty section shall update the control to its collapsed state without hiding any unrelated content. Expanding it shall restore the control to its expanded state.

#### 3. Nested headings

- Collapsing a parent heading shall hide all content belonging to its section, including nested headings and their content.
- Expanding the parent shall restore its section.
- Nested headings shall retain their previous expanded or collapsed states while the parent section is collapsed.
- Collapsing one heading shall not affect independent sections outside its boundaries.

#### 4. Code blocks and document blocks

- All code blocks and documentation blocks within a collapsed section shall be hidden.
- Expanding the section shall restore those blocks without modifying their contents.
- The collapse operation shall affect visibility only and shall not delete or rewrite source content.

#### 5. User interaction

- Collapse and expand controls shall be operable with a mouse and keyboard.
- The current expanded or collapsed state shall be available to assistive technologies.
- A user shall be able to repeatedly collapse and expand a section without losing content.
- Each collapse/expand control shall be keyboard-focusable and activated using Enter or Space. Its accessible name and expanded state shall be exposed to assistive technologies.

#### 6. Document updates

When a document is edited, the displayed heading structure and the boundaries of collapsible sections shall reflect the updated document. Collapsing and expanding shall not alter the Markdown source.

A heading's expanded or collapsed state shall be preserved when the editor can associate the heading before and after an edit using its existing document identity information. If the heading cannot be matched unambiguously, its state shall default to expanded. This requirement does not prescribe a new heading identification mechanism.

#### 7. Verification scenarios

The implementation shall be verified using the following scenarios:

1. Collapse a heading containing a paragraph and verify that the paragraph becomes hidden.
2. Expand the same heading and verify that its content becomes visible again.
3. Collapse a parent heading containing nested headings and verify that all nested content becomes hidden.
4. Collapse a heading containing code blocks and verify that the code blocks become hidden without modification.
5. Verify that a heading of the same or a higher level remains visible when the preceding section is collapsed.
6. Collapse a nested heading, collapse its parent, then expand the parent and verify that the nested heading retains its collapsed state.
7. Verify that the controls can be activated using a keyboard.
8. Edit a document's heading structure and verify that subsequent collapse operations use the updated section boundaries.

#### 8. Additional findings and implementation considerations

These notes supplement the existing requirements and leave implementation
choices open.

Extend the existing heading-collapse implementation, using the specified
section boundaries to coordinate visibility across documentation and code
blocks.

Use the existing heading-boundary rule to determine the content to hide; HTML
disclosure elements or CodeMirror folding support provide the visibility
mechanism.

* HTML [`<details>` and `<summary>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/details)
  provide a useful disclosure model: the label remains visible while the
  contents are hidden. If used, the initial `open` state must match the
  expanded-by-default requirement. A shared `name` creates an exclusive
  accordion, which would conflict with independent sections. Any generated
  disclosure markup must preserve the existing source-preservation requirement.
* CodeMirror's [language-data](https://codemirror.net/docs/ref/#language-data)
  package lists available language descriptions; folding support is documented
  under [`codeFolding`](https://codemirror.net/docs/ref/#language.codeFolding)
  and [`foldService`](https://codemirror.net/docs/ref/#language.foldService).
  These are options to evaluate for mixed code/documentation sections, whose
  heading boundaries may span several editor blocks.
* The current implementation discovers headings inside lists and blockquotes
  in Markdown-only mode, but only direct-child headings in mixed mode. Check
  these cases against the existing heading requirements. Browser verification
  should also cover scrolling and cursor movement across large collapsed
  sections: the current mixed-mode implementation hides code lines with CSS,
  and the focused tests do not establish correct editor layout behavior.
  Verify that expanding a section restores its content and that scrolling
  and cursor movement remain usable across folded regions.

### <a id="specification-code-blocks-and-doc-blocks"></a>Code blocks and doc blocks

Comments in most programming languages are either inline comments (which are
terminated by a newline) or block comments, which may span multiple lines. In
C/C++, the opening delimiter for an inline comment is `//`. Likewise, `/*` and
`*/` define the opening and closing delimiters for block comments.

This design treats source code on a line-by-line basis. It does not classify at
any deeper granularity -- for example, it does not support a mix of code block
and doc block on the same line.

A code block consists of all lines in a source file which aren't classified as a
doc block. Note that code blocks may consist entirely of a comment, as
illustrated below.

A doc block consists of a comment (inline or block) optionally preceded by
whitespace and optionally succeeded by whitespace. At least one whitespace
character must separate the opening comment delimiter from the doc block text.
Some examples in C:

```c
void foo(); // This is not a doc block, because these comments are preceded
void bar(); // by non-whitespace characters. Instead, they're a code block.
//This is not a doc block, because these inline comments lack
//whitespace after the opening comment delimiter //. They're also a code block.
/*This is not a doc block, because this block comment lacks
  whitespace after the opening comment delimiter /*. It's also a code block. */
/* This is not a doc block, because non-whitespace
   characters follow the closing comment delimiter.
   It's also a code block. */ void food();

// This is a doc block. It has no whitespace preceding the inline
// comment delimiters and one character of whitespace following it.
  // This is also a doc block. It has two characters of whitespace
  // preceding the comment delimiters and one character of whitespace following it.
/* This is a doc block. Because it's based on
   a block comment, a single comment can span multiple lines. */
/* This is also a doc block, even without the visual alignment
or a whitespace before the closing comment delimiter.*/
  /* This is a doc block
     as well. */
```

Doc blocks are differentiated by their indent: the whitespace characters
preceding the opening comment delimiter. Adjacent doc blocks with identical
indents are combined into a single, larger doc block.

```c
// This is all one doc block, since only the preceding
//   whitespace (there is none) matters, not the amount of
// whitespace following the opening comment delimiters.
  // This is the beginning of a different doc
  // block, since the indent is different.
    // Here's a third doc block; inline and block comments
    /* combine as long as the whitespace preceding the comment
delimiters is identical. Whitespace inside the comment doesn't affect
       the classification. */
// These are two separate doc blocks,
void foo();
// since they are separated by a code block.
```

### <a id="implementation-programming-language-support"></a>\[Programming language support\](index.md#programming-language-support)

Initial targets come from the Stack Overflow Developer Survey 2022's section on
[programming, scripting, and markup languages](https://survey.stackoverflow.co/2022/#section-most-popular-technologies-programming-scripting-and-markup-languages)
and IEEE Spectrum's
[Top Programming Languages 2022](https://spectrum.ieee.org/top-programming-languages-2022).

### <a id="specification-ide-integration"></a>IDE/text editor integration

Initial targets come from the Stack Overflow Developer Survey 2022's section on
[integrated development environments](https://survey.stackoverflow.co/2022/#section-most-popular-technologies-integrated-development-environment).

There are two basic approaches:

* Sync with current window (simplest): have an additional IDE window open that
  displays the file currently being edited. This requires:
  * Auto-save: the CodeChat Editor autosaves any changes made, to keep files
    synced. Have the host IDE auto-save, so that updates get pushed quickly.
  * Auto-reload: if a the currently-opened file changes, then automatically
    reload it. Have the host IDE do the same.
  * Current file sync: when the current tab changes, update the CodeChat Editor
    with the new file. Ideally, also sync the cursor position.
* Switchable editor (better, complex): provide a command to switch the current
  editor with the CodeChat Editor and vice versa. This requires:
  * To switch from the IDE editor to CodeChat, need to send the text of the
    IDE's editor to CodeChat. For the opposite, need to get the CodeChat Editor
    text and send that to the IDE's editor.
  * Need to preserve the current cursor location across switches. This is harder
    inside a doc block. An approximate find might be a good option.

Additional features:

* Smart navigation: following links to a locally-editable file will open that
  file in the current editor, saving any edits before navigating away. Following
  non-local links opens the file in an external browser.
* Memory: the editor remembers the last cursor location for recently-opened
  files, restoring that on the next file open.

### Zero-build support

The "build" should occur immediately (to any open files) or when when saving a
file (to closed files, which will be updated when they're next opened).
Exception: edits to the TOC are applied only after a save.

### Authoring support

This system should support custom tags to simplify the authoring process. The
GUI must indicate that text enclosed by the tags isn't directly editable,
instead providing an option to edit the underlying tag that produced the text.
When a new tag is inserted, any tag-produced content should be immediately
added.
