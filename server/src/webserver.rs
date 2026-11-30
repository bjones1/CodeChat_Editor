// The CodeChat Editor, a word processor for software developers.<br>Copyright
// (C) 2024-2026 Bryan A. Jones.
//
// This file is part of the CodeChat Editor. The CodeChat Editor is free
// software: you can redistribute it and/or modify it under the terms of the GNU
// General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// The CodeChat Editor is distributed in the hope that it will be useful, but
// WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
// FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more
// details.
//
// You should have received a copy of the GNU General Public License along with
// the CodeChat Editor. If not, see
// [http://www.gnu.org/licenses](http://www.gnu.org/licenses).
//! `webserver.rs` -- Serve CodeChat Editor Client webpages
//! =======================================================
// Submodules
// ----------
#[cfg(test)]
pub mod tests;

// Imports
// -------
//
// ### Standard library
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
    env, fs,
    hash::BuildHasher,
    io,
    net::SocketAddr,
    path::{self, Component, MAIN_SEPARATOR_STR, Path, PathBuf, Prefix},
    string::FromUtf8Error,
    sync::{Arc, LazyLock, Mutex},
    time::Duration,
};

// ### Third-party
use actix_files;

use actix_web::{
    App, HttpRequest, HttpResponse, HttpServer,
    dev::{Server, ServerHandle, ServiceFactory, ServiceRequest},
    error::Error,
    get,
    http::header::{ContentType, DispositionType},
    middleware,
    web::{self, Data},
};

use actix_web_httpauth::{extractors::basic::BasicAuth, middleware::HttpAuthentication};
use actix_ws::{AggregatedMessage, CloseCode, CloseReason};
use bytes::Bytes;
use dunce::simplified;
use futures_util::StreamExt;
use htmlize::{escape_attribute, escape_text};
use indoc::formatdoc;
use log::{LevelFilter, error, info, warn};
use log4rs::{
    self,
    config::{Deserializers, load_config_file},
};
use lru::LruCache;
use mime::Mime;
use mime_guess;
use path_slash::PathBufExt;
use serde::{Deserialize, Serialize};
use serde_json;
use tokio::{
    fs::File,
    io::AsyncReadExt,
    process::Command,
    select,
    sync::{
        mpsc::{Receiver, Sender},
        oneshot,
    },
    task::JoinHandle,
    time::{Instant, MissedTickBehavior, interval_at, sleep},
};
use ts_rs::TS;
use url::Url;

// ### Local
//use crate::capture::EventCapture;
use crate::processing::{
    CodeChatForWeb, SourceToCodeChatForWebError, TranslationResultsString,
    cache::{CacheMap, cache_map_capacity},
    find_path_to_toc, source_to_codechat_for_web_string,
};

use crate::capture::{
    CaptureEvent, CaptureEventWire, CaptureStatus, EventCapture, generate_capture_event_id,
    hash_capture_path,
};

use chrono::Utc;

// Data structures
// ---------------
//
// ### Data structures supporting a websocket connection between the IDE, this
//
// server, and the CodeChat Editor Client
/// Provide queues which send data to the IDE and the CodeChat Editor Client.
#[derive(Debug)]
pub struct WebsocketQueues {
    pub from_websocket_tx: Sender<EditorMessage>,
    pub to_websocket_rx: Receiver<EditorMessage>,
    pub pending_messages: HashMap<u64, JoinHandle<()>>,
}

#[derive(Debug)]
/// Since an `HttpResponse` doesn't implement `Send`, use this as a simply proxy
/// for it. This is used to send a response to the HTTP task to an HTTP request
/// made to that task. Send: String, response
pub struct ProcessingTaskHttpRequest {
    /// The URL provided by this request.
    pub url: String,
    /// The path of the file requested.
    pub file_path: PathBuf,
    /// Flags for this file: none, TOC, raw.
    pub flags: ProcessingTaskHttpRequestFlags,
    /// True if test mode is enabled.
    is_test_mode: bool,
    /// A queue to send the response back to the HTTP task.
    pub response_queue: oneshot::Sender<SimpleHttpResponse>,
}

#[derive(Debug, PartialEq)]
pub enum ProcessingTaskHttpRequestFlags {
    // No flags provided.
    None,
    // This file is a TOC.
    Toc,
    /// This should be sent as the raw file.
    Raw,
}

/// Since an `HttpResponse` doesn't implement `Send`, use this as a proxy to
/// cover all responses to serving a file.
#[derive(Debug)]
pub enum SimpleHttpResponse {
    /// Return a 200 with the provided string as the HTML body.
    Ok(String),
    /// Return an error as the HTML body.
    Err(SimpleHttpResponseError),
    /// Serve the raw file content, using the provided content type.
    Raw(String, Mime),
    /// The file contents are not UTF-8; serve it from the filesystem path
    /// provided.
    Bin(PathBuf),
}

/// What a page served by `file_to_response` shows, which the processing task
/// tracks in order to update that page later.
#[derive(Debug)]
pub enum ServedContents {
    /// The page is a Client, which this `Update` populates with the file's
    /// contents.
    Client(UpdateMessageContents),
    /// The page is the TOC shown in a sidebar, which consists of this HTML.
    Toc(String),
}

// List all the possible errors when responding to an HTTP request. See
// [The definitive guide to error handling in Rust](https://www.howtocodeit.com/articles/the-definitive-guide-to-rust-error-handling).
#[derive(Debug, thiserror::Error)]
pub enum SimpleHttpResponseError {
    #[error("Error opening file")]
    Io(#[from] io::Error),
    #[error("Project path {0:?} has no final component.")]
    ProjectPathShort(PathBuf),
    #[error("Path {0:?} cannot be translated to a string.")]
    PathNotString(PathBuf),
    #[error("Path {0:?} is not a project.")]
    PathNotProject(PathBuf),
    #[error("Bundled file {0} not found.")]
    BundledFileNotFound(String),
    #[error("Lexer error: {0}.")]
    LexerError(#[from] SourceToCodeChatForWebError),
}

/// Define the data structure used to pass data between the CodeChat Editor
/// Client, the IDE, and the CodeChat Editor Server.
#[derive(Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct EditorMessage {
    /// A value unique to this message; it's used to report results
    /// (success/failure) back to the sender.
    pub id: f64,
    /// The actual message.
    pub message: EditorMessageContents,
}

/// Define the data structure used to pass data between the CodeChat Editor
/// Client, the CodeChat Editor IDE extension, and the CodeChat Editor Server.
#[derive(Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub enum EditorMessageContents {
    // #### These messages may be sent by either the IDE or the Client.
    /// This sends an update; any missing fields are unchanged. Valid
    /// destinations: IDE, Client.
    Update(UpdateMessageContents),
    /// Specify the current file to edit. Valid destinations: IDE, Client.
    CurrentFile(
        // A path/URL to this file.
        String,
        // True if the file is text; False if it's binary; None if the file's
        // type hasn't been determined. This is only used by the IDE, which
        // needs to know whether it's opening a text file or a binary file. When
        // sending this message, the IDE and Client can both send `None`; the
        // Server will determine the value if needed.
        Option<bool>,
    ),
    /// Record an instrumentation event. Valid destinations: Server.
    Capture(Box<CaptureEventWire>),

    // #### These messages may only be sent by the IDE.
    /// This is the first message sent when the IDE starts up. It may only be
    /// sent at startup. Valid destinations: Server.
    Opened(IdeType),
    /// Request the Client to save any unsaved data then close. Valid
    /// destinations: Client.
    RequestClose,

    // #### This message may only be sent by the Client to the Server.
    /// Open the provided URL in a web browser. This is used from within
    /// plugins/extensions (such as VSCode), where the Client is prohibited from
    /// opening a new browser tab/window.
    OpenUrl(String),

    // #### These messages may only be sent by the Server.
    /// Ask the IDE if the provided file is already loaded. The IDE should
    /// always respond to this with a `ResultOkTypes::LoadFile` message. If the
    /// file was loaded, the IDE responds with `Some((` contents of file,
    /// version of file `))`; if the was isn't loaded, it responds with `None`.
    /// The boolean value accompanying this message Valid destinations: IDE.
    LoadFile(
        // Path to the file to load.
        PathBuf,
        // `is_current` - true if this is the current file being edited/viewed
        // by the Client.
        bool,
    ),
    /// This may only be used to respond to an `Opened` message; it contains the
    /// HTML for the CodeChat Editor Client to display in its built-in browser.
    /// Valid destinations: IDE.
    ClientHtml(String),
    /// Replace the contents of the TOC in the Client's sidebar with the
    /// provided HTML, the TOC re-rendered after a change which outdated it.
    /// Valid destinations: Client.
    UpdateToc(String),
    /// Sent when the IDE or Client websocket was closed, indicating that the
    /// unclosed websocket should be closed as well. Therefore, this message
    /// will never be received by the IDE or Client. Valid destinations: Server.
    Closed,

    // #### This message may be sent by anyone.
    /// Sent as a response to any of the above messages, reporting
    /// success/error.
    Result(MessageResult),
}

/// The contents of a `Result` message. We can't export this type, since `ts-rs`
/// only supports structs and enums.
pub type MessageResult = Result<
    // The result of the operation, if successful.
    ResultOkTypes,
    // The error message.
    ResultErrTypes,
>;

#[derive(Debug, Serialize, Deserialize, PartialEq, TS)]
pub enum ResultOkTypes {
    /// Most messages have no result.
    Void,
    /// The `LoadFile` message provides file contents and a revision number, if
    /// available. This message may only be sent from the IDE to the Server.
    LoadFile(
        Option<(
            // The text of the file.
            String,
            // The version of the file; ignored if the corresponding `LoadFile`
            // request's `is_current` value was false.
            f64,
        )>,
    ),
}

