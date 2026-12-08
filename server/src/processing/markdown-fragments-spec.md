Fragments in Markdown documents
-------------------------------

A Markdown document has no code blocks or doc blocks, so the rules which count
code/doc blocks cannot apply to it. This section defines what a `<fragment>`
encloses in a Markdown document, so that a gather element can display it just as
it displays a fragment in a source file. The rest of the cache (ids, dependents,
the reverse edge, outdating) is unchanged; only the *extent* and *content* of a
Markdown fragment are new.

This replaces the earlier rule that fragments are not allowed in Markdown
documents: such a fragment is now valid and has the extent defined below.

### What a fragment encloses

The rules are expressed in terms of the document's **top-level blocks**: the
children of the rendered document's root (a paragraph, heading, list, block
quote, code block, table, and so on). A block nested inside another (a list item
inside a list) belongs to its top-level block.

* **Default.** The fragment encloses the top-level block containing the
  `<fragment>` tag, then every following top-level block up to, but not
  including, the first one which:

  * is a heading whose level is the same as or higher (a smaller number) than
    that of the closest heading at or before the tag; or
  * is, or contains, a gather element.

  If no such block follows, the fragment ends at the end of the document; in
  particular, if no heading precedes the tag, only a gather element can end the
  fragment early. If the tag is inside a heading, that heading is the closest
  one, and it is included in the fragment. Skipped heading levels (a `###`
  directly under a `#`) make no difference: only the numeric levels are
  compared.

  A gather element ends the fragment because a section commonly ends with its
  own gather element, such as `<h4 data-gather="...">Implementation of
  ...</h4>`, whose level is lower than the section's heading. Enclosing it
  would make the fragment an error, since a fragment must not gather. These
  end conditions apply only to the blocks after the tag's block, which is
  always enclosed.
* **A gather element in the tag's own block is an error.** If the top-level
  block containing the tag is, or contains, a gather element -- for example,
  the tag is inside `<h4 data-gather="...">`, or inside a block quote which
  also holds such a heading -- the fragment's content is an error message. This
  takes precedence over every extent rule: it applies with the default extent
  and with any `following` value, including `following="0"`.
* **What counts as a heading.** A heading is any `h1` to `h6` element which is
  a top-level block, whatever syntax produced it: an ATX heading (`## A`), a
  setext heading (a line of text underlined with `===` or `---`), or raw HTML
  (`<h2 id="...">A</h2>`). Its level is the digit in its element name. A
  heading which is also a gather element is a heading too: it can be the
  closest heading of a tag which follows it.
* **Only top-level headings count.** A heading nested inside another block (a
  list item or block quote) is neither the "closest heading" nor a
  section-ending heading; it is ordinary content of its top-level block.
* **`following="N"`.** The fragment encloses the block containing the tag plus
  the next `N` top-level blocks, regardless of headings. `N` must be a whole
  number; `following="0"` encloses only the block containing the tag. A value
  larger than the number of remaining blocks is clamped to the end of the
  document. A value which isn't a whole number replaces the fragment's content
  with an error message, as in source files.
* The `<fragment>` tag itself is never part of the content: it is removed, along
  with any backlinks hydrated into it.

### Example

````markdown
## Request

<fragment id="req"></fragment>

The client sends a `POST` to `/upload`.

* The body is JSON.
* The reply is `204`.

## Response

The server replies...
````

`req` encloses the block holding the tag, the paragraph, and the list, and stops
before `## Response`, since that heading has the same level as `## Request`.
Replacing the tag with `<fragment id="req" following="1"></fragment>` encloses
only the tag's block and the paragraph.

### Content stored in the cache

The cache stores each Markdown fragment's content as cleaned HTML, produced by
the same cleaner used for source-file fragments:

* All `id` attributes are removed, so a gather element never duplicates an id.
* `<fragment>` tags are removed with their contents, so backlink hydration is
  excluded from the stored content; this is what keeps a gather element and the
  fragments it lists from outdating each other forever (see the reverse edge).
* Cross-references in the content are hydrated in the fragment's file, then
  re-hydrated by the gather element so that links lead from the gather
  element's file.
* Relative images and URLs in the content aren't rewritten; as stated under
  "Misc", they aren't supported when the gathering file lies in a different
  directory.

Unlike a source-file fragment, the content has no line-number gutter or indents,
since a Markdown document has none.

### Keeping the cache current

Because a Markdown fragment's extent depends on the document's structure, the
cache re-derives it each time the file is processed. A fragment's stored content
changes when any enclosed block changes, when the enclosing section gains or
loses blocks, or when a heading is added, removed, or changes level so that the
section ends elsewhere. As for any fragment, changed content outdates the files
containing gather elements which list it (`update_fragment_content`).

### Errors

A Markdown fragment produces an error message, as a source-file fragment does,
when:

* it has no `id`, or its `id` isn't a valid CSS identifier;
* its `following` value isn't a whole number;
* its enclosed blocks contain a gather element, including one whose `id` is
  missing or invalid (a fragment must not gather). This happens in two ways:
  the tag's own block is, or contains, a gather element, whatever the extent
  (see "What a fragment encloses"); or `following` reaches past one. A gather
  element after the tag's block can't cause it with the default extent, since
  such an element ends the fragment;
