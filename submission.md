Project 2 submission
====================

Team name: `<filetoc>` support 1

The specification consists of the file
[server/src/processing/filetoc-spec.md](server/src/processing/filetoc-spec.md).

Draft submission
================

Baisangur Yunussov
------------------

GitHub userid: Megabyte135

### Contributions

Wrote the initial `<filetoc>` specification and ran three LLM review rounds on
it, fixing the findings, and set up the team's fork, branch, and this
submission file.

### Build and run test

The first `./bt build` failed because `cargo-nextest` was missing; `./bt
install` then failed on `npm install -g pnpm` (no write access to the system npm
prefix), and succeeded when rerun with `NPM_CONFIG_PREFIX=$HOME/.local`,
installing pnpm, cargo-binstall, cargo-nextest, and the other tools. After that,
`./bt build` completed: it built the Rust server and builder, generated the
TypeScript bindings, bundled the Client with esbuild, and type-checked the
VSCode extension, with only warnings (unused dependencies `test_utils` and
`tracing-subscriber`, one unreachable call). Running the standalone server with
`cargo run -- --port 8765 serve` in `extensions/standalone` started the Actix
webserver, and a request for `/fw/fsb/<repo>/toc.md` returned HTTP 200 with the
rendered page.

### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 15       | Child elements moved after the tag instead of discarded; missing `data-content` keeps the text; htmd, ammonia, and TinyMCE requirements stated; errors decided by the cache only (directory error dropped); `<filetoc>` in fragments is an error; paths keyed by lexical normalization; indentation, path-escape, self-link, and empty-title edge cases defined |
| 2     | 11       | Odd-indent and tab placement made consistent; comments moved out like elements; `data-content` holds escaped inner HTML; `<filetoc>` in a paragraph is an error; only non-error fragments in source files disable a `<filetoc>`; exact-case lookup and `\` rejected; TinyMCE `whitespace_elements` and dprint wrapping covered; transient errors during the initial walk acknowledged |
| 3     | 13       | Blank lines omitted on save and blank lines around the block only where needed; dehydration parses `data-content` as HTML; inline `<filetoc>` written back unchanged; `href` percent-encoded after `relative_url`; nesting uses the placed level; empty `<filetoc>` renders nothing; TinyMCE attributes match `xref` |

### Last specification review

Prompting Claude Opus 5.5, running as a Claude Code subagent with a fresh
context, with the prompt below (the output path is shortened from a scratch
directory)

> Review the specification in server/src/processing/filetoc-spec.md of the
> repository at /mnt/library/repos/codechat_editor, writing findings to
> review-3.md. Review only that file. Check it for contradictions, ambiguities,
> missing edge cases, and inconsistencies with the existing design it builds on
> (server/src/processing/cache-spec.md, server/src/processing.rs,
> server/src/processing/cache.rs, client/src/tinymce-config.mts, and the
> Markdown/htmd conversion). Do not edit any repository file. Report only
> relevant findings; do not propose large rewrites or extra features — the spec
> should stay minimal. Format: a numbered list; each finding gives a short
> title, the spec line(s) it concerns, the problem, and a minimal suggested fix.
> End your final reply with the total finding count and a one-line summary of
> each finding.

produced the following output; strikethrough indicates LLM output that I
deemed incorrect or irrelevant. Finding 2 was struck as
overspecification: classifying NUL bytes, invalid UTF-8, drive letters, and URL
schemes adds rules for inputs which don't occur in a TOC, and the existing
"absolute path or URL" error already covers the intent.

1. **Backslash error missing from the error list** (L52-53 vs L154-155)
   - Problem: Syntax says a `\` in a path is an error. The Errors list (fragment, query, absolute, URL, invalid escape) leaves it out, so the two sections disagree on the full set of path errors.
   - Fix: add "contains a `\`" to the second bullet of Errors.

2. ~~**Order of path checks and what "absolute"/"URL" mean** (L50-55, L64-67)~~
   - ~~Problem: the spec says when the fragment/query check runs (before decoding) but not when the `\` check runs. A `%5C` decodes to `\`, `%2F` to `/` and `%00` to NUL, and `%FF` decodes to bytes that aren't UTF-8; none of these is classified. "Absolute" is undefined across platforms: `Path::is_absolute("/x")` is false on Windows, and `C:/x` is absolute only there. "A URL" is also undefined.~~
   - ~~Fix: one sentence. For example: "After decoding, a path containing `\` or NUL, or which isn't valid UTF-8, is an error. A path is absolute if it starts with `/` or a drive letter. It is a URL if it starts with `scheme:`."~~

3. **"Whitespace" is undefined** (L47-48, L56, L63)
   - Problem: Rust's `trim()` strips Unicode whitespace, NBSP included, but HTML does not treat NBSP as whitespace. "Leading spaces" doesn't say whether U+0020 is the only character that counts. cache-spec settles the same question for `<xref>` by using ASCII whitespace (processing.rs ~L1987).
   - Fix: say "ASCII whitespace" for trimming and skipping, and "U+0020" for the indent count. A leading indent containing any other whitespace is handled like a tab.

4. **Ambiguous reference level for nesting** (L57-62)
   - Problem: "at most one level deeper than the previous line" and "the deepest level allowed" don't say whether the previous line's written level or its placed (corrected) level is used. The two give different trees after an invalid line.
   - Fix: state "the previous line's placed level".

5. **Blank lines in the stored text break the saved Markdown** (L46-49, L85-88, L184-190)
   - Problem: Syntax allows (and skips) whitespace-only lines, and a `<filetoc>` edited in the TinyMCE source view can contain them. The htmd handler is required to emit "the stored lines unchanged". A whitespace-only line is a CommonMark blank line, so it ends the type-7 block. The next load then splits the list and moves the rest out of the `<filetoc>`, silently changing the document.
   - Fix: the handler omits lines that are empty after trimming. They carry no meaning, per L47-48.

6. **`<filetoc>` in phrasing context is underspecified and contradicts the handler** (L89-91, L184-190)
   - Problem:
     - Only `<p>` is named, but a `<ul>` is just as invalid inside an `<h1>`-`<h6>`, `<a>`, `<span>` and so on, for example in raw HTML.
     - The spec doesn't say whether such a `<filetoc>` records listings.
     - The handler is told to always emit a block (blank line, tag, lines, tag, blank line). For a `<filetoc>` inside a `<p>` this splits the paragraph on save. The text in that case has also lost its indentation, since CommonMark strips leading spaces of paragraph lines.
   - Fix: say "whose parent accepts only phrasing content (such as `<p>` or a heading)". Add "it records no listings, and the Markdown handler writes it inline, unchanged". Alternatively, state explicitly that saving deliberately converts it to a block.

7. **`href` "as for a cross-reference, percent-encoded" doesn't match the existing code** (L125-126)
   - Problem: `relative_url` (processing.rs L2381) doesn't percent-encode, so cross-reference hrefs today are raw paths. "As for a cross-reference" therefore contradicts "percent-encoded", and the set of characters to encode is not given. Since paths are decoded (L53-55), a file named `a#b.md` or `50%.md` needs `#`, `?`, `%` and space encoded to round-trip.
   - Fix: "computed by `relative_url`, as for a cross-reference, then percent-encoded (at least `%`, `#`, `?`, and space)".

