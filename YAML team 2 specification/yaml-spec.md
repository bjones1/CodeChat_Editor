YAML Front Matter Preservation in CodeChat Editor
=================================================

Status
------

Final specification. The rules below are normative for implementations.

Purpose
-------

Preserve YAML metadata at the beginning of a Markdown document across Markdown
to HTML and HTML to Markdown conversion in CodeChat Editor.

YAML is opaque text: the editor must not parse, validate, reorder, or reformat
it.

Scope
-----

This specification covers only a YAML block at the start of Markdown, recognized
by pulldown-cmark as a YAML-style metadata block. HTML represents it with
`<script type="application/yaml">`. Doc blocks in source files have no front
matter; they are rendered with the YAML metadata option removed.

It does not define YAML syntax, YAML validation, or metadata editing features.
“Ordinary conversion” means the existing Markdown/HTML converter in this
project with no YAML-specific processing: this baseline is unchanged except
for the explicit recognition and exclusion rules in this specification.

Terms
-----

* **Front matter**: the opening `---` line, YAML payload, and closing delimiter
  line at the beginning of a Markdown document.
* **Payload**: text between the opening and closing delimiters, excluding both
  delimiters and their surrounding line terminators.
* **YAML element**: an HTML [script data block][script] whose `type` matches
  `application/yaml` ignoring ASCII case, with no surrounding whitespace.
  The element must belong to the HTML namespace. The type attribute must belong
  to the null namespace. Duplicate attributes, unquoted attributes, tag-name
  case, and other attribute and namespace details follow the parsed DOM: the
  HTML parser supplies the effective attributes, and namespaced attributes do
  not match.

[script]: https://html.spec.whatwg.org/multipage/scripting.html#the-script-element

<h4 id="cc-bAJ7KLryhI" data-gather="cc-2oBzh41Mfc cc-8EmupRpe3B">Implementation of YAML element recognition</h4>

Markdown to HTML
----------------

`markdown_document_to_html` consumes one pulldown-cmark event stream with
`ENABLE_YAML_STYLE_METADATA_BLOCKS` enabled. If the first event opens a YAML
metadata block, collect its text through the matching end event and remove
one final LF. Emit the payload unescaped in a single raw HTML event for the
YAML element. Keep this generated element separate until the Server has
sanitized and minified the body.

Render the remaining events from the same stream. The HTML renderer normally
hides metadata, so display each later YAML block as a code block containing
its original source, including both delimiters. Escape HTML in the block.
Saving preserves the text as code in its original position.

