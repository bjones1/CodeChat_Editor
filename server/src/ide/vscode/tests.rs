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
//! `tests.rs` -- Unit tests for the VSCode interface
//! =================================================
//!
//! Most tests play the VSCode extension, calling `CodeChatEditorServer` as the
//! extension does through napi, and play the Client through its websocket, as
//! the real Client does. A few instead play the IDE through the `/vsc/ws-ide`
//! websocket; no current IDE uses it, but future IDEs may.
// Imports
// -------
//
// ### Standard library
use std::{
    env,
    fs::{self, File},
    io::Read,
    net::SocketAddr,
    path::{self, Path, PathBuf},
    sync::{LazyLock, Once},
    thread,
    time::Duration,
};

// ### Third-party
use assert_fs::TempDir;
use assertables::{assert_contains, assert_ends_with, assert_starts_with};
use dunce::simplified;
use futures_util::{SinkExt, StreamExt};
use indoc::indoc;
use minreq;
use path_slash::PathExt;
use pretty_assertions::assert_eq;
use tokio::{
    io::{AsyncRead, AsyncWrite},
    join,
    net::TcpStream,
    time::timeout,
};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{http::StatusCode, protocol::Message},
};

// ### Local
use crate::{
    ide::{CodeChatEditorServer, vscode::VscodeRoutes},
    processing::{
        CodeChatForWeb, CodeMirror, CodeMirrorDiff, CodeMirrorDiffable, CodeMirrorDocBlock,
        CodeMirrorDocBlockTransaction, CodeMirrorDocBlockUpdate, SourceFileMetadata, StringDiff,
    },
    translation::{EolType, find_eol_type},
    webserver::{
        EditorMessage, EditorMessageContents, INITIAL_CLIENT_MESSAGE_ID, INITIAL_IDE_MESSAGE_ID,
        INITIAL_MESSAGE_ID, IdeType, MESSAGE_ID_INCREMENT, RESERVED_MESSAGE_ID, ResultErrTypes,
        ResultOkTypes, UpdateMessageContents, drop_leading_slash, init_server, setup_server,
        test_root_path,
    },
};
use test_utils::{
    cast,
    test_utils::{check_logger_errors, configure_testing_logger, prep_test_dir_impl},
};

// Globals
// -------
//
// The websocket tests share one webserver; this is the port it listens on. Bind
// to an OS-assigned port, so these tests don't collide with anything else
// holding a fixed port (a running CodeChat Editor, or another test process
// under `cargo nextest`). The port is bound before this returns, so the OS
// queues connections until the server begins accepting them; tests needn't
// wait for it to start.
static IP_PORT: LazyLock<u16> = LazyLock::new(|| {
    init_test_server();
    let (server, app_state) = setup_server(
        // A port of 0 requests the OS to assign an open port.
        &SocketAddr::new("127.0.0.1".parse().unwrap(), 0),
        None,
        VscodeRoutes,
    )
    .expect("Unable to start the test webserver.");
    thread::spawn(|| {
        actix_web::rt::System::new()
            .block_on(server)
            .expect("The test webserver failed.");
    });
    *app_state.port.lock().unwrap()
});

// Support functions
// -----------------
//
// ### Both sides
//
/// Perform the global init which every server needs. `init_server` must run
/// only once, before any server starts.
fn init_test_server() {
    static INIT_SERVER: Once = Once::new();
    INIT_SERVER.call_once(|| {
        init_server(&test_root_path(), log::LevelFilter::Debug).unwrap();
    });
}

/// Send a message via a websocket.
async fn send_message<S: AsyncRead + AsyncWrite + Unpin>(
    ws_stream: &mut WebSocketStream<S>,
    message: &EditorMessage,
) {
    ws_stream
        .send(Message::Text(
            serde_json::to_string(message).unwrap().into(),
        ))
        .await
        .unwrap();
}

/// Read a message from a websocket.
async fn read_message<S: AsyncRead + AsyncWrite + Unpin>(
    // The websocket to read from.
    ws_stream: &mut WebSocketStream<S>,
    // The message read.
) -> EditorMessage {
    let msg_txt = timeout(Duration::from_secs(6), async {
        loop {
            let msg = ws_stream
                .next()
                .await
                .expect("The websocket ended without a close message.")
                .unwrap_or_else(|err| panic!("Unable to read from the websocket: {err}"));
            match msg {
                Message::Close(_) => panic!("Unexpected close message."),
                Message::Ping(data) => ws_stream.send(Message::Pong(data)).await.unwrap(),
                Message::Pong(_) => panic!("Unexpected pong message."),
                Message::Text(txt) => break txt,
                Message::Binary(_) => panic!("Unexpected binary message."),
                Message::Frame(_) => panic!("Unexpected frame message."),
            }
        }
    })
    .await
    .expect("Timeout waiting for message");
    serde_json::from_str(&msg_txt)
        .unwrap_or_else(|_| panic!("Unable to convert '{msg_txt}' to JSON."))
}

type WebSocketStreamTcp = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Connect a websocket to a test webserver.
async fn connect_async_server(
    // The port the webserver listens on.
    port: u16,
    // The websocket's route.
    prefix: &str,
    // The connection which the websocket joins.
    connection_id: &str,
    // The connected websocket.
) -> WebSocketStreamTcp {
    connect_async(format!("ws://127.0.0.1:{port}{prefix}/{connection_id}"))
        .await
        .expect("Failed to connect")
        .0
}

/// Connect an IDE websocket to the webserver which the websocket tests share.
async fn connect_async_ide(
    // The connection which the websocket opens.
    connection_id: &str,
    // The connected websocket.
) -> WebSocketStreamTcp {
    connect_async_server(*IP_PORT, "/vsc/ws-ide", connection_id).await
}

/// Connect the Client's websocket.
async fn connect_async_client(
    // The port the webserver listens on.
    port: u16,
    // The connection which the websocket joins.
    connection_id: &str,
    // The connected websocket.
) -> WebSocketStreamTcp {
    connect_async_server(port, "/vsc/ws-client", connection_id).await
}

/// Send the Client's edit of a Python file which replaces it with a single doc
/// block containing "edited".
async fn send_client_edit<S: AsyncRead + AsyncWrite + Unpin>(
    // The websocket to send this on.
    ws_client: &mut WebSocketStream<S>,
    // The id of this message.
    id: f64,
    // The file this message updates.
    file_path: &str,
    // The version of the edited file.
    version: f64,
) {
    send_message(
        ws_client,
        &EditorMessage {
            id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: file_path.to_string(),
                cursor_position: None,
                scroll_position: None,
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Plain(CodeMirror {
                        doc: "\n".to_string(),
                        doc_blocks: vec![CodeMirrorDocBlock {
                            from: 0,
                            to: 1,
                            indent: String::new(),
                            delimiter: "#".to_string(),
                            contents: "<p>edited".to_string(),
                        }],
                    }),
                    version,
                }),
            }),
        },
    )
    .await;
}

// ### The IDE
//
/// Start a Server for one test, placing its capture spool in that test's
/// temporary directory. Each test gets its own Server, so that tests share no
/// state, such as project caches.
fn start_ide(
    // The test's temporary directory.
    temp_dir: &TempDir,
    // The IDE's interface to the new Server.
) -> CodeChatEditorServer {
    init_test_server();
    CodeChatEditorServer::new_with_capture_spool(&temp_dir.path().join("capture-spool")).unwrap()
}

/// Read the next message which the Server sends to a `CodeChatEditorServer`.
async fn read_ide(
    // The IDE's interface to the Server.
    ide: &CodeChatEditorServer,
    // The message read.
) -> EditorMessage {
    ide.get_message_timeout(Duration::from_secs(6))
        .await
        .expect("Timeout waiting for IDE message")
}

