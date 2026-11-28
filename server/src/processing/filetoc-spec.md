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

* The element's direct text children, concatenated in order, form a list of
  lines. A line which is empty after trimming ASCII whitespace is skipped; every
  other line names one file. "Previous line" and "first line" below refer to
  non-skipped lines.
* A path is relative to the directory of the file containing the `<filetoc>`,
  exactly as the destination of a Markdown link is. In `toc.md`, this is the
  project root. Paths use `/` as the separator on every platform, and a `\` in
  a path is an error; paths are percent-decoded, matching Markdown link
  destinations, so a path containing a space may be written either literally
  or as `%20`.
* Leading spaces (U+0020) set a line's nesting level: each two spaces is one
  level, and an odd count rounds down. A line may be at most one level deeper
  than the level at which the previous line was placed; the first line must be
  at level 0. A line which is deeper, or whose indent has an odd number of
  spaces, is placed at the lesser of its rounded-down level and the deepest
  level allowed; a line whose indent contains a tab or other whitespace takes
  the previous line's level, or level 0 if it is the first line. Each still
  links to its file, followed by an error message.
* Trailing whitespace on a line is ignored.
* Before percent-decoding, a path may not contain a fragment (`#id`) or a query
  (`?...`); use an `<xref>` to link to a location within a file. A literal `#`
  in a file name is written as `%23`. An absolute path, a URL, or an invalid
  percent escape is also an error.
* A `<filetoc>` allows no attributes; all are silently stripped during
  hydration. In particular, a `<filetoc>` is never a `Target`, so an `id` is
  stripped.
* No child elements or comments are allowed. Any child node other than text is
  moved after the `<filetoc>`'s closing tag, as for a `<fragment>`, so that the
  next save doesn't erase it. A `<filetoc>` nested in another is therefore
  moved out and hydrated on its own.

### Markdown constraints

In Markdown, `<filetoc>` is an HTML block of CommonMark
[type 7](https://spec.commonmark.org/0.31.2/#html-blocks), which ends at the
first blank line. Therefore:

* The opening tag must be alone on its line and cannot interrupt a paragraph:
  precede it with a blank line. Follow the closing tag with a blank line, or the
  following Markdown becomes part of the HTML block.
* The list may not contain a blank line. A blank line ends the HTML block,
  leaving the `<filetoc>` unclosed; the remaining lines are parsed as Markdown,
  and the elements this produces are moved after the `<filetoc>` (see above).
  The `<filetoc>` lists only the lines before the blank line.
* A `<filetoc>` which doesn't start a block ends up inside a paragraph. Since a
  list can't be placed in an element which accepts only phrasing content (a
  `<p>`, a heading, etc.), such a `<filetoc>` renders an inline error message
  instead of its list, records no listings, and is written back to Markdown
  inline, unchanged.

Rendering
---------

The cache hydrates a `<filetoc>` to a nested list of links. Each list item links
to the listed file; the link's content is that file's title. The example below
is schematic: the actual `data-content` value is the encoded text described in
Editing and dehydration, including the newlines after the opening tag and before
the closing tag.

```html
<filetoc contenteditable="false" data-content="(the encoded lines)">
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
* If the file has no `<h1>`, the cleaned `<h1>` contains no non-whitespace
  character (the rule used for an `<xref>`'s optional content), or the file
  isn't translatable (an image, a PDF, etc.), the title is the file's name,
  without its directory.
* The `href` is computed by `relative_url`, as for a cross-reference, then
  percent-encoded (at least `%`, `#`, `?`, and space), since the listed path
  was percent-decoded. A file which lists itself uses its own file name as the
  `href`, since a relative path from a file to itself is empty. A self-listing
  needs no special case for outdating: its title is committed before
  hydration, and a commit never outdates its own file.
* The same file may be listed more than once; each listing produces its own
  link.
* A `<filetoc>` with no lines renders no list, leaving the element empty, since
  TinyMCE removes an empty `<ul>`.
* A `<filetoc>` in a doc block captured by a `<fragment>` in a source file
  renders an error message in place of its list, since its relative links would
  break when the fragment is gathered into another file. This applies only to a
  fragment which isn't itself an error; in particular, every fragment in a
  Markdown document is an error and captures nothing. Such a `<filetoc>` records
  no listings.

### Errors

A line which can't be rendered as a link becomes a list item which contains the
line's path, followed by an error message in a `<span class="cc-error">`, the
same form as a cross-reference's errors. The line still occupies its position
and nesting level, so the rest of the list renders as written. Errors are:

* the path isn't a file in the project: the cache has no entry for it. This
  covers a file which doesn't exist, lies outside the project's root directory,
  or is ignored by the walker, and a directory. The lookup is an exact match
  against the cache's key, so a path whose case differs from the file's is an
  error even on a case-insensitive filesystem. While the walker is still
  populating the cache, listed files may briefly show this error; each resolves
  as the walk adds it, as for a `Missing` id;