#[derive(Debug, Serialize, Deserialize, TS, PartialEq, thiserror::Error)]
pub enum ResultErrTypes {
    #[error("File out of sync; update rejected. Expected version {0} but saw version {1}")]
    OutOfSync(f64, f64),
    #[error("IDE must not send this message")]
    IdeIllegalMessage,
    #[error("Client not allowed to send this message")]
    ClientIllegalMessage,
    #[error("Client must not receive this message: {0}")]
    ClientIllegalMessageReceived(String),
    #[error("timeout: message id {0} unacknowledged")]
    MessageTimeout(f64),
    #[error("unable to convert path {0:?} to string")]
    NoPathToString(PathBuf),
    // We can't pass the full error, since it's not serializable.
    #[error("unable to convert URL {0} to path: {1}")]
    UrlToPathError(String, String),
    #[error("unable to canonicalize path: {0}")]
    TryCanonicalizeError(String),
    #[error("source incorrectly recognized as a TOC")]
    NotToc,
    #[error("unable to translate source to CodeChat: {0}")]
    CannotTranslateSource(String),
    #[error("unable to translate CodeChat to source: {0}")]
    CannotTranslateCodeChat(String),
    #[error("ignoring this edit, since the IDE's newer text can't be translated: {0}")]
    IgnoredClientEdit(String),
    #[error("TODO: support for updates with diffable sources")]
    TodoDiffSupport,
    #[error("TODO: support for binary files")]
    TodoBinarySupport,
    #[error("unable to open web browser: {0}")]
    WebBrowserOpenFailed(String),
    #[error("unexpected message {0}")]
    UnexpectedMessage(String),
    #[error("invalid IDE type: {0:?}")]
    InvalidIdeType(IdeType),
    #[error("update for file '{0}' doesn't match current file '{1:?}'")]
    WrongFileUpdate(String, Option<PathBuf>),
    #[error("file watcher error: {0}")]
    FileWatchingError(String),
    #[error("unable to unwatch file '{0}': {1}")]
    FileUnwatchError(PathBuf, String),
    #[error("unable to save file '{0}': {1}")]
    SaveFileError(PathBuf, String),
    #[error("unable to watch file '{0}': {1}")]
    FileWatchError(PathBuf, String),
    #[error("ignoring update for {0} because it's not the current file {1}")]
    IgnoredUpdate(String, String),
    #[error("no open document for {0}")]
    NoOpenDocument(String),
    #[error("unable to open file {0}: {1}")]
    OpenFileFailed(String, String),
    #[error("unable to update Client contents: {0}")]
    ClientUpdateError(String),
    #[error("JSON encoding failed: {0}")]
    JsonEncodingError(String),
    #[error("Send failed; websocket is closed")]
    WebsocketSendFailed,
}

/// Specify the type of IDE that this client represents.
#[derive(Debug, Serialize, Deserialize, PartialEq, TS)]
pub enum IdeType {
    /// True if the CodeChat Editor will be hosted inside VSCode; false means it
    /// should be hosted in an external browser.
    VSCode(bool),
    /// Another option -- temporary -- to allow for future expansion.
    Other,
}

/// <h3 id="cc-ptvg8NGyDX"><code>UpdateMessageContents</code></h3>
/// Contents of the `Update` message.
#[derive(Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export, optional_fields)]
pub struct UpdateMessageContents {
    /// The filesystem path to this file. This is only used by the IDE to
    /// determine which file to apply Update contents to. The Client stores this
    /// then sends it back to the IDE in `Update` messages. This helps deal with
    /// transition times when the IDE and Client have different files loaded,
    /// guaranteeing to updates are still applied to the correct file.
    pub file_path: String,
    /// The line in the file where the cursor is located or the DOM location of
    /// the cursor. TODO: Selections are not yet supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor_position: Option<CursorPosition>,
    /// The line at the top of the screen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scroll_position: Option<f64>,
    /// True if this is a re-translation, which can be ignored if the receiver's
    /// document is dirty. Therefore, this is written by the IDE and read by the
    /// Client and IDE; conversely, it's ignored by the Server. The IDE and
    /// Client should set this value to false.
    pub is_re_translation: bool,
    /// The contents of this file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contents: Option<CodeChatForWeb>,
}

/// Store the location of the cursor (the selection, assuming it's a zero-length
/// selection, i.e. a standard cursor).
#[derive(Debug, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub enum CursorPosition {
    /// The line the cursor is on. Use `u32`, not `u64`: JSON/JS `number` is an
    /// f64, which loses precision above 2^53, and `u64` values aren't
    /// type-checked against that limit, so a `u64` here could silently corrupt
    /// on the JS side. `u32`'s max (~4.3 billion) is always exactly
    /// representable, and no real source file has that many lines anyway.
    Line(u32),
    /// The exact location of the cursor in the HTML DOM. Only the Client and
    /// the Server may use this in messages to each other. The IDE will not
    /// receive a message with this variant and must not generate a message with
    /// this variant.
    DomLocation {
        /// The `from` location (character offset) of the doc block the cursor
        /// is in.
        from: usize,
        /// The index of each successive node in the DOM of the current
        /// selection (cursor location).
        dom_path: Vec<usize>,
        /// The offset within the last node (which must be a text node) of the
        /// current selection (cursor location).
        dom_offset: usize,
    },
}

/// ### Data structures used by the webserver
///
/// Define the [state](https://actix.rs/docs/application/#state) available to
/// all endpoints.
pub struct AppState {
    /// Provide methods to control the server.
    server_handle: Mutex<Option<ServerHandle>>,
    /// The number of the next connection ID to assign for the filewatcher.
    pub filewatcher_next_connection_id: Mutex<u32>,
    /// The port this server listens on.
    pub port: Mutex<u16>,
    /// For each connection ID, store a queue tx for the HTTP server to send
    /// requests to the processing task for that ID.
    pub processing_task_queue_tx: Mutex<HashMap<String, Sender<ProcessingTaskHttpRequest>>>,
    /// For each connection ID, store the queues for the IDE and Client.
    pub ide_queues: Arc<Mutex<HashMap<String, WebsocketQueues>>>,
    pub client_queues: Arc<Mutex<HashMap<String, WebsocketQueues>>>,
    /// Connection IDs that are currently in use.
    pub connection_id: Mutex<HashSet<String>>,
    /// The auth credentials if authentication is used.
    credentials: Option<Credentials>,
    // Added to support capture - JDS - 11/2025
    pub capture: Option<EventCapture>,
    /// A hash of project path to Cache.
    pub cache: CacheMap,
}

pub type WebAppState = web::Data<AppState>;

#[derive(Clone)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

// Macros
// ------
/// Create a macro to report an error when enqueueing an item.
#[macro_export]
macro_rules! queue_send {
    ($tx: expr) => {
        if let Err(err) = $tx.await {
            error!("Unable to enqueue: {err:?}");
            break;
        }
    };
    ($tx: expr, $label: tt) => {
        if let Err(err) = $tx.await {
            error!("Unable to enqueue: {err:?}");
            break $label;
        }
    };
}

#[macro_export]
macro_rules! queue_send_func {
    ($tx: expr) => {
        if let Err(err) = $tx.await {
            error!("Unable to enqueue: {err:?}");
            return false;
        }
    };
}

// See
// [Static Assertions in Rust](https://www.kdab.com/static-assertions-in-rust/).
#[macro_export]
macro_rules! const_assert {
    ($cond:expr) => {
        const _: () = assert!($cond);
    };
}

/// Globals
/// -------
// The timeout for a reply from a websocket, in ms. Use a short timeout to speed
// up unit tests.
pub const REPLY_TIMEOUT_MS: Duration = if cfg!(test) {
    Duration::from_millis(2500)
} else {
    Duration::from_secs(15)
};

/// How often this server pings each websocket, which is also how long it waits
/// for the answering pong before closing the websocket. The unit tests in
/// `ide/vscode/tests.rs` leave the Client's websocket unread while they wait
/// for the IDE, and tungstenite answers a ping only while its websocket is
/// read. Waiting on the cache's watcher can leave a websocket unread for longer
/// than twice the normal delay, so the unit tests use a delay which no wait
/// approaches.
const WEBSOCKET_PING_DELAY: Duration = if cfg!(test) {
    Duration::from_secs(10)
} else {
    Duration::from_secs(2)
};

/// A few message IDs reserved for use during startup or for sending errors.
pub const RESERVED_MESSAGE_ID: f64 = 0.0;
/// The initial value for the server's message ID.
pub const INITIAL_MESSAGE_ID: f64 = RESERVED_MESSAGE_ID + 3.0;
// The initial websocket message ID for a Client. This value **must** be the
// same on the Client. This is a manual process, since
// [ts-rs](https://docs.rs/ts-rs/latest/ts_rs/) only generates types, not
// constants. <fragment id="cc-kK31yjXjJd"></fragment>
pub const INITIAL_CLIENT_MESSAGE_ID: f64 = INITIAL_MESSAGE_ID + 1.0;
const_assert!(INITIAL_CLIENT_MESSAGE_ID == 4.0);
// The initial value for an IDE.
pub const INITIAL_IDE_MESSAGE_ID: f64 = INITIAL_CLIENT_MESSAGE_ID + 1.0;
/// The increment for a message ID. Since the Client, IDE, and Server all
/// increment by this same amount but start at different values, this ensures
/// that message IDs will be unique. (Given a mantissa of 53 bits plus a sign
/// bit, 2^54 seconds = 574 million years before the message ID wraps around
/// assuming an average of 1 message/second.)
pub const MESSAGE_ID_INCREMENT: f64 = 3.0;

pub static ROOT_PATH: LazyLock<Arc<Mutex<PathBuf>>> =
    LazyLock::new(|| Arc::new(Mutex::new(PathBuf::new())));

// Define the location of static files.
static CLIENT_STATIC_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    let mut client_static_path = ROOT_PATH.lock().unwrap().clone();
    #[cfg(debug_assertions)]
    client_static_path.push("client");

    client_static_path.push("static");
    client_static_path
});

// Read in the hashed names of files bundled by esbuild.
static BUNDLED_FILES_MAP: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    let mut hl = ROOT_PATH.lock().unwrap().clone();
    #[cfg(debug_assertions)]
    hl.push("server");
    hl.push("hashLocations.json");
    let json = fs::read_to_string(hl.clone())
        .unwrap_or_else(|err| panic!("Error: Unable to read {:#?}: {err}", hl.to_string_lossy()));
    let hmm: HashMap<String, String> = serde_json::from_str(&json)
        .unwrap_or_else(|_| panic!("Unable to parse JSON in {:#?}", hl.to_string_lossy()));
    hmm
});

