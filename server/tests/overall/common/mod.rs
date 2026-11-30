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
//! `overall/common/mod.rs` - test the overall system
//! =================================================
//!
//! These are functional tests of the overall system, performed by attaching a
//! testing IDE to generate commands then observe results, along with a browser
//! tester.
//!
//! Each test starts its own web driver server and browser session through
//! `WebDriver::managed`. Rust lacks an async `Drop`, so a `WebDriver` dropped
//! without first being quit falls back to a synchronous teardown that blocks
//! the async executor. To always quit explicitly, the harness runs each test in
//! an async block, catches any panic it produces using `catch_unwind()`, then
//! quits the driver before returning the test's result or panic as an error.
// Imports
// -------
//
// ### Standard library
use std::{
    collections::HashMap,
    env,
    error::Error,
    fs,
    panic::AssertUnwindSafe,
    path::{Path, PathBuf},
    pin::pin,
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};

use assert_fs::TempDir;
// ### Third-party
use dunce::canonicalize;
use futures::FutureExt;
use pretty_assertions::assert_eq;
use serde_json::Value;
use thirtyfour::{
    BrowserLogEntry, By, ChromiumLikeCapabilities, DesiredCapabilities, ElementRect, Key,
    LoggingPrefsLogLevel, TypingData, WebDriver, WebElement, error::WebDriverError,
    prelude::ElementQueryable,
};
use tokio::{select, time::sleep};
use tracing::{debug, error, info, warn};
use tracing_log::LogTracer;
use tracing_subscriber::EnvFilter;
use url::Url;

// ### Local
use code_chat_editor::{
    ide::CodeChatEditorServer,
    webserver::{
        CursorPosition, EditorMessage, EditorMessageContents, MESSAGE_ID_INCREMENT, ResultErrTypes,
        ResultOkTypes, UpdateMessageContents, set_root_path, test_root_path,
    },
};
use test_utils::cast;

// Console-log-polling server wrapper
// ----------------------------------
//
// The legacy `/log` "browser" buffer (where chromedriver collects page-side
// `console.*` output and uncaught JavaScript errors) is only drained when we
// ask for it. To interleave that output with the rest of the test's logging,
// this wrapper holds the `CodeChatEditorServer` together with a `WebDriver`
// handle and drains the buffer on every call the test framework makes. Each
// delegated method forwards to the inner server and, around that call, polls
// the browser log via \[`forward_browser_logs`\].
//
// The wrapper exposes the same method names as `CodeChatEditorServer`, so test
// bodies use it transparently.
pub struct CodeChatEditorServerLog {
    // Shared with `harness`, which stops the Server once the test ends.
    inner: Arc<CodeChatEditorServer>,
    // A `WebDriver` handle used only to read the browser log. `WebDriver` is
    // cheap to clone (it's an `Arc` internally), so a clone of the harness's
    // driver is stored here.
    driver: WebDriver,
}

impl CodeChatEditorServerLog {
    pub fn new(
        // The Server, shared with `harness`.
        inner: Arc<CodeChatEditorServer>,
        // A clone of the harness's driver, used only to read the browser log.
        driver: WebDriver,
        // The Server, wrapped so that each call also forwards the browser log.
    ) -> CodeChatEditorServerLog {
        CodeChatEditorServerLog { inner, driver }
    }

    // Drain and forward any console output the browser has produced so far,
    // returning the drained entries.
    pub async fn poll_log(&self) -> Vec<BrowserLogEntry> {
        forward_browser_logs(&self.driver).await
    }

    // The following methods mirror `CodeChatEditorServer`'s API. Each polls the
    // browser log so console output is emitted close to when it occurred, then
    // delegates to the inner server.
    pub async fn get_message_timeout(&self, timeout: Duration) -> Option<EditorMessage> {
        let msg = self.inner.get_message_timeout(timeout).await;
        // Waiting for a message is when the browser is most active, so poll
        // again after the wait to catch output produced during it.
        self.poll_log().await;
        msg
    }

    pub async fn send_message_opened(&self, hosted_in_ide: bool) -> std::io::Result<f64> {
        self.poll_log().await;
        self.inner.send_message_opened(hosted_in_ide).await
    }

    pub async fn send_message_current_file(&self, url: String) -> std::io::Result<f64> {
        self.poll_log().await;
        self.inner.send_message_current_file(url).await
    }

    // Used by some test targets but not others; each test binary compiles this
    // module separately, so it's dead code in the others.
    #[allow(dead_code)]
    pub async fn send_message_update_plain(
        &self,
        file_path: String,
        option_contents: Option<(String, f64)>,
        cursor_position: Option<u32>,
        scroll_position: Option<f64>,
    ) -> std::io::Result<f64> {
        self.poll_log().await;
        self.inner
            .send_message_update_plain(file_path, option_contents, cursor_position, scroll_position)
            .await
    }

    pub async fn send_result(
        &self,
        id: f64,
        message_result: Option<ResultErrTypes>,
    ) -> std::io::Result<()> {
        self.poll_log().await;
        self.inner.send_result(id, message_result).await
    }

    pub async fn send_result_loadfile(
        &self,
        id: f64,
        load_file: Option<(String, f64)>,
    ) -> std::io::Result<()> {
        self.poll_log().await;
        self.inner.send_result_loadfile(id, load_file).await
    }
}

// Utilities
// ---------
//
// Not all messages produced by the server are ordered. To accommodate
// out-of-order messages, this class provides a way to `insert` expected
// messages, then wait until they're all be received (`assert_all_messages`).
pub struct ExpectedMessages(HashMap<i64, (EditorMessageContents, bool)>);

impl ExpectedMessages {
    pub fn new() -> ExpectedMessages {
        ExpectedMessages(HashMap::new())
    }

    pub fn insert(
        &mut self,
        editor_message: EditorMessage,
        // For this message, copy the version from the received
        // EditorMessage.contents.version to the same field in the message to
        // check against.
        is_dynamic: bool,
    ) {
        assert!(
            self.0
                .insert(
                    editor_message.id as i64,
                    (editor_message.message, is_dynamic)
                )
                .is_none()
        );
    }

