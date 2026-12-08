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

Cache spec
==========

The cache stores the location (file name and ID) and content (inner HTML or
code/doc blocks for fragments) of targets and fragments. Targets are HTML
elements (excluding `<fragment>`s, `<xref>`s, and `<filetoc>`s) with an ID.

The goal of the cache is to support cross-references, gather elements, and
filetocs, and to assist in ensuring that all IDs are unique within a project.
This means that cross-references, gather elements, and filetocs persist across
moving or renaming files, since the IDs will be found in the cache.

Non-project files support a subset of this functionality: the "project" consists
only of the current file. Only targets, gather elements, cross-references,
fragments, and filetocs to items within the file work as expected; references
to other files do not.

The cache reflects data read directly from disk/IDE; content edited in the
Client does not update the cache until it's written to disk/IDE, at which point
the cache must re-process the file. Since the Client is designed around an
autosave principle which updates disk/IDE regularly, there's little gap between
the two.

The cache hydrates data to the Client; the dehydration routes are responsible
for removing all cache hydration artifacts.

<h2 id="cc-HZyE2Bv-eI">Cross-references</h2>

An `<xref ref="id">optional<br>content</xref>` is a cross-reference to a
`Target` or a gather element whose id is `ref`. The cache hydrates it to a link
to that target; the link's content is the optional content if provided, or the
target's inner HTML otherwise: `<xref ref="id" contenteditable="false"
data-content="optional&amp;lt;br&amp;gt;content"><a
href="../path/to/page#id">optional<br>content</a></xref>`. This hydrated form is
only present in the Client. Since the value of `data-content` is itself
attribute-encoded (see below), its serialized form is encoded twice.

Details:

* This element allows no attribute except for `ref`; all other attributes are
  silently stripped during hydration. In particular, an `<xref>` is never a
  `Target`, so an `id` attribute is stripped. While hydration temporarily adds
  the `data-content` and `contenteditable` attributes, dehydration removes them.

* The `<xref>` is marked `contenteditable="false"`; the optional content cannot
  be edited in the Client.

* The optional content is the
  [permitted content for an `<a>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#technical_summary);
  this content is <xref ref="cc-2dkkF9YJnL">cleaned</xref> during hydration to
  ensure compliance, except as noted below for block-level content in a
  paragraph. Cleaning strips `id` and `data-gather` attributes, removes
  `<fragment>` and `<filetoc>` elements, and unwraps nested `<xref>`, so the
  optional content never defines a target, gather element, cross-reference,
  auto-assigned `id`, fragment, or filetoc. The cleaned content is then
  hydrated to support math.

  * If the cleaned content, when serialized as HTML, contains at least one
    non-[whitespace](https://developer.mozilla.org/en-US/docs/Glossary/Whitespace#in_html)
    character, this content becomes the generated link content. This allows
    visually empty content (for example, an empty `<span>`), but avoids defining
    which HTML nodes count as non-empty. However, TinyMCE removes empty content
    (such as an empty `<span>`), which causes constant re-translation messages,
    an unfortunate cost for this design simplicity.

  * Otherwise, the inner HTML from the target or gather element is used instead;
    for gather elements, the gathered code/doc blocks are not used.
* Note that cleaning can't correct block-level content in a paragraph, since the
  HTML parser acts first. For example, `See <xref
  ref="id"><div>text</div></xref> more.` parses as an `<xref>` with no optional
  content, followed by a `<div>` and the text `more.`.

* The optional content as parsed, but before hydration and cleaning, is always
  stored (even when an error is produced) in the `data-content` attribute of the
  `<xref>`, then restored during dehydration. Dehydration doesn't descend into
  the restored content, which was not hydrated when saved.

  * Any previous `data-content` value is overwritten during hydration, then
    removed during dehydration.
  * If `data-content` is missing during dehydration, the `<xref>` optional
    content is empty.
  * The value for `data-content` is attribute-encoded to avoid removal by
    TinyMCE's sanitizer.
  * Leading and trailing whitespace may be trimmed: when TinyMCE loads the
    content, its XSS attribute sanitizer calls DOMPurify, which trims. The
    Server preserves this whitespace.
* When no optional content is provided, the link's content is the target's inner
  HTML, which is always taken before cache hydration, to prevent circular
  dependencies (see also <xref ref="cc-P-g5o100jN"></xref>):

  ```html
  <!-- file a -->
  <h1 id="a">See <xref ref="b"></xref></h1>
  <!-- file b -->
  <h1 id="b">See <xref ref="a"></xref></h1>
  ```

  Including cache hydration would cause the inner HTML to be updated each time
  the file is processed, outdating the other file. Math hydration depends on
  nothing in the cache, so the inner HTML is hydrated like optional content each
  time it's rendered, both here and in fragment backlinks (see
  <xref ref="cc-gKXTXIZnFm"></xref>).

