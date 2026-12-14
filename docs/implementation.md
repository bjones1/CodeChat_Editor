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

<h1 id="cc-ATacxUYcqc">Implementation</h1>

System architecture
-------------------

```graphviz
digraph {
    bgcolor = transparent;
    compound = true;
    node [shape = box];
    subgraph cluster_text_editor {
        label = "Text editor/IDE"
        source_code [label = "Source\ncode", style = dashed];
        CodeChat_plugin [label = "CodeChat\nEditor plugin"];
    }
    subgraph cluster_server {
        label = <CodeChat Editor Server>;
        websocket_server [label = "Websocket\nserver"];
        web_server [label = "Web\nserver"];
    }
    subgraph cluster_client_framework {
        label = "CodeChat Editor Client framework"
        subgraph cluster_client {
            label = "CodeChat Editor Client"
            rendered_code [label = "Rendered document", style = dashed];
        }
    }
    CodeChat_plugin -> websocket_server [label = "NAPI-RS", dir = both, lhead = cluster_server];
    websocket_server -> rendered_code [label = "websocket", dir = both, lhead = cluster_client_framework];
    web_server -> rendered_code [label = "HTTP", dir = both, lhead = cluster_client ];
}
```

Inside the client:

* The Framework exchanges messages with the Server and loads the appropriate
  Client (simple view, PDF view, editor, document-only editor).
* The editor provides basic Client services and handles document-only mode.
* The CodeMirror integration module embeds TinyMCE into CodeMirror, providing
  the primary editing environment.

The entire VSCode interface is contained in the extension, with the NAPI-RS glue
in the corresponding library.

### Capture path

Dissertation capture is a web-service-only path. The VS Code extension stores
the portal-issued capture token in VS Code SecretStorage after the user enters
it through the capture manager or **CodeChat Editor: Enter Capture Token**
command. The token is never written to settings, workspace files, or a JSON
configuration file. The extension keeps only non-secret participant/instance
metadata in VS Code global state and asks CaptureWebService for token status
before recording user events. The participant ID in each event comes from that
status response. The extension also caches the last capture-enabled decision for
the same token hash and service URL, so offline fallback cannot turn a
portal-disabled token back into a recordable state.

When consent, recording, and token status allow capture, the extension sends the
same capture event shape to the local CodeChat server through the existing
NAPI-RS bridge. The server hashes each event's file path, strips known path
fields from the event data, writes the event to a durable
`capture-spool` FIFO directory under VS Code's global extension storage, and
uploads batches to `POST /v1/capture/events` using `Authorization: Bearer
<token>`. CodeChat does not read database credentials from disk and does not
connect directly to PostgreSQL; the database schema under `server/scripts/`
documents the server-side table used by CaptureWebService. The previous local
JSON database-secret configuration path is intentionally removed; any database
writer role or password must remain server-side in the CaptureWebService
deployment. The service endpoint is read only from the user/application-level
`CodeChatEditor.Capture.ServiceBaseUrl` setting; workspace values are ignored so
a repository cannot redirect a stored token. Bearer-token requests require
HTTPS, with `http://localhost` and `http://127.0.0.1` allowed only for local
development. The bundled Rust HTTP client uses `minreq` with the
`https-rustls-probe` and `proxy` features enabled, so HTTPS requests validate
with the host platform certificate store and honor standard proxy environment
variables. Without HTTPS support, AWS HTTPS status checks and event uploads fail
before reaching CaptureWebService and the extension reports the service as
unavailable.

The upload worker deletes spooled events only after the service returns `202`.
After a token has been accepted at least once, transient service or network
failures still allow local recording and keep events queued for retry. Each
spool record includes a non-secret token hash and service URL identity; the
worker uploads only records matching the currently configured token/service, so
events queued under an old token remain local until that matching token is
configured again. Authentication failures pause upload until a valid token is
entered, malformed or oversized events are moved to the spool quarantine
directory, and blocking service calls use bounded request timeouts.

Capture events follow this route through AWS.