// <fragment id="oy0vDtlUs6"></fragment>
static CODECHAT_EDITOR_FRAMEWORK_JS: LazyLock<String> = LazyLock::new(|| {
    BUNDLED_FILES_MAP
        .get("CodeChatEditorFramework.js")
        .cloned()
        .expect("Unable to find framework JS in bundled files map.")
});
static CODECHAT_EDITOR_PROJECT_CSS: LazyLock<String> = LazyLock::new(|| {
    BUNDLED_FILES_MAP
        .get("CodeChatEditorProject.css")
        .cloned()
        .expect("Unable to find project CSS in bundled files map.")
});

// Define the location of the root path, which contains `static/`, `log4rs.yml`,
// and `hashLocations.json` in a production build, or `client/` and `server/` in
// a development build.
pub fn set_root_path(
    // The root path to use, already resolved by the caller. Since the correct
    // value depends entirely on that caller's own build/deployment layout (an
    // installed VSCode extension's directory, a dev build's location under
    // `target/`, a `cargo dist`-packaged binary's directory, ...), this
    // function does no further adjustment -- it's the caller's job to land on
    // the right directory, typically using its own `cfg!(debug_assertions)`/
    // `cfg!(test)` checks. See `extensions/standalone/src/main.rs`'s
    // `root_path` for an example.
    base_path: &Path,
) -> io::Result<()> {
    *ROOT_PATH.lock().unwrap() = canonicalize(base_path)?;
    Ok(())
}

/// A `base_path` for this package's own test suites to pass to
/// `set_root_path`/`main` when they start a real webserver in-process
/// (`ide::vscode::tests` and the `tests/overall` integration tests). Not
/// `#[cfg(test)]`-gated: integration tests under `tests/` link this crate as a
/// normal (non-`--test`) dependency, so a `#[cfg(test)]` item wouldn't be
/// visible to them. This is derived from this crate's manifest directory at
/// compile time, not from the test executable's location: where Cargo places
/// test binaries varies (`target/debug/deps/` before Cargo 1.100;
/// `target/debug/build/<package>/<hash>/out/` since; deeper still under `cargo
/// llvm-cov`).
// Returns the repository root, the parent of this crate's `server/` directory.
#[must_use]
pub fn test_root_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

// Webserver functionality
// -----------------------
#[get("/ping")]
async fn ping() -> HttpResponse {
    HttpResponse::Ok().body("pong")
}

#[get("/stop")]
async fn stop(app_state: WebAppState) -> HttpResponse {
    let Some(ref server_handle) = *app_state.server_handle.lock().unwrap() else {
        error!("Server handle not available to stop server.");
        return HttpResponse::InternalServerError().finish();
    };
    // Don't await this, since that shuts down the server, preventing the
    // following HTTP response. Assign it to a variable to suppress the warning.
    drop(server_handle.stop(true));
    HttpResponse::NoContent().finish()
}

/// Log a capture event if capture is enabled.
pub fn log_capture_event(app_state: &WebAppState, wire: CaptureEventWire) -> CaptureStatus {
    if let Some(capture) = &app_state.capture {
        let server_timestamp = Utc::now();
        // Default missing data to empty object
        let data = wire.data.unwrap_or_else(|| serde_json::json!({}));

        let data = if data.is_object() {
            data
        } else {
            serde_json::json!({ "value": data })
        };
        // Prefer hashing a raw local path on the server so all capture
        // transports use the same path-to-hash rule. The raw path is not
        // stored; `file_hash` remains only as a
        // backward-compatible/server-originated alternative.
        let file_hash = wire
            .file_path
            .as_deref()
            .map(hash_capture_path)
            .or(wire.file_hash);

        let event = CaptureEvent::with_columns(
            Some(
                wire.event_id
                    .unwrap_or_else(|| generate_capture_event_id("server")),
            ),
            wire.sequence_number,
            wire.schema_version,
            wire.user_id,
            wire.session_id,
            wire.event_source,
            wire.language_id,
            file_hash,
            wire.event_type,
            server_timestamp,
            wire.client_tz_offset_min,
            data,
        );

        capture.log(&event);
        capture.status()
    } else {
        CaptureStatus::disabled()
    }
}

pub fn capture_status(app_state: &WebAppState) -> CaptureStatus {
    app_state
        .capture
        .as_ref()
        .map_or_else(CaptureStatus::disabled, EventCapture::status)
}

// Get the `mode` query parameter to determine `is_test_mode`; default to
// `false`.
#[must_use]
pub fn get_test_mode(req: &HttpRequest) -> bool {
    let query_params = web::Query::<HashMap<String, String>>::from_query(req.query_string());
    if let Ok(query) = query_params {
        query.get("test").is_some()
    } else {
        false
    }
}

// Return an instance of the Client.
pub fn get_client_framework(
    // True if the page should enable test mode for Clients it loads.
    is_test_mode: bool,
    // The URL prefix for a websocket connection to the Server.
    ide_path: &str,
    // The ID of the websocket connection.
    connection_id: &str,
    // This returns a response (the Client, or an error).
) -> Result<String, String> {
    // Provide the pathname to the websocket connection. Quote the string using
    // JSON to handle any necessary escapes.
    let ws_url = match serde_json::to_string(&format!("{ide_path}/{connection_id}")) {
        Ok(v) => v,
        Err(err) => {
            return Err(format!(
                "Unable to encode websocket URL for {ide_path}, id {connection_id}: {err}"
            ));
        }
    };
    // `connection_id` may be attacker-controlled (for example, the VSCode
    // extension's `/vsc/cf/{connection_id}` endpoint takes it directly from the
    // URL). Since `ws_url` is embedded verbatim inside a `<script>` block
    // below, escape `<` so a value such as `</script><script>...` can't
    // prematurely close the script element and inject markup/script that the
    // HTML parser would otherwise treat as a new tag. JSON string escapes
    // (produced above) don't cover this, since `<` and `/` aren't special in
    // JSON.
    let ws_url = ws_url.replace('<', "\\u003C");

    // Build and return the webpage.
    Ok(formatdoc!(
        r#"
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="UTF-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <meta name="description" content="A programmer's word processor: the CodeChat Editor interleaves your source code with its documentation, rendering comments as rich text you can edit in place.">
                <title>The CodeChat Editor</title>
                <script type="module">
                    import {{ pageInit }} from "/{}"
                    pageInit({ws_url}, {is_test_mode})
                </script>
            </head>
            <body style="margin: 0px; padding: 0px; overflow: hidden">
                <main>
                    <!-- This page is a shell whose only content is the iframe
                         below, so it has nothing to title visibly; the heading
                         is hidden from sight but left in the accessibility
                         tree, where it names the page for a screen reader
                         moving by heading. Hide it by clipping rather than by
                         `display: none`, which would remove it from that tree
                         as well. -->
                    <h1 style="position: absolute;
                               width: 1px;
                               height: 1px;
                               margin: -1px;
                               padding: 0px;
                               border: 0px;
                               overflow: hidden;
                               clip-path: inset(50%);
                               white-space: nowrap">The CodeChat Editor</h1>
                    <iframe id="CodeChat-iframe"
                        style="width:100%; height:100vh; border:none;"
                        title="The CodeChat Editor main window"
                        srcdoc="<!DOCTYPE html>
                        <html lang='en'>
                            <body style='background-color:#f0f0ff'>
                                <div style='display:flex;justify-content:center;align-items:center;height:95vh;'>
                                    <div style='text-align:center;font-family:Trebuchet MS;'>
                                        <h1>The CodeChat Editor</h1>
                                        <p>Waiting for initial render. Switch the active source code window to begin.</p>
                                        <p>
                                            The CodeChat Editor, a word processor for software developers.<br>
                                            Copyright (C) 2024-2026 Bryan A. Jones.
                                        </p>
                                        <p>
                                            This program comes with ABSOLUTELY NO WARRANTY; for details see the <a href='https://github.com/bjones1/CodeChat_Editor/blob/main/LICENSE.md#15-disclaimer-of-warranty'>license</a>.
                                            This is free software, and you are welcome to redistribute it
                                            under <a href='https://github.com/bjones1/CodeChat_Editor/blob/main/LICENSE.md'>certain conditions</a>.
                                        </p>
                                    </div>
                                </div>
                            </body>
                        </html>"
                    >
                    </iframe>
                </main>
            </body>
        </html>"#,
        *CODECHAT_EDITOR_FRAMEWORK_JS
    ))
}

// ### Serve file
/// A filesystem route hands its handler the file's path percent-decoded, with
/// the separator which `path_to_url` dropped still missing. Restore it, so that
/// the result names the same file the URL was built from. Every route which
/// captures a file's path this way -- the Client's `fsc` route and the
/// standalone editor's `fsb` directory browser -- must agree on this
/// conversion, so they share it.
#[must_use]
pub fn request_path_to_file_path(
    // The file path captured by the route, such as `C:/foo/bar.py`.
    request_file_path: &str,
    // Output: the path, ready to canonicalize.
) -> String {
    if cfg!(target_os = "windows") {
        // HTTP doesn't treat a backslash as a path separator, but Windows does.
        // Re-encode any backslash, so that both agree on where this path's
        // components divide.
        let backslashes_encoded = request_file_path.replace('\\', "%5C");
        // A Windows path begins with a drive letter, unless it names a network
        // share: `path_to_url` spells a UNC path as `//server/share/...`, and
        // the route's match absorbs the first of those two separators along
        // with the one which ends the connection ID.
        if backslashes_encoded.starts_with('/') {
            format!("/{backslashes_encoded}")
        } else {
            backslashes_encoded
        }
    } else {
        // Restore the leading slash which the route's match absorbed. An
        // unsaved file has no location on disk, so `try_canonicalize` leaves
        // its path relative; `url_to_path` prepends the slash to that path too,
        // so both conversions name such a file the same way.
        format!("/{request_file_path}")
    }
}