    pub fn check(&mut self, editor_message: &EditorMessage) {
        if let Some((ref mut editor_message_contents, is_dynamic)) =
            self.0.remove(&(editor_message.id as i64))
        {
            if is_dynamic
                && let EditorMessageContents::Update(emc) = editor_message_contents
                && let Some(contents) = &mut emc.contents
            {
                let version = get_version(editor_message);
                contents.version = version;
            }
            // Special case:
            assert_eq!(&editor_message.message, editor_message_contents);
        } else {
            panic!(
                "Message not found: looked for \n{:#?}\nin:\n{:#?}",
                self.0, editor_message,
            );
        }
    }

    async fn _assert_message(
        &mut self,
        codechat_server: &CodeChatEditorServerLog,
        timeout: Duration,
    ) {
        self.check(&codechat_server.get_message_timeout(timeout).await.unwrap());
    }

    pub async fn assert_all_messages(
        &mut self,
        codechat_server: &CodeChatEditorServerLog,
        timeout: Duration,
    ) {
        while !self.0.is_empty() {
            if let Some(editor_message) = codechat_server.get_message_timeout(timeout).await {
                self.check(&editor_message);
            } else {
                panic!(
                    "No matching messages found. Unmatched messages:\n{:#?}",
                    self.0
                );
            }
        }
    }
}

// Time to wait for browser/WebDriver-backed client-server messages. This
// matches the client-side response window and gives CI enough room for autosave
// and loadfile acknowledgements under matrix load.
pub const TIMEOUT: Duration = Duration::from_secs(15);

// How long `assert_only_cursor_updates` waits without a message before deciding
// that the Client has nothing more to send. This must comfortably exceed the
// Client's autosave delay (`autoUpdateTimeoutMs` in `client/src/shared.mts`),
// since an unwanted edit arrives one delay after the event which produced it.
pub const QUIET_PERIOD: Duration = Duration::from_secs(2);

// The editable contents of a CodeChat Editor document -- a file translated
// entirely to a single doc block, with no CodeMirror editor around it.
pub const DOC_BLOCK_CSS: &str = "#CodeChat-body .CodeChat-doc-contents";

// Time to wait for the Client's asynchronously-rendered content (see
// `wait_for_stable_rect`) to settle. A doc block holding a Graphviz or Mermaid
// diagram grows by hundreds of pixels when that diagram appears, and on CI
// nextest runs the workspace's other tests alongside the browser tests, so
// allow generously for a loaded runner.
const RENDER_TIMEOUT: Duration = Duration::from_secs(20);

// How often `wait_for_stable_rect` re-checks while waiting.
const RENDER_POLL_INTERVAL: Duration = Duration::from_millis(100);

// How many consecutive identical geometry samples mean an element has stopped
// moving. Two samples can straddle a lull between two renderers finishing, so
// require a third.
const STABLE_RECT_SAMPLES: usize = 3;

// ### Test harness
//
// A test harness. It runs the webdriver, the Server, opens the Client, then
// runs provided tests. After testing finishes, it cleans up (handling panics
// properly). Each test gets its own browser, Server, and temporary directory,
// so nextest runs these tests in parallel; on a loaded machine, a test must
// therefore tolerate extra cursor-only updates which an idle machine's
// autosave delay would merge.
pub async fn harness<
    F: FnOnce(CodeChatEditorServerLog, WebDriver, PathBuf) -> Fut,
    Fut: Future<Output = Result<(), WebDriverError>>,