/// Open the Client in the VSCode browser. (Although, for testing, the Client
/// isn't opened at all.)
async fn open_client(
    // The IDE's interface to the Server.
    ide: &CodeChatEditorServer,
) {
    let id = ide.send_message_opened(true).await.unwrap();
    assert_eq!(
        read_ide(ide).await,
        EditorMessage {
            id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        }
    );
    let em = read_ide(ide).await;
    assert_starts_with!(
        cast!(&em.message, EditorMessageContents::ClientHtml),
        "<!DOCTYPE html>"
    );
    assert_eq!(em.id, RESERVED_MESSAGE_ID);
    ide.send_result(RESERVED_MESSAGE_ID, None).await.unwrap();
}

/// Perform all the setup for testing the Server through `CodeChatEditorServer`
/// and the Client's websocket. This should be invoked by the `prep_test!`
/// macro; otherwise, test files won't be found.
async fn prep_test_core(
    // The name of and Rust path to the test function.
    test_full_name: &str,
    // The temporary directory holding the test's files, the directory within
    // it holding the copied fixtures, the IDE's interface to the Server, and
    // the Client's websocket.
) -> (TempDir, PathBuf, CodeChatEditorServer, WebSocketStreamTcp) {
    configure_testing_logger();
    let (temp_dir, test_dir) = prep_test_dir_impl(test_full_name);
    let ide = start_ide(&temp_dir);
    let ws_client = connect_async_client(ide.port(), ide.connection_id_raw()).await;
    (temp_dir, test_dir, ide, ws_client)
}

/// This calls `prep_test_core` with the current function name. It must be a
/// macro, so that it's called with the test function's name; calling it inside
/// `prep_test_core` would give the wrong name.
macro_rules! prep_test {
    () => {{
        use test_utils::function_name;
        prep_test_core(function_name!())
    }};
}

/// Return the URL at which the Client fetches a file from the Server. This
/// names the address which the Server listens on, rather than `localhost`: on
/// Windows, a client trying `localhost`'s IPv6 address first waits about 2 s
/// for that connection to be refused.
fn fs_url(
    // The IDE's interface to the Server.
    ide: &CodeChatEditorServer,
    // The file's path, as it appears in the URL.
    file_path: &str,
    // The URL.
) -> String {
    format!(
        "http://127.0.0.1:{}/vsc/fs/{}/{file_path}",
        ide.port(),
        ide.connection_id_raw()
    )
}

/// Send an `Update` message from the IDE containing the given source code.
async fn send_ide_update(
    // The IDE's interface to the Server.
    ide: &CodeChatEditorServer,
    // The file this message updates.
    file_path: &str,
    // The source code.
    doc: &str,
    // The version of this source code.
    version: f64,
    // The id of the message sent.
) -> f64 {
    ide.send_message_update_plain(
        file_path.to_string(),
        Some((doc.to_string(), version)),
        None,
        None,
    )
    .await
    .unwrap()
}

/// Have the Client acknowledge a message, then verify that the Server forwards
/// the acknowledgement to the IDE.
async fn acknowledge_from_client(
    // The Client's websocket.
    ws_client: &mut WebSocketStreamTcp,
    // The IDE's interface to the Server.
    ide: &CodeChatEditorServer,
    // The id of the message to acknowledge.
    id: f64,
) {
    let result = EditorMessage {
        id,
        message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
    };
    send_message(ws_client, &result).await;
    assert_eq!(read_ide(ide).await, result);
}

/// Have the IDE acknowledge a message, then verify that the Server forwards
/// the acknowledgement to the Client.
async fn acknowledge_from_ide(
    // The IDE's interface to the Server.
    ide: &CodeChatEditorServer,
    // The Client's websocket.
    ws_client: &mut WebSocketStreamTcp,
    // The id of the message to acknowledge.
    id: f64,
) {
    ide.send_result(id, None).await.unwrap();
    assert_eq!(
        read_message(ws_client).await,
        EditorMessage {
            id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        }
    );
}

/// Fetch the TOC as the Client's sidebar does. The IDE reports that it doesn't
/// have the TOC, so the Server reads it from disk.
async fn fetch_sidebar_toc(
    // The IDE's interface to the Server.
    ide: &CodeChatEditorServer,
    // The directory containing the TOC.
    test_dir: &Path,
    // The id of the `LoadFile` message the Server sends to the IDE.
    load_file_id: f64,
    // The body of the response: the page showing the TOC.
) -> String {
    let url = fs_url(
        ide,
        &format!("{}/toc.md?mode=toc", test_dir.to_slash().unwrap()),
    );
    let join_handle = thread::spawn(move || {
        let response = minreq::get(url).send().unwrap();
        assert_eq!(response.status_code, 200);
        response.as_str().unwrap().to_string()
    });
    let em = read_ide(ide).await;
    let (_path, is_current) = cast!(
        em.message,
        EditorMessageContents::LoadFile,
        path,
        is_current
    );
    assert!(!is_current);
    assert_eq!(em.id, load_file_id);
    ide.send_result_loadfile(load_file_id, None).await.unwrap();
    join_handle.join().unwrap()
}

/// Close the Client's websocket as the real Client does, then wait for the
/// Server's Close frame in reply, which shows that the Server has read
/// everything sent before. Dropping the websocket sooner can reset the
/// connection, discarding whatever the Server hasn't yet read from it. Don't
/// wait any longer, though: the Server then waits for this side to drop the
/// connection, until a 1 s timeout.
async fn close_websocket(
    // The Client's websocket, which the caller should drop next.
    ws_client: &mut WebSocketStreamTcp,
) {
    ws_client.close(None).await.unwrap();
    loop {
        match ws_client.next().await {
            Some(Ok(Message::Close(_))) => break,
            Some(Ok(Message::Ping(_))) => {}
            msg => panic!("Unexpected message {msg:?}"),
        }
    }
}

/// Close the IDE as the VSCode extension does, while also playing the Client.
/// The extension calls `stop_server`, which sends the Client a `RequestClose`,
/// while its message loop keeps calling `get_message`, which delivers the
/// Client's reply to `stop_server`. The Client replies, then closes its
/// websocket, which lets the Server stop without waiting on that connection.
async fn close_ide(
    // The IDE's interface to the Server. Dropping it once the Server stops
    // drops the project caches it holds, which stops their watchers on the
    // test's files.
    ide: CodeChatEditorServer,
    // The Client's websocket.
    mut ws_client: WebSocketStreamTcp,
) {
    // This owns the websocket, so that it's dropped once closed.
    let client = async move {
        let em = read_message(&mut ws_client).await;
        assert_eq!(em.message, EditorMessageContents::RequestClose);
        send_message(
            &mut ws_client,
            &EditorMessage {
                id: em.id,
                message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
            },
        )
        .await;
        close_websocket(&mut ws_client).await;
    };
    // Since the Client's reply goes to `stop_server`, the only message left for
    // the IDE is the `Closed` which closing the Client's websocket produces. A
    // `MessageTimeout` for a reply which the test never read fails here.
    let message_loop = async {
        assert_eq!(read_ide(&ide).await.message, EditorMessageContents::Closed);
    };
    let (stop_result, (), ()) = join!(ide.stop_server(), client, message_loop);
    stop_result.unwrap();
}

