YAML Front Matter Test Specification
====================================

Behavioral cases for the [acceptance tests](yaml-spec.md#acceptance-tests) in
[yaml-spec.md](yaml-spec.md). In the examples, `\n` and `\r\n` represent line
endings; `\uFEFF`, `\u0001`, `\uFFFD`, and `\0` represent the actual BOM, U+0001
control character, U+FFFD replacement character, and NUL. Line endings follow
the specification's `eol_convert` rule.

Markdown to HTML and back
-------------------------

Expected HTML is the output of `markdown_document_to_html`, before
minification.

| \# | Category                                        | Example input                                                                             | Expected output                                                                                                                            |
| -- | ----------------------------------------------- | ----------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| 1  | Simple payload                                  | `---\na\n---\n`                                                                           | YAML element: `<script type="application/yaml">a</script>`; returned Markdown: `---\na\n---\n`.                                            |
| 2  | Payload and body                                | `---\na\n---\n\nHello\n`                                                                  | YAML element: `<script type="application/yaml">a</script>`; body: `<p>Hello</p>`; returned Markdown: `---\na\n---\n\nHello\n`.             |
| 3  | Multiline payload                               | `---\nitems:\n  - one\n\n  # keep\n---\n`                                                 | YAML element contains `items:\n  - one\n\n  # keep`; returned Markdown preserves that payload and its blank line.                          |
| 4  | Alternate closing delimiter                     | `---\na\n...\n`                                                                           | YAML element: `<script type="application/yaml">a</script>`; returned Markdown uses the canonical `---` closing delimiter: `---\na\n---\n`. |
| 5  | Missing final source newline                    | `---\na\n---`                                                                             | YAML element: `<script type="application/yaml">a</script>`; returned Markdown: `---\na\n---\n`.                                            |
| 6  | Ordinary ampersand                              | `---\nname: A & B\n---\n`                                                                 | YAML element: `<script type="application/yaml">name: A & B</script>`; returned Markdown preserves `A & B` unchanged.                       |
| 7  | Entity-like text                                | `---\nvalue: &lt;tag&gt;\n---\n`                                                          | YAML element contains the literal text `value: &lt;tag&gt;`, not escaped or decoded; returned Markdown preserves it.                       |
| 8  | Script end-tag sequence, comment opener, or NUL | `---\nvalue: </SCRIPT>\n---\n`, `---\nnote: <!-- <script>\n---\n`, and `---\na\0b\n---\n` | Explicit error through `SourceToCodeChatForWebError`; the document is not rendered and the file is unchanged.                              |
| 9  | Empty-looking block                             | `---\n---\n`                                                                              | No YAML element; ordinary conversion produces two horizontal rules.                                                                        |
| 10 | Blank first payload line                        | `---\n\na\n---\n`                                                                         | No YAML element; ordinary conversion produces `<hr />\n<h2>a</h2>\n`.                                                                      |
| 11 | Unterminated block                              | `---\na\n`                                                                                | No YAML element; ordinary conversion produces `<hr />\n<p>a</p>\n`.                                                                        |
| 12 | Preceded metadata-like text                     | `Text\n\n---\na\n---\n`                                                                   | No YAML element; ordinary conversion produces `<p>Text</p>\n<hr />\n<h2>a</h2>\n`.                                                         |

HTML to Markdown
----------------

HTML not produced by CodeChat Editor.

| \# | Category                         | Example input                                                                                  | Expected output                                                                                                                            |
| -- | -------------------------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| 13 | Permitted preceding content      | `<!-- c --> <script type="application/yaml">a</script><p>x</p>`                                | Markdown front matter `---\na\n---\n`, followed by the ordinary conversion of the retained `<!-- c --> <p>x</p>`, which keeps the comment. |
| 14 | Doctype and BOM                  | `\uFEFF<!doctype html><script type="application/yaml">a</script>`                              | Recognize the YAML element despite the leading BOM and doctype; output Markdown front matter `---\na\n---\n`.                              |
| 15 | Non-ASCII whitespace             | ` <script type="application/yaml">a</script>` (the preceding character is U+00A0)              | Conversion error: the YAML element is not at the start.                                                                                    |
| 16 | Earlier content                  | `<p>x</p><script type="application/yaml">a</script>`                                           | Conversion error: the YAML element is not at the start.                                                                                    |
| 17 | Nested YAML element              | `<div><script type="application/yaml">a</script></div>`                                        | Conversion error: the YAML element is not at the start.                                                                                    |
| 18 | Additional YAML element          | `<script type="application/yaml">a</script><script type="application/yaml">b</script>`         | Conversion error: the second YAML element is not silently discarded.                                                                       |
| 19 | Non-matching type                | `<script type="APPLICATION/YAML">a</script>` and `<script type="application/yaml ">a</script>` | Neither element is recognized as YAML; no front matter is emitted and ordinary conversion applies.                                         |
| 20 | Extra attributes                 | `<script type="application/yaml" class="metadata" data-x="1">a</script>`                       | Recognize and exclude the element; Markdown output: `---\na\n---\n`.                                                                       |
| 20a| DOM attribute variants   | `<SCRIPT TYPE=application/yaml>a</SCRIPT>`, `<script type=application/yaml>a</script>`, `<script type="application/yaml" type="other">a</script>` | Recognize and exclude the element using the HTML parser's effective null-namespace attributes; Markdown output: `---\na\n---\n`. |
| 21 | CRLF payload                     | `<script type="application/yaml">a\r\nb\r\n</script>`                                          | Apply `eol_convert`; Markdown output uses LF delimiters and normalized payload: `---\na\nb\n---\n`.                                        |
| 21a| Bare CR and mixed endings        | `<script type="application/yaml">a\r b\r\nc\nd</script>`                                       | HTML parsing normalizes CR and CRLF to LF; Markdown output: `---\na\nb\nc\nd\n---\n`.                                                      |
| 21b| Markdown mixed endings   | `---\ra\n---\r\n\nBody`                                                                          | Round-trip payload and delimiters use normalized LF; a CRLF-selected source file applies `eol_convert` after reconstruction.               |
| 22 | Internal and trailing boundaries | `<script type="application/yaml">a\n\nb\n</script>`                                            | Markdown output preserves the internal blank line and trailing payload boundary: `---\na\n\nb\n---\n`.                                     |
| 23 | Blank first payload line         | `<script type="application/yaml">\na</script>`                                                 | Conversion error: the first payload line is blank.                                                                                         |
| 24 | Empty payload                    | `<script type="application/yaml"></script>`                                                    | Conversion error: empty payload.                                                                                                           |
| 25 | Delimiter-like payload lines     | `<script type="application/yaml">a\n---  \nb\n... \nc</script>`                                | Conversion error: the payload contains complete closing-delimiter lines followed by spaces.                                                |
| 26 | No YAML element                  | `<p>x</p>`                                                                                     | Ordinary Markdown output: `x\n`.                                                                                                           |
| 27 | Ampersands and entity-like text  | `<script type="application/yaml">a &amp; &lt;tag&gt; &text</script>`                           | Markdown front matter preserves the script text literally: `---\na &amp; &lt;tag&gt; &text\n---\n`.                                        |
| 28 | Control characters and NUL       | `<script type="application/yaml">a\u0001b\0c</script>`                                         | HTML parsing replaces NUL with U+FFFD; Markdown front matter contains `---\na\u0001b\uFFFDc\n---\n`.                                       |

Sanitization and editor integration
-----------------------------------

| \# | Category          | Example input                                                                                                                       | Expected output                                                                                                                                          |
| -- | ----------------- | ----------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 29 | Unrelated script  | `<script>alert(1)</script>\n`                                                                                                       | Sanitized HTML contains no script element.                                                                                                               |
| 30 | Editor round trip | Open the Markdown file `---\nname: demo\n---\n\nBody\n` in the real editor, edit the body, use undo/redo and copy/paste, then save. | The YAML element and `name: demo` payload remain present and unchanged after each operation, sanitization, and minification; the element is not visible. |

Test 30 is a browser/editor acceptance procedure; automated equivalent coverage is
preferred, but the result is not established by server unit tests alone.
