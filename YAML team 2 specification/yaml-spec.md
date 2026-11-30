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
* **YAML element**: an HTML `<script>` element whose `type` attribute exactly
  equals `application/yaml`, case-sensitive, with no surrounding whitespace.

Markdown to HTML
----------------

pulldown-cmark does all the parsing. `markdown_to_html` already enables
`ENABLE_YAML_STYLE_METADATA_BLOCKS` through `Options::all()`, so no custom YAML
parsing or delimiter handling is needed.

Walk pulldown-cmark's event stream and rewrite only the metadata events. Replace
the metadata block with one raw HTML event containing a YAML script element.
Do not emit the payload as a normal text event, which would escape its
characters. Remove the final line ending from the metadata event's text; retain
the rest of the payload as-is. Every other event passes through to normal HTML
output unchanged. Do not write a parser.

Payload characters, including `<`, are emitted without escaping.

HTML to Markdown
----------------

1. A matching element is a YAML element (see [Terms](#terms)). Extra attributes
   are allowed.
2. Recognize a matching element only at the start of the document. Comments,
   doctype declarations, ASCII whitespace, and a leading BOM may precede it;
   other preceding content means it is not at the start.
3. A matching element in any other position, including any matching element in
   a doc block of a source file, and a second matching element, are explicit
   conversion errors. Never select or discard one silently.
4. Recognize and exclude elements on the parsed DOM before invoking the normal
   converter. Exclude exactly the recognized YAML element node from the HTML
   passed to the converter. Do not remove adjacent text nodes or comments. The
   excluded element must not produce visible Markdown or become an ordinary
   script or code block.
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

Only a metadata block at the very start of the document is front matter. This
follows the convention used by Jekyll, Hugo, and similar tools, where metadata
describes the whole document and therefore appears once, at the top.
pulldown-cmark may recognize a metadata block elsewhere, but a block in the
middle of a document has no conventional meaning, and accepting it would make
round-tripping ambiguous: it would be unclear where the block belongs when
Markdown is regenerated. A YAML element anywhere else, or a second one, is
reported as an error rather than silently dropped or moved. This is a design
choice, not the only correct one.

Preservation and error cases
----------------------------

* Preserve payload characters and ordering, including indentation, spaces,
  comments, blank lines, non-ASCII text, and ampersands. Line endings follow
  the editor's existing handling (`eol_convert` in
  `server/src/translation.rs`); reconstructed delimiter lines use LF.
* An HTML payload whose first line is blank, including one starting with a line
  ending, is an explicit conversion error. An empty payload read from HTML is
  also an explicit conversion error.
* The payload cannot contain a complete line consisting of `---` or `...`,
  optionally followed by spaces. Both forms are closing delimiters; reconstructed
  Markdown always uses the canonical `---` closing delimiter.
* A payload containing the case-insensitive HTML script end-tag sequence
  `</script>` is unsupported because HTML parsing would end the script element
  early. Do not escape it or claim it round-trips.
* HTML parsing of `type="application/yaml"` is exact and case-sensitive.
* Do not reject a payload because it is invalid YAML. YAML validation is out of
  scope.
* Sanitization and minification (`minify` in `server/src/processing.rs`: Ammonia
  and minify-html) and the client editor (TinyMCE,
  `client/src/tinymce-config.mts`) must keep the YAML element, its `type`
  attribute, and its content unchanged, including across undo/redo and
  copy/paste. The element must not be visible. All other `script` elements are
  still removed, as today.
* Report every explicit conversion error through
  `HtmlToMarkdownWrappedError`, the converter's existing error type.
* Standalone HTML imported without a YAML element follows ordinary conversion.
  Absence alone cannot establish that an external tool deleted metadata.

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
