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
//! `ide.rs` -- Provide interfaces with common IDEs
//! ===============================================
//!
//! This module bridges IDE extensions and the CodeChat Editor's core server.
//! Its central type, `CodeChatEditorServer`, starts the Actix web server in a
//! dedicated OS thread (isolating its async runtime from the IDE's own runtime)
//! and exposes a typed message-passing interface for the extension to use:
//!
//! - **`send_message_*`** methods push editor events (file opened, file
//!   changed, cursor moved, …) into the server's translation pipeline.
//! - **`get_message`** / **`get_message_timeout`** retrieve responses from the
//!   server (including synthetic timeout errors for unacknowledged messages).
//! - **`stop_server`** gracefully shuts the server down.
//!
//! All internal fields are private so that IDE extensions are forced to use
//! only this public interface, hiding the implementation details of the server.
//! The `vscode` sub-module contains IDE-specific logic. (The file watcher
//! "IDE" lives in `extensions/standalone`, since it's used only by that
//! binary.)
pub mod vscode;

// Imports
// -------
//
// ### Standard library
use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::Path,
    sync::Arc,
    thread,
    time::Duration,
};

// ### Third-party
use actix_server::{Server, ServerHandle};
use log::error;
use rand::random;
use tokio::{
    runtime::Handle,
    select,
    sync::{
        Mutex,
        mpsc::{self, Receiver, Sender},
        oneshot,
    },
    task::JoinHandle,
    time::sleep,
};

// ### Local
use crate::{
    capture::CaptureEventWire,
    ide::vscode::{VscodeRoutes, connection_id_raw_to_str, vscode_ide_core},
    processing::{CodeChatForWeb, CodeMirror, CodeMirrorDiffable, SourceFileMetadata},
    translation::{CreatedTranslationQueues, create_translation_queues},
    webserver::{
        self, CursorPosition, EditorMessage, EditorMessageContents, INITIAL_IDE_MESSAGE_ID,
        MESSAGE_ID_INCREMENT, MessageResult, REPLY_TIMEOUT_MS, RESERVED_MESSAGE_ID, ResultErrTypes,
        ResultOkTypes, UpdateMessageContents, WebAppState,
    },
};

// Code
// ----
//
// Using this macro is critical -- otherwise, the Actix system doesn't get
// correctly initialized, which makes calls to `actix_rt::spawn` fail. In
// addition, this ensures that the server runs in a separate thread, rather than
// depending on the extension to yield it time to run in the current thread.
#[actix_web::main]
async fn start_server(
    connection_id_raw: String,
    app_state_task: WebAppState,
    translation_queues: CreatedTranslationQueues,
    server: Server,
) -> std::io::Result<()> {
    vscode_ide_core(connection_id_raw, app_state_task, translation_queues);
    server.await
}

/// A message sent by `send_message_timeout` whose `Result` hasn't arrived yet.
struct PendingMessage {
    /// Produces a `MessageTimeout` error if the `Result` doesn't arrive in
    /// time.
    timer: JoinHandle<()>,
    /// Where to deliver the `Result` or timeout error for a caller awaiting
    /// it; `None` reports them through `get_message` instead.
    result_tx: Option<oneshot::Sender<MessageResult>>,
}

/// The state of the Client.
#[derive(PartialEq)]
enum RunState {
    /// The client is running.
    Running,
    /// The Client shutdown process has started.
    Stopping,
    /// Don't allow sending any more messages except a `Result`.
    StoppingNoMessages,
    /// The Client has stopped. Refuse calls to `get_message`.
    Stopped,
}

// Provide a class to start and stop the server. All its fields are opaque,
// since only Rust should use them.
pub struct CodeChatEditorServer {
    app_state: WebAppState,
    /// The ID naming this connection in the Client's URLs. The IDE learns it
    /// only from the iframe in the `ClientHtml` message, but tests, playing
    /// the Client, need it before then.
    #[cfg(test)]
    connection_id_raw: String,
    server_handle: ServerHandle,
    state: std::sync::Mutex<RunState>,
    from_ide_tx: Sender<EditorMessage>,
    /// The queues which `get_message` reads: messages for the IDE, then the IDs
    /// of messages whose `Result` never arrived. `get_message` always reads
    /// both, so one lock guards them. It's a Tokio `Mutex`, since `get_message`
    /// holds it across `recv().await`.
    receivers: Mutex<(Receiver<EditorMessage>, Receiver<f64>)>,
    current_id: std::sync::Mutex<f64>,
    /// Unlike `receivers`, this and `expired_messages_tx` are never locked
    /// across an `await`, which keeps `get_message` cancel-safe.
    pending_messages: Arc<std::sync::Mutex<HashMap<u64, PendingMessage>>>,
    /// `None` once `stop_server` has closed the expired-message queue.
    expired_messages_tx: std::sync::Mutex<Option<Sender<f64>>>,
}

