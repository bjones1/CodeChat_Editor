Filetoc tests
=============

These cases verify the <xref ref="cc-EjfXYS7lnm"></xref> section of the cache
spec; "Req." names the requirement of that section which each case verifies.
Unless a case says otherwise, `page.md` holds:

```markdown
# User guide {#guide}
## Installing {#install}
### On Windows
## Using $x^2$ {#use}
# Reference {#ref}
```

and the source shown is a line of `toc.md`, in the same directory. In the
expected HTML, `F(id)` abbreviates
`<filetoc ref="id" contenteditable="false">...</filetoc>` holding a link to that
heading, and `D[...]` abbreviates the `cc-filetoc-items` `<div>` holding that
nested list.

Hydration
---------

| #   | Source                                                  | Expected hydrated HTML                                                    | Req. |
| --- | ------------------------------------------------------- | ------------------------------------------------------------------------- | ---- |
| 1   | `<filetoc ref="guide"></filetoc>`                       | `<p>F(guide)</p>D[Installing[On Windows], Using x²]`                      | 1-3  |
| 2   | `<filetoc ref="install"></filetoc>`                     | `<p>F(install)</p>D[On Windows]`; "On Windows" is plain text              | 3    |
| 3   | `<filetoc ref="use"></filetoc>`                         | `<p>F(use)</p>`, with no `<div>`                                          | 2    |
| 4   | `<filetoc ref="ref"></filetoc>`                         | `<p>F(ref)</p>`, with no `<div>`: the outline ends at the end of the file | 3    |
| 5   | `* <filetoc ref="guide"></filetoc>`                     | `<ul><li>F(guide)D[...]</li></ul>`: the `<div>` is inside the `<li>`      | 2    |
| 6   | two `<filetoc>`s, `guide` then `install`, on one line   | `<p>F(guide) F(install)</p>D[Installing[...], Using x²]D[On Windows]`     | 2, 8 |
| 7   | `<filetoc ref="guide" id="x" class="y"></filetoc>`      | as case 1; `id` and `class` are gone, and `x` isn't a `Target`            | 6    |
| 8   | `<filetoc ref="guide">text</filetoc>`                   | as case 1, with `text` directly after `</filetoc>`                        | 7    |
| 9   | case 1's line placed in `page.md`, under `# User guide` | as case 1, with each `href` of the form `#id`                             | 8    |
| 10  | `<filetoc ref="use"></filetoc>` in a non-project file   | an error message: `use` is not found                                      | 8    |
| 11  | `<div><filetoc ref="use"></filetoc></div>`              | `<div>F(use)</div>`: no `<p>` is added                                    | 2    |

Outline
-------

Each case replaces `page.md`; the source is `<filetoc ref="a"></filetoc>`.

| #   | `page.md`                                                | Expected list                                                  | Req. |
| --- | -------------------------------------------------------- | -------------------------------------------------------------- | ---- |
| 12  | `## A {#a}`, `#### B {#b}`, `### C {#c}`                 | `[B, C]`: both are top-level items, with no empty item above B | 3    |
| 13  | `## A {#a}`, `### B {#b}`, `## C`, `### D {#d}`          | `[B]`: C ends the outline although it has no id                | 3    |
| 14  | `## A {#a}`, `### B {#b}`, `### C {#b}`                  | `[B, C]`, both plain text: `b` is on two headings of the file  | 3    |
| 15  | `## A {#a}`, `### B {#b}`; another file also defines `b` | `[B]`, a link to `page.md#b`                                   | 3    |
| 16  | `## A {#a}`, then a list item holding `### B {#b}`       | `[B]`: a heading counts at any depth                           | 3    |
| 17  | `## A {#a}`, `### B {#1b}`, `### C {#*}`                 | `[B, C]`, both plain text                                      | 3    |
| 18  | `## A {#a}`, `### B {#b}`, `# Z`, `<span id="b">`        | `[B]`, plain text: `b` is on another `Target`                  | 3    |

Errors
------

Each row of table 1 is a case: the `<filetoc>` contains only an error message,
no `<div>` follows, and dehydration restores the source exactly. (Req. 1, 4.)

| #   | Source                                                         |
| --- | -------------------------------------------------------------- |
| 19  | `<filetoc></filetoc>`; `<filetoc ref=""></filetoc>`            |
| 20  | `<filetoc ref="1 x"></filetoc>`                                |
| 21  | `<filetoc ref="none"></filetoc>`, where no file defines `none` |
| 22  | `<filetoc ref="dup"></filetoc>`, where two files define `dup`  |
| 23  | `<filetoc ref="f"></filetoc>`, where `f` is a fragment         |
| 24  | `<filetoc ref="p"></filetoc>`, where `p` is `<p id="p">`       |

Round trip and outdating
------------------------

Cases 7 and 8 are normalized by their first hydration, so case 25 applies to
their second.

| #   | Action                                                          | Expected                                                   | Req. |
| --- | --------------------------------------------------------------- | ---------------------------------------------------------- | ---- |
| 25  | hydrate, then dehydrate, each source of cases 1-11              | the HTML before hydration, exactly                         | 4    |
| 26  | hydrate case 1; pass the result through the sanitizer           | `filetoc`, its attributes, and the `<div>`'s class survive | 1, 2 |
| 27  | retitle, remove, or re-level `## Installing`, or drop its id    | `toc.md` of case 1 is outdated                             | 5    |
| 28  | insert `### On Linux` after `### On Windows`                    | `toc.md` of cases 1 and 2 is outdated; of case 3, not      | 5    |
| 29  | retitle `# Reference`, or add a heading after it                | `toc.md` of case 1 is not outdated                         | 5    |
| 30  | change `# User guide {#guide}` to a paragraph with `id="guide"` | `toc.md` of case 1 is outdated, and shows case 24's error  | 5    |
| 31  | in case 21, add `# None {#none}` to `page.md`                   | `toc.md` is outdated, and shows a link                     | 5    |
| 32  | in case 18, remove the `<span>`                                 | `toc.md` is outdated, and B is a link                      | 5    |
| 33  | remove the `<filetoc>` of case 1, then retitle `## Installing`  | `toc.md` is not outdated                                   | 5    |
