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

`<filetoc>` spec
================

A `<filetoc>` element produces a table of contents from a list of files, one per
line, in the style of PreTeXt: the author lists the files in reading order, and
the Server renders each as a link whose text is that file's title. This
implements the second option of
[issue #144](https://github.com/bjones1/CodeChat_Editor/issues/144); the
current approach (any Markdown in `toc.md`) and a future filesystem-based TOC
coexist with it in the same `toc.md`.

```html
<filetoc>
README.md
docs/design.md
  docs/implementation.md
server/src/lib.rs
</filetoc>
```

The example above renders as a bulleted list of four links; the link to
`docs/implementation.md` is nested under the link to `docs/design.md`.

Syntax
------

* The element's text content is a list of lines. Each non-empty line names one
  file.
* A path is relative to the directory of the file containing the `<filetoc>`,
  exactly as the destination of a Markdown link is. In `toc.md`, this is the
  project root. Paths use `/` as the separator on every platform; they are
  percent-decoded, matching Markdown link destinations, so a path containing a
  space may be written either literally or as `%20`.
* Leading spaces set a line's nesting level: each two spaces is one level. Tabs
  and an odd number of leading spaces are errors for that line. A line may be
  at most one level deeper than the line before it; the first line must be at
  level 0. A line which violates this is rendered at the deepest level allowed,
  with an error message.
* Trailing whitespace on a line is ignored.
* A path may not contain a fragment (`#id`) or a query (`?...`); such a line
  produces an error message. Use an `<xref>` to link to a location within a
  file.
* A `<filetoc>` allows no attributes; all are silently stripped during
  hydration. In particular, a `<filetoc>` is never a `Target`, so an `id` is
  stripped.
* Any child elements are discarded; only the text content is read. A
  `<filetoc>` nested in another `<filetoc>` is therefore reduced to its text.

### Markdown constraints

In Markdown, `<filetoc>` is an HTML block of CommonMark
[type 7](https://spec.commonmark.org/0.31.2/#html-blocks), which ends at the
first blank line. Therefore:

* The opening tag must be alone on its line and cannot interrupt a paragraph:
  precede it with a blank line.
* The list may not contain a blank line. A blank line ends the HTML block,
  leaving the `<filetoc>` unclosed; the remaining lines are parsed as Markdown.
  The resulting element contains only the lines before the blank line.

Rendering
---------

The cache hydrates a `<filetoc>` to a nested list of links. Each list item links
to the listed file; the link's content is that file's title:

```html
<filetoc contenteditable="false" data-content="README.md&#10;docs/design.md&#10;  docs/implementation.md">
  <ul>
    <li><a href="README.md">The CodeChat Editor</a></li>
    <li><a href="docs/design.md">CodeChat Editor Design</a>
      <ul>
        <li><a href="docs/implementation.md">Implementation</a></li>
      </ul>
    </li>
  </ul>
</filetoc>
```

* A file's title is the inner HTML of the first `<h1>` in the file, in
  document order; in a source file, this `<h1>` is in a doc block. The title is
  <xref ref="cc-2dkkF9YJnL">cleaned</xref> as a `Target`'s inner HTML is, then
  hydrated to support math. It is taken before cache hydration, for the same
  reason as a cross-reference's link text: see layer 1 under
  <xref ref="cc-P-g5o100jN"></xref>.
* If the file has no `<h1>`, or isn't translatable (an image, a PDF, etc.), the
  title is the file's name, without its directory.
* The `href` is the path to the file relative to the file containing the
  `<filetoc>`, as for a cross-reference.
* The same file may be listed more than once; each listing produces its own
  link.
* A file which lists itself uses the title from the source being rendered, not
  the cached title.

### Errors

A line which can't be rendered as a link becomes a list item which contains the
line's path, followed by an error message in a `<span class="cc-error">`, the
same form as a cross-reference's errors. The line still occupies its position
and nesting level, so the rest of the list renders as written. Errors are:

* the file isn't in the project: it doesn't exist, it lies outside the
  project's root directory, or the walker ignores it;
* the path is a directory;
* the path contains a fragment or a query;
* the line's indentation is invalid (see Syntax).

A `<filetoc>` outside a project (in a single-file "project") renders each line
as the file's name linked by path, since the cache has no titles; a listed file
which doesn't exist produces an error, as above.

### Editing and dehydration

A hydrated `<filetoc>` is marked `contenteditable="false"`; its list can't be
edited in the Client. To change it, edit the source in the IDE, or edit the
`<filetoc>` with TinyMCE's source code view.

* During hydration, the element's text content, as parsed, is stored in its
  `data-content` attribute, attribute-encoded as for an `<xref>`. Any previous
  `data-content` is overwritten.
* Dehydration replaces the element's children with the text from
  `data-content`, then removes the `data-content` and `contenteditable`
  attributes. If `data-content` is missing, the `<filetoc>` is empty.
* Converting the dehydrated HTML to Markdown must reproduce the element as an
  HTML block: the opening tag, the stored lines unchanged (including leading
  spaces), then the closing tag, each on its own line.
* The Client's TinyMCE configuration must accept `<filetoc>` as a custom
  block element with the `contenteditable` and `data-content` attributes, as
  it does for `<xref>`.

Cache
-----

### Titles

The cache stores each file's title in its `FileEntry`. A title is a pure
function of the file's source, so it belongs to layer 1 of
<xref ref="cc-P-g5o100jN"></xref>; `<filetoc>` hydration depends only on layer
1, which keeps propagation finite.

### Dependencies

A `<filetoc>` depends on files, not ids, so the cache tracks its dependents by
path: `Cache::file_dependents` maps the canonicalized absolute path of each
listed file to the set of files whose `<filetoc>`s list it. Like an `IdEntry`
in the `Missing` state, an entry may exist for a path the cache doesn't know,
holding the files waiting on it, and an entry with no dependents is removed.
When a file is committed, its old listings are unlinked and its new ones linked,
the round trip used for cross-references.

A listed file's state, for the purpose of outdating its dependents, is its
presence in the cache, whether it is translatable, and its title. When the
cache adds or removes a file, or a commit changes its title, every file in
`file_dependents` for that path is marked outdated. A rename is a delete
followed by a create, so it outdates the dependents of both paths. The existing
rules for outdated files then apply; in particular, if the dependent is the
project TOC, the cache sends `TocOutdated` to all connections, which updates
each sidebar.

Design decisions
----------------

* **Paths are relative to the containing file.** This matches Markdown links,
  so authors need no new rule; in `toc.md`, the common case, it equals the
  project root.
* **Nesting by two-space indent.** The existing `toc.md` is a nested list
  indented by two spaces; the same shape keeps conversion easy. Forbidding a
  jump of more than one level gives every item a parent.
* **The title is the first `<h1>`.** Every page in this project begins with a
  level-1 heading, and the style guide requires one per source file. Falling
  back to the file name means every listed file gets a usable link.
* **Errors don't remove lines.** An item with an error keeps its place, so a
  single typo doesn't reshape the rest of the TOC.
* **No anchors.** `<xref>` already links to locations within files; a
  `<filetoc>` lists whole files only.
* **Dependencies by path.** A file may have no ids at all, so the existing
  id-keyed `dependents` can't express "this TOC lists that file".

Out of scope
------------

* Section numbering and previous/next/up navigation derived from the TOC (see
  [design.md](../../../docs/design.md)).
* A filesystem TOC which lists all files in the project (option 3 of issue
  #144).
* Globs or directories as entries.
* Editing the list in the Client other than through the source code view.