>(
    f: F,
    // The output from calling `prep_test_dir!()`.
    prep_test_dir: (TempDir, PathBuf),
) -> Result<(), Box<dyn Error + Send + Sync>> {
    // Send log events to the tracing subscriber, since the code currently uses
    // a log-based framework. As below, ignore re-initialization errors.
    let _ = LogTracer::init();
    let filter = EnvFilter::new("debug")
        .add_directive("html5ever=off".parse().unwrap())
        .add_directive("thirtyfour::session=off".parse().unwrap())
        .add_directive("hyper_util=off".parse().unwrap());
    // Construct a subscriber that prints formatted traces to stdout.
    let subscriber = tracing_subscriber::fmt().with_env_filter(filter).finish();
    // Use that subscriber to process traces emitted after this point. Ignore
    // errors, since other threads may initialize this first, causing an
    // re-initialization error.
    let _ = tracing::subscriber::set_global_default(subscriber);
    let (temp_dir, test_dir) = prep_test_dir;
    let mut caps = DesiredCapabilities::chrome();
    // Ensure the screen is wide enough for an 80-character line, used to word
    // wrapping test in `test_client_updates`. Otherwise, this test send the End
    // key to go to the end of the line...but it's not the end of the full line
    // on a narrow screen.
    caps.add_arg("--window-size=1920,768")?;
    // Tell chromedriver to capture page-side `console.*` output and uncaught
    // JavaScript errors in the `browser` log buffer, which we drain below and
    // forward to Rust logging. Without this capability the `/log` endpoint
    // returns nothing regardless of what the page does.
    caps.set_browser_log_level(LoggingPrefsLogLevel::All)?;
    // TinyMCE treats a browser without a fine pointer (`any-pointer: fine`) as
    // a touch device and shows its touch UI, such as a horizontal context menu
    // which lacks the `.tox-menu` these tests look for. Headless Chrome on Linux
    // reports no pointer, so report a mouse instead, as Windows and macOS do.
    // The values are `POINTER_TYPE_FINE` and `HOVER_TYPE_HOVER` from
    // [pointer\_device.h](https://source.chromium.org/chromium/chromium/src/+/main:ui/base/pointer/pointer_device.h).
    caps.add_arg(concat!(
        "--blink-settings=primaryPointerType=4,availablePointerTypes=4,",
        "primaryHoverType=2,availableHoverTypes=2"
    ))?;

    // Debug support:
    //
    // Comment/uncomment these out to debug test failures.
    caps.add_arg("--headless")?;
    // See
    // [SO](https://stackoverflow.com/questions/78996364/chrome-129-headless-shows-blank-window)
    // -- this prevents a blank windows popping up for each test. Tested with
    // Chrome version 150.0.7871.47 (Official Build) (64-bit). No longer needed
    // when tested with Chrome version 152.0.7977.83.
    //caps.add_arg("--window-position=-2400,-2400")?;
    //caps.add_arg("--auto-open-devtools-for-tabs")?;
    // Insert the code in a test to pause it for manual inspection.
    //use std::time::Duration;
    //use tokio::time::sleep;
    //sleep(Duration::from_hours(1)).await;

    // On Ubuntu CI, avoid failures, probably due to running Chrome as root.
    #[cfg(target_os = "linux")]
    if env::var("CI") == Ok("true".to_string()) {
        caps.add_arg("--disable-gpu")?;
        caps.add_arg("--no-sandbox")?;
    }
    // Start the webdriver. By default, the driver manager fetches
    // Chrome-for-Testing metadata to pick a chromedriver matching the local
    // Chrome, which costs 0.5 to 2 seconds per test, since nextest runs each
    // test in its own process. Offline, it instead picks the newest cached
    // chromedriver with the same major version. Fall back to fetching when the
    // cache lacks one -- on the first run, or after Chrome's major version
    // changes.
    let driver = match WebDriver::managed(caps.clone()).offline().await {
        Ok(driver) => driver,
        Err(err) => {
            warn!("Unable to start a cached chromedriver; downloading one instead: {err}");
            WebDriver::managed(caps).await?
        }
    };
    // The profile which chromedriver created for Chrome, which this harness
    // removes once Chrome exits. chromedriver deletes the profile only after
    // replying to the request which ends the session, but thirtyfour's
    // `quit()` kills chromedriver as soon as that reply arrives, leaving the
    // profile, about 15 MB per test. On Windows, under load, Chrome may also
    // still hold files in the profile open once the session ends, which would
    // defeat chromedriver's single attempt to delete it; this harness retries.
    // Don't supply a profile with `--user-data-dir` instead: chromedriver then
    // neither writes its default preferences to the profile nor opens a blank
    // page first, and in a Chrome started that way, a script's `focus()` fires
    // no focus events, failing `test_focus_link_py_unfocused`.
    //
    // chromedriver creates its profile in the temporary directory. Leave a
    // profile anywhere else -- such as one supplied with `--user-data-dir`
    // while debugging -- which may be one the developer wants to keep.
    //
    // TODO: remove this lookup, `is_in_temp_dir`, and the removal of
    // `chrome_profile` below once a thirtyfour release shuts chromedriver down
    // gracefully, so that chromedriver deletes the profile itself, and test
    // runs on a loaded Windows machine no longer leave profiles behind.
    let chrome_profile = driver
        .handle()
        .capabilities()
        .get("chrome")
        .and_then(|chrome| chrome.get("userDataDir"))
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .filter(|chrome_profile| {
            let is_in_temp_dir = is_in_temp_dir(chrome_profile);
            if !is_in_temp_dir {
                warn!(
                    "Not removing Chrome's profile {chrome_profile:?}, which isn't in the temporary directory."
                );
            }
            is_in_temp_dir
        });
    let driver_clone = driver.clone();
    // The Server, once the test below starts it, so that the cleanup which
    // follows can stop it.
    let server = Arc::new(OnceLock::<Arc<CodeChatEditorServer>>::new());
    let server_clone = server.clone();

    // Run the test inside an async, so we can shut down the driver before
    // returning an error. Mark the function as unwind safe. though I'm not
    // certain this is correct. Hopefully, it's good enough for testing.
    let ret = AssertUnwindSafe(async move {
        // ### Setup
        set_root_path(&test_root_path()).unwrap();
        // Wrap the server so every call the test framework makes also drains
        // the browser's JavaScript console log (see `CodeChatEditorServerLog`).
        let codechat_server = CodeChatEditorServerLog::new(
            server_clone
                .get_or_init(|| Arc::new(CodeChatEditorServer::new().unwrap()))
                .clone(),
            driver_clone.clone(),
        );

        // Get the resulting web page text.
        let opened_id = codechat_server.send_message_opened(true).await.unwrap();
        assert_eq!(
            codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
            EditorMessage {
                id: opened_id,
                message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
            }
        );
        let em_html = codechat_server.get_message_timeout(TIMEOUT).await.unwrap();
        codechat_server.send_result(em_html.id, None).await.unwrap();

        // Parse out the address to use.
        let client_html = cast!(&em_html.message, EditorMessageContents::ClientHtml);
        let find_str = "<iframe src=\"";
        let address_start = client_html.find(find_str).unwrap() + find_str.len();
        let address_end = client_html[address_start..].find('"').unwrap() + address_start;
        let address = &client_html[address_start..address_end];

        // Open the Client and send it a file to load.
        goto_client(&driver_clone, address).await?;
        f(codechat_server, driver_clone.clone(), test_dir).await?;
        Ok(())
    })
    // Catch any panics/assertions, again to ensure the driver shuts down
    // cleanly.
    .catch_unwind()
    .await;

    // Drain any JavaScript console output captured during the test and forward
    // it to Rust logging. Do this even when the test failed or panicked, since
    // the console output often explains the failure.
    forward_browser_logs(&driver).await;
    // Stop the Server while the browser still shows the Client, since stopping
    // the Server first asks the Client to save and close. Dropping the last
    // reference to the Server then drops its caches, which stops their
    // watchers: the Server keeps watching a project's directory after its last
    // connection closes (see the LRU map of project caches in
    // `cache-spec.md`), and re-reads that directory as files in it are deleted.
    // Report a failure to close only after the cleanup below, so that the
    // browser and the temporary directories are always removed.
    let stop_result = match Arc::into_inner(server).and_then(OnceLock::into_inner) {
        Some(server) => stop_server_as_ide(&server).await,
        None => Ok(()),
    };
    // Always explicitly close the browser. On a loaded machine, chromedriver has
    // dropped the request to close it, though the browser closed; dropping the
    // failed `WebDriver` then repeats the request. This says nothing about the
    // code under test, so only warn.
    if let Err(err) = driver.quit().await {
        warn!("Unable to quit the browser: {err}");
    }
    // Report any errors produced when removing the temporary directory.
    remove_dir(temp_dir.into_persistent().path(), REMOVE_TEMP_DIR_TIMEOUT).await?;
    // Chrome may still be exiting, holding its profile open, after the browser
    // closes: under load, for over 10 s. Wait for it, but only warn if it
    // outlasts the wait, since that says nothing about the code under test.
    if let Some(chrome_profile) = chrome_profile
        && let Err(err) = remove_dir(&chrome_profile, CHROME_EXIT_TIMEOUT).await
    {
        warn!("Unable to remove Chrome's profile: {err}");
    }

    let ret = ret.unwrap_or_else(
        // Convert a panic to an error.
        |err| Err::<(), Box<dyn Error + Send + Sync>>(Box::from(format!("{err:#?}"))),
    );
    match stop_result {
        // A test which passed must leave the Client able to close cleanly.
        Err(err) if ret.is_ok() => {
            Err(Box::from(format!("The Client didn't close cleanly: {err}")))
        }
        // A failed test may leave the Client in any state, so the test's own
        // error explains more than this one.
        Err(err) => {
            warn!("The Client didn't close cleanly: {err}");
            ret
        }
        Ok(()) => ret,
    }
}