/// This could be a plain text file (for example, one not recognized as source
/// code that this program supports), a binary file (image/video/etc.), a
/// CodeChat Editor file, or a non-existent file. Determine which type this file
/// is then serve it. Serve a CodeChat Editor Client webpage using the
/// FileWatcher "IDE".
pub async fn filesystem_endpoint(
    connection_id: String,
    request_file_path: String,
    req: &HttpRequest,
    app_state: &WebAppState,
) -> HttpResponse {
    let fixed_file_path = request_path_to_file_path(&request_file_path);
    // TODO: security: ensure the resulting path is within the current project /
    // some expected directory.
    let file_path = match try_canonicalize(&fixed_file_path) {
        Ok(v) => v,
        Err(err) => {
            let msg = format!("Error: unable to convert path {request_file_path}: {err}.");
            error!("{msg}");
            return http_not_found(&msg);
        }
    };

    // Get the `mode` query parameter to determine `is_toc`; default to `false`.
    let query_params: Result<
        web::Query<HashMap<String, String>>,
        actix_web::error::QueryPayloadError,
    > = web::Query::<HashMap<String, String>>::from_query(req.query_string());
    let is_toc = query_params
        .as_ref()
        .is_ok_and(|query| query.get("mode").is_some_and(|mode| mode == "toc"));
    let is_raw = query_params
        .as_ref()
        .is_ok_and(|query| query.get("raw").is_some());
    let is_test_mode = get_test_mode(req);
    let flags = if is_toc {
        // This ignores the raw flag if it's set; since this makes not sense,
        // this is ignored.
        ProcessingTaskHttpRequestFlags::Toc
    } else if is_raw {
        ProcessingTaskHttpRequestFlags::Raw
    } else {
        ProcessingTaskHttpRequestFlags::None
    };

    // Create a one-shot channel used by the processing task to provide a
    // response to this request.
    let (tx, rx) = oneshot::channel();

    let processing_tx = {
        // Get the processing queue; only keep the lock during this block.
        let processing_queue_tx = app_state.processing_task_queue_tx.lock().unwrap();
        let Some(processing_tx) = processing_queue_tx.get(&connection_id) else {
            let msg = format!("Error: no processing task queue for connection id {connection_id}.");
            error!("{msg}");
            return http_not_found(&msg);
        };
        processing_tx.clone()
    };

    // Send it the request.
    if let Err(err) = processing_tx
        .send(ProcessingTaskHttpRequest {
            url: req.path().to_string(),
            file_path,
            flags,
            is_test_mode,
            response_queue: tx,
        })
        .await
    {
        let msg = format!("Error: unable to enqueue: {err}.");
        error!("{msg}");
        return http_not_found(&msg);
    }

    // Return the response provided by the processing task.
    match rx.await {
        Ok(simple_http_response) => match simple_http_response {
            SimpleHttpResponse::Ok(body) => HttpResponse::Ok()
                .content_type(ContentType::html())
                .body(body),
            SimpleHttpResponse::Err(body) => http_not_found(&format!("{body}")),
            SimpleHttpResponse::Raw(body, content_type) => {
                HttpResponse::Ok().content_type(content_type).body(body)
            }
            SimpleHttpResponse::Bin(path) => match actix_files::NamedFile::open(&path) {
                Ok(mut v) => {
                    if path.extension().is_some_and(|ext| ext == "pdf") {
                        let mut cd = v.content_disposition().clone();
                        cd.disposition = DispositionType::Inline;
                        v = v.set_content_disposition(cd);
                    }
                    v.into_response(req)
                }
                Err(err) => http_not_found(&format!(
                    "Error opening file \"{}\": {err}.",
                    path.display()
                )),
            },
        },
        Err(err) => http_not_found(&format!("Error: {err}")),
    }
}

// Determine if the provided file is text or binary. If text, return it as a
// Unicode string. If binary, return None.
pub async fn try_read_as_text(file: &mut File) -> Option<String> {
    let mut file_contents = String::new();
    // TODO: this is a rather crude way to detect if a file is binary. It's
    // probably slow for large file (the
    // [underlying code](https://github.com/tokio-rs/tokio/blob/master/tokio/src/io/util/read_to_string.rs#L57)
    // looks like it reads the entire file to memory, then converts that to
    // UTF-8). Find a heuristic sniffer instead, such as
    // [libmagic](https://docs.rs/magic/0.13.0-alpha.3/magic/).
    if file.read_to_string(&mut file_contents).await.is_ok() {
        Some(file_contents)
    } else {
        None
    }
}

// Given a text file, determine the appropriate HTTP response: a Client, or the
// file contents itself (if it's not editable by the Client). If responding with
// a Client, also return an Update message which will provided the contents for
// the Client.
#[allow(clippy::too_many_lines)]
pub async fn file_to_response(
    // The HTTP request presented to the processing task.
    http_request: &ProcessingTaskHttpRequest,
    // The map of project caches.
    cache: &CacheMap,
    // The version of this file.
    version: f64,
    // Path to the file currently being edited. This path should be cleaned by
    // `try_canonicalize`.
    current_filepath: &Path,
    // Contents of this file, if it's text; None if it was binary data.
    file_contents: Option<&String>,
    // True to use the PDF.js viewer for this file.
    use_pdf_js: bool,
) -> (
    // The response to send back to the HTTP endpoint.
    SimpleHttpResponse,
    // If the response is a Client, also return the appropriate `Update` data to
    // populate the Client with the parsed `file_contents`; if it's a TOC, also
    // return the TOC's HTML. In all other cases, return None.
    Option<ServedContents>,
) {
    // Use a lossy conversion, since this is UI display, not filesystem access.
    let file_path = &http_request.file_path;
    let Some(file_name) = file_path.file_name() else {
        return (
            SimpleHttpResponse::Err(SimpleHttpResponseError::ProjectPathShort(file_path.clone())),
            None,
        );
    };
    let name = escape_text(file_name.to_string_lossy());

    // Get the locations for bundled files.
    let js_test_suffix = if http_request.is_test_mode {
        "-test"
    } else {
        ""
    };
    let codechat_editor_js_name = format!("CodeChatEditor{js_test_suffix}.js");
    // <fragment id="POHIjx6j3N"></fragment>.
    let Some(codechat_editor_js) = BUNDLED_FILES_MAP.get(&codechat_editor_js_name) else {
        return (
            SimpleHttpResponse::Err(SimpleHttpResponseError::BundledFileNotFound(
                codechat_editor_js_name,
            )),
            None,
        );
    };
    let codechat_editor_css_name = format!("CodeChatEditor{js_test_suffix}.css");
    let Some(codechat_editor_css) = BUNDLED_FILES_MAP.get(&codechat_editor_css_name) else {
        return (
            SimpleHttpResponse::Err(SimpleHttpResponseError::BundledFileNotFound(
                codechat_editor_css_name,
            )),
            None,
        );
    };

    // Compare these files, since both have been canonicalized by
    // `try_canonical`.
    let is_current_file = file_path == current_filepath;
    let is_toc = http_request.flags == ProcessingTaskHttpRequestFlags::Toc;
    let translation_results = if let Some(file_contents_text) = file_contents {
        if is_current_file || is_toc {
            source_to_codechat_for_web_string(
                // Ensure we work with Unix-style (LF only) files, since other
                // line endings break the translation process.
                &file_contents_text.replace("\r\n", "\n"),
                file_path,
                version,
                is_toc,
                cache,
            )
        } else {
            // If this isn't the current file, then don't parse it.
            Ok((TranslationResultsString::Unknown, None))
        }
    } else {
        Ok((
            TranslationResultsString::Binary,
            find_path_to_toc(file_path),
        ))
    };
    let (translation_results_string, path_to_toc) = match translation_results {
        // Report a lexer error.
        Err(err) => {
            return (
                SimpleHttpResponse::Err(SimpleHttpResponseError::LexerError(err)),
                None,
            );
        }
        Ok(tr) => tr,
    };
    let is_project = path_to_toc.is_some();
    // For project files, add in the sidebar. Convert this from a Windows path
    // to a Posix path if necessary.
    let (sidebar_iframe, sidebar_css) = if is_project {
        (
            format!(
                r#"<nav id="CodeChat-sidebar-nav"><iframe src="{}?mode=toc" id="CodeChat-sidebar" title="CodeChat Editor table of contents"></iframe></nav>"#,
                escape_attribute(path_to_toc.unwrap().to_slash_lossy())
            ),
            format!(
                r#"<link rel="stylesheet" href="/{}">"#,
                *CODECHAT_EDITOR_PROJECT_CSS
            ),
        )
    } else {
        (String::new(), String::new())
    };

    // Do we need to respond with a [simple viewer](#Client-simple-viewer)?
    if (translation_results_string == TranslationResultsString::Binary
        || translation_results_string == TranslationResultsString::Unknown)
        && is_project
        && is_current_file
        && http_request.flags != ProcessingTaskHttpRequestFlags::Raw
    {
        let Some(file_name) = file_name.to_str() else {
            return (
                SimpleHttpResponse::Err(SimpleHttpResponseError::PathNotString(PathBuf::from(
                    file_name,
                ))),
                None,
            );
        };
        return (
            make_simple_viewer(
                http_request,
                &if use_pdf_js {
                    // For the [PDF.js viewer](#pdf.js), pass the file to view
                    // as the query parameter.
                    format!(
                        r#"<iframe src="/static/pdfjs-main.html?{}" style="height: 100vh; border: 0px" id="CodeChat-contents" title="CodeChat Editor contents"></iframe>"#,
                        escape_attribute(&http_request.url)
                    )
                } else {
                    format!(
                        r#"<iframe src="{}?raw" style="height: 100vh" id="CodeChat-contents" title="CodeChat Editor contents"></iframe>"#,
                        escape_attribute(file_name)
                    )
                },
            ),
            None,
        );
    }

    let codechat_for_web = match translation_results_string {
        // The file type is binary. Ask the HTTP server to serve it raw.
        TranslationResultsString::Binary => return
            (SimpleHttpResponse::Bin(file_path.clone()), None)
        ,
        // The file type is unknown. Serve it raw.
        TranslationResultsString::Unknown => {
            return (
                SimpleHttpResponse::Raw(
                    file_contents.unwrap().clone(),
                    mime_guess::from_path(file_path).first_or_text_plain(),
                ),
                None,
            );
        }
        // This is a CodeChat file. The following code wraps the CodeChat for
        // web results in a CodeChat Editor Client webpage.
        TranslationResultsString::CodeChat(codechat_for_web) => codechat_for_web,
        TranslationResultsString::Toc(html) => {
            // The TOC is a simplified web page which requires no additional
            // processing.
            return (
                SimpleHttpResponse::Ok(formatdoc!(
                    r#"
                    <!DOCTYPE html>
                    <html lang="en">
                        <head>
                            <meta charset="UTF-8">
                            <meta name="viewport" content="width=device-width, initial-scale=1">
                            <title>{name} - The CodeChat Editor</title>
                            <link rel="stylesheet" href="/{codechat_editor_css}">
                        </head>
                        <body class="CodeChat-theme-light">
                            <nav>
                                <div class="CodeChat-TOC">
                                    {html}
                                </div>
                            </nav>
                        </body>
                    </html>"#,
                )),
                Some(ServedContents::Toc(html)),
            );
        }
    };

    // Provided info from the HTTP request, determine the following parameters.
    let Some(raw_dir) = file_path.parent() else {
        return (
            SimpleHttpResponse::Err(SimpleHttpResponseError::ProjectPathShort(file_path.clone())),
            None,
        );
    };
    let dir = path_display(raw_dir);
    let Some(file_path) = file_path.to_str() else {
        return (
            SimpleHttpResponse::Err(SimpleHttpResponseError::PathNotString(file_path.clone())),
            None,
        );
    };
    // Build and return the webpage.
    (
        SimpleHttpResponse::Ok(formatdoc!(
            r#"
            <!DOCTYPE html>
            <html lang="en">
                <head>
                    <meta charset="UTF-8">
                    <meta name="viewport" content="width=device-width, initial-scale=1">
                    <title>{name} - The CodeChat Editor</title>
                    <script type="module">import "/{codechat_editor_js}"</script>
                    <link rel="stylesheet" href="/{codechat_editor_css}">
                    {sidebar_css}
                </head>
                <body class="CodeChat-theme-light">
                    <!-- The overlay is a modal announcement: `haltOnError` in
                         `CodeMirror-integration.mts` fills in the message,
                         reveals it, then moves focus here. It uses
                         `alertdialog` rather than `alert` because only a
                         dialog role supports `aria-modal`, and that modality
                         is what tells a screen reader to ignore the dead UI
                         behind the overlay. -->
                    <div id="error-overlay" role="alertdialog" aria-modal="true"
                        aria-labelledby="error-overlay-title"
                        aria-describedby="error-overlay-message" tabindex="-1">
                        <div class="centered-text">
                            <h1 id="error-overlay-title">Fatal error</h1>
                            <p id="error-overlay-message"></p>
                        </div>
                    </div>
                    {sidebar_iframe}
                    <div id="CodeChat-contents">
                        <header id="CodeChat-top">
                            <div>
                                <div id="CodeChat-filename">
                                    <p>
                                        {name} - {dir}
                                    </p>
                                </div>
                                <div id="CodeChat-menu"></div>
                            </div>
                        </header>
                        <main>
                            <div id="CodeChat-body"></div>
                        </main>
                        <div id="CodeChat-bottom"></div>
                        <div id="mocha"></div>
                    </div>
                </body>
            </html>"#
        )),
        // If this file is editable and is the main file, send an `Update`. The
        // `simple_http_response` contains the Client.
        Some(ServedContents::Client(UpdateMessageContents {
            file_path: file_path.to_string(),
            cursor_position: None,
            scroll_position: None,
            is_re_translation: false,
            contents: Some(codechat_for_web),
        })),
    )
}