* If the `ref` attribute is missing, the `id` referred to isn't found, refers to
  a duplicate id or a fragment, or is an invalid CSS identifier, the content is
  instead an appropriate error message, replacing the displayed optional content
  or the target's inner HTML.

  * Cross-references to fragments are not allowed. Without optional content this
    would create a circular dependency (see <xref ref="cc-P-g5o100jN"></xref>);
    with it, there is none, but a single rule is simpler.

<h3
  data-gather="cc-49851a1jdJ cc-BHC6fJQ8bU cc-MwcxCRjY8b cc-FqIILGgnfo"
  id="cc-oRzUk5hMXK"
>Implementation of Cross-references</h3>

<h2 id="cc-gKXTXIZnFm">Fragments and gather elements</h2>

A gather element such as `<h3 id="bar" data-gather="id1 id2...">Bazzy
things</h3>` is a `Target` with the `data-gather` attribute. It becomes a list
of the content of fragments it refers to after hydration by the cache. An
example fragment tag, after cache hydration: `<fragment id="id1"
contenteditable="false">See <a href="path/to/gather#bar">Bazzy things</a>, <a
href="path/to/another/gather#zap">Zappy things</a></fragment>`. A fragment's
content by default includes the content of the current doc block and the content
of the following code/doc block; fragments are not allowed in Markdown documents
(in this case, the fragment content consists of an error message). Fragments may
include the `following` attribute to enclose a specific number of the following
code/doc blocks; for example, `<fragment id="bar" following="3"></fragment>`
includes the current doc block along with the next 3 code/doc blocks;
`following` must be a whole number.

Details:

* Fragment content may not include a gather element; in this case, the list in
  each gather element which includes this fragment shows an error message
  instead.
* Fragments do support indirection: gather element A includes content from
  fragment B, which contains a cross-reference to target C. Changes to target C
  make B and A outdated.
* If a gather element refers to an `id` that is a `Target`, not a `Fragment`,
  the resulting output for this in the list of fragments is an error message.
* If a gather element refers to an `id` that wasn't found or is a duplicate, its
  content will be replaced by an error message.
* Fragments store an HTML rendering of the code and doc blocks they contain,
  excluding the content produced by hydrating the `<fragment>` tags, to avoid
  duplication and circular dependencies. Cross-references in this rendering are
  hydrated in the fragment's file, so their links lead from there; a gather
  element re-hydrates each which hydrated to a link so that it leads from the
  gather element's file instead; likewise for each `<filetoc>` which hydrated to
  a list (see <xref ref="cc-EjfXYS7lnm"></xref>). An error message reads the
  same anywhere, so it's kept as is. See layer 4 under <xref
  ref="cc-P-g5o100jN"></xref>: this exclusion is what keeps a gather element and
  the fragments it lists from outdating each other forever. The HTML rendering
  of a fragment reproduces the layout of the source it came from: each doc block
  includes its indent, each line of a code block or the first line of a doc
  block is preceded by that line's number, and the two are aligned -- a doc
  block and a line of code indented equally in the source begin in the same
  column, with the line numbers in a gutter of their own to the left of both.
* The backlinks a `<fragment>` hydrates to are derived from the gather elements
  which list it: for each such element, its containing file, its `id`, and its
  inner HTML (the link text). A fragment's rendered output therefore depends on
  the gather elements which reference it -- the reverse of the direction in
  which references are written; see <xref ref="cc-P-g5o100jN"></xref>.
* No content is allowed in a `<fragment>`. Any content placed here is moved
  after the fragment's closing tag. Otherwise, the next save would erase it;
  this avoids data loss when a user first creates a fragment tag, but hasn't
  closed it.
* A `<fragment following="0">` is valid; it contains only the current doc block.
* The `following` attribute is clamped if it would exceed the number of code/doc
  blocks in the document.
* If the `following` value cannot be parsed to a whole number, an error message
  replaces the fragment content.
* A gather element, as a type of `Target`, requires an `id`. A `data-gather`
  attribute on an element without an `id` produces an error message which
  requests the missing `id`.
* Likewise, a fragment requires an id, producing an error message when the `id`
  is missing.
* All ids must be valid
  [CSS identifiers](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/ident)
  per
  [MDN recommendations](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/id).
  Invalid ids produce error messages in the hydrated tag content.

Example hydration of the gather tag `<h3 id="bar" data-gather="id1 id2...">Bazzy
things</h3>`:

```html
<h3 class="cc-gather" id="bar" data-gather="id1 id2...">Bazzy things</h3>
<div class="cc-gather-items" contenteditable="false">
  <p class="cc-gather-item-link">
    From <a href="link/to/first/tag#id1">Path to file</a>:
  </p>
  (first item content) ...
  <p class="cc-gather-item-link">
    From <a href="link/to/last/tag#idn">Path to file</a>:
  </p>
  (last item content)
</div>
```

<h3 data-gather="cc-St8Bme4paE" id="cc-sOVPXHcva8">
  Implementation of Fragments and gather elements
</h3>

<h2 id="cc-EjfXYS7lnm">Filetocs</h2>