8. **Dehydration wording treats serialized HTML as text** (L171-176)
   - Problem: `data-content` holds the *serialized* inner HTML (escaped). Dehydration "replaces the element's children with the text from `data-content`". Inserting it as a text node would escape it twice, so `&amp;` would become `&amp;amp;` on every save. Two smaller inaccuracies:
     - html5ever's text serializer also escapes `>` and NBSP, not just `&` and `<`.
     - The spec doesn't say whether serialization happens before or after non-text children are moved out (L71-74).
   - Fix: say "parsed as HTML, as for an `<xref>`" (`parse_html_fragment`), drop "with `&` and `<` escaped", and add "after non-text children are moved out".

9. **Missing `data-content` on a hydrated element** (L177-180)
   - Problem: "the element's text is kept as is" is clear for a freshly typed `<filetoc>`. It isn't for a hydrated one that lost `data-content`, for example by deleting the attribute in the source view. That element's children are the generated `<ul>`, and "its text" could be read as its text content, i.e. the link titles. That would save titles as paths.
   - Fix: "only its direct text children are kept; element children, which are generated, are dropped".

10. **Self-listing bullets contradict each other** (L125-132)
    - Problem: L127-128 defines a special case for a self-listing (the `href` is the file's own name), then L131-132 says a self-listing "needs no special case". There are two separate bullets on the same topic.
    - Fix: merge them, and change the second to "needs no special case for outdating: ...".

11. **Empty `<filetoc>` renders an empty `<ul>`** (L96-113, L46-49)
    - Problem: a `<filetoc>` with no non-skipped lines, such as `<filetoc></filetoc>` just typed, would render `<ul></ul>`. TinyMCE removes empty elements, so the Client's HTML never matches and the Server re-translates constantly. cache-spec L80-82 documents the same cost for an empty `<span>`.
    - Fix: "a `<filetoc>` with no lines renders no list (an empty element)".

12. **TinyMCE attribute list deviates from the `<xref>` precedent** (L194-199)
    - Problem: the existing config allows `xref[contenteditable|ref]` without `data-content` (tinymce-config.mts L151), and `data-*` attributes survive without it. Listing `data-content` only for `filetoc` is inconsistent. Also, `whitespace_elements` replaces TinyMCE's default list rather than adding to it, and "keeping TinyMCE's defaults" doesn't say what that list is.
    - Fix: use `filetoc[contenteditable]` to match `xref`, or note why it differs. Spell out the default list (`pre script noscript style textarea video audio iframe object code`) followed by `filetoc`.

13. **Mandatory blank lines inside a list item make a tight list loose** (L185-188)
    - Problem: inside a list item, a blank line between the `<filetoc>` and adjoining content makes the whole list loose under CommonMark. The next load then wraps every item's text in `<p>`, so the document's rendering changes on its first save. The blank line is needed only where a paragraph would otherwise be absorbed into, or interrupted by, the HTML block. An HTML block also ends when its container ends.
    - Fix: "preceded and followed by a blank line where it adjoins other content in the same container".

Total: 13 findings.

(Team member 2 name)
--------------------

GitHub userid: (team member 2's GitHub userid)

### Contributions

(Team member 2's contributions)

### Build and run test

(Summarized LLM output)

### Specification review rounds

(Table showing spec review rounds)

### Last specification review

(LLM and prompt used)

(LLM output, possibly with strikethrough)

(Team member 3 name)
--------------------

(Same sections as Team member 1)

(Team member 4 name)
--------------------

(Same sections as Team member 1)

Final submission
================

Baisangur Yunussov
------------------

GitHub userid: Megabyte135

### Contributions

(Contributions)

### Specification review rounds

(Table showing spec review rounds)

### Last specification review

(LLM and prompt used)

(LLM output, possibly with strikethrough)

### Implementation review rounds

(Table showing implementation review rounds)

### Last implementation review

(LLM and prompt used)

(LLM output, possibly with strikethrough)

(Team member 2 name)
--------------------

(Same sections as Team member 1)

(Team member 3 name)
--------------------

(Same sections as Team member 1)

(Team member 4 name)
--------------------

(Same sections as Team member 1)