// How many times `goto_client` navigates to the Client before giving up.
const GOTO_CLIENT_ATTEMPTS: u32 = 3;
// How long `goto_client` waits for each navigation to show the Client.
const GOTO_CLIENT_SETTLE: Duration = Duration::from_secs(2);

/// Show the Client in the browser. On a loaded machine, chromedriver may report
/// that a navigation succeeded while the browser still shows the blank `data:,`
/// page which chromedriver opens as the session starts; the Client then never
/// connects, so the Server holds every message sent to it. So, watch where the
/// browser ends up, navigating again if it doesn't show the Client in time.
/// Don't navigate again sooner: a navigation reported early may still commit,
/// and navigating away from a Client which has connected ends its session,
/// since the Server treats the websocket's close as deliberate.
async fn goto_client(
    // The browser.
    driver: &WebDriver,
    // The Client's URL, which the Server sent in its `ClientHtml` message.
    address: &str,
    // WebDriver's errors; a browser which never shows the Client panics
    // instead.
) -> Result<(), WebDriverError> {
    // Compare URLs in the normalized form which `current_url` reports.
    let address = Url::parse(address).unwrap();
    for _ in 0..GOTO_CLIENT_ATTEMPTS {
        driver.goto(address.as_str()).await?;
        let deadline = Instant::now() + GOTO_CLIENT_SETTLE;
        loop {
            let current_url = driver.current_url().await?;
            if current_url.as_str() == address.as_str() {
                return Ok(());
            }
            if Instant::now() >= deadline {
                warn!("Navigating to the Client at {address} left the browser at {current_url}.");
                break;
            }
            sleep(Duration::from_millis(100)).await;
        }
    }
    panic!("The browser never showed the Client at {address}.");
}

// Stop the Server, playing the IDE while it does so. `stop_server` sends the
// Client a `RequestClose`; the Client then saves, replies, and closes its
// websocket. Both the save's `Update` and the reply reach the IDE only through
// `get_message`, which the VSCode extension's message loop calls; without a
// caller, `stop_server` waits until the reply times out.
async fn stop_server_as_ide(
    // The Server to stop.
    server: &CodeChatEditorServer,
    // `stop_server`'s report of whether the Client closed cleanly.
) -> std::io::Result<()> {
    let mut stop = pin!(server.stop_server());
    loop {
        select! {
            result = &mut stop => return result,
            Some(msg) = server.get_message() => match msg.message {
                // The Client's save before closing, or an update which a failed
                // test left unanswered.
                EditorMessageContents::Update(_) => {
                    if let Err(err) = server.send_result(msg.id, None).await {
                        warn!("Unable to acknowledge update {}: {err}", msg.id);
                    }
                }
                // Answer as an IDE without that file open would, so that the
                // Server reads it from disk.
                EditorMessageContents::LoadFile(..) => {
                    if let Err(err) = server.send_result_loadfile(msg.id, None).await {
                        warn!("Unable to answer LoadFile {}: {err}", msg.id);
                    }
                }
                // Includes timeouts for requests which a failed test left
                // unanswered.
                EditorMessageContents::Result(_) => {}
                EditorMessageContents::Closed => debug!("The Client closed."),
                message => warn!("Unexpected message {} while closing: {message:?}", msg.id),
            },
        }
    }
}

// How long `remove_dir` keeps retrying to remove a test's temporary directory,
// and Chrome's profile, and how long it waits between attempts.
const REMOVE_TEMP_DIR_TIMEOUT: Duration = Duration::from_secs(10);
const CHROME_EXIT_TIMEOUT: Duration = Duration::from_secs(60);
const REMOVE_DIR_POLL_INTERVAL: Duration = Duration::from_millis(100);

/// Remove a directory, if it exists. On Windows, another process -- an
/// antivirus scanner or the search indexer, inspecting files the test wrote, or
/// a Chrome process still exiting, holding its profile -- may hold some of the
/// files in it open, leaving their deletion pending. Removal then fails with
/// `DirectoryNotEmpty`, with `NotFound` when a pending deletion completes
/// mid-walk, or with a sharing violation; on a loaded machine, many tests'
/// removals fail at once. So, retry until the directory is gone.
async fn remove_dir(
    // The directory to remove.
    path: &Path,
    // How long to keep retrying.
    timeout: Duration,
    // The last error from removing the directory, if it still exists once
    // `timeout` expires.
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let start = Instant::now();
    let mut is_retry = false;
    while path.exists() {
        let Err(err) = fs::remove_dir_all(path) else {
            return Ok(());
        };
        if !is_retry {
            warn!("Unable to remove {path:?}; retrying: {err}");
            is_retry = true;
        }
        if start.elapsed() > timeout {
            return Err(Box::new(err));
        }
        sleep(REMOVE_DIR_POLL_INTERVAL).await;
    }
    Ok(())
}

/// Report whether `path` is inside the system's temporary directory. Compare
/// canonical paths, since the two may name the same directory differently: on
/// Windows, `TEMP` may use 8.3 short names, such as `RUNNER~1` on GitHub's
/// runners; on macOS, `/var` is a symlink to `/private/var`.
fn is_in_temp_dir(
    // The path to check, which must exist.
    path: &Path,
    // True if `path` is inside the temporary directory, but isn't that
    // directory itself.
) -> bool {
    let (Ok(path), Ok(temp_dir)) = (canonicalize(path), canonicalize(env::temp_dir())) else {
        return false;
    };
    path != temp_dir && path.starts_with(&temp_dir)
}