// Tests
// -----
//
// ### The IDE websocket
//
/// Test incorrect inputs: two connections with the same ID, sending the wrong
/// first message.
#[actix_web::test]
async fn test_vscode_ide_websocket1() {
    configure_testing_logger();
    let connection_id = "test-connection-id1";
    let mut ws_ide = connect_async_ide(connection_id).await;

    // Start a second connection; verify that it fails.
    let err = connect_async(format!(
        "ws://127.0.0.1:{}/vsc/ws-ide/{connection_id}",
        *IP_PORT,
    ))
    .await
    .expect_err("Should fail to connect");
    let response = cast!(err, tokio_tungstenite::tungstenite::Error::Http);
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    // Note: we can't check the logs, since the server runs in a separate
    // thread. Changing the logger to log across threads means we get logs from
    // other tests (which run in parallel by default). The benefit of running
    // all tests single-threaded plus fixing the logger is low.
    //
    // Send a message that's not an `Opened` message.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: String::new(),
                cursor_position: None,
                scroll_position: None,
                is_re_translation: false,
                contents: None,
            }),
        },
    )
    .await;

    // Get the response. It should be an error.
    let em = read_message(&mut ws_ide).await;
    assert_eq!(em.id, INITIAL_IDE_MESSAGE_ID);
    let result = cast!(em.message, EditorMessageContents::Result);
    assert!(matches!(
        cast!(&result, Err),
        ResultErrTypes::UnexpectedMessage(_)
    ));

    // Next, expect the websocket to be closed.
    let err = &ws_ide.next().await.unwrap().unwrap();
    assert_eq!(*err, Message::Close(None));

    check_logger_errors(0);
}

/// Open the Client, pass a message through the Server each way, then close the
/// IDE's websocket, which closes the Client's.
#[actix_web::test]
async fn test_vscode_ide_websocket_smoke() {
    configure_testing_logger();
    let connection_id = "test-connection-id-smoke";
    let mut ws_ide = connect_async_ide(connection_id).await;
    let mut ws_client = connect_async_client(*IP_PORT, connection_id).await;

    // Open the Client, as `open_client` does through `CodeChatEditorServer`.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
            message: EditorMessageContents::Opened(IdeType::VSCode(true)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_ide).await,
        EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        }
    );
    let em = read_message(&mut ws_ide).await;
    assert_starts_with!(
        cast!(&em.message, EditorMessageContents::ClientHtml),
        "<!DOCTYPE html>"
    );
    assert_eq!(em.id, RESERVED_MESSAGE_ID);
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: RESERVED_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;

    // The Server passes a `RequestClose` to the Client, then the Client's reply
    // back to the IDE.
    let request_close = EditorMessage {
        id: INITIAL_IDE_MESSAGE_ID + MESSAGE_ID_INCREMENT,
        message: EditorMessageContents::RequestClose,
    };
    send_message(&mut ws_ide, &request_close).await;
    assert_eq!(read_message(&mut ws_client).await, request_close);
    let result = EditorMessage {
        id: request_close.id,
        message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
    };
    send_message(&mut ws_client, &result).await;
    assert_eq!(read_message(&mut ws_ide).await, result);

    // Closing the IDE's websocket closes the Client's.
    ws_ide.close(None).await.unwrap();
    loop {
        match ws_client.next().await.unwrap().unwrap() {
            Message::Ping(data) => ws_client.send(Message::Pong(data)).await.unwrap(),
            Message::Close(_) => break,
            _ => panic!("Unexpected message."),
        }
    }

    check_logger_errors(0);
}

// ### `CodeChatEditorServer`
//
/// Send the wrong first message: the Server reports an error, then closes the
/// connection.
#[actix_web::test]
async fn test_vscode_ide_websocket1a() {
    configure_testing_logger();
    let temp_dir = TempDir::new().unwrap();
    let ide = start_ide(&temp_dir);

    let id = ide.send_message_current_file(String::new()).await.unwrap();
    let em = read_ide(&ide).await;
    assert_eq!(em.id, id);
    let result = cast!(em.message, EditorMessageContents::Result);
    assert!(matches!(
        cast!(&result, Err),
        ResultErrTypes::UnexpectedMessage(_)
    ));
    assert_eq!(
        read_ide(&ide).await,
        EditorMessage {
            id: RESERVED_MESSAGE_ID,
            message: EditorMessageContents::Closed,
        }
    );

    // The IDE can't send anything more. Since the connection is already
    // closed, stopping the Server doesn't ask the Client to close.
    assert!(ide.send_message_opened(true).await.is_err());
    ide.stop_server().await.unwrap();
    drop(ide);

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Test opening the Client in an external browser.
#[actix_web::test]
async fn test_vscode_ide_websocket2() {
    // Running this in CI on Windows causes the test suite to never exit. Avoid
    // this. See the
    // [docs](https://docs.github.com/en/actions/reference/workflows-and-actions/variables)
    // on GitHub Actions environment variables.
    if env::var("RUNNER_OS") == Ok("Windows".to_string()) {
        // TODO: call a function here which tells the test running we're
        // skipping this test.
        return;
    }

    let (temp_dir, _, ide, ws_client) = prep_test!().await;

    // Send the `Opened` message. The response should be success.
    let id = ide.send_message_opened(false).await.unwrap();
    assert_eq!(
        read_ide(&ide).await,
        EditorMessage {
            id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        }
    );

    close_ide(ide, ws_client).await;
    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Fetch a non-existent file and verify the response returns an error.
#[actix_web::test]
async fn test_vscode_ide_websocket3() {
    let (temp_dir, test_dir, ide, ws_client) = prep_test!().await;
    open_client(&ide).await;

    let file_path = test_dir.join("none.py");
    let url = fs_url(&ide, drop_leading_slash(&file_path.to_slash().unwrap()));

    // Do this is a thread, since the request generates a message that requires
    // a response in order to complete.
    let join_handle = thread::spawn(move || {
        assert_eq!(minreq::get(url).send().unwrap().status_code, 404);
    });

    // The HTTP request produces a `LoadFile` message.
    let em = read_ide(&ide).await;
    let (msg, is_current) = cast!(em.message, EditorMessageContents::LoadFile, a, b);
    // Compare these as strings -- we want to ensure the path separator is
    // correct for the current platform.
    assert_eq!(file_path.to_string_lossy(), msg.to_string_lossy());
    assert_eq!(is_current, false);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);

    // Reply to the `LoadFile` message -- the file isn't present. This should
    // cause the HTTP request to complete by receiving the response (file not
    // found).
    ide.send_result_loadfile(em.id, None).await.unwrap();
    join_handle.join().unwrap();

    close_ide(ide, ws_client).await;
    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Fetch a file that exists, but using backslashes. This should still fail,
/// even on Windows.
#[actix_web::test]
async fn test_vscode_ide_websocket3a() {
    let (temp_dir, test_dir, ide, ws_client) = prep_test!().await;
    open_client(&ide).await;

    let file_path = test_dir.join("test.py");
    // Force the path separator to be Window-style for this test, even on
    // non-Windows platforms.
    let url = fs_url(&ide, &file_path.to_str().unwrap().replace('/', "\\"));

    // Do this is a thread, since the request generates a message that requires
    // a response in order to complete.
    let join_handle = thread::spawn(move || {
        assert_eq!(minreq::get(url).send().unwrap().status_code, 404);
    });

    // The HTTP request produces a `LoadFile` message.
    let em = read_ide(&ide).await;
    cast!(em.message, EditorMessageContents::LoadFile, a, b);
    // Skip comparing the file names, due to the backslash encoding.
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);

    // Reply to the `LoadFile` message -- the file isn't present. This should
    // cause the HTTP request to complete by receiving the response (file not
    // found).
    ide.send_result_loadfile(em.id, None).await.unwrap();
    join_handle.join().unwrap();

    close_ide(ide, ws_client).await;
    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Send a `CurrentFile` message with a file to edit that exists only in the
/// IDE.
#[actix_web::test]
async fn test_vscode_ide_websocket8() {
    let (temp_dir, test_dir, ide, mut ws_client) = prep_test!().await;
    open_client(&ide).await;

    let file_path = test_dir.join("only-in-ide.py");
    let file_path_str = file_path.to_str().unwrap().to_string();
    let id = ide
        .send_message_current_file(file_path_str.clone())
        .await
        .unwrap();

    // This should be passed to the Client.
    let em = read_message(&mut ws_client).await;
    assert_eq!(em.id, id);
    assert_ends_with!(
        cast!(
            &em.message,
            EditorMessageContents::CurrentFile,
            file_name,
            is_text
        )
        .0,
        "/only-in-ide.py"
    );

    // The Client should send a response, which the IDE should receive.
    acknowledge_from_client(&mut ws_client, &ide, id).await;

    // The Client should send a GET request for this file.
    let url = fs_url(&ide, drop_leading_slash(&file_path.to_slash().unwrap()));
    let join_handle = thread::spawn(move || {
        assert_eq!(minreq::get(url).send().unwrap().status_code, 200);
    });

    // This should produce a `LoadFile` message.
    let em = read_ide(&ide).await;
    let (msg, is_current) = cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(
        path::absolute(Path::new(&msg)).unwrap(),
        path::absolute(&file_path).unwrap()
    );
    assert_eq!(is_current, true);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);

    // Reply to the `LoadFile` message with the file's contents.
    ide.send_result_loadfile(em.id, Some(("# testing".to_string(), 0.0)))
        .await
        .unwrap();
    join_handle.join().unwrap();

    // This should also produce an `Update` message sent from the Server.
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: file_path_str.clone(),
                cursor_position: None,
                scroll_position: None,
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Plain(CodeMirror {
                        doc: "\n".to_string(),
                        doc_blocks: vec![CodeMirrorDocBlock {
                            from: 0,
                            to: 1,
                            indent: String::new(),
                            delimiter: "#".to_string(),
                            contents: "<p>testing".to_string()
                        }],
                    }),
                    version: 0.0,
                }),
            })
        }
    );
    // The Client's response, though a result for the `Update` sent by the
    // Server, will still be echoed back to the IDE.
    acknowledge_from_client(
        &mut ws_client,
        &ide,
        INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
    )
    .await;

    close_ide(ide, ws_client).await;
    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Send an `Update` message from the IDE.