impl CodeChatEditorServer {
    // Creating the server could fail, so this must return an `io::Result`.
    pub fn new() -> std::io::Result<CodeChatEditorServer> {
        let capture_spool_path = webserver::ROOT_PATH.lock().unwrap().join("capture-spool");
        Self::new_with_capture_spool(&capture_spool_path)
    }

    pub fn new_with_capture_spool(
        capture_spool_path: &Path,
    ) -> std::io::Result<CodeChatEditorServer> {
        // Start the server.
        let (server, app_state) = webserver::setup_server_with_capture_spool(
            // A port of 0 requests the OS to assign an open port.
            &SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0),
            None,
            capture_spool_path,
            VscodeRoutes,
        )?;
        let server_handle = server.handle();

        // Start a thread to translate between this IDE and a Client.
        let connection_id_raw = random::<u64>().to_string();
        let connection_id = connection_id_raw_to_str(&connection_id_raw);
        let app_state_task = app_state.clone();
        let translation_queues = create_translation_queues(connection_id.clone(), &app_state)
            .map_err(|err| std::io::Error::other(format!("Unable to create queues: {err}")))?;
        let connection_id_raw_task = connection_id_raw.clone();
        thread::spawn(move || {
            start_server(
                connection_id_raw_task,
                app_state_task,
                translation_queues,
                server,
            )
        });

        // Get the IDE queues created by this task for use with the `get`/`put`
        // methods.
        let websocket_queues = app_state
            .ide_queues
            .lock()
            .map_err(|e| std::io::Error::other(format!("Unable to lock queue: {e}")))?
            .remove(&connection_id)
            .ok_or_else(|| {
                std::io::Error::other(format!("Unable to find queue named {connection_id}"))
            })?;