// Create a [Client Simple Viewer](#Client-simple-viewer) (which shows just the
// TOC, then whatever HTML is provided). This is useful to show images/videos,
// unsupported text files, error messages, etc. when inside a project.
fn make_simple_viewer(http_request: &ProcessingTaskHttpRequest, html: &str) -> SimpleHttpResponse {
    // Use a lossy conversion, since this is UI display, not filesystem access.
    let file_path = &http_request.file_path;
    let Some(file_name) = file_path.file_name() else {
        return SimpleHttpResponse::Err(SimpleHttpResponseError::ProjectPathShort(
            file_path.clone(),
        ));
    };
    let Some(file_name) = file_name.to_str() else {
        return SimpleHttpResponse::Err(SimpleHttpResponseError::PathNotString(file_path.clone()));
    };
    let file_name = escape_text(file_name);

    let Some(path_to_toc) = find_path_to_toc(file_path) else {
        return SimpleHttpResponse::Err(SimpleHttpResponseError::PathNotProject(file_path.clone()));
    };
    let Some(path_to_toc) = path_to_toc.to_str() else {
        return SimpleHttpResponse::Err(SimpleHttpResponseError::PathNotString(
            path_to_toc.clone(),
        ));
    };
    let path_to_toc = escape_text(path_to_toc);

    SimpleHttpResponse::Ok(
        // The JavaScript is a stripped-down version of
        // [on\_navigate from CodeChatEditor.mts](../../client/src/CodeChatEditor.mts).
        formatdoc!(
            r#"
                <!DOCTYPE html>
                <html lang="en">
                    <head>
                        <meta charset="UTF-8">
                        <meta name="viewport" content="width=device-width, initial-scale=1">
                        <title>{file_name} - The CodeChat Editor</title>
                        <script>
                            const on_navigate = (navigateEvent) => {{
                                if (navigateEvent.hashChange ||
                                    navigateEvent.downloadRequest ||
                                    navigateEvent.formData ||
                                    !navigateEvent.canIntercept
                                ) {{
                                    return;
                                }}
                                navigateEvent.intercept();
                                navigation.removeEventListener("navigate", on_navigate);
                                parent.window.CodeChatEditorFramework.webSocketComm.currentFile(new URL(navigateEvent.destination.url));
                            }};

                            const on_load_func = () => {{
                                document.getElementById("CodeChat-sidebar").contentWindow.navigation.addEventListener("navigate", on_navigate);
                            }};
                            if (document.readyState === "loading") {{
                                document.addEventListener("DOMContentLoaded", on_load_func);
                            }} else {{
                                on_load_func();
                            }}
                        </script>
                        <link rel="stylesheet" href="/{}">
                    </head>
                    <body class="CodeChat-theme-light">
                        <iframe src="{path_to_toc}?mode=toc" id="CodeChat-sidebar" title="CodeChat Editor table of contents"></iframe>
                        {html}
                    </body>
                </html>"#,
            *CODECHAT_EDITOR_PROJECT_CSS
        ),
    )
}