#[actix_web::test]
async fn test_vscode_ide_websocket7() {
    let (temp_dir, test_dir, ide, mut ws_client) = prep_test!().await;
    open_client(&ide).await;

    // Set the current file, so a subsequent `Update` message can be translated.
    let file_path = test_dir.join("test.py");
    let file_path_str = file_path.to_str().unwrap().to_string();
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(
                fs_url(&ide, &file_path.to_slash().unwrap()),
                None,
            ),
        },
    )
    .await;
    let em = read_ide(&ide).await;
    let (cf, is_text) = cast!(
        em.message,
        EditorMessageContents::CurrentFile,
        file_name,
        is_text
    );
    assert_eq!(path::absolute(Path::new(&cf)).unwrap(), file_path);
    // Since the file doesn't exist, it's classified as binary by default.
    assert_eq!(is_text, Some(false));
    assert_eq!(em.id, INITIAL_CLIENT_MESSAGE_ID);
    acknowledge_from_ide(&ide, &mut ws_client, INITIAL_CLIENT_MESSAGE_ID).await;

    // Send an `Update` message.
    let id = send_ide_update(&ide, &file_path_str, "# more", 0.0).await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: file_path_str.clone(),
                cursor_position: None,
                scroll_position: None,
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Plain(CodeMirror {
                        doc: "\n".to_string(),
                        doc_blocks: vec![CodeMirrorDocBlock {
                            from: 0,
                            to: 1,
                            indent: String::new(),
                            delimiter: "#".to_string(),
                            contents: "<p>more".to_string()
                        }]
                    }),
                    version: 0.0,
                }),
            })
        }
    );
    acknowledge_from_client(&mut ws_client, &ide, id).await;

    // Send a message with an update that produces a diff.
    let id = send_ide_update(
        &ide,
        &file_path_str,
        indoc!(
            "
            # more
            code
            # most"
        ),
        1.0,
    )
    .await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: file_path_str.clone(),
                cursor_position: None,
                scroll_position: None,
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                        doc: vec![StringDiff {
                            from: 1,
                            to: None,
                            insert: "code\n\n".to_string()
                        }],
                        doc_blocks: vec![CodeMirrorDocBlockTransaction::Add(CodeMirrorDocBlock {
                            from: 6,
                            to: 7,
                            indent: String::new(),
                            delimiter: "#".to_string(),
                            contents: "<p>most".to_string(),
                        },),],
                        version: 0.0,
                    }),
                    version: 1.0,
                }),
            })
        }
    );
    acknowledge_from_client(&mut ws_client, &ide, id).await;

    close_ide(ide, ws_client).await;
    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Verify that source from the IDE which can't be translated produces one error