* the path contains a fragment, a query, or a `\`, is absolute, is a URL, or
  has an invalid percent escape;
* the line's indentation is invalid (see Syntax); this error is appended to the
  link rather than replacing it.

Outside a project (in a single-file "project"), only the check that the file is
in the project is skipped, since references to other files don't work outside a
project: every other error still applies, and each valid line links to its file
with the file's name as its text, except that a self-listing keeps its own
title.

### Editing and dehydration

A hydrated `<filetoc>` is marked `contenteditable="false"`; its list can't be
edited in the Client. To change it, edit the source in the IDE, or edit the
`<filetoc>` with TinyMCE's source code view.

* During hydration, after non-text children are moved out, the element's
  serialized inner HTML is stored in its `data-content` attribute,
  attribute-encoded as for an `<xref>`. Any previous `data-content` is
  overwritten.
* Dehydration replaces the element's children with `data-content`, parsed as
  HTML as for an `<xref>`, then removes the `data-content` and `contenteditable`
  attributes. If `data-content` is missing -- for example, a `<filetoc>` just
  typed in the source code view -- only its direct text children are kept;
  element children, which hydration generated, are dropped. Edits in
  the source code view therefore change `data-content`, or replace the element
  with an unhydrated `<filetoc>`; edits to the rendered list are discarded.
* Leading and trailing whitespace of the stored text may be trimmed by the
  Client, as for an `<xref>`'s `data-content`; this affects only an indent on
  the first line, which is an error anyway.
* Converting the dehydrated HTML to Markdown, including the word wrapping which
  follows htmd, must reproduce the element as an HTML block: the opening tag,
  the stored lines unchanged and HTML-escaped (including leading spaces) except
  that lines empty after trimming are omitted, then the closing tag, preceded
  and followed by a blank line where it adjoins other content in the same
  container, with each line prefixed by the
  indent or `>` of any enclosing list item or blockquote. htmd today writes
  unknown elements such as this one as inline HTML with collapsed whitespace,
  so this requires a dedicated `filetoc` handler.
* The Server's `AMMONIA_OPTIONS` allowlist must include `filetoc` with its
  `contenteditable` and `data-content` attributes, since all hydrated HTML
  passes through it.
* The Client's TinyMCE configuration must register `filetoc` as a block custom
  element (in `custom_elements`, without the `~` used for the inline `<xref>`)
  and allow `filetoc[contenteditable]` in `extended_valid_elements`, matching
  `xref[contenteditable|ref]`; `data-*` attributes survive without being
  listed. It must also set `whitespace_elements` to TinyMCE's default list
  followed by `filetoc`, so that a `<filetoc>`
  typed in the source code view keeps its newlines and indentation.

Cache
-----

### Titles

The cache stores each file's optional title in its `FileEntry`: absent if the
file has no usable `<h1>` or isn't translatable. A title is a pure function of
the file's source, so it belongs to layer 1 of
<xref ref="cc-P-g5o100jN"></xref>. `<filetoc>` hydration, like `<xref>`
hydration (layer 2), depends only on layer 1, which keeps propagation finite;
since a `<filetoc>` inside a fragment renders only an error, fragment content
(layer 3) never depends on titles.

### Dependencies

A `<filetoc>` depends on files, not ids, so the cache tracks its dependents by
path. Each `FileEntry` stores the paths its `<filetoc>`s list, alongside
`xrefs`. `Cache::file_dependents` maps each listed path to the set of files
which list it. A listed path is joined to the directory of the containing file
and lexically normalized (`.` and `..` resolved, without filesystem access),
since a file which doesn't exist can't be canonicalized; the containing file's
directory is already canonical, as every cache path is. Like an `IdEntry` in
the `Missing` state, an entry may exist for a path the cache doesn't know,
holding the files waiting on it, and an entry with no dependents is removed.
When a file is committed, its old listings are unlinked and its new ones linked,
the round trip used for cross-references.

A listed file's state, for the purpose of outdating its dependents, is its
presence in the cache and its title. When the cache adds or removes a file, or
a commit changes its title, every file in `file_dependents` for that path is
marked outdated. A rename is a delete followed by a create, so it outdates the
dependents of both paths. The existing rules for outdated files then apply; in
particular, if the dependent is the project TOC, the cache sends `TocOutdated`
to all connections, which updates each sidebar.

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
* **No `<filetoc>` in fragments.** Supporting it would require re-hydrating its
  links in the gathering file and would make fragment content depend on titles;
  a TOC inside a gathered code excerpt has no clear use.
* **Errors from the cache only.** Every error is decided by what the cache
  holds, so hydration needs no filesystem access and every result is tracked
  by `file_dependents`.

Out of scope
------------

* Section numbering and previous/next/up navigation derived from the TOC (see
  [design.md](../../../docs/design.md)).
* A filesystem TOC which lists all files in the project (option 3 of issue
  #144).
* Globs or directories as entries.
* Editing the list in the Client other than through the source code view.