Payload characters, including `<`, are emitted without escaping (see
[Preservation and error cases](#preservation-and-error-cases) for `</script`,
`<!--`, and NUL).

HTML to Markdown
----------------

1. A matching element is a [YAML element](#terms). Extra attributes are allowed.
2. Recognize a matching element only at the start of the document. Comments,
   doctype declarations, ASCII whitespace (TAB, LF, FF, CR, SPACE), and a
   leading BOM may precede it; other preceding content means it is not at the
   start. Allow at most one BOM in the complete leading prefix. It may occur
   at any position among comments, doctype declarations, and ASCII whitespace,
   but repeated BOM characters reject recognition. Comments and declarations
   do not reset or count as the BOM.
3. Leave all other matching elements in the DOM for normal conversion by
   htmd. This includes nested elements, additional elements, elements after
   substantive content or a repeated BOM, and elements in source doc blocks.
   CodeChat uses Faithful mode, which retains scripts as HTML. Pure mode
   ignores scripts. Only the extracted element undergoes payload validation.
4. Recognize and exclude elements on the parsed DOM before invoking the normal
   converter. Exclude exactly the recognized YAML element node from the HTML
   passed to the converter. Do not remove adjacent text nodes or comments. The
   excluded element must not produce visible Markdown or become an ordinary
   script or code block. DOM parsing, rather than textual regular-expression
   matching, determines the node's start and end boundaries, so tag-name case,
   quoted and unquoted attributes, and extra attributes are handled consistently
   with the HTML parser.
5. Prepend a front matter block to the converted Markdown using canonical LF
   delimiters and the payload text. Append no extra newline when payload already
   ends in LF; otherwise append LF before the closing delimiter. The canonical
   form is `---\n` + payload + (payload ends in LF? `""` : `"\n"`) +
   `---\n`, followed by one blank line if converted Markdown follows.
   Word wrapping (`dprint`, in `HtmlToMarkdownWrapped`) must leave the front
   matter unchanged.
6. If no YAML element is found, convert the HTML as usual.

A YAML element must not change conversion of the rest of the document.
Exclusion occurs after DOM parsing and before the normal converter; retained
text nodes and comments keep the converter's existing behavior.

### Why only the first block is accepted

Only a metadata block at the very start of the document is front matter.
[Jekyll](https://jekyllrb.com/docs/front-matter/) requires front matter to
come first. [Hugo](https://gohugo.io/content-management/front-matter/)
describes it as metadata at the top of a content file.
Treating a later block as front matter would move it away from the text
around it on save.

<h4 id="cc-o10XGBK0u9" data-gather="cc-RGPylHGMeG cc-pp0292eoc3">Implementation of front matter conversion</h4>

Preservation and error cases
----------------------------

* Preserve payload characters and ordering, including indentation, spaces,
  comments, blank lines, non-ASCII text, and ampersands. Markdown input and
  HTML parsing normalize CRLF and bare CR to LF before reconstruction. The
  reconstructed Markdown uses LF. For a CRLF source file, `eol_convert` in
  `server/src/translation.rs` applies CRLF after reconstruction.
* Reject an empty front matter payload or a blank first line (empty or only
  spaces and tabs) when reconstructing Markdown from the leading element.
* The payload cannot contain a complete line consisting of `---` or `...`,
  optionally followed by ASCII spaces (U+0020). Tabs, other whitespace, and
  text outside the complete line do not make it a closing delimiter. Both forms
  are closing delimiters; reconstructed Markdown always uses the canonical
  `---` closing delimiter. A leading YAML element containing such a line
  is an explicit conversion error.
* A front matter payload containing the case-insensitive sequence `</script`,
  the sequence `<!--`, or a NUL character cannot be represented in a script
  element: HTML parsing would end the element early, fail to end it, or replace
  NUL with U+FFFD. Markdown to HTML reports an
  explicit error through `SourceToCodeChatForWebError` instead of rendering the
  document, so the file is never saved without its front matter.
  HTML-to-Markdown has no Markdown-to-HTML escape step: it preserves text in
  the parsed script payload where the HTML parser makes it available, while
  applying the NUL replacement and delimiter/blank-line rules above. A literal
  `</script` cannot remain in a parsed script payload because it terminates the
  element under HTML parsing.
* Do not reject a payload because it is invalid YAML. YAML validation is out of
  scope.
* Sanitization and minification (`minify` in `server/src/processing.rs`: Ammonia
  and minify-html) and the Client must keep the YAML element, its `type`
  attribute, and its content unchanged, including across undo/redo and
  copy/paste. The Client keeps it outside TinyMCE
  (`client/src/CodeChatEditor.mts`), whose sanitizer removes every `<script>`,
  and restores it on save. The element must not be visible. All other `script`
  elements are still removed, as today.
* Standalone HTML imported without a YAML element follows ordinary conversion.
  Absence alone cannot establish that an external tool deleted metadata.

### How conversion errors reach the user

* On opening a file, a Markdown-to-HTML failure
  (`SourceToCodeChatForWebError`) displays a “Lexer error” page (HTTP 404)
  with the reason in place of the editor.
* On an IDE update, the Server acknowledges the IDE and sends the Client
  `CannotTranslateSource`. The Client shows a toast and keeps the last good
  rendering read-only until a successful update from the IDE. The Server
  suppresses consecutive identical errors.
* On save, an HTML-to-Markdown failure (`HtmlToMarkdownWrappedError`) sends
  `CannotTranslateCodeChat` to the Client. The Client shows the reason in a
  toast and remains editable. The Server sends no source update to the IDE
  or standalone file watcher, so the failed edit does not reach disk.

Acceptance tests
----------------

The categorized cases in [yaml-support.tests.md](yaml-support.tests.md) specify
the expected behavior. At minimum, they cover:

* Opaque payload preservation on Markdown-to-HTML-to-Markdown conversion,
  including unescaped characters and normalized line endings.
* Recognition boundaries, unsupported payloads, and canonical delimiters.
* HTML position, matching, exclusion, payload preservation, and explicit errors.
* Ordinary conversion when metadata is absent, plus sanitization and editor
  preservation.