A `<filetoc ref="id"></filetoc>` is a table of contents for a heading: like
`<xref ref="id">`, it links to the heading whose id is `ref`, and it also lists
every heading nested under it in the file which defines it. For example,
a project's `toc.md` can hold one `<filetoc>` per page, each naming that page's
`<h1>`; the headings of each page then appear beneath it without being copied
by hand, and stay current as the page changes.

Given this Markdown source, in any file of the project:

```markdown
# User guide {#guide}
## Installing {#install}
### On Windows
## Using $x^2$ {#use}
# Reference {#ref}
```

`<filetoc ref="guide"></filetoc>` hydrates to:

```html
<filetoc ref="guide" contenteditable="false">
  <ul>
    <li><a href="path/to/page#guide">User guide</a>
      <ul>
        <li><a href="path/to/page#install">Installing</a>
          <ul><li>On Windows</li></ul>
        </li>
        <li><a href="path/to/page#use">Using <span class="math math-inline
          mceNonEditable" contenteditable="false">\(x^2\)</span></a></li>
      </ul>
    </li>
  </ul>
</filetoc>
```

This hydrated form is only present in the Client; dehydration restores the
empty `<filetoc>` with its `ref`, if any.

### The outline

* A heading is an `<h1>`-`<h6>` element in the file's HTML before cache
  hydration, at any depth -- including inside a list, a `<blockquote>`, or a
  `<details>` -- in document order. In a source file, this order runs through
  all doc blocks. Content the cache generates is not searched: the
  fact-collection walk skips gather lists and `<xref>` content, and a
  `<filetoc>` is empty when the walk reaches it, since its content is moved out
  first.
* The outline of a heading of level $n$ is the heading itself followed by each
  later heading, up to but not including the next heading whose level is $n$ or
  less, or the end of the file. Every heading counts toward this bound,
  including one without an id.
* Each later heading in the outline is nested under the nearest preceding
  heading of the outline with a lower level. Skipped levels therefore don't
  create empty list items: an `<h4>` directly after an `<h2>` is a child of the
  `<h2>`.
* Every heading in the outline produces one list item. Its content is the
  heading's inner HTML, captured when the fact-collection walk visits the
  heading, before any hydration (as for `TargetFact::inner_html`), <xref
  ref="cc-2dkkF9YJnL">cleaned</xref> as a `Target`'s inner HTML, then hydrated
  for math. If the heading is a `Target`, this content is a link to it, whose
  `href` is the one an `<xref>` in the file holding the `<filetoc>` would use
  (`#id` when that file defines the heading). A heading without an id is listed
  as plain text, since there's nothing to link to; adding an id (`{#id}` in
  Markdown, or `id="*"`) makes it a link. A heading whose id is a duplicate or
  an invalid CSS identifier is listed as plain text followed by the
  corresponding error message; a heading whose id was auto-assigned when its own
  file was last translated is plain text until that file is written and re-read
  (see `Auto-assignment of ids`).
* A heading which is also a gather element is one entry; its content is the
  heading's inner HTML, not its gathered list.