        let (expired_messages_tx, expired_messages_rx) = mpsc::channel(100);
        Ok(CodeChatEditorServer {
            app_state,
            #[cfg(test)]
            connection_id_raw,
            server_handle,
            state: std::sync::Mutex::new(RunState::Running),
            from_ide_tx: websocket_queues.from_websocket_tx,
            receivers: Mutex::new((websocket_queues.to_websocket_rx, expired_messages_rx)),
            // Use a unique ID for each websocket message sent. See the
            // Implementation section on Message IDs for more information.
            current_id: std::sync::Mutex::new(INITIAL_IDE_MESSAGE_ID),
            pending_messages: Arc::new(std::sync::Mutex::new(HashMap::new())),
            expired_messages_tx: std::sync::Mutex::new(Some(expired_messages_tx)),
        })
    }

    /// This returns `None` if both the incoming-message queue and the
    /// expired-message queue are closed, or the next available message (an
    /// incoming message, or a synthetic timeout `Result` for an unacknowledged
    /// message) otherwise. A `Result` which a caller of `send_message_timeout`
    /// awaits goes to that caller instead. This is cancel-safe: once a message
    /// is received, nothing awaits before it's delivered, so dropping this
    /// future (as `get_message_timeout` does) never loses a message.
    pub async fn get_message(&self) -> Option<EditorMessage> {
        // Get a message -- either an expired message result or an incoming
        // message.
        let mut receivers = self.receivers.lock().await;
        let (to_ide_rx, expired_messages_rx) = &mut *receivers;
        loop {
            if *self.state.lock().expect("mutex poisoned.") == RunState::Stopped {
                return None;
            }
            select! {
                Some(EditorMessage { id, message }) = to_ide_rx.recv() => {
                    if message == EditorMessageContents::Closed {
                        *self.state.lock().expect("mutex poisoned.") = RunState::Stopped;
                    }
                    // Cancel the timer on this pending message.
                    let Some(pending) = self
                        .pending_messages
                        .lock()
                        .expect("mutex poisoned.")
                        .remove(&id.to_bits())
                    else {
                        return Some(EditorMessage { id, message });
                    };
                    pending.timer.abort();
                    match (pending.result_tx, message) {
                        (Some(result_tx), EditorMessageContents::Result(result)) => {
                            // If the awaiting caller was cancelled, no one
                            // else wants this `Result`, so drop it.
                            let _ = result_tx.send(result);
                        }
                        (_, message) => return Some(EditorMessage { id, message }),
                    }
                },
                Some(id) = expired_messages_rx.recv() => {
                    // A timer which expired as `stop_server` ran may still
                    // deliver its message; since the server stopped, don't
                    // report it.
                    if self
                        .expired_messages_tx
                        .lock()
                        .expect("mutex poisoned.")
                        .is_none()
                    {
                        continue;
                    }
                    // Report this unacknowledged message.
                    return Some(
                        EditorMessage {
                            id,
                            message: EditorMessageContents::Result(Err(webserver::ResultErrTypes::MessageTimeout(id)))
                        }
                    );
                },
                else => {
                    // The websocket is closed or the expired messages queue is closed; either indicates the Client has shut down.
                    *self.state.lock().expect("mutex poisoned.") = RunState::Stopped;
                    return None;
                }
            }
        }
    }

    // Like `get_message`, but with a timeout.
    pub async fn get_message_timeout(&self, timeout: Duration) -> Option<EditorMessage> {
        select! {
            () = sleep(timeout) => None,
            v = self.get_message() => v
        }
    }

    /// Send the provided message contents; add in an ID and add this to the
    /// list of pending messages. This produces a timeout if a matching
    /// `Result` message isn't received within the timeout.
    async fn send_message_timeout(
        &self,
        // The message to send.
        editor_message_contents: EditorMessageContents,
        // Where to deliver this message's `Result` or timeout error, or `None`
        // to report them through `get_message`.
        result_tx: Option<oneshot::Sender<MessageResult>>,
        // The ID assigned to the sent message.
    ) -> std::io::Result<f64> {
        if *self.state.lock().expect("mutex poisoned.") == RunState::StoppingNoMessages {
            return Err(std::io::Error::other(
                "Cannot send messages during shutdown.",
            ));
        }

        // Get and update the current ID.
        let id = {
            let mut id = self.current_id.lock().expect("mutex poisoned.");
            let old_id = *id;
            *id += MESSAGE_ID_INCREMENT;
            old_id
        };
        // Build the resulting message to send.
        let editor_message = EditorMessage {
            id,
            message: editor_message_contents,
        };

        // Start a timeout in case the message isn't acknowledged.
        //
        // Hold this lock until the message is pending. `stop_server` takes
        // the `Sender` under this lock before discarding pending messages,
        // so each message either becomes pending in time to be discarded or
        // finds the server stopped. To avoid deadlock, always lock
        // `expired_messages_tx` before `pending_messages`.
        {
            let expired_messages_tx_guard =
                self.expired_messages_tx.lock().expect("mutex poisoned.");
            let expired_messages_tx = expired_messages_tx_guard
                .clone()
                .ok_or_else(|| std::io::Error::other("Server stopped"))?;
            let pending_messages = self.pending_messages.clone();
            // Important: there's already a Tokio runtime since this is an async
            // function. Use that to spawn a new task; there's not an Actix
            // System/Arbiter running in this thread.
            let timer = Handle::current().spawn(async move {
                sleep(REPLY_TIMEOUT_MS).await;
                // Since the websocket failed to send a `Result`, produce a
                // timeout `Result` for it. Deliver it directly to an awaiting
                // caller, rather than through `get_message`, so that the caller
                // wakes even if nothing is calling `get_message`.
                //
                // Removing this message's entry under the lock decides who
                // handles it: `get_message` and `stop_server` remove the entry
                // before aborting this timer, but this task may already be past
                // its `sleep` when the abort arrives.
                let pending = pending_messages
                    .lock()
                    .expect("mutex poisoned.")
                    .remove(&id.to_bits());
                match pending {
                    // The `Result` arrived or the server stopped; there's
                    // nothing to report.
                    None => {}
                    Some(PendingMessage {
                        result_tx: Some(result_tx),
                        ..
                    }) => {
                        // If the awaiting caller was cancelled, no one else
                        // wants this timeout, so drop it.
                        let _ = result_tx.send(Err(ResultErrTypes::MessageTimeout(id)));
                    }
                    Some(PendingMessage {
                        result_tx: None, ..
                    }) => {
                        if let Err(err) = expired_messages_tx.send(id).await {
                            error!("Error -- unable to send expired message: {err}");
                        }
                    }
                }
            });
            // Add this to the list of pending messages.
            self.pending_messages
                .lock()
                .expect("mutex poisoned.")
                .insert(id.to_bits(), PendingMessage { timer, result_tx });
        }

        if let Err(err) = self.send_message_raw(editor_message).await {
            // No `Result` will arrive for a message which was never sent, so
            // discard it rather than later report a timeout for it.
            if let Some(pending) = self
                .pending_messages
                .lock()
                .expect("mutex poisoned.")
                .remove(&id.to_bits())
            {
                pending.timer.abort();
            }
            return Err(err);
        }
        Ok(id)
    }

    // Send a message with no timeout or other additional steps.
    async fn send_message_raw(&self, editor_message: EditorMessage) -> std::io::Result<()> {
        if *self.state.lock().expect("mutex poisoned.") == RunState::Stopped {
            Err(std::io::Error::other(
                "Cannot send messages to closed client.",
            ))
        } else {
            self.from_ide_tx
                .send(editor_message)
                .await
                .map_err(|e| std::io::Error::other(e.to_string()))
        }
    }

    pub async fn send_message_opened(&self, hosted_in_ide: bool) -> std::io::Result<f64> {
        self.send_message_timeout(
            EditorMessageContents::Opened(webserver::IdeType::VSCode(hosted_in_ide)),
            None,
        )
        .await
    }

    pub async fn send_capture_event(
        &self,
        capture_event: CaptureEventWire,
    ) -> std::io::Result<f64> {
        self.send_message_timeout(
            EditorMessageContents::Capture(Box::new(capture_event)),
            None,
        )
        .await
    }

    #[must_use]
    pub fn capture_status(&self) -> crate::capture::CaptureStatus {
        webserver::capture_status(&self.app_state)
    }

    pub fn configure_capture_service(
        &self,
        base_url: &str,
        token: Option<String>,
    ) -> Result<(), String> {
        self.app_state
            .capture
            .as_ref()
            .ok_or_else(|| "Capture worker is not available".to_string())?
            .configure_service(base_url, token)
    }

    pub fn clear_capture_token(&self) -> Result<(), String> {
        self.app_state
            .capture
            .as_ref()
            .ok_or_else(|| "Capture worker is not available".to_string())?
            .clear_token();
        Ok(())
    }

    pub fn check_capture_service_status(
        &self,
    ) -> Result<crate::capture::CaptureServiceStatusResponse, String> {
        self.app_state
            .capture
            .as_ref()
            .ok_or_else(|| "Capture worker is not available".to_string())?
            .check_service_status()
    }

    // Send a `CurrentFile` message. The other parameter (true if text/false if
    // binary/None if ignored) is ignored by the server, so it's always sent as
    // `None`.
    pub async fn send_message_current_file(&self, url: String) -> std::io::Result<f64> {
        self.send_message_timeout(EditorMessageContents::CurrentFile(url, None), None)
            .await
    }

    // Send an `Update` message, optionally with plain text (instead of a diff)
    // containing the source code from the IDE.
    pub async fn send_message_update_plain(
        &self,
        file_path: String,
        // `null` to send no source code; a string to send the source code.
        option_contents: Option<(String, f64)>,
        cursor_position: Option<u32>,
        scroll_position: Option<f64>,
    ) -> std::io::Result<f64> {
        self.send_message_timeout(
            EditorMessageContents::Update(UpdateMessageContents {
                file_path,
                cursor_position: cursor_position.map(CursorPosition::Line),
                scroll_position,
                is_re_translation: false,
                contents: option_contents.map(|contents| CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        // The IDE doesn't need to provide the `mode`; this will
                        // determined by the server.
                        mode: String::new(),
                    },
                    source: CodeMirrorDiffable::Plain(CodeMirror {
                        doc: contents.0,
                        doc_blocks: vec![],
                    }),
                    version: contents.1,
                }),
            }),
            None,
        )
        .await
    }

    /// Send either an Ok(Void) or an Error result to the Client.
    pub async fn send_result(
        &self,
        id: f64,
        message_result: Option<ResultErrTypes>,
    ) -> std::io::Result<()> {
        let editor_message = EditorMessage {
            id,
            message: webserver::EditorMessageContents::Result(
                if let Some(message_result) = message_result {
                    Err(message_result)
                } else {
                    Ok(ResultOkTypes::Void)
                },
            ),
        };
        self.send_message_raw(editor_message).await
    }

    pub async fn send_result_loadfile(
        &self,
        id: f64,
        load_file: Option<(String, f64)>,
    ) -> std::io::Result<()> {
        self.send_message_raw(EditorMessage {
            id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::LoadFile(load_file))),
        })
        .await
    }

    /// Send a request to close the Client, then wait for its response. The
    /// Client saves before replying, and both that save's `Update` and the
    /// reply arrive through `get_message`; unless another task is calling it
    /// (as the VSCode extension's message loop does), this returns only after
    /// the timeout. A Client which replies then closes its websocket; if the
    /// Client doesn't reply in time, this closes the websocket instead.
    async fn wait_request_close(
        &self,
        // `Ok` if the Client acknowledged the request, or if the server stopped
        // before the reply arrived; an `Err` if the request couldn't be sent,
        // the Client didn't reply in time, or its reply reported an error.
    ) -> std::io::Result<()> {
        if *self.state.lock().expect("mutex poisoned.") != RunState::Running {
            // If this was already called, don't re-run it.
            return Ok(());
        }
        *self.state.lock().expect("mutex poisoned.") = RunState::Stopping;
        let (result_tx, result_rx) = oneshot::channel();
        self.send_message_timeout(EditorMessageContents::RequestClose, Some(result_tx))
            .await?;
        // Prevent any other messages from going out.
        *self.state.lock().expect("mutex poisoned.") = RunState::StoppingNoMessages;
        let Ok(client_response) = result_rx.await else {
            // An error here means the `Result` couldn't be delivered, because the queue shut down. This means the Client shut down before it could respond. While there might be unsaved data, the current design doesn't provide a way to avoid this. Rather than report an error, simply indicate that the Client was closed.
            return Ok(());
        };
        match client_response {
            Ok(ResultOkTypes::Void) => Ok(()),
            Ok(ResultOkTypes::LoadFile(lf)) => Err(std::io::Error::other(format!(
                "closing Client: Client replied with unexpected LoadFile {lf:#?}"
            ))),
            Err(err) => {
                // A graceful stop waits for open connections until Actix's
                // shutdown timeout (30 s), so close the websocket of a Client
                // which didn't reply. A Client which replied, even with an
                // error, closes its own websocket; sending a `Closed` as well
                // would race with that, logging an error when the Client's
                // close wins.
                if matches!(err, ResultErrTypes::MessageTimeout(_)) {
                    // This fails only if the connection is already closed.
                    let _ = self
                        .send_message_raw(EditorMessage {
                            id: RESERVED_MESSAGE_ID,
                            message: EditorMessageContents::Closed,
                        })
                        .await;
                }
                Err(std::io::Error::other(format!("closing client: {err}")))
            }
        }
    }

    /// This returns after the server shuts down. It must be safe for the IDE to
    /// call multiple times (between the awaits below) to help keep the IDE code
    /// simpler. The server is always shut down; any errors indicate problems
    /// shutting the Client down.
    pub async fn stop_server(&self) -> std::io::Result<()> {
        // Wait until the server shutdown finishes to return with an error.
        let result = self.wait_request_close().await;
        // The Client is closed or unresponsive; prevent further `get_message` calls.
        *self.state.lock().expect("mutex poisoned.") = RunState::Stopped;
        self.server_handle.stop(true).await;
        // Take the `Sender` before discarding pending messages: afterwards,
        // `send_message_timeout` fails instead of adding a pending message
        // which the loop below would miss. Since the server is closing, don't
        // report any expired message: `get_message` discards those received
        // once the `Sender` is gone, and dropping it closes the queue once the
        // timers drop their clones of it.
        self.expired_messages_tx
            .lock()
            .expect("mutex poisoned.")
            .take();
        // Stop all running timers. Dropping each `result_tx` wakes any caller
        // still awaiting a `Result`.
        for (_id, pending) in self
            .pending_messages
            .lock()
            .expect("mutex poisoned.")
            .drain()
        {
            pending.timer.abort();
        }
        result
    }
}

// Tests play the Client, which fetches files from and connects its websocket
// to URLs built from these.
#[cfg(test)]
impl CodeChatEditorServer {
    /// Return the port which the Server listens on.
    fn port(
        &self,
        // The port, which the OS assigned when the Server started, since the
        // Server requested port 0.
    ) -> u16 {
        *self.app_state.port.lock().unwrap()
    }

    /// Return this connection's ID.
    fn connection_id_raw(
        &self,
        // The ID as the Client's URLs name it, lacking the prefix which
        // `connection_id_raw_to_str` adds.
    ) -> &str {
        &self.connection_id_raw
    }
}