/// Decode a `BrowserLogEntry::message` produced by a `console.*` call.
/// chromedriver formats these as `<source-url> <line>:<column> <serialized
/// message>`, where the serialized message is the JSON encoding of each
/// argument passed to `console.*` (strings included, hence the embedded
/// quotes/escapes). Strip the `<source-url> <line>:<column>` prefix and decode
/// the remainder, falling back to the raw message if it doesn't match the
/// expected shape.
fn decode_console_message(message: &str) -> String {
    // Split off the `<source-url> <line>:<column>` prefix: the first two
    // whitespace-separated fields.
    let mut parts = message.splitn(3, ' ');
    let (Some(_source_url), Some(_line_col), Some(serialized)) =
        (parts.next(), parts.next(), parts.next())
    else {
        return message.to_string();
    };

    // The serialized message is a whitespace-separated sequence of JSON-encoded
    // values (one per `console.*` argument). Decode each, rendering strings
    // without their surrounding quotes and falling back to the raw text for
    // anything that isn't valid JSON.
    let mut decoded_parts = Vec::new();
    let mut deserializer = serde_json::Deserializer::from_str(serialized).into_iter::<Value>();
    for value in &mut deserializer {
        match value {
            Ok(Value::String(s)) => decoded_parts.push(s),
            Ok(other) => decoded_parts.push(other.to_string()),
            Err(_) => return message.to_string(),
        }
    }
    // If there's leftover, unparsed text, give up and return the raw message.
    if !serialized[deserializer.byte_offset()..].trim().is_empty() {
        return message.to_string();
    }

    decoded_parts.join(" ")
}

/// Drain the browser's `console.*` / uncaught-error log buffer, re-emit each
/// entry through the Rust `tracing` macros (mapping the Selenium log level to
/// the closest Rust log level), and return the drained entries so callers can
/// inspect them. Requires `set_browser_log_level(...)` to have been set on the
/// capabilities used to start the driver (see `harness`).
///
/// Errors fetching the log are ignored: `get_log("browser")` is a legacy,
/// non-W3C endpoint, and a failure to read it should never fail a test. In that
/// case an empty `Vec` is returned.
async fn forward_browser_logs(driver: &WebDriver) -> Vec<BrowserLogEntry> {
    let entries = match driver.get_log("browser").await {
        Ok(entries) => entries,
        Err(err) => {
            debug!("Unable to read browser console log: {err}");
            return Vec::new();
        }
    };
    for entry in &entries {
        // chromedriver emits SCREAMING levels (`SEVERE`, `WARNING`, `INFO`,
        // `DEBUG`, `FINE`, ...). Map them onto Rust log levels.
        let msg = format!(
            "JS console [{}]: {}",
            entry.level,
            decode_console_message(&entry.message)
        );
        match entry.level.as_str() {
            "SEVERE" => error!("{msg}"),
            "WARNING" => warn!("{msg}"),
            "INFO" | "CONFIG" => info!("{msg}"),
            // FINE/FINER/FINEST/DEBUG and anything else.
            _ => debug!("{msg}"),
        }
    }
    entries
}

#[macro_export]
macro_rules! make_test {
    // The name of the test function to call inside the harness.
    ($test_name: ident, $test_core_name: ident) => {
        #[tokio::test]
        #[tracing::instrument]
        async fn $test_name() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            $crate::common::harness($test_core_name, prep_test_dir!()).await
        }
    };

    // Same as above, but for a test that's currently known to fail (a
    // regression test pinning down an unfixed bug). `harness` converts a panic
    // into a `Result::Err` (see its `catch_unwind` use, needed to shut the
    // WebDriver down cleanly), so the failure never becomes a live unwind --
    // meaning `#[should_panic]` can't detect it. `#[ignore]` is the
    // alternative: the test is skipped by default (so the suite stays green)
    // but still compiles, and can be run explicitly with `cargo nextest run
    // --run-ignored only` to check whether the bug has been fixed yet.
    ($test_name: ident, $test_core_name: ident, ignore = $reason: literal) => {
        #[tokio::test]
        #[tracing::instrument]
        #[ignore = $reason]
        async fn $test_name() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            $crate::common::harness($test_core_name, prep_test_dir!()).await
        }
    };
}

// Given an `Update` message with contents, get the version.
pub fn get_version(msg: &EditorMessage) -> f64 {
    let ccfw = cast!(&msg.message, EditorMessageContents::Update)
        .contents
        .as_ref();
    ccfw.unwrap_or_else(|| panic!("No contents in message:\n{msg:#?}"))
        .version
}

// Used in one of the common tests, but not in the other...so we get a clippy
// lint.
#[allow(dead_code)]
#[tracing::instrument(skip_all)]
pub async fn goto_line(
    codechat_server: &CodeChatEditorServerLog,
    driver_ref: &WebDriver,
    client_id: &mut f64,
    path_str: &str,
    line: u32,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let code_line_css = ".CodeChat-CodeMirror .cm-line";
    let code_line = driver_ref
        .query(By::Css(code_line_css))
        .first()
        .await
        .unwrap();
    code_line
        .send_keys(
            Key::Alt
                + if cfg!(target_os = "macos") {
                    Key::Command
                } else {
                    Key::Control
                }
                + "g",
        )
        .await
        .unwrap();
    // Enter a line in the dialog that pops up.
    driver_ref
        .find(By::Css("input.cm-textfield"))
        .await
        .unwrap()
        .send_keys(line.to_string() + Key::Enter)
        .await
        .unwrap();
    // The cursor movement produces a cursor/scroll position update after an
    // autosave delay. Earlier cursor movements -- focusing the code line before
    // typing, opening the dialog, or restoring the selection after a
    // re-translation -- may each produce an update before it; the autosave
    // delay merges these on an idle machine, but not on a loaded one. Ignore
    // them.
    let mut msg = codechat_server.get_message_timeout(TIMEOUT).await.unwrap();
    while msg.id == *client_id
        && let EditorMessageContents::Update(update) = &msg.message
        && update.file_path == path_str
        && update.cursor_position != Some(CursorPosition::Line(line))
        && update.scroll_position == Some(1.0)
        && !update.is_re_translation
        && update.contents.is_none()
    {
        debug!("Accepted optional cursor update message for {path_str}.");
        codechat_server.send_result(*client_id, None).await.unwrap();
        *client_id += MESSAGE_ID_INCREMENT;
        msg = codechat_server.get_message_timeout(TIMEOUT).await.unwrap();
    }
    assert_eq!(
        msg,
        EditorMessage {
            id: *client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.to_string(),
                cursor_position: Some(CursorPosition::Line(line)),
                scroll_position: Some(1.0),
                is_re_translation: false,
                contents: None,
            })
        }
    );
    codechat_server.send_result(*client_id, None).await.unwrap();
    *client_id += MESSAGE_ID_INCREMENT;

    Ok(())
}