* If the cleaned inner HTML, serialized, contains no non-whitespace character
  (the test used for an `<xref>`'s optional content), the entry shows the
  heading's id, or an error message if it has none, so that no entry is
  invisible.

### Details

* This element allows no attribute except for `ref`; all others are silently
  stripped during hydration. A `<filetoc>` is never a `Target`, so an `id` is
  stripped. Hydration adds `contenteditable="false"`; dehydration removes it.
* No content is allowed in a `<filetoc>`. As with a `<fragment>`, any content is
  moved after the closing tag during hydration, so that the next save doesn't
  erase it; dehydration then empties the element.
* If `ref` is missing or empty, isn't a valid CSS identifier, isn't found, is a
  duplicate, names a fragment, or names a `Target` which isn't a heading, the
  `<filetoc>` contains only an error message. Dehydration still restores
  `<filetoc ref="id"></filetoc>`.
* A `<filetoc>` may appear in a file which its own outline lists, including
  under the heading it names. This needs no special case: the outline is read
  from the cache after this file's facts are committed, and a commit never
  outdates its own file.
* Several `<filetoc>`s may name the same heading; each hydrates independently.
* In a non-project file, only headings in the current file are found, as for
  `<xref>`.

### Block placement

A `<filetoc>` hydrates to a list, which HTML doesn't allow inside a paragraph:
when the Client parses `<p><filetoc><ul>`, the `<ul>` closes the `<p>` and lands
outside the `<filetoc>`, and the next save would write the generated list back
to the source. However, CommonMark treats a line holding only `<filetoc
ref="id"></filetoc>` as inline HTML (an HTML block of [type
7](https://spec.commonmark.org/0.31.2/#html-blocks) must start with a complete
open or closing tag followed only by whitespace on its line), so a `<filetoc>`
written on its own line in Markdown arrives inside a `<p>`. Therefore:

* If a `<p>` without attributes holds one or more `<filetoc>`s and only
  whitespace text besides (a comment or a `<br>` counts as other content) --
  for example, several `<filetoc>` lines with no blank line between them --
  hydration changes it to a
  `<div class="cc-filetoc-paragraph" contenteditable="false">` with the same
  children, and dehydration changes that `<div>` back to a `<p>` without
  attributes. This doesn't apply within an `<xref>`'s optional content, which
  the fact-collection walk skips. As with the `cc-gather-items` `<div>`, the
  element itself records what to undo, so the HTML round-trips exactly. Word
  wrapping on save may still join several `<filetoc>`s of one paragraph onto
  shared lines; to keep one per line, write each as its own paragraph, with a
  blank line between them.
* After that, a `<filetoc>` renders a list only if none of its ancestors accepts
  only [phrasing
  content](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Content_categories#phrasing_content):
  a `<p>`, a heading, a `<pre>`, or any element in that list, including those
  with a transparent content model such as `<a>`. Only a `<p>` or a nested `<a>`
  actually breaks when the Client re-parses the HTML, but a list in any of these
  is invalid HTML which TinyMCE may restructure. Otherwise, it contains an error
  message instead of a list; it is still a dependent of `ref`.
* A `<filetoc>` in a tight list item, as in `* <filetoc ref="id"></filetoc>`,
  has the `<li>` as its parent and renders a list. This nests the generated list
  under the item's bullet, so a `toc.md` should place `<filetoc>`s in paragraphs
  instead.
* TinyMCE must keep a `<filetoc>` where the Server placed it. A Client test must
  confirm this for a `<filetoc>` which renders a list (in a
  `cc-filetoc-paragraph` `<div>`, in a tight `<li>`) and for one in an error
  state inside a `<p>` and inside inline markup. If TinyMCE splits a parent or
  moves the list out, use its `valid_children` option to allow `filetoc` in
  those parents and `ul` in `filetoc`, rather than declaring `filetoc` inline,
  which would make the list itself invalid.

### Cache

* Each `Target` stores, as layer-1 data, `Target::heading`: none if it isn't a
  heading; otherwise its level (1-6) and its outline, which lists, for each
  later heading in the outline, its level, its `id` attribute as written (none
  if it is missing or empty, or was auto-assigned in this pass, matching the
  fact-collection walk), and its cleaned inner HTML. Like `Target::inner_html`,
  this is a pure function of the source. Since `commit_file` keeps only the
  first definition of an id duplicated within a file, only that heading's
  outline is stored; a `<filetoc>` naming a duplicate id is an error anyway.
* `Target::heading` joins the state checked for differences (see <xref
  ref="cc-P-g5o100jN"></xref>). So inserting, removing, retitling, or
  re-leveling any heading in the outline -- including one without an id, which
  the cache otherwise doesn't track -- or turning the heading into another
  element outdates every file which depends on the `ref` heading.
* A file containing `<filetoc ref="id">` is a dependent of `id`, in
  `IdEntry::dependents`, exactly as for an `<xref ref="id">`. Since one set
  serves both, a heading edit also re-renders each file with an `<xref>` to any
  enclosing heading, though its link didn't change; this is accepted for
  simplicity, as a cross-reference with optional content already is.
* `<filetoc>` hydration reads layer 1 (the `ref` heading's level, inner HTML,
  and outline) and, to decide whether each listed id is a link or a duplicate,
  that id's current `IdState`; whether an id is invalid depends on the id alone.
  Both are determined by commits alone, never by hydration, so the layering
  argument still holds. A listed id can become, or stop being, a duplicate
  without any change to the outline, so the file is also a dependent of each id
  its `<filetoc>`s list: `FileFacts` keeps `<filetoc>` refs apart from `<xref>`
  refs, and `commit_file`, after storing the new definitions, links the file to
  each `ref` and to every id in that heading's current outline. `FileEntry`
  remembers these refs and listed ids, since the outline they came from may
  change before the next commit, which unlinks them. When the outline changes,
  the `ref` heading's difference outdates this file, whose next commit links the
  new listed ids.
* In a fragment's content, a `<filetoc>`, like an `<xref>`, is hydrated in the
  fragment's file; a gather element re-hydrates each one which hydrated to a
  list, so that its links lead from the gathering file, leaving error messages
  as they are. This adds no dependency: the fragment's content holds the list as
  rendered, so any change to the outline or to a listed id's state changes that
  content, which outdates the gathering file.

### Where to make changes

* `processing.rs`:
  * `hydrating_walk_node`: test for `<filetoc>` before the id check, as for
    `<xref>`, so that its `id` never makes it a target; record its `ref` in
    `FileFacts` apart from `<xref>` refs and keep its node for patching. Collect
    every heading, with or without an id, in a flat list of its level, its id,
    and its cleaned inner HTML, recorded when the walk visits it (as
    `TargetFact::inner_html` is, before its math is hydrated), noting the
    `TargetFact` each heading with an id produced. After the walk and before
    `commit_file`, `hydrate_dom` builds each of those facts' outlines from that
    list, since the walk reaches a heading before the headings which follow it.
  * `hydrate_dom`: hoist a `<filetoc>`'s content (extending
    `hoist_fragment_content`), then convert `<p>`s holding only `<filetoc>`s,
    both before the walk; patch each `<filetoc>` after the commit, next to
    `hydrate_source_xref`.
  * `assign_auto_ids`: skip a `<filetoc>`, as for an `<xref>`, since its `id` is
    stripped.
  * `hydrate_xrefs_within`, called by `hydrate_gathers`: re-hydrate each
    `<filetoc>` in gathered content whose child is a `<ul>`, which marks a
    rendered list.
  * `dehydrating_walk_node`: remove `contenteditable`, empty the element, and
    change each `cc-filetoc-paragraph` `<div>` back to a `<p>`.
  * `remove_tinymce_data`: add `filetoc` to the elements which keep
    `contenteditable`. `compare_html` in `translation.rs` passes the Client's
    HTML through it; otherwise the two copies never match and every save is
    re-translated.
  * `AMMONIA_OPTIONS`: allow `filetoc` with `ref` and `contenteditable`, and the
    `cc-filetoc-paragraph` class on `div`; without these, `minify` removes the
    tag and the marker class before the Client sees them.
    `CLEAN_LINK_CONTENT_HTML` removes `<filetoc>` along with its contents, so
    that labels never hold a list; `CLEAN_FRAGMENT_HTML` keeps it, with `ref`
    and `contenteditable`, as it does an `<xref>`.
* `cache.rs`: add `heading` to `Target` and `TargetFact`, and to the comparison
  in `commit_file` which decides whether a target changed. Add the `<filetoc>`
  refs to `FileFacts` and the linked listed ids to `FileEntry`; `commit_file`
  links and unlinks both, as described under Cache.
* `processing/tests.rs`: test hydration, dehydration, and the Markdown text
  round trip of each block placement case. `cache.rs` tests: outdating by each
  kind of outline change, and by a listed id becoming or ceasing to be a
  duplicate.
* `client/src/tinymce-config.mts`: add `filetoc[contenteditable|ref]` to
  `extended_valid_elements`, and `filetoc` -- without the `~` which marks `xref`
  as inline -- to `custom_elements`.

### Design choices

* Headings without ids are plain text; the cache doesn't give them ids. It
  never modifies user content unasked (see `Missing and duplicate ids`), and an
  id it invented would change with each translation until written back, as
  `id="*"` shows. An author who wants a link adds `{#id}` or `id="*"`.
* The named heading is the first entry. In the `toc.md` use case it is the only
  link to the page itself, and a `<filetoc>` naming a heading with no
  subheadings would otherwise render an empty list.
* There's no depth limit: `ref` is the only attribute. Naming a deeper heading
  already narrows the outline, and a `depth` attribute could be added later
  without changing this design, since all other attributes are stripped now.

Search (future work)
--------------------

The cache will support searching the (cleaned) inner HTML of all `Target`s and
gather elements; search will not include `Fragment` content.

Auto-assignment of ids
----------------------

If `id="*"` on either a fragment, target, or gather element, the cache replaces
this with a random autogenerated `id` placed in the resulting HTML content, but
this new `id` is not yet recorded in the cache. It enters the cache only when
source containing it is next translated: the Server translates each edit the
Client saves back to the Client, to check for changes, which commits the edit;
otherwise, the consumer reads the file once it's written to disk. This helps
avoid cases where the cache and file content become unsynchronized: if the `id`
is placed in the cache before the write and the write fails, or if the file is
never written (it was being scanned, but not actively edited, so the file
content wasn't written back).

TODO: an `id="*"` typed in the IDE reaches the source only when the Client sends
back the HTML containing its replacement, which it does only once the user edits
in the Client; until then, each translation of the IDE's text assigns a
different id. Resolve this by sending the replacement to the IDE when a
translation assigns ids.

The autogenerated id must be a valid
[CSS identifier](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/ident).
Autogenerated ids must be checked to make sure they don't collide with an
existing id.

<h2 id="cc-P-g5o100jN">Cache design</h2>

The cache is a single plain-data structure, shared as an `Arc<Mutex<Cache>>`;
all consistency comes from that one lock, so no per-item locking (and therefore
no lock ordering) is needed. Items refer to each other by key -- files by path,
targets and fragments by id -- rather than by `Arc`/`Weak` pointers. This keeps
the structure acyclic, `Send`, and (in the future) serializable, and avoids
garbage-collecting stale weak references. Note that the watcher, consumer tx
channel, and connections struct cache members aren't serializable, but can be
re-created after deserialization.

Cached state always converges by design. Each layer depends only on
lower-numbered layers:

1. `Target::inner_html` (including a gather element's), `Target::gather_ids`,
   and `Target::heading` are pure functions of the source (pre-hydration) --
   they depend on nothing.
2. `<xref>` hydration depends on layer 1 and its optional content only;
   `<filetoc>` hydration depends on layer 1 and on the `IdState` of each id it
   lists, which commits alone determine (see
   <xref ref="cc-EjfXYS7lnm"></xref>).
3. `Fragment::content` depends on the source plus layer 2.
4. `<fragment>` backlink hydration depends on layer 1 only: it renders, for each
   gather element which lists this fragment, that element's containing file,
   `id`, and inner HTML. Critically, this output is *excluded* from
   `Fragment::content` (layer 3); were it included, a gather element and each
   fragment it lists would outdate one another forever.
5. Gather-list hydration depends on layers 1 and 3. It also re-hydrates each
   `<xref>` within a fragment's content (layer 2) which hydrated to a link, and
   each `<filetoc>` which hydrated to a list, so that it links from the
   gathering file. That needs no dependency of its own:
   everything about a target which this reads is embedded in the fragment's
   content, so any change to it also changes that content, which outdates the
   gathering file.

Only layers 1 and 3 are cached, and layer 3 depends only on layer 1 through
layer 2. So a change travels at most two steps (C → B → A), which matches the
indirection example, ensuring that propagation terminates.

Supporting cross-references, fragments, and gather elements requires the cache
to track dependents of an id, so that files containing these dependencies can be
marked `Outdated` (see below); these are sent to the `Cache::consumer_tx`
channel for processing. Dependencies are tracked at file granularity, on the id
rather than on the item defining it: `IdEntry::dependents` is the set of files
whose rendered output depends on this id, by any means -- an `<xref ref="id">`,
a `<filetoc>` naming it or listing it, or a `data-gather` list naming it. One
uniform set suffices in all three `IdState`s because the typical action taken on
a dependent is marking this file outdated (fragments also use their dependents
to generate "See x" links).

Updating dependencies requires a definition of what constitutes a difference
which would trigger outdating dependencies. The state which is checked for
differences is:

* Target/gather element: type (a target/gather element), path of the containing
  file, id, IdState, inner HTML, and heading data (see
  <xref ref="cc-EjfXYS7lnm"></xref>). (A cross-reference with optional content
  doesn't depend on the target's inner HTML; it is nonetheless outdated when
  that HTML changes, for simplicity.)
* Fragment: type (a fragment), path of the containing file, id, IdState, and
  content.

A gather element's `gather_ids` are absent from this list because no dependent
reads them: a cross-reference to a gather element renders only its inner HTML.
The fragments a gather element lists do depend on them, through the reverse edge
described below.

This also makes indirection (gather A includes fragment B, whose content
cross-references target C) work without extra machinery: a change to C outdates
B's file; reprocessing B's file changes B's content, which outdates A's file.

Updating the cache is a multi-phase process; see
<xref ref="cc-HfGbqqRaWs"></xref>. One output from this process (see
<xref ref="cc-MtbstS0OHd"></xref>) is a list of outdated files. For each
outdated file, mark its status as `Outdated` (see
<xref ref="cc-MxbstS0OHd"></xref>) then:

1. If the outdated file is the project TOC, then send `TocOutdated` to all
   connections.
2. If the outdated file is the current file for one or more connections, then
   send `CurrentFileOutdated` to those connections.
3. If neither 1 or 2 is true, the `Rescan(file)` message is sent to itself via
   the consumer TX channel for later processing.

### Gather elements: the reverse edge

`dependents` alone is not enough for gather elements, because the reference runs
in both directions: a gather element renders the *content* of each fragment it
lists, and each of those fragments renders a *backlink* to the gather element
(see layer 4 above). The set of gather elements referencing a fragment is
therefore not merely bookkeeping -- it is observable output in the fragment's
own file.

This is why changes to the outgoing references of gather elements cannot be
determined by the unlink-all/relink-all round trip used for cross-references
(see `commit_file`): that round trip destroys the very information a diff would
need. `commit_file` instead diffs `Target::gather_ids` explicitly, and applies
this rule:

> When a gather element `G` is committed, outdate the file defining each id in
> the symmetric difference of `G`'s old and new `gather_ids`; if `G`'s inner
> HTML also changed, outdate the file defining each id in the union instead,
> since the backlink text those fragments render comes from it.

A gather element moving to a different file needs no special case: the old
file's commit sees the element deleted (new `gather_ids` empty) and the new
file's commit sees it added, so both ends of the move outdate the fragments.

Propagation terminates here for the reason given under layer 4: rebuilding a
fragment's file updates its backlinks, but backlinks are excluded from
`Fragment::content`, so nothing further is outdated.

### Missing and duplicate ids

An id referenced before (or without) being defined has an `IdEntry` whose state
is `IdState::Missing`; `dependents` holds the files waiting on it. When the id
later appears, the state transition marks those files outdated, and they simply
remain dependents; when a defined id disappears, the state returns to `Missing`
and the dependents are again waiters. An `IdEntry` which is `Missing` with no
dependents carries no information and is removed.

Duplicate ids are never renamed (file timestamps can't reliably identify the
original, and renaming would silently modify user content). Instead, duplicates
are reported as errors to the user.

### Misc

All file names (stored as `PathBuf`) must be canonicalized absolute paths.

<h4 id="cc-2dkkF9YJnL">HTML cleaning</h4>

HTML stored as cross-reference optional content, `Target` inner HTML, or as
`Fragment` content requires cleaning:

* To avoid duplicate IDs, all `id` attributes are stripped.
* Note that images, URLs, etc. may not work if the referring path in their new
  location isn't valid; these simply aren't supported.
* Cross-reference optional content and `Target` inner HTML must allow only the
  [permitted content for an `<a>` element](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#technical_summary).
  In particular, it strips `<fragment>`s and `<filetoc>`s and unwraps
  `<xref>`s, replacing them with cleaned optional content.
* `Fragment` content must preserve the `data-content` attribute of each
  `<xref>`, since a gather element re-hydrates the `<xref>` from it so that its
  link leads from the gather element's file.
* `Fragment` content must preserve each `<filetoc>` and its `ref`, for the same
  reason.

<h5 data-gather="cc-3oEQyySkFc" id="cc-fSybbvuqQB">
  Implementation of HTML cleaning
</h5>

Cache population and maintenance
--------------------------------

The cache must contain information about all renderable files in the project.
The following design employs a file watcher to update the cache when files
change, and a file walker to populate the cache initially and responds to
directory changes.

The `AppState` structure keeps an LRU map of project path -> cache (note that
the cache includes a watcher and walker). Adding/removing connections resizes
the LRU size to (connections \* `LRU_ENTRIES_PER_CONNECTION`) + 1; however, the
cache for all current connections may not be dropped during an LRU eviction.
This LRU-based approach seeks to balance cache memory consumption with the time
required to load the cache for an uncached project.

The cache fully supports multiple connections to the same project. It does not
walk symlinks, since these could lead to two cache entries for the same file.
There's no explicit support for nested projects.

The cache initially registers a watcher with the provided project path and a
consumer thread which receives results from the walker, along with a message
channel connecting them.

### Watcher/walker

The watcher/walker thread monitors the root directory of the project and all
children for changes using the
[notify-debouncer-full](https://docs.rs/notify-debouncer-full/latest/notify_debouncer_full/)
crate. At startup:

1. It registers the watcher, to ensure that any changes during the walk are
   still reported.
   * The watcher sends file names of files that were created, modified, or
     deleted and the path of created or deleted directories to the walker
     encoded as `WatcherPathState`s via the walker channel; renames are treated
     as a delete of the `from` path followed by a create of the `to` path.
   * If the watcher encounters lost events (`EventKind::Other` with
     `Flag::Rescan`), it requests a re-walk of the entire project.
2. Even if the watcher fails, it then runs a filesystem walker loop rooted at
   the project path, initially sending it the root directory to walk and
   providing it the consumer channel and a second walker channel.

A closed channel signals the watcher/walker thread to exit. Note that this
approach means extraneous watcher events from ignored directories, such as
`.git`, and additional use of OS resources such as inotify watches.

#### Walker

The walker is based on the [ignore](https://docs.rs/ignore/latest/ignore/)
crate, allowing users to exclude files from the project. After the initial
traverse of the project, it keeps an
[IncrementalIgnore](https://docs.rs/ignore/latest/ignore/struct.IncrementalIgnore.html)
for checking files in the `WatcherPathState`s received from the watcher.

* If the path is a deleted file or directory and is not ignored by the walker,
  it's sent directly to the consumer thread.
* If the path refers to any of the walker's ignore files (per the
  [ignore docs](https://docs.rs/ignore/latest/ignore/struct.WalkBuilder.html),
  this is `.gitignore`, `.git/info/exclude`, and `.ignore`):
  * The walker and incremental ignores are reloaded.
  * For `.gitignore` and `.ignore`, the path containing this file is re-walked;
    for `.git/info/exclude`, the entire tree is re-walked. For simplicity, this
    occurs even outside a Git repository, or in subrepos, etc. TODO: also have
    the watcher monitor global ignore files.
* If the path is a file and is not ignored by the walker, it's sent to the
  consumer thread.
* If the path is a directory, it's walked; any files found are sent to the
  consumer thread.

Before performing a walk, the walker sends a `WalkStarted` to the consumer
thread via the `Cache::consumer_tx` channel; when the walk is completed, it
sends a `WalkFinished`.

After processing a path, the walker then loops to wait for the next path. The
thread ends when either channel is closed (indicating the cache was dropped). It
ignores any errors produced during the walk, assuming that files it can't walk
aren't usable by the IDE.

### Consumer

A consumer reads paths from the receiver paired to the `Cache::consumer_tx`
channel. It holds a weak reference to the cache, and exits when this channel is
closed or the weak reference can't be upgraded. It is implemented as a thread.

The consumer decides whether a file changed by its stamp, as Git's index does: a
snapshot of the file's length and modification time (plus its change time and
inode on Unix), taken before its content was read. A stamp taken within a few
seconds of the file's last write never matches, since a later write in the same
timestamp tick could leave this metadata unchanged (Git's "racy clean" problem).

* If the file exists and doesn't match its cached stamp or if the file's status
  is `Outdated`:

  * If the file is the TOC and doesn't match its cached stamp, send `TocChanged`
    to all connections once the processing below is done, even if it ignores the
    file: each connection's sidebar renders the TOC from the text it last
    loaded, which it must therefore re-load (see `Connections` below).

  * If the file is the current file for any of the cache's connections, ignore
    it. This is handled by the standard IDE to Client translation mechanism.

  * If not translatable, the file is still added to the cache, to prevent
    reprocessing if the directory is re-walked.

  * If translatable, it translates the file to the CodeChatForWeb format in
    order to update the cache for that file. If the `SaveOnScan` option is
    enabled, it then translates the file back to source code and writes the
    result if there are any changes, updating the file's stamp in the cache
    after the write. This costs additional CPU time and produces watcher events
    and may rewrite files open in the IDE, motivating the choice of a
    user-selected option.
* If the path doesn't exist, search the cache for it; if found, remove it.
  Otherwise, assume the path was a directory. Search the cache for all files in
  this directory, removing them.

* A `Rescan(file)` asks the consumer to bring a file the cache already has up to
  date: one a commit outdated, or a connection's current file once no connection
  shows it, since the consumer ignores current files. Unlike a path from the
  walker, a `Rescan` hasn't passed the walker's ignore rules. It's therefore
  skipped if the cache has since forgotten the file (a walk may have found it
  newly ignored, for example), and it doesn't keep a walk in progress from
  forgetting the file.

* If this is a `WalkStarted`, put all files in the cache which this directory
  contains in a set. Remove files produced by the walk from this set. After
  `WalkFinished`, remove any files remaining in the set from the cache, since
  these no longer exist.

Neither kind of removal applies to a file a connection shows -- its current
file, or the TOC -- since the connection's IDE may still hold the file's text.
Instead, each connection whose current file it is re-translates it, and, if it's
the TOC, every connection re-loads it.

The cache doesn't record images or multimedia files referenced by a source file
as dependencies, requiring the user to manually refresh the page when these
files change.

### Connections

Every connection in a project also shows the project's TOC in its Client's
sidebar, so whenever a commit marks the TOC outdated, the cache sends
`TocOutdated` to every connection in the project. The connection re-renders the
TOC from the text its sidebar last loaded -- from the IDE if the IDE has the TOC
open, otherwise from disk -- then, if the rendering changed, sends the new HTML
to the Client in an `UpdateToc` message. The Client replaces the contents of its
sidebar in place, which preserves the sidebar's scroll position along with the
listener its page attached to intercept clicks on the TOC's links; reloading the
sidebar would discard both.

Committing the TOC itself doesn't outdate the TOC, since a commit never outdates
its own file. This matters because each sidebar load translates, and therefore
commits, the TOC: were that commit to outdate the TOC, each refresh would
trigger another. Instead, edits to the TOC reach the sidebar in other ways:

* When a connection's current file is the TOC, the connection refreshes its
  sidebar after each edit to the TOC, whether made in the IDE or the Client.
* When the TOC changes on disk, the consumer sends `TocChanged` to every
  connection in the project. Since the TOC's text then differs from the text the
  sidebar last loaded, this prompts the connection to fetch the TOC's new text
  from its IDE (with a `LoadFile`), falling back to disk, before re-rendering
  it.

### Shutdown

Overall shutdown sequence:

1. The LRU map drops a `Cache` and the upgraded Weak reference by the consumer
   thread is dropped.
2. The `Cache` drops the `_watcher` and the `consumer_tx` channel.
3. When dropped, the `_watcher` closes its channel to the walker, stops the
   watcher, drops its `consumer_tx` channel, and exits.
4. The consumer thread exits when either its consumer rx channel closes or the
   weak pointer fails to upgrade.

<h2 id="cc-srNQxJ2znz">Links in hydrated content</h2>

Some content, such as math, cross-references, fragments, gather lists, and
filetocs (see <xref ref="cc-HZyE2Bv-eI"></xref>,
<xref ref="cc-gKXTXIZnFm"></xref>, and <xref ref="cc-EjfXYS7lnm"></xref>), sits
inside an element marked `contenteditable=false`. TinyMCE's link plugin offers
no context menu items for non-editable content, so a right click (mouse) or long
press (touch) on one of these links is ignored. Therefore, when the user
performs either of these actions, the Client must show the TinyMCE context menu,
whose only item, "Open link", follows the link as a Ctrl+click does. A right
click or long press on non-editable content beside its links offers no "Open
link". With a non-editable element selected, the keyboard's context menu
shortcut (the Menu key, or Shift+F10) shows the same menu, which follows the
element's first link, as Alt+Enter does. The Client also follows these links in
the other ways it follows any link (see `Link navigation` in
[implementation.md](../../../docs/implementation.md)):

* Ctrl+click (Cmd+click on macOS) follows the clicked link.
* Alt+Enter, with the non-editable element selected, follows its first link.

TODO
----

* `SaveOnScan` and search functionality are not implemented yet. This is future
  work.