/// Websockets
/// ----------
///
/// Each CodeChat Editor IDE instance pairs with a CodeChat Editor Client
/// through the CodeChat Editor Server. Together, these form a joint editor,
/// allowing the user to edit the plain text of the source code in the IDE, or
/// make GUI-enhanced edits of the source code rendered by the CodeChat Editor
/// Client.
#[allow(clippy::too_many_lines)]
pub fn client_websocket<S: BuildHasher + 'static>(
    connection_id: String,
    req: &HttpRequest,
    body: web::Payload,
    websocket_queues: Arc<Mutex<HashMap<String, WebsocketQueues, S>>>,
) -> Result<HttpResponse, Error> {
    let (response, mut session, mut msg_stream) = actix_ws::handle(req, body)?;

    // Websocket task: start a task to handle receiving `JointMessage` websocket
    // data from the CodeChat Editor Client and forwarding it to the IDE and
    // vice versa. It also handles low-level details (ping/pong, websocket
    // errors/closing).
    actix_rt::spawn(async move {
        msg_stream = msg_stream.max_frame_size(1_000_000);
        let mut aggregated_msg_stream = msg_stream.aggregate_continuations();
        aggregated_msg_stream = aggregated_msg_stream.max_continuation_size(10_000_000);

        // Transfer the queues from the global state to this task.
        let (from_websocket_tx, mut to_websocket_rx, mut pending_messages) =
            if let Some(queues) = websocket_queues.lock().unwrap().remove(&connection_id) {
                (
                    queues.from_websocket_tx.clone(),
                    queues.to_websocket_rx,
                    queues.pending_messages,
                )
            } else {
                error!("No websocket queues for connection id {connection_id}.");
                return;
            };

        // Shutdown may occur in a controlled process or an immediate websocket
        // close. If the Client needs to close, it can simply close its
        // websocket, since the IDE maintains all state (case 2). However, if
        // the IDE plugin needs to close, it should inform the Client first, so
        // the Client can send the IDE any unsaved data (case 1). However, bad
        // things can also happen; if either websocket connection is closed,
        // then the other websocket should also be immediately closed (also case
        // 2).
        //
        // 1. The IDE plugin needs to close.
        //    1. The IDE plugin sends a `RequestClose` message.
        //    2. The Client replies with a `Result` message, acknowledging the
        //       close. It first sends an `Update` message if necessary to save the
        //       current file.
        //    3. After receiving the acknowledge from the Update message (if
        //       sent), the Client closes the websocket. The rest of this
        //       sequence is covered in the next case.
        // 2. Either websocket is closed. In this case, the other websocket
        //    should be immediately closed; there's no longer the opportunity to
        //    perform a more controlled shutdown (see the first case).
        //    1. The websocket which closed enqueues a `Closed` message for the
        //       other websocket.
        //    2. When the other websocket receives this message, it closes.
        //
        // True when the websocket's client deliberately closes the websocket;
        // otherwise, closing represents a network interruption (such as the
        // computer going to sleep).
        let mut is_closing = false;
        // The status code and description which the Server's Close frame sends
        // the websocket's client, if any.
        let mut close_reason: Option<CloseReason> = None;
        // True if a ping was sent, but a matching pong wasn't yet received.
        let mut sent_ping = false;
        // Ping on a fixed schedule, rather than after a quiet period, so that a
        // steady stream of outgoing messages can't put off the ping, and with
        // it the detection of a broken websocket, indefinitely. A send which
        // stalls the loop past a tick mustn't produce a burst of catch-up
        // ticks, which would close the websocket before its pong could arrive.
        let mut ping_interval =
            interval_at(Instant::now() + WEBSOCKET_PING_DELAY, WEBSOCKET_PING_DELAY);
        ping_interval.set_missed_tick_behavior(MissedTickBehavior::Delay);

        loop {
            select! {
                // Poll the branches in the order written, rather than at
                // random. Reading the websocket comes first, so that a tick
                // never judges the websocket broken while the answering pong
                // waits unread, as it may after a send stalls the loop. The
                // tick comes before outgoing messages, so that a steady stream
                // of those can't put off the ping.
                biased;

                // Process a message received from the websocket.
                Some(msg_wrapped) = aggregated_msg_stream.next() => {
                    match msg_wrapped {
                        Ok(msg) => {
                            #[allow(clippy::match_wildcard_for_single_variants)]
                            match msg {
                                // Send a pong in response to a ping.
                                AggregatedMessage::Ping(bytes) => {
                                    if let Err(err) = session.pong(&bytes).await {
                                        error!("Unable to send pong: {err}");
                                        break;
                                    }
                                }

                                AggregatedMessage::Pong(_bytes) => {
                                    // Acknowledge the matching pong to the ping
                                    // that was most recently sent.
                                    sent_ping = false;
                                }

                                // Decode text messages as JSON then dispatch
                                // then to the IDE.
                                AggregatedMessage::Text(b) => {
                                    // The CodeChat Editor Client should always
                                    // send valid JSON.
                                    match serde_json::from_str::<EditorMessage>(&b) {
                                        Err(err) => {
                                            error!(
                                                "Unable to decode JSON message from the CodeChat Editor IDE or client: {err}.\nText was: '{b}'."
                                            );
                                            break;
                                        }
                                        Ok(joint_message) => {
                                            // If this was a `Result`, remove it from
                                            // the pending queue.
                                            if let EditorMessageContents::Result(_) = joint_message.message {
                                                // Cancel the timeout for this result.
                                                if let Some(task) = pending_messages.remove(&joint_message.id.to_bits()) {
                                                    task.abort();
                                                }
                                            }
                                            // Check for messages that only the server
                                            // can send.
                                            match &joint_message.message {
                                                // Check for an invalid message.
                                                EditorMessageContents::LoadFile(..) |
                                                EditorMessageContents::ClientHtml(_) |
                                                EditorMessageContents::UpdateToc(_) |
                                                EditorMessageContents::Closed => {
                                                    let err = ResultErrTypes::ClientIllegalMessage;
                                                    error!("{err}");
                                                    queue_send!(from_websocket_tx.send(EditorMessage {
                                                        id: joint_message.id,
                                                        message: EditorMessageContents::Result(Err(err))
                                                    }));
                                                },

                                                // Send everything else.
                                                _ => {
                                                    // Send the `JointMessage` to the
                                                    // processing task.
                                                    queue_send!(from_websocket_tx.send(joint_message));
                                                }
                                            }
                                        }
                                    }
                                }

                                // Forward a close message from the client to
                                // the IDE, so that both this websocket
                                // connection and the other connection will both
                                // be closed.
                                AggregatedMessage::Close(reason) => {
                                    info!("Closing per client request: {reason:?}");
                                    is_closing = true;
                                    queue_send!(from_websocket_tx.send(EditorMessage { id: 0.0, message: EditorMessageContents::Closed }));
                                    break;
                                }

                                // Lint allow on `match` above allows this: it's
                                // a catch-all for anything not know here.
                                other => {
                                    warn!("Unexpected message {other:?}");
                                    break;
                                }
                            }
                        }
                        // A protocol error must
                        // [fail the connection](https://www.rfc-editor.org/rfc/rfc6455#section-7.1.7),
                        // sending a Close frame with an
                        // [appropriate status code](https://www.rfc-editor.org/rfc/rfc6455#section-7.4.1).
                        // The stream may also report the same error on every
                        // poll, which, since this branch is polled first, would
                        // starve the others.
                        Err(err) => {
                            error!("websocket receive error {err:?}");
                            close_reason = Some(CloseCode::Protocol.into());
                            break;
                        }
                    }
                }

                // Send pings on a regular basis.
                _ = ping_interval.tick() => {
                    if sent_ping {
                        // If we haven't received the answering pong, the
                        // websocket must be broken.
                        break;
                    }
                    // Send a ping to check that the websocket is still open.
                    // For example, putting a PC to sleep then waking it breaks
                    // the websocket, but the server doesn't detect this without
                    // sending a ping (which then fails).
                    if let Err(err) = session.ping(&Bytes::new()).await {
                        error!("Unable to send ping: {err}");
                        break;
                    }
                    sent_ping = true;
                }

                // Forward a message from the processing task to the websocket.
                Some(m) = to_websocket_rx.recv() => {
                    // A `Closed` message causes the websocket to close.
                    if m.message == EditorMessageContents::Closed {
                        info!("Closing per request.");
                        is_closing = true;
                        break;
                    }

                    // Otherwise, encode then send the message to the websocket.
                    let is_result = matches!(m.message, EditorMessageContents::Result(_));
                    let send_result = match serde_json::to_string(&m) {
                        Ok(s) => session
                            .text(s)
                            .await
                            .map_err(|_| ResultErrTypes::WebsocketSendFailed),
                        Err(err) => Err(ResultErrTypes::JsonEncodingError(err.to_string())),
                    };
                    match send_result {
                        // Await the reply to each sent message other than a
                        // `Result`.
                        Ok(()) if !is_result => {
                            let timeout_tx = from_websocket_tx.clone();
                            let waiting_task = actix_rt::spawn(async move {
                                sleep(REPLY_TIMEOUT_MS).await;
                                let err = ResultErrTypes::MessageTimeout(m.id);
                                error!("{err}");
                                // Since the websocket failed to send a
                                // `Result`, produce a timeout `Result` for it.
                                'timeout: {
                                    queue_send!(timeout_tx.send(EditorMessage {
                                        id: m.id,
                                        message: EditorMessageContents::Result(Err(err))
                                    }), 'timeout);
                                }
                            });
                            pending_messages.insert(m.id.to_bits(), waiting_task);
                        }
                        Ok(()) => {}
                        Err(err) => {
                            let is_closed = matches!(err, ResultErrTypes::WebsocketSendFailed);
                            // Nothing awaits a reply to a `Result`, so only
                            // log its failure. Reply to any other message now,
                            // rather than at its timeout.
                            if is_result {
                                error!("{err}");
                            } else {
                                queue_send!(from_websocket_tx.send(EditorMessage {
                                    id: m.id,
                                    message: EditorMessageContents::Result(Err(err))
                                }));
                            }
                            // A failed send means the websocket closed.
                            if is_closed {
                                break;
                            }
                        }
                    }
                }

                else => break,
            }
        }

        // Shut down the session, to stop any incoming messages.
        if let Err(err) = session.close(close_reason).await {
            error!("Unable to close session: {err}");
        }

        // Re-enqueue this unless the client requested the websocket to close.
        if is_closing {
            info!("Websocket closed.");
            to_websocket_rx.close();
            // Drain any remaining messages after closing the queue.
            while let Some(m) = to_websocket_rx.recv().await {
                warn!("Dropped queued message {m:?}");
            }
            // Stop all timers.
            for (_id, join_handle) in pending_messages.drain() {
                join_handle.abort();
            }
        } else {
            // Don't stop timers; the re-connection may handle them.
            info!("Websocket re-enqueued.");
            websocket_queues.lock().unwrap().insert(
                connection_id.clone(),
                WebsocketQueues {
                    from_websocket_tx,
                    to_websocket_rx,
                    pending_messages,
                },
            );
        }

        info!("Websocket exiting.");
    });

    Ok(response)
}

// Webserver core
// --------------
#[actix_web::main]
pub async fn main(
    base_path: &Path,
    addr: &SocketAddr,
    credentials: Option<Credentials>,
    level: LevelFilter,
    register_routes: impl RegisterRoutes,
) -> std::io::Result<()> {
    init_server(base_path, level)?;
    let server = setup_server(addr, credentials, register_routes)?.0;
    server.await
}

// Perform global init of the server. This must only be called once; it must be
// called before the server is run.
pub fn init_server(
    // See `set_root_path`'s docs for what this should contain.
    base_path: &Path,
    level: LevelFilter,
) -> std::io::Result<()> {
    set_root_path(base_path)?;
    // The unit tests include a test logger; don't config the logger in a test
    // build.
    #[cfg(test)]
    let _ = level;
    #[cfg(not(test))]
    configure_logger(level).map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(())
}

// Set up the server so it's ready to run, but don't start it yet. This does
// check that the assigned `addr` is available, returning an error if not.
pub fn setup_server(
    addr: &SocketAddr,
    credentials: Option<Credentials>,
    register_routes: impl RegisterRoutes,
) -> std::io::Result<(Server, Data<AppState>)> {
    let capture_spool_path = ROOT_PATH.lock().unwrap().join("capture-spool");
    setup_server_with_capture_spool(addr, credentials, &capture_spool_path, register_routes)
}