/// for the Client and leaves it on the last source which could be: the next
/// update which translates is a diff against that source, and an edit from the
/// Client doesn't replace the IDE's newer source.
#[actix_web::test]
async fn test_vscode_ide_websocket13() {
    let (temp_dir, test_dir, ide, mut ws_client) = prep_test!().await;
    open_client(&ide).await;

    // A lexer directive naming an unknown lexer can't be translated. Obscure
    // this, so that this file can be successfully lexed by the CodeChat Editor.
    let untranslatable = concat!("# CodeChat Editor ", "lexer: nope\ncode\n# most");
    let translation_error = "unknown lexer nope".to_string();

    // Set the current file, so subsequent `Update` messages can be translated.
    let file_path = test_dir.join("test.py");
    let file_path_str = file_path.to_str().unwrap().to_string();
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(
                fs_url(&ide, &file_path.to_slash().unwrap()),
                None,
            ),
        },
    )
    .await;
    let em = read_ide(&ide).await;
    cast!(
        em.message,
        EditorMessageContents::CurrentFile,
        file_name,
        is_text
    );
    acknowledge_from_ide(&ide, &mut ws_client, INITIAL_CLIENT_MESSAGE_ID).await;

    // Give the Client its first translation.
    let ide_id = send_ide_update(&ide, &file_path_str, "# more", 0.0).await;
    let em = read_message(&mut ws_client).await;
    cast!(em.message, EditorMessageContents::Update);
    acknowledge_from_client(&mut ws_client, &ide, ide_id).await;

    // The Client, but not the IDE, learns of an update which can't be
    // translated.
    let ide_success = |id| EditorMessage {
        id,
        message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
    };
    let client_error = |id| EditorMessage {
        id,
        message: EditorMessageContents::Result(Err(ResultErrTypes::CannotTranslateSource(
            translation_error.clone(),
        ))),
    };
    let ide_id = send_ide_update(&ide, &file_path_str, untranslatable, 1.0).await;
    assert_eq!(read_ide(&ide).await, ide_success(ide_id));
    assert_eq!(read_message(&mut ws_client).await, client_error(ide_id));

    // The same error isn't reported to the Client again. If it were, then the
    // next read from `ws_client` below would fail, since it would return this
    // error.
    let ide_id = send_ide_update(&ide, &file_path_str, untranslatable, 1.5).await;
    assert_eq!(read_ide(&ide).await, ide_success(ide_id));

    // The next update which translates is a diff against the Client's version.
    let ide_id = send_ide_update(&ide, &file_path_str, "# more\ncode\n# most", 2.0).await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: ide_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: file_path_str.clone(),
                cursor_position: None,
                scroll_position: None,
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                        doc: vec![StringDiff {
                            from: 1,
                            to: None,
                            insert: "code\n\n".to_string()
                        }],
                        doc_blocks: vec![CodeMirrorDocBlockTransaction::Add(CodeMirrorDocBlock {
                            from: 6,
                            to: 7,
                            indent: String::new(),
                            delimiter: "#".to_string(),
                            contents: "<p>most".to_string(),
                        })],
                        version: 0.0,
                    }),
                    version: 2.0,
                }),
            }),
        }
    );
    acknowledge_from_client(&mut ws_client, &ide, ide_id).await;

    // Fail again, so that the IDE holds source newer than the Client's. Since
    // the last update translated, this reports the error to the Client again.
    let ide_id = send_ide_update(&ide, &file_path_str, untranslatable, 3.0).await;
    assert_eq!(read_ide(&ide).await, ide_success(ide_id));
    assert_eq!(read_message(&mut ws_client).await, client_error(ide_id));

    // The Client can still report its cursor position ...
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID + MESSAGE_ID_INCREMENT;
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: file_path_str.clone(),
                cursor_position: None,
                scroll_position: None,
                is_re_translation: false,
                contents: None,
            }),
        },
    )
    .await;
    let em = read_ide(&ide).await;
    assert_eq!(em.id, client_id);
    cast!(em.message, EditorMessageContents::Update);
    acknowledge_from_ide(&ide, &mut ws_client, client_id).await;

    // ... but its edits are rejected. If one reached the IDE, then the next
    // read from the IDE below would fail, since it would return this edit.
    client_id += MESSAGE_ID_INCREMENT;
    send_client_edit(&mut ws_client, client_id, &file_path_str, 4.0).await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Result(Err(ResultErrTypes::IgnoredClientEdit(
                translation_error.clone()
            ))),
        }
    );

    // The Client now holds text which the Server doesn't, so the next update
    // which translates contains the full text.
    let ide_id = send_ide_update(&ide, &file_path_str, "# newest", 5.0).await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: ide_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: file_path_str.clone(),
                cursor_position: None,
                scroll_position: None,
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Plain(CodeMirror {
                        doc: "\n".to_string(),
                        doc_blocks: vec![CodeMirrorDocBlock {
                            from: 0,
                            to: 1,
                            indent: String::new(),
                            delimiter: "#".to_string(),
                            contents: "<p>newest".to_string(),
                        }],
                    }),
                    version: 5.0,
                }),
            }),
        }
    );
    acknowledge_from_client(&mut ws_client, &ide, ide_id).await;

    // With the IDE's source translating again, edits from the Client reach it.
    client_id += MESSAGE_ID_INCREMENT;
    send_client_edit(&mut ws_client, client_id, &file_path_str, 6.0).await;
    let em = read_ide(&ide).await;
    assert_eq!(em.id, client_id);
    cast!(em.message, EditorMessageContents::Update);
    acknowledge_from_ide(&ide, &mut ws_client, client_id).await;

    close_ide(ide, ws_client).await;
    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Send an `Update` message from the Client.
#[actix_web::test]
async fn test_vscode_ide_websocket6() {
    let (temp_dir, test_dir, ide, mut ws_client) = prep_test!().await;
    open_client(&ide).await;

    let file_path = test_dir.join("foo.py").to_string_lossy().to_string();
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: file_path.clone(),
                cursor_position: None,
                scroll_position: None,
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Plain(CodeMirror {
                        doc: "\n".to_string(),
                        doc_blocks: vec![CodeMirrorDocBlock {
                            from: 0,
                            to: 1,
                            indent: String::new(),
                            delimiter: "#".to_string(),
                            contents: "less\n".to_string(),
                        }],
                    }),
                    version: 0.0,
                }),
            }),
        },
    )
    .await;
    assert_eq!(
        read_ide(&ide).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path,
                cursor_position: None,
                scroll_position: None,
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Plain(CodeMirror {
                        doc: "# less\n".to_string(),
                        doc_blocks: vec![],
                    }),
                    version: 0.0,
                }),
            })
        }
    );
    acknowledge_from_ide(&ide, &mut ws_client, INITIAL_CLIENT_MESSAGE_ID).await;

    close_ide(ide, ws_client).await;
    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Send a `CurrentFile` message from the Client, requesting a file that exists
/// on disk, but not in the IDE.
#[actix_web::test]
async fn test_vscode_ide_websocket4() {
    let (temp_dir, test_dir, ide, mut ws_client) = prep_test!().await;
    open_client(&ide).await;

    let file_path_temp = fs::canonicalize(test_dir.join("test.py")).unwrap();
    let file_path = simplified(&file_path_temp);
    let file_path_str = file_path.to_str().unwrap().to_string();
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(
                fs_url(&ide, &file_path.to_slash().unwrap()),
                None,
            ),
        },
    )
    .await;
    assert_eq!(
        read_ide(&ide).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(file_path_str.clone(), Some(true))
        }
    );
    acknowledge_from_ide(&ide, &mut ws_client, INITIAL_CLIENT_MESSAGE_ID).await;

    // The Client should send a GET request for this file.
    let url = fs_url(
        &ide,
        &format!(
            "{}/{}",
            test_dir.to_slash().unwrap(),
            // On Windows, send incorrect case for this file; the server should
            // correct it.
            if cfg!(windows) { "Test.py" } else { "test.py" }
        ),
    );
    let join_handle = thread::spawn(move || {
        assert_eq!(minreq::get(url).send().unwrap().status_code, 200);
    });

    // This should produce a `LoadFile` message.
    let em = read_ide(&ide).await;
    let (msg, is_current) = cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(fs::canonicalize(&msg).unwrap(), file_path_temp);
    assert_eq!(is_current, true);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);

    // Reply to the `LoadFile` message: the IDE doesn't have the file.
    ide.send_result_loadfile(em.id, None).await.unwrap();
    join_handle.join().unwrap();

    // This should also produce an `Update` message sent from the Server.
    //
    // Since the version is randomly generated, copy that from the received
    // message.
    let msg = read_message(&mut ws_client).await;
    assert_eq!(
        msg,
        EditorMessage {
            id: INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: file_path_str.clone(),
                cursor_position: None,
                scroll_position: None,
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Plain(CodeMirror {
                        doc: "\n".to_string(),
                        doc_blocks: vec![CodeMirrorDocBlock {
                            from: 0,
                            to: 1,
                            indent: String::new(),
                            delimiter: "#".to_string(),
                            contents: "<p>test.py".to_string()
                        }],
                    }),
                    version: cast!(&msg.message, EditorMessageContents::Update)
                        .contents
                        .as_ref()
                        .unwrap()
                        .version,
                }),
            })
        }
    );
    acknowledge_from_client(
        &mut ws_client,
        &ide,
        INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
    )
    .await;

    // Simulate a related fetch for a project -- the `toc.md` file.
    let url = fs_url(&ide, &format!("{}/toc.md", test_dir.to_slash().unwrap()));
    let join_handle = thread::spawn(move || {
        assert_eq!(minreq::get(url).send().unwrap().status_code, 200);
    });

    // This should also produce a `LoadFile` message.
    let em = read_ide(&ide).await;
    let (msg, is_current) = cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(
        fs::canonicalize(&msg).unwrap(),
        fs::canonicalize(test_dir.join("toc.md")).unwrap()
    );
    assert_eq!(is_current, false);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + 3.0 * MESSAGE_ID_INCREMENT);

    // Reply to the `LoadFile` message: the IDE doesn't have the file.
    ide.send_result_loadfile(em.id, None).await.unwrap();
    join_handle.join().unwrap();

    // What makes sense here? If the IDE didn't load the file, either the Client
    // shouldn't edit it or the Client should switch to using a filewatcher for
    // edits.
    /***
    // Send an update from the Client, which should produce a diff.
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID + MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: file_path_str.clone(),
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Plain(CodeMirror {
                        doc: "More\n".to_string(),
                        doc_blocks: vec![CodeMirrorDocBlock {
                            from: 5,
                            to: 6,
                            indent: "".to_string(),
                            delimiter: "#".to_string(),
                            contents: "<p>test.py</p>".to_string(),
                        }],
                    }),
                    version: 1.0,
                }),
                cursor_position: None,
                scroll_position: None,
            }),
        },
    )
    .await;
    assert_eq!(
        read_ide(&ide).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID + MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: file_path_str.clone(),
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                        doc: vec![StringDiff {
                            from: 0,
                            to: None,
                            insert: format!("More{}", if cfg!(windows) { "\r\n" } else { "\n" }),
                        }],
                        doc_blocks: vec![],
                        version: 0.0,
                    }),
                    version: 1.0,
                }),
                cursor_position: None,
                scroll_position: None,
            })
        }
    );
    acknowledge_from_ide(
        &ide,
        &mut ws_client,
        INITIAL_CLIENT_MESSAGE_ID + MESSAGE_ID_INCREMENT,
    )
    .await;
    */

    close_ide(ide, ws_client).await;
    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Send a `CurrentFile` message from the Client, requesting a binary file that