```
VS Code extension -> local CodeChat server -> CaptureWebService HTTPS API
  -> API Gateway/Lambda -> SQS -> writer Lambda -> capture.events
```

#### Multi-file capture in schema v3

Each event identifies at most one file by the SHA-256 hash of its local path.
Capture does not enumerate project files or open tabs. The editor's separate
local cache indexes files for cross-references. Hashing the file identifier
does not redact edit contents. The server's `write_code` and `write_doc` diffs
can include changed lines, paths in those lines, and even an entire file when
its contents are replaced.

The translation layer logs only the event type for incoming Capture messages
in debug builds. Other editor diagnostics can include local paths and text.
Review diagnostic logs before sharing them.

The extension records `file_focus_changed` independently of preview rendering.
Switching quickly from A to B and back to A records both transitions. Changing
the active editor's column also counts, even if the file stays the same.
When VS Code reports no active text editor, the event has no file hash.
`switch_pane` records transitions between documentation and code, which can
also occur within one file.

Moving directly from documentation in A to documentation in B ends A's
`doc_session` and starts a segment for B. Both share an `activity_episode_id`.
The first `segment_index` is zero and each file change increments it.
Changing only the editor group leaves the segment running. Moving to code
or losing the active text editor ends the episode. Ending a documentation
segment keeps recording active. Pausing recording or withdrawing consent
discards any open segment without uploading a new duration.

Study commands and reflection events follow earlier file changes in the
extension's send queue. Pausing invalidates pending activity. Withdrawing
consent signals the local server before checking token status over HTTP.
Replacing a token stops the old recording before the new credentials are
stored. A different participant gets a new session ID and sequence counter,
and recording resumes with the editor that is active after verification.

The extension snapshots the time and editor context before queuing a focus
change. Segment durations measure elapsed time and may include idle time.
The local server sends that timestamp as `client_event_time` when available
and valid. For server-generated writes and missing or invalid times, it
uses the time it observed the event.

<h2 id="an-implementation">Architecture</h2>

Overall, the code is something like this:

### Client/server partitioning

Doc blocks consist of Markdown augmented with custom HTML elements which provide
authoring support. Some of these elements depend only on information in the
current page. For example, a GraphViz graph tag transforms the graph provided in
its tag into an SVG; it doesn't need information from other files. Other
elements, such as a cross-reference tag, depend on information from other pages
(in this case, the page containing the referenced item). The client lacks the
ability to access other files, while the server has direct access to these
files. Therefore, the overall strategy is:

* On page load, the server transforms custom tags which depend on information
  from other pages into tags which include this information. For example, a
  cross-reference tag might be transformed into a hyperlink whose link text
  comes from the cross-reference on another page.