// Cursor-navigation helpers
// -------------------------
//
// On macOS, key combinations that are supposed to jump to the beginning/end of
// a document (`Ctrl+Home`, `Ctrl+End`, `Cmd+Up`, `Cmd+Down`, ...) are handled
// by macOS's native Cocoa/WebKit text-editing bridge rather than by pure
// JavaScript `keydown`/`keyup` DOM events. ChromeDriver's `send_keys` only
// injects DOM-level key events, so on macOS these shortcuts are silently
// swallowed before they ever produce the OS-level cursor jump. This is a
// longstanding WebDriver/Selenium limitation, not a bug in this project -- see
// [Command key modifier doesn't work on Mac OS](https://github.com/SeleniumHQ/selenium/issues/1290).
//
// `Ctrl+Home`/`Ctrl+End` do work via `send_keys` on Windows/Linux for a plain
// CodeMirror line, but empirically do *not* reliably reach the true
// beginning/end inside a TinyMCE `contenteditable` doc block (observed landing
// partway through the block instead of at the first/last paragraph, even on
// Windows) -- presumably TinyMCE's own keyboard-shortcut handling intercepts or
// only partially handles them. So rather than branch by OS,
// \[`beginning_of_document`\] and \[`end_of_document`\] always use the
// repeated-arrow-key approach below, which works uniformly on every platform
// and in both CodeMirror and TinyMCE elements -- except in a doc block with a
// code line below it, where a `Down` pressed on the doc block's last line may
// move the caret into that line, as the arrow-key specification above
// `docBlockNavKeymap` in `CodeMirror-integration.mts` requires; likewise for
// `Up` and a code line above it. Whether the caret stays there depends on
// timing, so in such a doc block, move by an exact number of lines instead.
//
// Each helper accepts `keys_after`, sent in the same `send_keys` call as the
// navigation keys (rather than a separate `send_keys` call afterward): each
// `send_keys` call can produce its own debounced cursor-update message, so
// splitting one logical action into two calls can surface an extra, unwanted
// intermediate update. One call only makes this less likely: on a loaded
// machine, WebDriver may deliver its keys further apart than the autosave
// delay. Hence, a test waiting for an edit uses \[`skip_cursor_updates`\].

// Move the cursor to the beginning of the current line, then send `keys_after`
// (which may be empty). Plain `Home` (no modifier) is handled by the browser
// itself on every platform, so no OS-specific workaround is needed here.
#[allow(dead_code)]
#[tracing::instrument(skip(element))]
pub async fn beginning_of_line(
    element: &WebElement,
    keys_after: impl Into<TypingData> + std::fmt::Debug,
) -> Result<(), WebDriverError> {
    element.send_keys(Key::Home + keys_after).await
}

// Move the cursor to the end of the current line, then send `keys_after` (which
// may be empty). Plain `End` (no modifier) is handled by the browser itself on
// every platform, so no OS-specific workaround is needed here.
#[allow(dead_code)]
#[tracing::instrument(skip(element))]
pub async fn end_of_line(
    element: &WebElement,
    keys_after: impl Into<TypingData> + std::fmt::Debug,
) -> Result<(), WebDriverError> {
    element.send_keys(Key::End + keys_after).await
}

// Move the cursor to the beginning of the document, then send `keys_after`
// (which may be empty). See the module-level comment above for why this presses
// `Up` enough times to reach line 1 from anywhere within a test fixture's
// (small) document, rather than using `Ctrl+Home`/`Cmd+Up`.
#[allow(dead_code)]
#[tracing::instrument(skip(element))]
pub async fn beginning_of_document(
    element: &WebElement,
    keys_after: impl Into<TypingData> + std::fmt::Debug,
) -> Result<(), WebDriverError> {
    // Test fixtures used by this suite are well under this many lines;
    // repeating `Up` past the first line is a no-op, so an overshoot is
    // harmless. Sent as a single `send_keys` call, along with `keys_after`, so
    // this usually produces one cursor update rather than one per repeated key.
    let keys: TypingData = repeated_key(&Key::Up, MAX_TEST_DOCUMENT_LINES) + keys_after;
    element.send_keys(keys).await
}

// Move the cursor to the end of the document, then send `keys_after` (which may
// be empty). See the module-level comment above for why this presses `Down`
// enough times to reach the last line from anywhere within a test fixture's
// (small) document (then `End` to reach the end of that line), rather than
// using `Ctrl+End`/`Cmd+Down`.
#[allow(dead_code)]
#[tracing::instrument(skip(element))]
pub async fn end_of_document(
    element: &WebElement,
    keys_after: impl Into<TypingData> + std::fmt::Debug,
) -> Result<(), WebDriverError> {
    let keys: TypingData =
        repeated_key(&Key::Down, MAX_TEST_DOCUMENT_LINES) + Key::End + keys_after;
    element.send_keys(keys).await
}

// Build a `TypingData` consisting of `key` repeated `count` times, for the
// macOS repeated-arrow-key workaround in \[`beginning_of_document`\] and
// \[`end_of_document`\].
fn repeated_key(key: &Key, count: u32) -> TypingData {
    std::iter::repeat_n(key.value(), count as usize)
        .collect::<String>()
        .into()
}

// An upper bound on the number of lines in any document used by this test
// suite's fixtures, used by the macOS `Up`/`Down`-repeating workaround in
// \[`beginning_of_document`\] and \[`end_of_document`\] above.
const MAX_TEST_DOCUMENT_LINES: u32 = 100;