/// exists on disk, but not in the IDE.
#[actix_web::test]
async fn test_vscode_ide_websocket4a() {
    let (temp_dir, test_dir, ide, mut ws_client) = prep_test!().await;
    open_client(&ide).await;

    let hw = "helloworld.pdf";
    let file_path_temp = fs::canonicalize(test_dir.join(hw)).unwrap();
    let file_path = simplified(&file_path_temp);
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(
                fs_url(&ide, &file_path.to_slash().unwrap()),
                None,
            ),
        },
    )
    .await;

    assert_eq!(
        read_ide(&ide).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(
                file_path.to_str().unwrap().to_string(),
                // `helloworld.pdf` is a text file! (But perhaps should mark all
                // PDFs as binary, regardless?)
                Some(true)
            )
        }
    );
    acknowledge_from_ide(&ide, &mut ws_client, INITIAL_CLIENT_MESSAGE_ID).await;

    // The Client should send a GET request for this file.
    let url = fs_url(&ide, &format!("{}/{hw}", test_dir.to_slash().unwrap()));
    let pdf_path = test_dir.join(hw);
    let join_handle = thread::spawn(move || {
        // Read the file.
        let response = minreq::get(url).send().unwrap();
        assert_eq!(response.status_code, 200);
        // Since this isn't a project, the response should be just the image.
        let mut helloworld_pdf_data = vec![];
        File::open(pdf_path)
            .unwrap()
            .read_to_end(&mut helloworld_pdf_data)
            .unwrap();
        assert_eq!(response.as_bytes().to_vec(), helloworld_pdf_data);
    });

    // This should produce a `LoadFile` message.
    let em = read_ide(&ide).await;
    let (msg, is_current) = cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(fs::canonicalize(&msg).unwrap(), file_path_temp);
    assert_eq!(is_current, true);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);

    // Reply to the `LoadFile` message: the IDE doesn't have the file.
    ide.send_result_loadfile(em.id, None).await.unwrap();
    join_handle.join().unwrap();

    close_ide(ide, ws_client).await;
    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Send a `CurrentFile` message from the Client, requesting a PDF that exists
/// on disk, but not in the IDE, inside a project.
#[actix_web::test]
async fn test_vscode_ide_websocket4b() {
    let (temp_dir, test_dir, ide, mut ws_client) = prep_test!().await;
    open_client(&ide).await;

    let hw = "helloworld.pdf";
    let file_path_temp = fs::canonicalize(test_dir.join(hw)).unwrap();
    let file_path = simplified(&file_path_temp);
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(
                fs_url(&ide, &file_path.to_slash().unwrap()),
                None,
            ),
        },
    )
    .await;

    assert_eq!(
        read_ide(&ide).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(
                file_path.to_str().unwrap().to_string(),
                // `helloworld.pdf` is a text file! (But perhaps should mark all
                // PDFs as binary, regardless?)
                Some(true)
            )
        }
    );
    acknowledge_from_ide(&ide, &mut ws_client, INITIAL_CLIENT_MESSAGE_ID).await;

    // The Client should send a GET request for this file.
    let url = fs_url(&ide, &format!("{}/{hw}", test_dir.to_slash().unwrap()));
    let url_thread = url.clone();
    let join_handle = thread::spawn(move || {
        let response = minreq::get(url_thread).send().unwrap();
        assert_eq!(response.status_code, 200);
        // This is a project; the response should be a Client Simple Viewer.
        assert_contains!(
            response.as_str().unwrap(),
            r#"<iframe src="/static/pdfjs-main.html?"#
        );
    });

    // This should produce a `LoadFile` message.
    let em = read_ide(&ide).await;
    let (msg, is_current) = cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(fs::canonicalize(&msg).unwrap(), file_path_temp);
    assert_eq!(is_current, true);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);

    // Reply to the `LoadFile` message: the IDE doesn't have the file.
    ide.send_result_loadfile(em.id, None).await.unwrap();
    join_handle.join().unwrap();

    // Now, request the PDF as a raw file, as the Simple Viewer does.
    let pdf_path = test_dir.join(hw);
    let join_handle = thread::spawn(move || {
        let response = minreq::get(format!("{url}?raw")).send().unwrap();
        assert_eq!(response.status_code, 200);
        let mut helloworld_pdf_data = vec![];
        File::open(pdf_path)
            .unwrap()
            .read_to_end(&mut helloworld_pdf_data)
            .unwrap();
        assert_eq!(response.as_bytes(), helloworld_pdf_data);
    });

    // This, too, produces a `LoadFile` message, though not for the file to
    // edit.
    let em = read_ide(&ide).await;
    let (msg, is_current) = cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(fs::canonicalize(&msg).unwrap(), file_path_temp);
    assert_eq!(is_current, false);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT);
    ide.send_result_loadfile(em.id, None).await.unwrap();
    join_handle.join().unwrap();

    close_ide(ide, ws_client).await;
    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Close the IDE as `close_ide` does, but with unsaved edits in the Client,