* The client them defines a set of
  [Web Components](https://developer.mozilla.org/en-US/docs/Web/Web_Components)
  which implement custom tags which only need local information. For example, a
  GraphViz custom tag renders graphs based on a description of the graph inside
  the tag. Likewise, MathJax interprets anything in matching math delimiters
  (`<span class="math math-inline mceNonEditable">...</span>`, for example),
  then transforms it back to text before saving.
* On save, the client sends its text back to the server, which de-transforms
  custom tags which depend on information from other pages. If de-transforms
  disagree with the provided text, then re-load the updated text after the save
  is complete. For example, after inserting an auto-titled link, the auto-titled
  text is missing; a save/reload fixes this.

### Page processing pipeline

On load:

* Classify the file; inputs are mutable global state (which, if present,
  indicates this is a project build), if the file is a TOC, the file's binary
  data, and the file's path. Output of the classification: binary, raw text, a
  CodeChat document (a Markdown file), or a CodeChat file.

The load processing pipelines for CodeChat files:

* (CodeChat files only) Run pre-parse hooks: they receive source code, file
  metadata. Examples: code formatters. Skip if cache is up to date.
* (CodeChat files only) Lex the file into code and doc blocks.
* Run post-parse hooks: they receive an array of code and doc blocks.
* Transform Markdown to HTML.
* Run HTML hooks:
* Determine next/prev/up hyperlinks based on this file's location in the TOC.
* Transform the code and doc blocks into CodeMirror's format.

We want a clean separate between the webserver and the processing pipeline. The
webserver should provide I/O between the local file system and the client, but
do little processing. The processing pipeline should not perform I/O. Therefore:

* On load, the webserver receives a request for a file. It should gather and
  pass the following to the page processor:
  * The loaded file as text (or an Err result).
  * The global state (empty if this isn't a project build).
  * The pathname of the file.
  * If this file should be processed as a TOC or not.
* The page processor returns:
  * An Enum with the file's contents:

On save:

* Transform the CodeMirror format back to code and doc blocks.
* Run HTML hooks:
  * Update the cache for the current file. Mark the file as "dirty" (reload
    needed) if any changes are made.
  * Check tags whose contents depend on data from other files; if the contents
    differ, mark the file as dirty.
  * Transform HTML to Markdown.
* Run post-parse hooks; mark the file as dirty if any changes are made.
* De-lex the file into source code.
* Run pre-parse hooks; mark the file as dirty if any changes are made.
* Save the file to disk.
* If dirty, re-load the file.

### IDE/editor integration

The IDE extension client (IDE for short) and the CodeChat Editor Client (or
Editor for short) exchange messages with each other, mediated by the CodeChat
Server. The Server forwards messages from one client to the other, translating
as necessary (for example, between source code and the Editor format).

#### Architecture

**Reviewed to here**

Clients always come in pairs: one IDE client is always paired with one CodeChat
Editor client. The server uses a set of queues to decouple websocket protocol
activity from the core processing needed to translate source code between a
CodeChat Editor Client and an IDE client. Specifically, one task handles the
receive and transmit function for the websocket:

* The task sends a periodic ping to the CodeChat Editor Client or the IDE
  client, then waits for a pong, closing the connection if the pong isn't
  received in a timely manner. This helps detect a broken websocket connection
  produced when a computer is put to sleep then wakes back up.
* Likewise, the task responds to a ping message from the CodeChat Editor Client
  by sending a pong in response.
* It tracks messages sent and produces an error message if a sent message isn't
  acknowledged within a timeout window.
* If the websocket is closed without warning, the websocket stores the relevant
  data so that it can resume when the client reconnects to it.
* If the websocket is closed purposefully (for example, by closing a CodeChat
  Editor Client tab in a web browser), the receive task detects this and shuts
  down the websocket along with the associated IDE client tasks.

To decouple these low-level websocket details from high-level processing (such
as translating between source code and its web equivalent), the websocket tasks
enqueue all high-level messages to the processing task; they listen to any
enqueued messages in the client or ide queue, passing these on via the websocket
connection.

Simplest non-IDE integration: the file watcher.

* On startup, it sends the current file to the CodeChat Editor.
* It uses a file watcher to send update commands when the current file changes.
* It writes a file to disk when it receives an update command.
* It closes the editor if the file is deleted or moved.

Simplest IDE integration:

* On startup, it sends the current file to the CodeChat Editor.
* It sends update commands if edits are made in the IDE, when scrolling, or when
  the active editor changes.
* It updates the IDE contents or opens a new file when it receives a update
  command.

More complex IDE integration: everything that the simple IDE does, plus the
ability to toggle between the IDE's editor and the CodeChat Editor.

Build system
------------

The app needs build support because of complexity:

* The client's NPM libraries need patching and some partial copying.
* After building a release for a platform, client/server binaries must be copied
  to the VSCode extension, then a release published for that platform.

So, this project contains Rust code to automate this process -- see the
[builder](../builder/Cargo.toml). The `bt` script simplifies invoking the
builder.

<h3
  data-gather="cc-T6v4Yb2tCo cc-MhYeYCCTxn cc-T3IsnVlz14 cc-ENVtePRoYi cc-ZTqrakWBqI"
  id="cc-1s8bUScadp"
><code>bt</code> (build tool) script</h3>

Misc topics
-----------

### <a id="Client-simple-viewer"></a>CodeChat Editor Client Viewer Types

The Client supports several classes of files:

* Source files, rendered as intermingled code/doc blocks.
* Document-only files -- these contain only Markdown and typically have a file
  extension of `.md`.
* Unsupported text files -- the CodeChat Editor cannot edit some files, such as
  miscellaneous text files, unsupported languages, images, video, etc. The
  simple viewer displays (without allowing editing) these files as raw text in
  the browser, though wrapped in the appropriate project structure (with a TOC
  on the left).
* PDFs, where a plugin viewer for VSCode provides rendering, since the built-in
  browser doesn't.

### Broken fences (Markdown challenges)

All Markdown blocks are terminated by a blank line followed by unindented
content, except for fenced code blocks and some types of HTML blocks. To ensure
that doc blocks containing an opening fence but no matching closing fence, or a
start HTML tag but no closing tag, are properly closed (instead of affecting the
remainder of the doc blocks), the editor injects closing tags and fences after
each doc block, then repairs them (if needed, due to a missing closing fence) or
removed them. This means that some HTML tags won't be properly closed, since the
closing tags are removed from the HTML. This is fixed by later HTML processing
steps (currently, by TinyMCE), which properly closes tags.

### Cursor tracking

Ideally, both the scroll location and the cursor position/current selection
would be synced between the IDE and the Client. However, it's difficult to
maintain the selection through a number of transformations which occur between
the IDE and Client.

#### Client to IDE selection sync

One approach to maintaining the selection through these transformations is to
insert a marker character in the Client, transform this to the IDE, then recover
the line number of the marker, removing it after the transformations. However,
this requires sending updated text each time the cursor moves; for a Markdown
document, this means sending the entire document. Therefore, this approach is
impractical.

A second approach is to store the selection as offsets with the HTML DOM in the
Client; the server then re-parses the DOM, inserts a marker, performs
transformations, then recovers the line number and removes the marker. This is
the approach taken.

However, this leads to several challenges: whitespace differences in HTML are
often not rendered, but produce different DOMs. TinyMCE minifies incoming HTML,
adds additional nodes and attributes for editing, then removes these and
de-minifies when retrieving the HTML from the editor. Again, this produces
dissimilar DOMs.

To overcome this, the Server uses a minifier that produces similar results to
TinyMCE's minifier, so that the HTML DOM before edits will be very similar. 
HTML from TinyMCE is taken in raw form, preserving the DOM; the Server then
removes TinyMCE attributes and tags as an initial transformation step. The few
differences not corrected by this process are fixed via (kludgy) string
replacements when comparing HTML between a re-translation from the Server and
the Client's updated text.

Future work
-----------

### Table of contents

* While the TOC file must be placed in the root of the project, it will be
  served alongside pages served from subdirectories. Therefore, place this in an
  iframe to avoid regenerating it for every page.

* The TOC is just Markdown. Numbered sections are expressed as nested ordered
  lists, with links to each section inside these lists.

* All numbering is stored internally as a number, instead of the corresponding
  marker (I, II, III, etc.). This allows styles to customize numbering easily.

  * Given an `a` element in the TOC, looking through its parents provides the
    section number. Given an array of section numbers, use CSS to style all the
    headings. Implement numbering using CSS variables, which makes it easy for a
    style sheet to include or exclude section numbers:

    `:root {` `--section-counter-reset: s1 4 s2 5;` `--section-counter-content:
    counter(s1, numeric) '-' counter(s2, numeric);` `}`

    `h1::before {` `counter-reset: var(--section-counter-reset);` `content:
    var(--section-counter-content);` `}`

### Numbering

On a page, the local TOC numbering comes only from heading tags. The CSS (which
would adding numbering to selected headings) must be kept in sync with the code
which infers the numbering. A simple value (4, meaning h1-h4 are numbered) is
all the code needs. How to do this?

On the TOC, numbering may come from both heading tags and ordered lists, again
based on the CSS. Numbered headings should be included in the numbering,
followed by ordered list numbering.

### Settings

The settings should be configurable from a nice GUI. I like the VSCode idea --
make it easy to add more config values. Settings should also be available for
plug-ins. Store the config values in a bare JSON file; provide a web-based GUI
with descriptions of each setting.

* Files/directories to process/ignore
* Header/footer info (name, version, copyright, etc.)
* The programming language, markup language, and spellchecker language for each
  source file.
* Text wrap width when saving.
* Visual styling (theme/style sheets, color, fonts, size of TOC sidebar,
  location of sidebar, etc.).
* HTML `<head>` modifications: CSS/JS to add to all pages/a set of pages.
* Depth of headings to include in the page-local TOC.
* Auto-reload if modified externally or not
* Tabs vs spaces; newline type
* Substitutions

## <a id="core-developmnt-priorities"></a>Core development priorities

1. Bug fixes
2. Book support

### <a id="next-steps"></a>Next steps

1. Implement caching for all anchors/headings.
2. Implement author support: TOC, auto-titled links.
3. Implement a good GUI for inserting hyperlinks.
4. Better support for template literals.
5. Decide how to handle nested block comments.
6. Define the architecture for IDE extensions/plug-ins. Goal: minimize
   extension/plug-in complexity.
7. Define desired UI behavior. Priority: auto-reload; dirty document detection;
   auto-backup.
8. Propose visual styling, dark mode, etc.

### To do

1. Open the TOC as a single-file edit? If not, at least hide the sidebar, since
   that's redundant.

### Open questions

* I'd like to be able to wrap a heading and associated content in a `<section>`
  tag. This is hard to do -- if a heading appears in the middle of an indented
  comment, then need special processing (close the section, then the indent,
  then restart a new indent and section). In addition, it requires that code is
  nested inside doc blocks, which is tricky. However, I would like to do this.
* How to handle images/videos/PDFs/etc. when file are moved? Currently, we
  expect the user to move them as well. There's not an easy way to tag them with
  an unique ID, then refer to them using that ID than I can think of.
* Config file format: I really like and prefer Python's strictyaml. Basically, I
  want something that includes type validation and allows comments within the
  config file. Perhaps JSON with a pre-parse step to discard comments then
  [JSON Typedef](https://jsontypedef.com/)? Possibly, vlang can do this
  somewhat, since it wants to decode JSON into a V struct.

Organization
------------

### Client

As shown in the figure below, the CodeChat Editor Client starts with
`client/package.json`, which tells
[NPM](https://en.wikipedia.org/wiki/Npm_(software)) which JavaScript libraries
are used in this project. Running `npm update` copies these libraries and all
their dependencies to the `client/node_modules` directory. The CodeChat Editor
Client source code (see [CodeChatEditor.mts](../client/src/CodeChatEditor.mts))
imports these libraries.

Next, [esbuild](https://esbuild.github.io/) analyzes the CodeChat Editor client
based by transforming any [TypeScript](https://www.typescriptlang.org/) into
JavaScript then packaging all dependencies (JavaScript, CSS, images, etc.) into
a smaller set of files. At a user's request, the CodeChat Editor Server
generates HTML which creates an editor around the user-requested file. This HTML
loads the packaged dependencies to create the CodeChat Editor Client webpage.

```graphviz
digraph {
    JS_lib [label = "JavaScript libraries"]
    "package.json" -> JS_lib [label = "npm update"]
    JS_lib -> esbuild;
    CCE_source [label = "CodeChat Editor\nClient source"]
    JS_lib -> CCE_source [label = "imports"]
    CCE_source -> esbuild
    esbuild -> "Bundled JavaScript"
    esbuild -> "Bundle metadata"
    "Bundle metadata" -> "HashReader.mts"
    "HashReader.mts" -> server_HTML
    CCE_webpage [label = "CodeChat Editor\nClient webpage"]
    "Bundled JavaScript" -> CCE_webpage
    server_HTML [label = "CodeChat Editor\nServer-generated\nHTML"]
    server_HTML -> CCE_webpage
}
```

Note: to edit these diagrams, use an
[HTML entity encoder/decoder](https://mothereff.in/html-entities) and a Graphviz
editor such as [Edotor](https://edotor.net/).

TODO: GUIs using TinyMCE. See the
[how-to guide](https://www.tiny.cloud/docs/tinymce/6/dialog-components/#panel-components).

Code style
----------

JavaScript functions are a
[disaster](https://dmitripavlutin.com/differences-between-arrow-and-regular-functions/).
Therefore, we use only arrow functions for this codebase.

Other than that, follow the
[MDN style guide](https://developer.mozilla.org/en-US/docs/MDN/Writing_guidelines/Writing_style_guide/Code_style_guide/JavaScript).

Client modes
------------

The CodeChat Editor client supports four modes:

* Edit:
  * Document only: just TinyMCE to edit a pure Markdown file.
  * Usual: the usual CodeMirror + TinyMCE editor
* View:
  * For a ReadTheDocs / browsing experience: clicking on links navigates to them
    immediately, instead of placing the cursor in them as Edit mode does. Still
    use CodeMirror for syntax highlighting, collapsing, etc.
* <a id="Client-simple-viewer"></a>Simple viewer:
  * For text or binary files that aren't supported by the editor. In project
    mode, this displays the TOC on the left and the file contents in the main
    area; otherwise, it's only the main area. See: \<gather here>.

Link navigation
---------------

Note: this section is specification; all other sections are documentation.

In Edit mode, a source file has one TinyMCE editor, which the Client moves into
a doc block when that block gains focus; it stays there until another doc block
gains focus. Since TinyMCE runs inline, nothing marks which block holds it, so
links must behave alike in every doc block. In the block holding TinyMCE, a
click or tap on a link places the cursor (or selects the link's non-editable
element) without following it, while a Ctrl+click (Cmd+click on macOS) follows
it. In any other doc block, the browser would follow the link on a plain click
and open it in a new tab on a Ctrl+click. Instead, the Client makes a plain
click or tap move TinyMCE into that block, placing the cursor where the click
landed, or beside the link's non-editable element, since TinyMCE keeps the
cursor out of non-editable content. A Ctrl+click follows the link, as in the
block holding TinyMCE. Focusing a link from the keyboard, as the Tab key does,
likewise moves TinyMCE into its block, placing the cursor at the link's start.

The Client, not TinyMCE's link plugin, follows every link, through `followLink`:
a link to an id scrolls the element with that id into view, a link to a CodeChat
Editor file loads through `saveThenNavigate`, and an external link opens through
the IDE in VSCode or in a new tab in a browser. This covers a Ctrl+click in any
doc block; Alt+Enter in the block holding TinyMCE, which follows the link
holding the start of the selection, or else the first link in the selection; and
the "Open link" item of the context menu for a link in the block holding
TinyMCE, whether or not the link is editable (see
<xref ref="cc-srNQxJ2znz"></xref>).

The one exception is a Ctrl+click, in a browser, on an external link in a doc
block which doesn't hold TinyMCE: the Client leaves that click to the browser,
which opens the link as the click's modifier keys ask, such as in a background
tab. The browser follows no link in editable content, and TinyMCE cancels a
click in non-editable content, so in the block holding TinyMCE, `followLink`
opens an external link in a new tab itself.

TODO: the "Open link" button of the link plugin's quick link form, which the
quick toolbar's link button opens, follows a link to an id itself, searching
only the block holding TinyMCE. Route it through `followLink` once `followLink`
finds an id anywhere in the current file (see the TODO in `followLink`).

TODO: a right click or long press on a link in a doc block which doesn't hold
TinyMCE should show TinyMCE's context menu (see
<xref ref="cc-srNQxJ2znz"></xref>). Remove this once
`test_open_non_editable_link_py_unfocused` passes without its `ignore`.

Misc
----

Eventually, provide a read-only mode with possible auth (restrict who can view)
using JWTs; see
[one approach](https://auth0.com/blog/build-an-api-in-rust-with-jwt-authentication-using-actix-web/).

A better approach to make macros accessible where they're defined, instead of at
the crate root: see
[SO](https://stackoverflow.com/questions/26731243/how-do-i-use-a-macro-across-module-files/67140319#67140319).