pub fn setup_server_with_capture_spool(
    addr: &SocketAddr,
    credentials: Option<Credentials>,
    capture_spool_path: &Path,
    register_routes: impl RegisterRoutes,
) -> std::io::Result<(Server, Data<AppState>)> {
    // Pre-load the bundled files before starting the webserver.
    let _ = &*BUNDLED_FILES_MAP;
    let app_data = make_app_data_with_capture_spool(credentials, capture_spool_path);
    let app_data_server = app_data.clone();
    let server = match HttpServer::new(move || {
        let auth = HttpAuthentication::with_fn(basic_validator);
        configure_app(
            App::new().wrap(middleware::Condition::new(
                app_data_server.credentials.is_some(),
                auth,
            )),
            &app_data_server,
            &register_routes,
        )
    })
    // We only have one user; don't spawn lots of threads.
    .workers(1)
    .bind(addr)
    {
        Ok(server) => {
            // Store the port in the global state. Use the port of the first
            // bound address.
            *app_data.port.lock().unwrap() = server.addrs()[0].port();
            server.run()
        }
        Err(err) => {
            error!("Unable to bind to {addr} - {err}");
            return Err(err);
        }
    };
    // Store the server handle in the global state.
    *(app_data.server_handle.lock().unwrap()) = Some(server.handle());

    Ok((server, app_data))
}

// Use HTTP basic authentication (if provided) to mediate access.
async fn basic_validator(
    req: ServiceRequest,
    credentials: BasicAuth,
) -> Result<ServiceRequest, (Error, ServiceRequest)> {
    // Get the provided credentials.
    if let Some(app_state) = &req.app_data::<WebAppState>()
        && let Some(expected_credentials) = app_state.credentials.as_ref()
        && credentials.user_id() == expected_credentials.username
        && credentials.password() == Some(expected_credentials.password.as_str())
    {
        Ok(req)
    } else {
        Err((
            actix_web::error::ErrorUnauthorized("Incorrect username or password."),
            req,
        ))
    }
}

pub fn configure_logger(level: LevelFilter) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(not(debug_assertions))]
    let l4rs = ROOT_PATH.lock().unwrap().clone();
    #[cfg(debug_assertions)]
    let mut l4rs = ROOT_PATH.lock().unwrap().clone();
    #[cfg(debug_assertions)]
    l4rs.push("server");
    let config_file = l4rs.join("log4rs.yml");
    let mut config = load_config_file(&config_file, Deserializers::default())?;
    config.root_mut().set_level(level);
    log4rs::init_config(config)?;
    Ok(())
}

// Quoting the [docs](https://actix.rs/docs/application#shared-mutable-state),
// "To achieve *globally* shared state, it must be created **outside** of the
// closure passed to `HttpServer::new` and moved/cloned in." Putting this code
// inside `configure_app` places it inside the closure which calls
// `configure_app`, preventing globally shared state.
#[must_use]
pub fn make_app_data(credentials: Option<Credentials>) -> WebAppState {
    let capture_spool_path = ROOT_PATH.lock().unwrap().join("capture-spool");
    make_app_data_with_capture_spool(credentials, &capture_spool_path)
}

fn make_app_data_with_capture_spool(
    credentials: Option<Credentials>,
    capture_spool_path: &Path,
) -> WebAppState {
    // Initialize capture with a durable local upload spool. The VS Code
    // extension supplies the CaptureWebService endpoint and bearer token at
    // runtime; this server never reads database credentials from disk or env.
    let capture: Option<EventCapture> = match EventCapture::new(capture_spool_path.to_path_buf()) {
        Ok(ec) => {
            info!(
                "Capture: enabled with local upload spool at \"{}\"",
                capture_spool_path.display()
            );
            Some(ec)
        }
        Err(err) => {
            warn!("Capture: failed to initialize local upload spool: {err}");
            None
        }
    };

    web::Data::new(AppState {
        server_handle: Mutex::new(None),
        filewatcher_next_connection_id: Mutex::new(0),
        // Use a dummy value until the server binds to a port.
        port: Mutex::new(0),
        processing_task_queue_tx: Mutex::new(HashMap::new()),
        ide_queues: Arc::new(Mutex::new(HashMap::new())),
        client_queues: Arc::new(Mutex::new(HashMap::new())),
        connection_id: Mutex::new(HashSet::new()),
        credentials,
        capture,
        // There are no connections yet; `translation_task` resizes this as they
        // come and go.
        cache: Arc::new(Mutex::new(LruCache::new(cache_map_capacity(0)))),
    })
}

// A callback which adds IDE-specific routes to the web application.
// `HttpServer::new` builds a fresh `App` per worker, and its inner service
// factory type (`AppEntry`) is private to `actix-web`; a plain `Fn(App<T>) ->
// App<T>` closure can't be named as a field or parameter type generically
// enough to pass through `setup_server`. This trait sidesteps that: its method
// is itself generic over `T`, so a single implementor works for whatever `T`
// `HttpServer::new` picks internally.
pub trait RegisterRoutes: Clone + Send + 'static {
    fn register<T>(&self, app: App<T>) -> App<T>
    where
        T: ServiceFactory<ServiceRequest, Config = (), Error = Error, InitError = ()>;
}

// A `RegisterRoutes` implementation which adds no additional routes.
#[derive(Clone)]
pub struct NoExtraRoutes;

impl RegisterRoutes for NoExtraRoutes {
    fn register<T>(&self, app: App<T>) -> App<T>
    where
        T: ServiceFactory<ServiceRequest, Config = (), Error = Error, InitError = ()>,
    {
        app
    }
}

// Combine two `RegisterRoutes` implementors into one, so a caller (such as the
// standalone CLI) can opt into more than one route group.
impl<A: RegisterRoutes, B: RegisterRoutes> RegisterRoutes for (A, B) {
    fn register<T>(&self, app: App<T>) -> App<T>
    where
        T: ServiceFactory<ServiceRequest, Config = (), Error = Error, InitError = ()>,
    {
        self.1.register(self.0.register(app))
    }
}

// Registers the `/ping` and `/stop` process-lifecycle routes. These are only
// meaningful when the server runs as an independent OS process that another
// process must poll for liveness and can ask to shut down over HTTP -- the
// standalone CLI's `start`/`stop` subcommands. The VSCode extension embeds the
// server in-process and controls its lifecycle directly via
// \[`crate::ide::CodeChatEditorServer::stop_server`\], so it doesn't need these
// routes.
#[derive(Clone)]
pub struct LifecycleRoutes;

impl RegisterRoutes for LifecycleRoutes {
    fn register<T>(&self, app: App<T>) -> App<T>
    where
        T: ServiceFactory<ServiceRequest, Config = (), Error = Error, InitError = ()>,
    {
        app.service(ping).service(stop)
    }
}

// Configure the web application with the core, IDE-agnostic routes (static file
// serving). Every IDE integration (VSCode, the filewatcher IDE, ...) registers
// its own routes via `register_routes`, invoked after the core routes are
// added. I'd like to make this return an `App<AppEntry>`, but `AppEntry` is a
// private module.
pub fn configure_app<T>(
    app: App<T>,
    app_data: &WebAppState,
    register_routes: &impl RegisterRoutes,
) -> App<T>
where
    T: ServiceFactory<ServiceRequest, Config = (), Error = Error, InitError = ()>,
{
    let app = app
        // Provide data to all endpoints -- the compiler lexers.
        .app_data(app_data.clone())
        // Serve static files per the
        // [docs](https://actix.rs/docs/static-files).
        .service(actix_files::Files::new(
            "/static",
            CLIENT_STATIC_PATH.as_os_str(),
        ));
    register_routes.register(app)
}

// Utilities
// ---------
//
// Send a response to the client after processing a message from the client.
pub async fn send_response(client_tx: &Sender<EditorMessage>, id: f64, result: MessageResult) {
    if let Err(err) = client_tx
        .send(EditorMessage {
            id,
            message: EditorMessageContents::Result(result),
        })
        .await
    {
        error!("Unable to enqueue: {err}");
    }
}