// Typing
// ------
/// Type `text` into `element` as a single edit, after focusing `element` as
/// `send_keys` does, then sending `keys_before` (which may be empty). Typed
/// with `send_keys` instead, each character is a separate key press; on a
/// loaded machine, WebDriver may deliver these further apart than the Client's
/// autosave delay, splitting the edit across several updates.
///
/// This edits using `document.execCommand` rather than CDP's
/// `Input.insertText`, which emulates an IME: TinyMCE skips the whitespace
/// normalization it performs after each edit for input which is part of an IME
/// composition.
///
/// Unlike typing, this may turn a space at the edge of the edited text node
/// into a non-breaking space; check the result when editing near existing
/// spaces.
#[allow(dead_code)]
#[tracing::instrument(skip(driver, element))]
pub async fn type_text(
    // The browser, with the frame holding `element` selected.
    driver: &WebDriver,
    // The element to type into.
    element: &WebElement,
    // Keys to send before typing, such as navigation keys.
    keys_before: impl Into<TypingData> + std::fmt::Debug,
    // The text to type.
    text: &str,
    // An error if WebDriver can't send the keys or run the edit.
) -> Result<(), WebDriverError> {
    element.send_keys(keys_before).await?;
    driver
        .execute(
            "document.execCommand('insertText', false, arguments[0]);",
            vec![text.into()],
        )
        .await?;
    Ok(())
}

pub async fn perform_loadfile(
    codechat_server: &CodeChatEditorServerLog,
    test_dir: &Path,
    file_name: &str,
    file_contents: Option<(String, f64)>,
    has_toc: bool,
    server_id: f64,
) -> f64 {
    let mut expected_messages = ExpectedMessages::new();
    let path = canonicalize(test_dir.join(file_name)).unwrap();
    let path_str = path.to_str().unwrap().to_string();
    let current_file_id = codechat_server
        .send_message_current_file(path_str.clone())
        .await
        .unwrap();
    // The ordering of these messages isn't fixed -- one can come first, or the
    // other.
    expected_messages.insert(
        EditorMessage {
            id: current_file_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
        false,
    );
    expected_messages.insert(
        EditorMessage {
            id: server_id,
            message: EditorMessageContents::LoadFile(path.clone(), true),
        },
        false,
    );
    expected_messages
        .assert_all_messages(codechat_server, TIMEOUT)
        .await;

    // Respond to the load request.
    codechat_server
        .send_result_loadfile(server_id, file_contents)
        .await
        .unwrap();
    let mut server_id = server_id + MESSAGE_ID_INCREMENT;

    if has_toc {
        // Respond to the load request for the TOC.
        let toc_path = canonicalize(test_dir.join("toc.md")).unwrap();
        server_id += MESSAGE_ID_INCREMENT;
        assert_eq!(
            codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
            EditorMessage {
                id: server_id,
                message: EditorMessageContents::LoadFile(toc_path, false),
            }
        );
        codechat_server
            .send_result_loadfile(server_id, None)
            .await
            .unwrap();
        server_id -= MESSAGE_ID_INCREMENT;
    }

    // The loadfile produces a message to the client, which comes back here. We
    // don't need to acknowledge it.
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: server_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );
    server_id += MESSAGE_ID_INCREMENT;

    if has_toc {
        server_id + MESSAGE_ID_INCREMENT
    } else {
        server_id
    }
}

// Report whether the Client has finished rendering everything whose layout
// arrives asynchronously. See `wait_for_stable_rect`, which polls this.
//
// Graphviz and Mermaid each render into a shadow root, replacing its contents
// with an `svg` once they finish; the `GraphViz, Mathjax, Mermaid` test in
// `CodeChatEditor-test.mts` waits on the same condition.
//
// MathJax instead loads lazily -- see `mathJaxTypeset` in
// `CodeMirror-integration.mts`, which walks through the states enumerated
// here. `window.MathJax` stays `undefined` until the Client finds math on the
// page, at which point it becomes the configuration object that MathJax's
// script reads as it loads; `startup` therefore appears only once the library
// itself is loaded, and `startup.promise` resolves once its initial
// typesetting is done.
//
// Since that promise can stay pending, race it against a timer so this probe
// always answers promptly and the caller keeps polling, instead of blocking
// here until WebDriver's script timeout expires.
const RENDER_COMPLETE_JS: &str = r#"
    const pollMs = arguments[0];
    const done = arguments[arguments.length - 1];
    const diagramsReady = () =>
        [...document.querySelectorAll("graphviz-graph, wc-mermaid")].every(
            (element) => element.shadowRoot?.querySelector("svg") != null,
        );
    const mathJaxLoading =
        window.MathJax !== undefined && window.MathJax.startup === undefined;
    let mathReady = false;
    const noteMathReady = () => {
        mathReady = true;
    };
    Promise.race([
        Promise.resolve(window.MathJax?.startup?.promise).then(
            noteMathReady,
            noteMathReady,
        ),
        new Promise((resolve) => setTimeout(resolve, pollMs)),
    ]).then(() => done(!mathJaxLoading && mathReady && diagramsReady()));
"#;