/// which the real Client saves before it replies to the `RequestClose`.
#[actix_web::test]
async fn test_vscode_ide_websocket5() {
    let (temp_dir, test_dir, ide, mut ws_client) = prep_test!().await;
    open_client(&ide).await;

    let file_path = test_dir.join("foo.py").to_string_lossy().to_string();
    // As in `close_ide`, this owns the websocket, so that it's dropped once
    // closed.
    let client = async move {
        let em = read_message(&mut ws_client).await;
        assert_eq!(em.message, EditorMessageContents::RequestClose);
        send_client_edit(&mut ws_client, INITIAL_CLIENT_MESSAGE_ID, &file_path, 1.0).await;
        assert_eq!(
            read_message(&mut ws_client).await,
            EditorMessage {
                id: INITIAL_CLIENT_MESSAGE_ID,
                message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
            }
        );
        send_message(
            &mut ws_client,
            &EditorMessage {
                id: em.id,
                message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
            },
        )
        .await;
        close_websocket(&mut ws_client).await;
    };
    // Once it sends the `RequestClose`, `stop_server` refuses to send new
    // messages, but the IDE can still answer the save.
    let message_loop = async {
        let em = read_ide(&ide).await;
        assert_eq!(em.id, INITIAL_CLIENT_MESSAGE_ID);
        cast!(em.message, EditorMessageContents::Update);
        ide.send_result(em.id, None).await.unwrap();
        assert_eq!(read_ide(&ide).await.message, EditorMessageContents::Closed);
    };
    let (stop_result, (), ()) = join!(ide.stop_server(), client, message_loop);
    stop_result.unwrap();
    drop(ide);

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Verify that `wait_request_close` reports a timeout when no Client replies,
/// even though nothing calls `get_message`.
#[actix_web::test]
async fn test_wait_request_close_timeout() {
    configure_testing_logger();
    let temp_dir = TempDir::new().unwrap();
    let ide = start_ide(&temp_dir);
    open_client(&ide).await;

    // Don't connect a Client websocket, so the `RequestClose` goes unanswered.
    assert!(ide.stop_server().await.is_err());
    drop(ide);

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Close the IDE while the Client doesn't answer: `stop_server` reports the
/// timeout, then closes the Client's websocket, rather than leaving the Server
/// to wait on it until Actix's 30 s shutdown timeout.
#[actix_web::test]
async fn test_vscode_ide_websocket9() {
    let (temp_dir, _, ide, mut ws_client) = prep_test!().await;
    open_client(&ide).await;

    // This owns the websocket, so that it's dropped once the Server closes it;
    // the Server's half of the connection otherwise waits for it.
    let client = async move {
        let em = read_message(&mut ws_client).await;
        assert_eq!(em.message, EditorMessageContents::RequestClose);
        // On a slow machine, the Server's periodic ping may precede its Close
        // frame. Leaving the ping unanswered is harmless, since the Server
        // closes the connection before its next ping would check for a pong.
        loop {
            match ws_client.next().await {
                Some(Ok(Message::Close(None))) => break,
                Some(Ok(Message::Ping(_))) => {}
                msg => panic!("Unexpected message {msg:?}"),
            }
        }
    };
    let (stop_result, ()) = timeout(Duration::from_secs(15), async {
        join!(ide.stop_server(), client)
    })
    .await
    .expect("Stopping the Server stalled.");
    assert!(stop_result.is_err());
    drop(ide);

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Verify that the Server re-translates the current file when a change to
/// another file on disk outdates it. The current file cross-references an id
/// which no file defines until the test rewrites the TOC on disk to define it.
/// The project's watcher reports this change, so its consumer re-translates the
/// TOC, outdating the current file.
#[actix_web::test]
async fn test_vscode_ide_websocket10() {
    let (temp_dir, test_dir, ide, mut ws_client) = prep_test!().await;
    open_client(&ide).await;

    // Load the current file, following the protocol in
    // `test_vscode_ide_websocket4`.
    let file_path_temp = fs::canonicalize(test_dir.join("test.py")).unwrap();
    let file_path = simplified(&file_path_temp);
    let file_path_str = file_path.to_str().unwrap().to_string();
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(
                fs_url(&ide, &file_path.to_slash().unwrap()),
                None,
            ),
        },
    )
    .await;
    assert_eq!(
        read_ide(&ide).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(file_path_str.clone(), Some(true))
        }
    );
    acknowledge_from_ide(&ide, &mut ws_client, INITIAL_CLIENT_MESSAGE_ID).await;

    // Fetch the current file, which the IDE doesn't have, so the Server reads
    // it from disk.
    let url = fs_url(&ide, &format!("{}/test.py", test_dir.to_slash().unwrap()));
    let join_handle = thread::spawn(move || {
        assert_eq!(minreq::get(url).send().unwrap().status_code, 200);
    });
    let em = read_ide(&ide).await;
    cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);
    ide.send_result_loadfile(em.id, None).await.unwrap();
    join_handle.join().unwrap();

    // No file defines `foo` yet, so the cross-reference can't be resolved.
    // Lacking a version from the IDE, the Server keeps its initial version.
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: file_path_str.clone(),
                cursor_position: None,
                scroll_position: None,
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Plain(CodeMirror {
                        doc: "\n".to_string(),
                        doc_blocks: vec![CodeMirrorDocBlock {
                            from: 0,
                            to: 1,
                            indent: String::new(),
                            delimiter: "#".to_string(),
                            contents: r#"<p>See <xref contenteditable=false data-content ref=foo><span class=cc-error>id "foo" not found</span></xref>."#.to_string(),
                        }],
                    }),
                    version: 0.0,
                }),
            }),
        }
    );
    acknowledge_from_client(
        &mut ws_client,
        &ide,
        INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
    )
    .await;

    // Define `foo` by rewriting the TOC on disk. After its debounce (2 s,
    // checked every 0.5 s, so within `read_message`'s timeout), the watcher
    // reports this change, so the consumer re-translates the TOC.
    //
    // The consumer's initial scan of the project may reach the TOC on either
    // side of this write; either way, only one commit defines `foo`, outdating
    // the current file once. A scan before the write finds no ids in the TOC. A
    // scan after it commits the new TOC, which makes the watcher's report a
    // no-op: the TOC's metadata then matches the cache's, so the consumer skips
    // it.
    fs::write(test_dir.join("toc.md"), "<h1 id=\"foo\">Foo</h1>\n").unwrap();

    // Translating the TOC outdates the current file, which the Server
    // re-translates, sending the Client the resolved cross-reference. The
    // source is unchanged, so the version is too.
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_MESSAGE_ID + 3.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: file_path_str.clone(),
                cursor_position: None,
                scroll_position: None,
                is_re_translation: true,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                        doc: vec![],
                        doc_blocks: vec![CodeMirrorDocBlockTransaction::Update(
                            CodeMirrorDocBlockUpdate {
                                from: 0,
                                from_new: None,
                                to: None,
                                indent: None,
                                delimiter: None,
                                contents: vec![StringDiff {
                                    from: 0,
                                    to: Some(110),
                                    insert: "<p>See <xref contenteditable=false data-content ref=foo><a href=toc.md#foo>Foo</a></xref>.".to_string(),
                                }],
                            }
                        )],
                        version: 0.0,
                    }),
                    version: 0.0,
                }),
            }),
        }
    );
    acknowledge_from_client(
        &mut ws_client,
        &ide,
        INITIAL_MESSAGE_ID + 3.0 * MESSAGE_ID_INCREMENT,
    )
    .await;

    close_ide(ide, ws_client).await;
    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Verify that the Server refreshes the TOC in the Client's sidebar when its
