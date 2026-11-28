YAML Front Matter Test Cases
============================

Concrete test cases for the [acceptance tests](yaml-spec.md#acceptance-tests)
in [yaml-spec.md](yaml-spec.md). Line endings are written as `\n` and NUL as
`\0`. "Expected HTML" shows only the YAML element, or says that there is none.

Markdown to HTML and back
-------------------------

| #  | Given Markdown                | Expected HTML                                                                        | Returned Markdown             |
| -- | ----------------------------- | ------------------------------------------------------------------------------------ | ----------------------------- |
| 1  | `---\na\n---\n`               | `<script type="application/yaml">a</script>`                                         | `---\na\n---\n`               |
| 2  | `---\na\n---\n\nHello\n`      | `<script type="application/yaml">a</script>`, then `<p>Hello</p>`                    | `---\na\n---\n\nHello\n`      |
| 3  | `---\na\n\nb\n---\n`          | `<script type="application/yaml">a\n\nb</script>`                                    | `---\na\n\nb\n---\n`          |
| 4  | `---\na\n...\n`               | `<script type="application/yaml">a</script>`                                         | `---\na\n---\n`               |
| 5  | `---\na\n---`                 | `<script type="application/yaml">a</script>`                                         | `---\na\n---\n`               |
| 6  | `---\nname: A &amp; B\n---\n` | `<script type="application/yaml">name: A &amp; B</script>`                           | `---\nname: A &amp; B\n---\n` |
| 7  | `---\n</script>\n---\n`       | `<script type="application/yaml" data-codechat-yaml-base64="PC9zY3JpcHQ+"></script>` | `---\n</script>\n---\n`       |
| 8  | `---\na\0b\n---\n`            | `<script type="application/yaml" data-codechat-yaml-base64="YQBi"></script>`         | `---\na\0b\n---\n`            |
| 9  | `---\n---\n`                  | none: two `<hr>` elements                                                            | ordinary conversion           |
| 10 | `---\n\na\n---\n`             | none: the first line is blank                                                        | ordinary conversion           |
| 11 | `---\na\n`                    | none: no closing delimiter                                                           | ordinary conversion           |
| 12 | `Text\n\n---\na\n---\n`       | none: `<p>Text</p>`, `<hr>`, `<h2>a</h2>`                                            | ordinary conversion           |
| 13 | `<script>alert(1)</script>\n` | none: removed by sanitization                                                        | as before                     |

HTML to Markdown
----------------

HTML not produced by CodeChat Editor.

| #  | Given HTML                                                                             | Expected result                                                                      |
| -- | -------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| 14 | `<!-- c --> <script type="application/yaml">a</script><p>x</p>`                        | `---\na\n---\n`, a blank line, then the ordinary conversion of `<!-- c --> <p>x</p>` |
| 15 | as 14, with U+00A0 in place of the space                                               | error: the YAML element is not first                                                 |
| 16 | `<p>x</p><script type="application/yaml">a</script>`                                   | error: the YAML element is not first                                                 |
| 17 | `<div><script type="application/yaml">a</script></div>`                                | error: the YAML element is not first                                                 |
| 18 | `<script type="application/yaml">a</script><script type="application/yaml">b</script>` | error: a second YAML element                                                         |
| 19 | `<script type="APPLICATION/YAML">a</script>`                                           | not a YAML element: ordinary conversion                                              |
| 20 | `<script type="application/yaml" data-codechat-yaml-base64="%%"></script>`             | error: invalid Base64                                                                |
| 21 | `<script type="application/yaml" data-codechat-yaml-base64="/w=="></script>`           | error: invalid UTF-8                                                                 |
| 22 | `<script type="application/yaml" data-codechat-yaml-base64="YQ==">b</script>`          | error: a Base64 element with text content                                            |
| 23 | `<script type="application/yaml"></script>`                                            | error: empty payload                                                                 |
| 24 | `<script type="application/yaml">\na</script>`                                         | error: the first line is blank                                                       |
| 25 | `<script type="application/yaml">---</script>`                                         | error: a closing-delimiter line                                                      |
| 26 | `<p>x</p>`                                                                             | `x\n`, as before                                                                     |