/// Wait until `element`'s geometry has settled, then return it.
///
/// A test which clicks at an offset from an element's center must measure that
/// element only once it has stopped moving. WebDriver re-derives the center
/// when the action runs, so a measurement taken before Graphviz, Mermaid or
/// MathJax finishes rendering yields an offset computed from a stale height:
/// the click then lands roughly half the growth below where it was aimed --
/// for a doc block holding a diagram, far enough down to miss the first line
/// entirely.
///
/// Waiting for those renderers to report completion is not sufficient on its
/// own, since the reflow they trigger lands afterwards; waiting for the
/// geometry to stop changing is not sufficient either, since a renderer which
/// has yet to start looks indistinguishable from one which has finished. So do
/// both.
async fn wait_for_stable_rect(
    driver_ref: &WebDriver,
    // The element whose geometry the caller is about to measure.
    element: &WebElement,
    // That element's settled geometry.
) -> Result<ElementRect, WebDriverError> {
    let deadline = Instant::now() + RENDER_TIMEOUT;
    let poll_ms: Value = (RENDER_POLL_INTERVAL.as_millis() as u64).into();
    while !driver_ref
        .execute_async(RENDER_COMPLETE_JS, vec![poll_ms.clone()])
        .await?
        .convert::<bool>()?
    {
        assert!(
            Instant::now() < deadline,
            "Timed out waiting for Graphviz/Mermaid/MathJax rendering to finish."
        );
        sleep(RENDER_POLL_INTERVAL).await;
    }

    let mut rect = element.rect().await?;
    let mut matches = 1;
    while matches < STABLE_RECT_SAMPLES {
        assert!(
            Instant::now() < deadline,
            "Timed out waiting for an element's geometry to stop changing."
        );
        sleep(RENDER_POLL_INTERVAL).await;
        let next = element.rect().await?;
        matches = if (next.x, next.y, next.width, next.height)
            == (rect.x, rect.y, rect.width, rect.height)
        {
            matches + 1
        } else {
            1
        };
        rect = next;
    }

    Ok(rect)
}

/// Click near the top-left corner of `element`. By default, `click()` selects
/// the middle of an element; we want to start at the first line, so use an
/// action chain to offset from the middle (the origin used by
/// `move_to_element_with_offset`) toward the top left.
///
/// Note that the offset must be computed from the element's `width`/`height`,
/// measured once the element has stopped moving -- see `wait_for_stable_rect`.
/// A few pixels of inset is also added so the click lands just inside the
/// element rather than on its border or in any surrounding padding.
#[allow(dead_code)]
pub async fn click_element_top_left(
    driver_ref: &WebDriver,
    element: &WebElement,
) -> Result<(), WebDriverError> {
    let element_size = wait_for_stable_rect(driver_ref, element).await?;
    driver_ref
        .action_chain()
        .move_to_element_with_offset(
            element,
            (-element_size.width / 2.0 + 8.0) as i64,
            (-element_size.height / 2.0 + 8.0) as i64,
        )
        .click()
        .perform()
        .await
}

#[allow(deprecated)]
pub async fn select_codechat_iframe(driver_ref: &WebDriver) -> WebElement {
    // Target the iframe containing the Client.
    let codechat_iframe = driver_ref
        .query(By::Css("#CodeChat-iframe"))
        .first()
        .await
        .unwrap();
    codechat_iframe.clone().enter_frame().await.unwrap();

    codechat_iframe
}

pub async fn assert_no_more_messages(codechat_server: &CodeChatEditorServerLog) {
    if let Some(msg) = codechat_server
        .get_message_timeout(Duration::from_millis(500))
        .await
    {
        panic!("Unprocessed messages: {msg:#?}");
    }
}

/// Wait for a message. If it matches the provided optional message, acknowledge
/// it and update the client ID, then wait for another message. Return the most
/// recently received message.
#[allow(dead_code)]
#[tracing::instrument(skip_all)]
pub async fn optional_message(
    codechat_server: &CodeChatEditorServerLog,
    client_id: &mut f64,
    optional_message: EditorMessageContents,
) -> EditorMessage {
    let msg = codechat_server.get_message_timeout(TIMEOUT).await.unwrap();
    if msg
        == (EditorMessage {
            id: *client_id,
            message: optional_message,
        })
    {
        debug!("Accepted optional update message.");
        codechat_server.send_result(*client_id, None).await.unwrap();
        *client_id += MESSAGE_ID_INCREMENT;
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap()
    } else {
        msg
    }
}

/// Wait for a message which isn't a cursor-only update from the Client,
/// acknowledging any cursor-only updates which precede it; each must be for
/// `path_str`. Use this before a message which the Client sends in response to
/// an edit, since the clicks and keys leading up to that edit may produce
/// cursor-only updates first. How many, and where they place the cursor,
/// depends on how many of these events arrive within one autosave delay; on a
/// loaded machine, WebDriver may deliver even the keys of a single `send_keys`
/// call further apart than that.
#[allow(dead_code)]
#[tracing::instrument(skip(codechat_server, client_id))]
pub async fn skip_cursor_updates(
    // The Server, through which the test plays the IDE.
    codechat_server: &CodeChatEditorServerLog,
    // The id of the next message the Client sends; updated for each skipped
    // update.
    client_id: &mut f64,
    // The file the Client is editing, which each skipped update must name.
    path_str: &str,
    // The first message which isn't a cursor-only update.
) -> EditorMessage {
    let mut msg = codechat_server.get_message_timeout(TIMEOUT).await.unwrap();
    while let EditorMessageContents::Update(UpdateMessageContents {
        file_path,
        contents: None,
        ..
    }) = &msg.message
    {
        assert_eq!(msg.id, *client_id);
        assert_eq!(file_path, path_str);
        debug!("Skipped a cursor-only update.");
        codechat_server.send_result(*client_id, None).await.unwrap();
        *client_id += MESSAGE_ID_INCREMENT;
        msg = codechat_server.get_message_timeout(TIMEOUT).await.unwrap();
    }
    msg
}

/// Acknowledge cursor-only updates from the Client until none arrives for
/// `QUIET_PERIOD`, panicking on any other message. Use this after an action
/// which must not edit the document, such as moving the cursor, since an edit
/// arrives as an update with contents.
#[allow(dead_code)]
#[tracing::instrument(skip(codechat_server, client_id))]
pub async fn assert_only_cursor_updates(
    // The Server, through which the test plays the IDE.
    codechat_server: &CodeChatEditorServerLog,
    // The id of the next message the Client sends; updated for each
    // acknowledged update.
    client_id: &mut f64,
    // The file the Client is editing, which each update must name.
    path_str: &str,
) {
    while let Some(msg) = codechat_server.get_message_timeout(QUIET_PERIOD).await {
        let EditorMessageContents::Update(UpdateMessageContents {
            file_path,
            contents: None,
            ..
        }) = &msg.message
        else {
            panic!("Expected only cursor-only updates, but received: {msg:#?}");
        };
        assert_eq!(msg.id, *client_id);
        assert_eq!(file_path, path_str);
        codechat_server.send_result(*client_id, None).await.unwrap();
        *client_id += MESSAGE_ID_INCREMENT;
    }
}