/// project's cache reports the TOC outdated -- the TOC cross-references a
/// heading in the current file, which the IDE then renames -- or changed on
/// disk.
#[actix_web::test]
async fn test_vscode_ide_websocket11() {
    let (temp_dir, test_dir, ide, mut ws_client) = prep_test!().await;
    open_client(&ide).await;

    // Load the current file, following the protocol in
    // `test_vscode_ide_websocket10`.
    let file_path_temp = fs::canonicalize(test_dir.join("test.py")).unwrap();
    let file_path = simplified(&file_path_temp);
    let file_path_str = file_path.to_str().unwrap().to_string();
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(
                fs_url(&ide, &file_path.to_slash().unwrap()),
                None,
            ),
        },
    )
    .await;
    assert_eq!(
        read_ide(&ide).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(file_path_str.clone(), Some(true))
        }
    );
    acknowledge_from_ide(&ide, &mut ws_client, INITIAL_CLIENT_MESSAGE_ID).await;
    let url = fs_url(&ide, &format!("{}/test.py", test_dir.to_slash().unwrap()));
    let join_handle = thread::spawn(move || {
        assert_eq!(minreq::get(url).send().unwrap().status_code, 200);
    });
    let em = read_ide(&ide).await;
    cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);
    ide.send_result_loadfile(em.id, None).await.unwrap();
    join_handle.join().unwrap();
    let em = read_message(&mut ws_client).await;
    cast!(em.message, EditorMessageContents::Update);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT);
    acknowledge_from_client(
        &mut ws_client,
        &ide,
        INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
    )
    .await;

    // The sidebar's TOC shows the heading's text.
    let toc_page = fetch_sidebar_toc(
        &ide,
        &test_dir,
        INITIAL_MESSAGE_ID + 3.0 * MESSAGE_ID_INCREMENT,
    )
    .await;
    assert_contains!(toc_page, "<a href=test.py#foo>Foo</a>");

    // Rename the heading in the IDE. The Client receives the edit...
    let id = send_ide_update(&ide, &file_path_str, "# <h1 id=\"foo\">Bar</h1>\n", 1.0).await;
    let em = read_message(&mut ws_client).await;
    cast!(em.message, EditorMessageContents::Update);
    assert_eq!(em.id, id);
    acknowledge_from_client(&mut ws_client, &ide, id).await;

    // ...then, since the edit outdated the TOC, the TOC's new rendering.
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_MESSAGE_ID + 4.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::UpdateToc(
                "<ul><li><xref contenteditable=false data-content ref=foo><a href=test.py#foo>Bar</a></xref></ul>"
                    .to_string()
            ),
        }
    );
    acknowledge_from_client(
        &mut ws_client,
        &ide,
        INITIAL_MESSAGE_ID + 4.0 * MESSAGE_ID_INCREMENT,
    )
    .await;

    // Change the TOC on disk. Once the cache's watcher reports this, the Server
    // re-loads the TOC, asking the IDE for it first...
    fs::write(
        test_dir.join("toc.md"),
        "* <xref ref=\"foo\"></xref>\n* More\n",
    )
    .unwrap();
    let em = read_ide(&ide).await;
    let (path, is_current) = cast!(
        em.message,
        EditorMessageContents::LoadFile,
        path,
        is_current
    );
    assert_eq!(path.file_name().unwrap(), "toc.md");
    assert!(!is_current);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + 5.0 * MESSAGE_ID_INCREMENT);
    ide.send_result_loadfile(em.id, None).await.unwrap();
    // ...then, since the IDE doesn't have it, from disk.
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_MESSAGE_ID + 6.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::UpdateToc(
                "<ul><li><xref contenteditable=false data-content ref=foo><a href=test.py#foo>Bar</a></xref><li>More</ul>"
                    .to_string()
            ),
        }
    );
    acknowledge_from_client(
        &mut ws_client,
        &ide,
        INITIAL_MESSAGE_ID + 6.0 * MESSAGE_ID_INCREMENT,
    )
    .await;

    close_ide(ide, ws_client).await;
    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Verify that editing the TOC, from either the IDE or the Client, refreshes
/// the TOC in the Client's sidebar, unless the edit leaves its rendering
/// unchanged.
#[actix_web::test]
async fn test_vscode_ide_websocket12() {
    let (temp_dir, test_dir, ide, mut ws_client) = prep_test!().await;
    open_client(&ide).await;

    // Make the TOC the current file, following the protocol in
    // `test_vscode_ide_websocket10`.
    let file_path_temp = fs::canonicalize(test_dir.join("toc.md")).unwrap();
    let file_path = simplified(&file_path_temp);
    let file_path_str = file_path.to_str().unwrap().to_string();
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(
                fs_url(&ide, &file_path.to_slash().unwrap()),
                None,
            ),
        },
    )
    .await;
    assert_eq!(
        read_ide(&ide).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(file_path_str.clone(), Some(true))
        }
    );
    acknowledge_from_ide(&ide, &mut ws_client, INITIAL_CLIENT_MESSAGE_ID).await;
    let url = fs_url(&ide, &format!("{}/toc.md", test_dir.to_slash().unwrap()));
    let join_handle = thread::spawn(move || {
        assert_eq!(minreq::get(url).send().unwrap().status_code, 200);
    });
    let em = read_ide(&ide).await;
    let (_path, is_current) = cast!(
        em.message,
        EditorMessageContents::LoadFile,
        path,
        is_current
    );
    assert!(is_current);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);
    ide.send_result_loadfile(em.id, None).await.unwrap();
    join_handle.join().unwrap();
    let em = read_message(&mut ws_client).await;
    cast!(em.message, EditorMessageContents::Update);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT);
    acknowledge_from_client(
        &mut ws_client,
        &ide,
        INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
    )
    .await;
    let toc_page = fetch_sidebar_toc(
        &ide,
        &test_dir,
        INITIAL_MESSAGE_ID + 3.0 * MESSAGE_ID_INCREMENT,
    )
    .await;
    assert_contains!(toc_page, "<h1>Contents</h1>");

    // Edit the TOC in the IDE. The Client receives the edit, then the sidebar's
    // new rendering of it.
    let id = send_ide_update(&ide, &file_path_str, "# Contents\n\nMore\n", 1.0).await;
    let em = read_message(&mut ws_client).await;
    cast!(em.message, EditorMessageContents::Update);
    assert_eq!(em.id, id);
    acknowledge_from_client(&mut ws_client, &ide, id).await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_MESSAGE_ID + 4.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::UpdateToc("<h1>Contents</h1><p>More".to_string()),
        }
    );
    acknowledge_from_client(
        &mut ws_client,
        &ide,
        INITIAL_MESSAGE_ID + 4.0 * MESSAGE_ID_INCREMENT,
    )
    .await;

    // An edit which doesn't change the TOC's rendering doesn't refresh the
    // sidebar; otherwise, an `UpdateToc` would precede the one checked below.
    let id = send_ide_update(&ide, &file_path_str, "# Contents\n\nMore\n\n", 2.0).await;
    let em = read_message(&mut ws_client).await;
    cast!(em.message, EditorMessageContents::Update);
    assert_eq!(em.id, id);
    acknowledge_from_client(&mut ws_client, &ide, id).await;

    // Edit the TOC in the Client. The sidebar receives the new rendering, while
    // the IDE receives the edit.
    let client_id = INITIAL_CLIENT_MESSAGE_ID + MESSAGE_ID_INCREMENT;
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: file_path_str.clone(),
                cursor_position: None,
                scroll_position: None,
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "markdown".to_string(),
                    },
                    source: CodeMirrorDiffable::Plain(CodeMirror {
                        doc: "<h1>Contents</h1><p>More and more</p>".to_string(),
                        doc_blocks: vec![],
                    }),
                    version: 3.0,
                }),
            }),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_MESSAGE_ID + 5.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::UpdateToc(
                "<h1>Contents</h1><p>More and more".to_string()
            ),
        }
    );
    let em = read_ide(&ide).await;
    cast!(em.message, EditorMessageContents::Update);
    assert_eq!(em.id, client_id);
    acknowledge_from_ide(&ide, &mut ws_client, client_id).await;
    acknowledge_from_client(
        &mut ws_client,
        &ide,
        INITIAL_MESSAGE_ID + 5.0 * MESSAGE_ID_INCREMENT,
    )
    .await;

    close_ide(ide, ws_client).await;
    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

#[test]
fn test_find_eoltypes() {
    assert_eq!(
        find_eol_type(""),
        if cfg!(windows) {
            EolType::Crlf
        } else {
            EolType::Lf
        }
    );
    assert_eq!(find_eol_type("Testing\nOne, two, three"), EolType::Lf);
    assert_eq!(find_eol_type("Testing\r\nOne, two, three"), EolType::Crlf);
}