#[derive(Debug, thiserror::Error)]
pub enum UrlToPathError {
    #[error("unable to parse URL")]
    ParseError(#[from] url::ParseError),
    #[error("URL {0} cannot be a base.")]
    NotBase(String),
    #[error("URL {0} has incorrect prefix.")]
    IncorrectPrefix(String),
    #[error("unable to decode URL")]
    UnableToDecode(#[from] FromUtf8Error),
    #[error(transparent)]
    UrlNotFile(#[from] TryCanonicalizeError),
}

// Convert a URL referring to a file in the filesystem into the path to that
// file.
pub fn url_to_path(
    // The URL for the file.
    url_string: &str,
    // An array of URL path segments; the URL must start with these. They will
    // be dropped from the resulting file's path.
    expected_prefix: &[&str],
    // Output: the resulting path to the file, or a string explaining why an
    // error occurred during conversion.
) -> Result<PathBuf, UrlToPathError> {
    // Parse to a URL, then split it to path segments.
    let url = Url::parse(url_string)?;
    let path_segments_vec: Vec<_> = url
        .path_segments()
        .ok_or_else(|| UrlToPathError::NotBase(url_string.to_string()))?
        .collect();

    // Make sure the path segments start with the `expected_prefix`.
    let prefix_equal = expected_prefix
        .iter()
        .zip(&path_segments_vec)
        .all(|(a, b)| a == b);
    // The URL should have at least the expected prefix plus one more element
    // (the connection ID).
    if path_segments_vec.len() < expected_prefix.len() + 1 || !prefix_equal {
        return Err(UrlToPathError::IncorrectPrefix(url_string.to_string()));
    }

    // Strip the expected prefix; the remainder is a file path.
    let path_segments_suffix = path_segments_vec[expected_prefix.len() + 1..].to_vec();

    // URL decode each segment. On Windows, re-encode the `\`, since this isn't
    // a valid path separator in a URL but is incorrectly treated as such by
    // Windows; `request_path_to_file_path` does the same to the path a route
    // captures. On OS X/Linux a `\` is an ordinary character in a file name, so
    // leave it alone.
    let path_segments_suffix_decoded = path_segments_suffix
        .iter()
        .map(|path_segment| {
            urlencoding::decode(path_segment)
                .map_err(UrlToPathError::UnableToDecode)
                .map(|path_seg| {
                    if cfg!(target_os = "windows") {
                        path_seg.replace('\\', "%5C")
                    } else {
                        path_seg.into_owned()
                    }
                })
        })
        .collect::<Result<Vec<String>, UrlToPathError>>()?;

    // Join the segments into a path.
    let path_str = path_segments_suffix_decoded.join(MAIN_SEPARATOR_STR);

    // Restore the separator which `path_to_url` dropped. On non-Windows
    // systems, that's the leading `/` of every absolute path. A Windows path
    // instead begins with a drive letter, unless it names a network share: an
    // empty first segment marks the `//server/share` spelling of a UNC path,
    // which needs the first of its two leading separators back.
    let path_str = if cfg!(target_os = "windows") {
        if path_segments_suffix_decoded
            .first()
            .is_some_and(String::is_empty)
        {
            MAIN_SEPARATOR_STR.to_string() + &path_str
        } else {
            path_str
        }
    } else {
        MAIN_SEPARATOR_STR.to_string() + &path_str
    };

    try_canonicalize(&path_str).map_err(UrlToPathError::UrlNotFile)
}

// The prefix `canonicalize` produces for a file on a network share.
const VERBATIM_UNC_PREFIX: &str = r"\\?\UNC\";

/// Decide whether the components of a path on a network share survive the loss
/// of that prefix. `dunce` asks this question only of a path on a drive, so ask
/// it that way instead: a server or share name obeys the rules which apply to a
/// file name, and the drive's longer prefix only makes dunce's length check
/// stricter than it needs to be here.
fn is_safe_to_strip_verbatim_unc(
    // A path on a network share, with the verbatim prefix already removed:
    // `server\share\...`.
    share_path: &str,
    // Output: whether the path can be spelled without the verbatim prefix.
) -> bool {
    let as_disk_path = PathBuf::from(format!(r"\\?\C:\{share_path}"));
    simplified(&as_disk_path) != as_disk_path.as_path()
}

/// Convert a path to the most compatible form which still names the same file.
/// `dunce::simplified` does this for a path on a drive, but leaves a path on a
/// network share in the verbatim `\\?\UNC\server\share\...` form which
/// `canonicalize` returns. Reduce that to `\\server\share\...`, the spelling
/// IDEs send and the rest of this program compares against.
#[must_use]
pub fn simplify(
    // The path to convert.
    path: &Path,
    // Output: the path, in its most compatible form.
) -> Cow<'_, Path> {
    match path
        .to_str()
        .and_then(|path_str| path_str.strip_prefix(VERBATIM_UNC_PREFIX))
    {
        Some(share_path) if is_safe_to_strip_verbatim_unc(share_path) => {
            Cow::Owned(PathBuf::from(format!(r"\\{share_path}")))
        }
        _ => Cow::Borrowed(simplified(path)),
    }
}

/// `std::fs::canonicalize`, followed by `simplify`, so that every canonical
/// path in this program uses one spelling of a given file. Prefer this to
/// `std::fs::canonicalize`, whose result on Windows names a file on a network
/// share in a verbatim form which matches neither the path an IDE sends nor the
/// URL the Client requests.
pub fn canonicalize(
    // The path to canonicalize; it must name an existing file.
    path: &Path,
    // Output: the canonical path, or the error `canonicalize` reported.
) -> io::Result<PathBuf> {
    Ok(simplify(&fs::canonicalize(path)?).into_owned())
}

#[derive(Debug, thiserror::Error)]
pub enum TryCanonicalizeError {
    #[error("unable to make file path absolute")]
    CannotAbsolute(#[from] io::Error),
}
// Given a string representing a file, transform it into a `PathBuf`. Correct it
// as much as possible:
//
// 1. Convert Linux path separators to this platform's path separators.
// 2. If the file exists and if this is Windows, correct case based on the
//    actual file's naming (even though the filesystem is case-insensitive; this
//    makes comparisons in the TypeScript simpler).
pub fn try_canonicalize(file_path: &str) -> Result<PathBuf, TryCanonicalizeError> {
    let path_buf = PathBuf::from(file_path);
    match canonicalize(&path_buf) {
        Ok(p) => Ok(p),
        // [Canonicalize](https://doc.rust-lang.org/stable/std/fs/fn.canonicalize.html#errors)
        // fails if the path doesn't exist. For unsaved files, this is expected;
        // in this case, we can't correct case based on the actual file's
        // naming. If the path isn't already absolute, don't make it absolute,
        // since a newly-created, unsaved file (in at least VSCode) doesn't have
        // specific path/location in the filesystem; assuming a path by making
        // it absolute causes the IDE to not recognize the file name with this
        // assume absolute location. On the other hand, if the path is already
        // absolute, then call `absolute` to clean up forward vs. backward
        // slashes.
        Err(_) => {
            if path_buf.is_absolute() {
                match path::absolute(&path_buf) {
                    Err(err) => Err(TryCanonicalizeError::CannotAbsolute(err)),
                    Ok(p) => Ok(p),
                }
            } else {
                Ok(path_buf)
            }
        }
    }
}

// Given a file path, convert it to a URL, encoding as necessary.
#[must_use]
pub fn path_to_url(
    // The URL path segments which precede the file's path.
    prefix: &str,
    // The connection ID to place between the prefix and the file's path, when
    // the URL needs one.
    connection_id: Option<&str>,
    // The path to convert.
    file_path: &Path,
    // Output: a URL naming the given file.
) -> String {
    // Convert each of the path's components to a URL path segment. A Windows
    // path prefix is the only component whose text contains separators of its
    // own -- the backslashes in `\\server\share` -- so each form of prefix
    // needs its own translation; every other component becomes a single
    // segment. Each verbatim prefix translates to the same segments as the
    // legacy prefix naming the same file, so a path needs no simplification
    // first.
    let mut segments: Vec<String> = Vec::new();
    for component in file_path.components() {
        match component {
            Component::Prefix(prefix_component) => match prefix_component.kind() {
                // A drive letter forms one segment, such as `C:`.
                Prefix::Disk(drive) | Prefix::VerbatimDisk(drive) => {
                    segments.push(format!("{}:", drive as char));
                }
                // Spell a UNC path as a URL does: `//server/share`. The empty
                // segment supplies the doubled slash, which identifies the URL
                // as a UNC path when it's converted back to a path.
                Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => {
                    segments.push(String::new());
                    segments.push(server.to_string_lossy().into_owned());
                    segments.push(share.to_string_lossy().into_owned());
                }
                // A device namespace such as `\\.\COM1`, or a verbatim prefix
                // naming neither a drive nor a share, doesn't refer to a file
                // in a directory tree, so no URL names it. Pass its text
                // through as one segment, which at least produces a readable
                // error when the Client requests it.
                Prefix::DeviceNS(_) | Prefix::Verbatim(_) => {
                    warn!(
                        "Unable to convert the path prefix of {} to a URL.",
                        file_path.display()
                    );
                    segments.push(prefix_component.as_os_str().to_string_lossy().into_owned());
                }
            },
            // Dropping the root directory avoids a doubled slash in the URL;
            // the separator which precedes the next segment stands in for it.
            Component::RootDir => {}
            _ => segments.push(component.as_os_str().to_string_lossy().into_owned()),
        }
    }
    // Percent-encode each segment, which avoids encoding the separators, then
    // join the segments back into a path.
    let pathname = segments
        .iter()
        .map(|segment| urlencoding::encode(segment))
        .collect::<Vec<_>>()
        .join("/");
    if let Some(connection_id) = connection_id {
        format!("{prefix}/{connection_id}/{pathname}")
    } else {
        format!("{prefix}/{pathname}")
    }
}

// Given a string (which is probably a pathname), drop the leading slash if it's
// present.
#[must_use]
pub fn drop_leading_slash(path_: &str) -> &str {
    path_.strip_prefix('/').unwrap_or(path_)
}

// Given a `Path`, transform it into a displayable HTML string (with any
// necessary escaping).
#[must_use]
pub fn path_display(p: &Path) -> Cow<'_, str> {
    escape_text(simplified(p).to_string_lossy())
}

// Return a Not Found (404) error with the provided text (not HTML) body.
#[must_use]
pub fn http_not_found(msg: &str) -> HttpResponse {
    HttpResponse::NotFound()
        .content_type(ContentType::html())
        .body(html_wrapper(&escape_text(msg)))
}

// Wrap the provided HTML body in DOCTYPE/html/head tags.
#[must_use]
pub fn html_wrapper(body: &str) -> String {
    formatdoc!(
        r#"
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="UTF-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>The CodeChat Editor</title>
            </head>
            <body>
                {body}
            </body>
        </html>"#
    )
}

// This lists all errors produced by calling `get_server_url`. TODO: rework and
// re-think the overall error framework. How should I group errors?
#[derive(Debug, thiserror::Error)]
pub enum GetServerUrlError {
    #[error("Expected environment variable not found.")]
    Io(#[from] env::VarError),
    #[error("Error running process.")]
    Process(#[from] std::io::Error),
    #[error("Process exit status {0:?} indicates error.")]
    NonZeroExitStatus(Option<i32>),
}

// Determine the URL for this server; supports running locally and in a GitHub
// Codespace.
pub async fn get_server_url(port: u16) -> Result<String, GetServerUrlError> {
    // This is always true in a GitHub Codespace per the
    // [docs](https://docs.github.com/en/codespaces/developing-in-codespaces/default-environment-variables-for-your-codespace#list-of-default-environment-variables).
    if env::var("CODESPACES") == Ok("true".to_string()) {
        let codespace_name = env::var("CODESPACE_NAME")?;
        let codespace_domain = env::var("GITHUB_CODESPACES_PORT_FORWARDING_DOMAIN")?;
        // Use the GitHub CLI to
        // [forward this port](https://docs.github.com/en/codespaces/developing-in-a-codespace/using-github-codespaces-with-github-cli#modify-ports-in-a-codespace).
        let status = Command::new("gh")
            .args([
                "codespace",
                "ports",
                "visibility",
                &format!("{port}:public"),
                "-c",
                &codespace_name,
            ])
            .status()
            .await?;
        if status.success() {
            Ok(format!(
                "https://{codespace_name}-{port}.{codespace_domain}"
            ))
        } else {
            Err(GetServerUrlError::NonZeroExitStatus(status.code()))
        }
    } else {
        // We're running locally, so use localhost.
        Ok(format!("http://127.0.0.1:{port}"))
    }
}