* its `id` is a duplicate.

A gather element listing a Markdown fragment follows the existing rules: an
error message replaces the content for an id which is missing, duplicated, or
names a target rather than a fragment.

### Edge cases

* Two fragments in the same section both enclose the rest of the section, so
  their contents overlap; this is allowed.
* A fragment tag in the last block of the document encloses only that block.
* A tag inside a code block or inline code is literal text, not a fragment.
* Nested block quotes and lists count as one top-level block.
* A heading inside a list item or block quote never starts or ends a section.
* A gather element ends a fragment with the default extent just before it; a
  fragment whose `following` reaches past one is an error.
* A tag whose own block is, or contains, a gather element is an error with
  any extent.
* ATX, setext, and raw HTML headings behave identically.

### Test cases

Each case gives a Markdown document and the expected result. The documents use
placeholder text, so that the result can name each block briefly:

* `# Title`, `## A`, `### A.1`, `## B`, and similar lines are headings. Their
  titles mean nothing; only the number of `#` marks (the heading's level)
  matters. `### A.1` is a subsection of `## A`, and `## B` is the section after
  `## A`.
* `Para 1.`, `Para 2.`, `Intro.`, `Before.`, and `After.` are ordinary
  paragraphs, each standing in for any text.
* `Item 1`, `Item 2`, ... are the items of a list.
* `f`, `f1`, `f2`, `g`, and `other` are fragment ids.

"Encloses" lists the fragment's top-level blocks in order; "the tag's block" is
the top-level block containing the `<fragment>` tag. A tag alone on a line forms
a paragraph, since CommonMark doesn't treat `<fragment ...></fragment>` as an
HTML block. Unless a case says otherwise, the fragment has no error and is
cached.

#### Default extent

1. **A same-level heading ends the section; deeper headings don't.**

   ```markdown
   ## A

   <fragment id="f"></fragment>

   Para 1.

   ### A.1

   Para 2.

   ## B
   ```

   Encloses: the tag's block, `Para 1.`, `### A.1`, `Para 2.`.
2. **A higher-level heading ends the section.**

   ```markdown
   ### A.1

   <fragment id="f"></fragment>

   Para 1.

   ## B
   ```

   Encloses: the tag's block, `Para 1.`.
3. **No heading before the tag: the fragment runs to the end of the
   document.**

   ```markdown
   <fragment id="f"></fragment>

   Intro.

   ## A

   Para 1.
   ```

   Encloses: the tag's block, `Intro.`, `## A`, `Para 1.`.
4. **A tag inside a heading includes that heading.**

   ```markdown
   ## Request <fragment id="f"></fragment>

   Para 1.

   ## Response
   ```

   Encloses: `## Request`, `Para 1.`.
5. **Skipped levels compare numerically.**

   ```markdown
   # Title

   ### Deep

   <fragment id="f"></fragment>

   Para 1.

   #### Deeper

   Para 2.

   ## Next
   ```

   The closest heading is `### Deep` (level 3). Encloses: the tag's block,
   `Para 1.`, `#### Deeper`, `Para 2.`; `## Next` (level 2) ends it.
6. **Blocks before the tag are excluded.**

   ```markdown
   ## A

   Before.

   <fragment id="f"></fragment>

   After.
   ```

   Encloses: the tag's block, `After.`.
7. **A tag in the last block encloses only that block.**

   ```markdown
   ## A

   Para 1. <fragment id="f"></fragment>
   ```

   Encloses: `Para 1.`.
8. **Two fragments in one section overlap.**

   ```markdown
   ## A

   <fragment id="f1"></fragment>

   Para 1.

   <fragment id="f2"></fragment>

   Para 2.
   ```

   `f1` encloses: its tag's block, `Para 1.`, the block of `f2`'s tag,
   `Para 2.`. `f2` encloses: its tag's block, `Para 2.`. Neither stored content
   contains the other's tag.
9. **A gather heading ends the section.**

   ```markdown
   ## A

   <fragment id="f"></fragment>

   Para 1.

   <h4 data-gather="other">Implementation of A</h4>

   ## B
   ```

   Encloses: the tag's block, `Para 1.`; no error, although the `h4` is lower
   than `## A`.
10. **A block containing a gather element ends the section.**

    ```markdown
    ## A

    <fragment id="f"></fragment>

    Para 1.

    > <h4 data-gather="other">Gathered</h4>

    Para 2.
    ```

    Encloses: the tag's block, `Para 1.`; the block quote and `Para 2.` are
    excluded.
11. **Setext and raw HTML headings count.**

    ```markdown
    <h2 id="cc-example03">A</h2>

    <fragment id="f"></fragment>

    Para 1.

    B
    ---

    Para 2.
    ```

    The closest heading is the raw HTML `h2`. Encloses: the tag's block,
    `Para 1.`; the setext heading `B`, also level 2, ends it.

#### Top-level blocks

12. **Nested headings don't end a section.**

    ```markdown
    ## A

    <fragment id="f"></fragment>

    * Item
      ## Not a boundary

    > ## Also not a boundary

    Para 1.

    ## B
    ```

    Encloses: the tag's block, the list, the block quote, `Para 1.`.
13. **A tag inside a list item starts at the whole list.**

    ```markdown
    ## A

    * Item 1
    * Item 2 <fragment id="f"></fragment>
    * Item 3

    Para 1.
    ```

    Encloses: the entire list (including `Item 1`), `Para 1.`.
14. **A tag in code is literal text.**

    ````markdown
    ## A

    `<fragment id="f1"></fragment>`

    ```html
    <fragment id="f2"></fragment>
    ```
    ````

    No fragment exists: neither `f1` nor `f2` is cached, no error message is
    produced, and a gather element listing either reports a missing id.

#### `following`

15. **`following="0"` encloses only the tag's block.**

    ```markdown
    ## A

    Para 1. <fragment id="f" following="0"></fragment>

    Para 2.
    ```

    Encloses: `Para 1.`.
16. **`following` ignores headings.**

    ```markdown
    ## A

    <fragment id="f" following="2"></fragment>

    Para 1.

    ## B

    Para 2.
    ```

    Encloses: the tag's block, `Para 1.`, `## B`.
17. **A too-large `following` is clamped.**

    ```markdown
    ## A

    <fragment id="f" following="99"></fragment>

    Para 1.
    ```

    Encloses: the tag's block, `Para 1.`; no error.
18. **A `following` which isn't a whole number is an error.** For each of
    `following="-1"`, `following="1.5"`, and `following="two"`, the fragment's
    stored content is the error message saying that `following` must be a
    whole number.

#### Stored content

19. **Ids and nested fragment tags are removed.**

    ```markdown
    ## A

    <fragment id="f"></fragment>

    <h3 id="cc-example01">Sub</h3>

    Para 1. <fragment id="g"></fragment>
    ```

    `f`'s stored content contains the `Sub` heading without its `id`, and
    `Para 1.` without the `g` tag or the backlinks hydrated into it.
20. **Cross-references are re-hydrated by the gather element.** A fragment
    contains a cross-reference whose target lies in a second document. A gather
    element listing the fragment lies in a third document, in a different
    directory. The link it shows leads from the third document to the target in
    the second, not from the fragment's document.

#### Errors

21. **Missing or invalid id.** `<fragment></fragment>` and
    `<fragment id="1abc"></fragment>` each display an error message in place of
    the fragment, and neither is cached.
22. **An enclosed gather element is an error.**

    ```markdown
    ## A

    <fragment id="f" following="1"></fragment>

    <h4 data-gather="other">Gathered</h4>
    ```

    `f`'s stored content is an error message, since a fragment must not gather.
    Without `following`, the gather element would instead end the fragment, as
    in case 9.
23. **A gather element in the tag's own block is an error.**

    ```markdown
    ## A

    <h4 data-gather="other">Gathered <fragment id="f1"></fragment></h4>

    > <fragment id="f2" following="0"></fragment>
    >
    > <h4 data-gather="other">Gathered</h4>

    Para 1.
    ```

    The stored content of both `f1` (default extent) and `f2` (`following="0"`)
    is an error message, since each tag's block is, or contains, a gather
    element.
24. **Duplicate id.** Two `<fragment id="f"></fragment>` tags, in the same
    document or in two documents, produce the duplicate-id error, both at the
    fragments and in any gather element listing `f`.

#### Keeping the cache current

For each case, a Markdown document holds fragment `f` (with the default extent),
placed as in case 1, and a second document, the *gathering document*, holds a
gather element listing `f`.

25. **Adding a block to the section** changes `f`'s content and outdates the
    gathering document.
26. **Lowering the next heading's level** (`## B` becomes `### B`) extends the
    section, changes `f`'s content, and outdates the gathering document.
27. **Editing a block outside the extent** leaves `f`'s content unchanged and
    doesn't outdate the gathering document.
28. **Processing an unchanged document again** leaves `f`'s content unchanged
    and doesn't outdate the gathering document; this guards against the gather
    element and the fragment outdating each other forever.

### Why this design

Alternatives considered:

1. **Everything in the current heading, ignoring the tag's position.** Simple,
   but the author can't enclose less than a whole section, and content above
   the tag within the same heading is always included. Starting at the block
   holding the tag lets the author choose where a fragment begins by placing
   the tag, while still ending at the section's end by default.
2. **Only the text inside the tag** (`<fragment>...</fragment>`). Markdown's HTML
   block rules end an HTML block at the first blank line, so multi-paragraph
   content wouldn't stay inside the tag.
3. **An explicit end tag.** Flexible, but easy to forget, and an unclosed tag
   silently swallows the rest of the document.
4. **Block counting only.** Matches source files, but breaks when blocks are
   added or removed; the section default adapts automatically.

The chosen design keeps the existing `following` attribute, so source files and
Markdown behave alike, and adds a default which follows the document's own
structure.
