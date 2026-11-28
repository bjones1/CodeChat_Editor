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
//! `test.rs` -- Unit tests for the vscode interface
//! ================================================
// Imports
// -------
use std::{
    env,
    fs::{self, File},
    io::Read,
    net::SocketAddr,
    path::{self, Path, PathBuf},
    sync::LazyLock,
    thread,
    time::Duration,
};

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
    net::TcpStream,
    time::{sleep, timeout},
};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{http::StatusCode, protocol::Message},
};

use crate::webserver::{
    EditorMessage, EditorMessageContents, INITIAL_CLIENT_MESSAGE_ID, INITIAL_IDE_MESSAGE_ID,
    INITIAL_MESSAGE_ID, IdeType, MESSAGE_ID_INCREMENT, RESERVED_MESSAGE_ID, ResultErrTypes,
};
use crate::{
    ide::{CodeChatEditorServer, vscode::VscodeRoutes},
    translation::{EolType, find_eol_type},
    webserver::{init_server, setup_server, test_root_path},
};
use crate::{
    processing::{
        CodeChatForWeb, CodeMirror, CodeMirrorDiff, CodeMirrorDiffable, CodeMirrorDocBlock,
        CodeMirrorDocBlockTransaction, CodeMirrorDocBlockUpdate, SourceFileMetadata, StringDiff,
    },
    webserver::{ResultOkTypes, UpdateMessageContents, drop_leading_slash},
};
use test_utils::{
    cast,
    test_utils::{check_logger_errors, configure_testing_logger, prep_test_dir_impl},
};

// Globals
// -------
//
// Start a webserver shared by all tests in this process; this is the port it
// listens on. Bind to an OS-assigned port, so these tests don't collide with
// anything else holding a fixed port (a running CodeChat Editor, or another
// test process under `cargo nextest`). The port is bound before this returns,
// so the OS queues connections until the server begins accepting them; tests
// needn't wait for it to start.
static IP_PORT: LazyLock<u16> = LazyLock::new(|| {
    init_server(&test_root_path(), log::LevelFilter::Debug).unwrap();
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

async fn connect_async_server(prefix: &str, connection_id: &str) -> WebSocketStreamTcp {
    connect_async(format!(
        "ws://127.0.0.1:{}{prefix}/{connection_id}",
        *IP_PORT
    ))
    .await
    .expect("Failed to connect")
    .0
}

async fn connect_async_ide(connection_id: &str) -> WebSocketStreamTcp {
    connect_async_server("/vsc/ws-ide", connection_id).await
}

async fn connect_async_client(connection_id: &str) -> WebSocketStreamTcp {
    connect_async_server("/vsc/ws-client", connection_id).await
}

/// Open the Client in the VSCode browser. (Although, for testing, the Client
/// isn't opened at all.)
///
/// Message ids at function end: IDE - 4, Server - 3, Client - 2.
async fn open_client<S: AsyncRead + AsyncWrite + Unpin>(ws_ide: &mut WebSocketStream<S>) {
    // 1. Send the `Opened` message.
    //
    // Message ids: IDE - 1->4, Server - 0, Client - 2.
    send_message(
        ws_ide,
        &EditorMessage {
            id: 1.0,
            message: EditorMessageContents::Opened(IdeType::VSCode(true)),
        },
    )
    .await;

    // Get the response. It should be success.
    assert_eq!(
        read_message(ws_ide).await,
        EditorMessage {
            id: 1.0,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        }
    );

    // 2. Next, wait for the next message -- the HTML.
    //
    // Message ids: IDE - 4, Server - 0->3, Client - 2.
    let em = read_message(ws_ide).await;
    assert_starts_with!(
        cast!(&em.message, EditorMessageContents::ClientHtml),
        "<!DOCTYPE html>"
    );
    assert_eq!(em.id, 0.0);

    // Send a success response to this message.
    send_message(
        ws_ide,
        &EditorMessage {
            id: 0.0,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
}

/// Perform all the setup for testing the Server via IDE and Client websockets.
/// This should be invoked by the `prep_test!` macro; otherwise, test files
/// won't be found.
async fn prep_test_core(
    connection_id: &str,
    test_full_name: &str,
) -> (TempDir, PathBuf, WebSocketStreamTcp, WebSocketStreamTcp) {
    configure_testing_logger();
    let (temp_dir, test_dir) = prep_test_dir_impl(test_full_name);

    // Connect to the VSCode IDE websocket.
    let ws_ide = connect_async_ide(connection_id).await;
    let ws_client = connect_async_client(connection_id).await;

    (temp_dir, test_dir, ws_ide, ws_client)
}

/// This calls `prep_test_core` with the current function name. It must be a
/// macro, so that it's called with the test function's name; calling it inside
/// `prep_test_core` would give the wrong name.
macro_rules! prep_test {
    ($connection_id: ident) => {{
        use test_utils::function_name;
        prep_test_core($connection_id, function_name!())
    }};
}

// Tests
// -----
/// Test incorrect inputs: two connections with the same ID, sending the wrong
/// first message.
#[actix_web::test]
async fn test_vscode_ide_websocket1() {
    let connection_id = "test-connection-id1";
    let (_, _, mut ws_ide, _) = prep_test!(connection_id).await;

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
    let result = cast!(em.message, EditorMessageContents::Result);

    matches!(cast!(&result, Err), ResultErrTypes::ClientIllegalMessage);

    // Next, expect the websocket to be closed.
    let err = &ws_ide.next().await.unwrap().unwrap();
    assert_eq!(*err, Message::Close(None));

    check_logger_errors(0);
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

    let connection_id = "test-connection-id2";
    let (_, _, mut ws_ide, _) = prep_test!(connection_id).await;

    // Send the `Opened` message.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
            message: EditorMessageContents::Opened(IdeType::VSCode(false)),
        },
    )
    .await;

    // Get the response. It should be success.
    let em = read_message(&mut ws_ide).await;
    assert_eq!(
        cast!(em.message, EditorMessageContents::Result),
        Ok(ResultOkTypes::Void)
    );

    check_logger_errors(0);
}

/// Fetch a non-existent file and verify the response returns an error.
#[actix_web::test]
async fn test_vscode_ide_websocket3() {
    let connection_id = "test-connection-id3";
    let (temp_dir, test_dir, mut ws_ide, _) = prep_test!(connection_id).await;
    open_client(&mut ws_ide).await;

    let file_path = test_dir.join("none.py");
    let file_path_str = drop_leading_slash(&file_path.to_slash().unwrap()).to_string();

    // Since we expect a 404 error, wait some to ensure the 404 results from not
    // finding the requested file, instead of the web server not being fully
    // ready.
    sleep(Duration::from_millis(500)).await;

    // Do this is a thread, since the request generates a message that requires
    // a response in order to complete.
    let file_path_str_thread = file_path_str.clone();
    let join_handle = thread::spawn(move || {
        assert_eq!(
            minreq::get(format!(
                "http://localhost:{}/vsc/fs/{connection_id}/{file_path_str_thread}",
                *IP_PORT,
            ))
            .send()
            .unwrap()
            .status_code,
            404
        );
    });

    // The HTTP request produces a `LoadFile` message.
    //
    // Message ids: IDE - 0, Server - 1->2, Client - 0.
    let em = read_message(&mut ws_ide).await;
    let (msg, is_current) = cast!(em.message, EditorMessageContents::LoadFile, a, b);
    // Compare these as strings -- we want to ensure the path separator is
    // correct for the current platform.
    assert_eq!(file_path.to_string_lossy(), msg.to_string_lossy());
    assert_eq!(is_current, false);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);

    // Reply to the `LoadFile` message -- the file isn't present.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::LoadFile(None))),
        },
    )
    .await;

    // This should cause the HTTP request to complete by receiving the response
    // (file not found).
    join_handle.join().unwrap();

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Fetch a file that exists, but using backslashes. This should still fail,
/// even on Windows.
#[actix_web::test]
async fn test_vscode_ide_websocket3a() {
    let connection_id = "test-connection-id3a";
    let (temp_dir, test_dir, mut ws_ide, _) = prep_test!(connection_id).await;
    open_client(&mut ws_ide).await;

    let file_path = test_dir.join("test.py");
    // Force the path separator to be Window-style for this test, even on
    // non-Windows platforms.
    let file_path_str = file_path.to_str().unwrap().to_string().replace('/', "\\");

    // Since we expect a 404 error, wait some to ensure the 404 results from not
    // finding the requested file, instead of the web server not being fully
    // ready.
    sleep(Duration::from_millis(500)).await;

    // Do this is a thread, since the request generates a message that requires
    // a response in order to complete.
    let file_path_str_thread = file_path_str.clone();
    let join_handle = thread::spawn(move || {
        assert_eq!(
            minreq::get(format!(
                "http://localhost:{}/vsc/fs/{connection_id}/{file_path_str_thread}",
                *IP_PORT,
            ))
            .send()
            .unwrap()
            .status_code,
            404
        );
    });

    // The HTTP request produces a `LoadFile` message.
    //
    // Message ids: IDE - 0, Server - 0->2, Client - 0.
    let em = read_message(&mut ws_ide).await;
    cast!(em.message, EditorMessageContents::LoadFile, a, b);
    // Skip comparing the file names, due to the backslash encoding.
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);

    // Reply to the `LoadFile` message -- the file isn't present.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::LoadFile(None))),
        },
    )
    .await;

    // This should cause the HTTP request to complete by receiving the response
    // (file not found).
    join_handle.join().unwrap();

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Send a `CurrentFile` message with a file to edit that exists only in the
/// IDE.
#[actix_web::test]
async fn test_vscode_ide_websocket8() {
    let connection_id = "test-connection-id8";
    let (temp_dir, test_dir, mut ws_ide, mut ws_client) = prep_test!(connection_id).await;
    open_client(&mut ws_ide).await;

    // Message ids: IDE - 0->1, Server - 0, Client - 0.
    let file_path = test_dir.join("only-in-ide.py");
    let file_path_str = file_path.to_str().unwrap().to_string();
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(file_path_str.clone(), None),
        },
    )
    .await;

    // This should be passed to the Client.
    let em = read_message(&mut ws_client).await;
    assert_eq!(em.id, INITIAL_IDE_MESSAGE_ID);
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

    // The Client should send a response.
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;

    // The IDE should receive it.
    assert_eq!(
        read_message(&mut ws_ide).await,
        EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );

    // The Client should send a GET request for this file.
    let file_path_thread = file_path.clone();
    let join_handle = thread::spawn(move || {
        assert_eq!(
            minreq::get(format!(
                "http://localhost:{}/vsc/fs/{connection_id}/{}",
                *IP_PORT,
                drop_leading_slash(&file_path_thread.to_slash().unwrap())
            ))
            .send()
            .unwrap()
            .status_code,
            200
        );
    });

    // This should produce a `LoadFile` message.
    //
    // Message ids: IDE - 1, Server - 1->2, Client - 0.
    let em = read_message(&mut ws_ide).await;
    let (msg, is_current) = cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(
        path::absolute(Path::new(&msg)).unwrap(),
        path::absolute(&file_path).unwrap()
    );
    assert_eq!(is_current, true);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);

    // Reply to the `LoadFile` message with the file's contents.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::LoadFile(Some((
                "# testing".to_string(),
                0.0,
            ))))),
        },
    )
    .await;
    join_handle.join().unwrap();

    // This should also produce an `Update` message sent from the Server.
    //
    // Message ids: IDE - 1, Server - 2->3, Client - 0.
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
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;

    // The message, though a result for the `Update` sent by the Server, will
    // still be echoed back to the IDE.
    assert_eq!(
        read_message(&mut ws_ide).await,
        EditorMessage {
            id: INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Send an `Update` message from the IDE.
#[actix_web::test]
async fn test_vscode_ide_websocket7() {
    let connection_id = "test-connection-id7";
    let (temp_dir, test_dir, mut ws_ide, mut ws_client) = prep_test!(connection_id).await;
    open_client(&mut ws_ide).await;

    // Set the current file, so a subsequent `Update` message can be translated.
    //
    // Message ids: IDE - 0, Server - 1, Client - 0->1.
    let file_path = test_dir.join("test.py");
    let file_path_str = file_path.to_str().unwrap().to_string();
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(
                format!(
                    "http://localhost:{}/vsc/fs/{connection_id}/{}",
                    *IP_PORT,
                    file_path.to_slash().unwrap(),
                ),
                None,
            ),
        },
    )
    .await;
    let em = read_message(&mut ws_ide).await;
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

    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );

    // Send an `Update` message.
    //
    // Message ids: IDE - 0->1, Server - 1, Client - 1.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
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
                        doc: "# more".to_string(),
                        doc_blocks: vec![],
                    }),
                    version: 0.0,
                }),
            }),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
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
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_ide).await,
        EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );

    // Send a message with an update that produces a diff.
    //
    // Message ids: IDE - 1->2, Server - 1, Client - 1.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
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
                        doc: indoc!(
                            "
                            # more
                            code
                            # most"
                        )
                        .to_string(),
                        doc_blocks: vec![],
                    }),
                    version: 1.0,
                }),
            }),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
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
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_ide).await,
        EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Send an `Update` message from the IDE containing the given source code.
async fn send_ide_update<S: AsyncRead + AsyncWrite + Unpin>(
    // The websocket to send this on.
    ws_ide: &mut WebSocketStream<S>,
    // The id of this message.
    id: f64,
    // The file this message updates.
    file_path: &str,
    // The source code.
    doc: &str,
    // The version of this source code.
    version: f64,
) {
    send_message(
        ws_ide,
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
                        doc: doc.to_string(),
                        doc_blocks: vec![],
                    }),
                    version,
                }),
            }),
        },
    )
    .await;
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

/// Send a success response on one websocket, then check that the Server
/// forwards it to the other.
async fn send_and_check_result<S: AsyncRead + AsyncWrite + Unpin>(
    // The websocket which sends the response.
    ws_from: &mut WebSocketStream<S>,
    // The websocket which receives the response.
    ws_to: &mut WebSocketStream<S>,
    // The id of the message this responds to.
    id: f64,
) {
    let result = EditorMessage {
        id,
        message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
    };
    send_message(ws_from, &result).await;
    assert_eq!(read_message(ws_to).await, result);
}

/// Verify that source from the IDE which can't be translated produces one error
/// for the Client and leaves it on the last source which could be: the next
/// update which translates is a diff against that source, and an edit from the
/// Client doesn't replace the IDE's newer source.
#[actix_web::test]
async fn test_vscode_ide_websocket13() {
    let connection_id = "test-connection-id13";
    let (temp_dir, test_dir, mut ws_ide, mut ws_client) = prep_test!(connection_id).await;
    open_client(&mut ws_ide).await;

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
                format!(
                    "http://localhost:{}/vsc/fs/{connection_id}/{}",
                    *IP_PORT,
                    file_path.to_slash().unwrap(),
                ),
                None,
            ),
        },
    )
    .await;
    let em = read_message(&mut ws_ide).await;
    cast!(
        em.message,
        EditorMessageContents::CurrentFile,
        file_name,
        is_text
    );
    send_and_check_result(&mut ws_ide, &mut ws_client, INITIAL_CLIENT_MESSAGE_ID).await;

    // Give the Client its first translation.
    let mut ide_id = INITIAL_IDE_MESSAGE_ID;
    send_ide_update(&mut ws_ide, ide_id, &file_path_str, "# more", 0.0).await;
    let em = read_message(&mut ws_client).await;
    cast!(em.message, EditorMessageContents::Update);
    send_and_check_result(&mut ws_client, &mut ws_ide, ide_id).await;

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
    ide_id += MESSAGE_ID_INCREMENT;
    send_ide_update(&mut ws_ide, ide_id, &file_path_str, untranslatable, 1.0).await;
    assert_eq!(read_message(&mut ws_ide).await, ide_success(ide_id));
    assert_eq!(read_message(&mut ws_client).await, client_error(ide_id));

    // The same error isn't reported to the Client again. If it were, then the
    // next read from `ws_client` below would fail, since it would return this
    // error.
    ide_id += MESSAGE_ID_INCREMENT;
    send_ide_update(&mut ws_ide, ide_id, &file_path_str, untranslatable, 1.5).await;
    assert_eq!(read_message(&mut ws_ide).await, ide_success(ide_id));

    // The next update which translates is a diff against the Client's version.
    ide_id += MESSAGE_ID_INCREMENT;
    send_ide_update(
        &mut ws_ide,
        ide_id,
        &file_path_str,
        "# more\ncode\n# most",
        2.0,
    )
    .await;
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
    send_and_check_result(&mut ws_client, &mut ws_ide, ide_id).await;

    // Fail again, so that the IDE holds source newer than the Client's. Since
    // the last update translated, this reports the error to the Client again.
    ide_id += MESSAGE_ID_INCREMENT;
    send_ide_update(&mut ws_ide, ide_id, &file_path_str, untranslatable, 3.0).await;
    assert_eq!(read_message(&mut ws_ide).await, ide_success(ide_id));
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
    let em = read_message(&mut ws_ide).await;
    assert_eq!(em.id, client_id);
    cast!(em.message, EditorMessageContents::Update);
    send_and_check_result(&mut ws_ide, &mut ws_client, client_id).await;

    // ... but its edits are rejected. If one reached the IDE, then the next
    // read from `ws_ide` below would fail, since it would return this edit.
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
    ide_id += MESSAGE_ID_INCREMENT;
    send_ide_update(&mut ws_ide, ide_id, &file_path_str, "# newest", 5.0).await;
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
    send_and_check_result(&mut ws_client, &mut ws_ide, ide_id).await;

    // With the IDE's source translating again, edits from the Client reach it.
    client_id += MESSAGE_ID_INCREMENT;
    send_client_edit(&mut ws_client, client_id, &file_path_str, 6.0).await;
    let em = read_message(&mut ws_ide).await;
    assert_eq!(em.id, client_id);
    cast!(em.message, EditorMessageContents::Update);
    send_and_check_result(&mut ws_ide, &mut ws_client, client_id).await;

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Send an `Update` message from the Client.
#[actix_web::test]
async fn test_vscode_ide_websocket6() {
    let connection_id = "test-connection-id6";
    let (temp_dir, test_dir, mut ws_ide, mut ws_client) = prep_test!(connection_id).await;
    open_client(&mut ws_ide).await;

    // Message ids: IDE - 0, Server - 1, Client - 0->1.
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
        read_message(&mut ws_ide).await,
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
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Send a `CurrentFile` message from the Client, requesting a file that exists
/// on disk, but not in the IDE.
#[actix_web::test]
async fn test_vscode_ide_websocket4() {
    let connection_id = "test-connection-id4";
    let (temp_dir, test_dir, mut ws_ide, mut ws_client) = prep_test!(connection_id).await;
    open_client(&mut ws_ide).await;

    // Message ids: IDE - 0, Server - 1, Client - 0->1.
    let file_path_temp = fs::canonicalize(test_dir.join("test.py")).unwrap();
    let file_path = simplified(&file_path_temp);
    let file_path_str = file_path.to_str().unwrap().to_string();
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(
                format!(
                    "http://localhost:{}/vsc/fs/{connection_id}/{}",
                    *IP_PORT,
                    file_path.to_slash().unwrap()
                ),
                None,
            ),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_ide).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(file_path_str.clone(), Some(true))
        }
    );

    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );

    // The Client should send a GET request for this file.
    let test_dir_thread = test_dir.clone();
    let join_handle = thread::spawn(move || {
        // Get the file itself.
        assert_eq!(
            minreq::get(format!(
                "http://localhost:{}/vsc/fs/{connection_id}/{}/{}",
                *IP_PORT,
                test_dir_thread.to_slash().unwrap(),
                // On Windows, send incorrect case for this file; the server
                // should correct it.
                if cfg!(windows) { "Test.py" } else { "test.py" }
            ))
            .send()
            .unwrap()
            .status_code,
            200
        );
    });

    // This should produce a `LoadFile` message.
    //
    // Message ids: IDE - 0, Server - 1->2, Client - 1.
    let em = read_message(&mut ws_ide).await;
    let (msg, is_current) = cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(fs::canonicalize(&msg).unwrap(), file_path_temp);
    assert_eq!(is_current, true);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);

    // Reply to the `LoadFile` message: the IDE doesn't have the file.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::LoadFile(None))),
        },
    )
    .await;
    join_handle.join().unwrap();

    // This should also produce an `Update` message sent from the Server.
    //
    // Message ids: IDE - 0, Server - 2->3, Client - 0.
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
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_ide).await,
        EditorMessage {
            id: INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        }
    );

    // Simulate a related fetch for a project -- the `toc.md` file.
    let test_dir_thread = test_dir.clone();
    let join_handle = thread::spawn(move || {
        assert_eq!(
            minreq::get(format!(
                "http://localhost:{}/vsc/fs/{connection_id}/{}/toc.md",
                *IP_PORT,
                test_dir_thread.to_slash().unwrap()
            ))
            .send()
            .unwrap()
            .status_code,
            200
        );
    });

    // This should also produce a `LoadFile` message.
    //
    // Message ids: IDE - 0, Server - 3->4, Client - 0.
    let em = read_message(&mut ws_ide).await;
    let (msg, is_current) = cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(
        fs::canonicalize(&msg).unwrap(),
        fs::canonicalize(test_dir.join("toc.md")).unwrap()
    );
    assert_eq!(is_current, false);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + 3.0 * MESSAGE_ID_INCREMENT);

    // Reply to the `LoadFile` message: the IDE doesn't have the file.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_MESSAGE_ID + 3.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::LoadFile(None))),
        },
    )
    .await;
    join_handle.join().unwrap();

    // What makes sense here? If the IDE didn't load the file, either the Client
    // shouldn't edit it or the Client should switch to using a filewatcher for
    // edits.
    /***
    // Send an update from the Client, which should produce a diff.
    //
    // Message ids: IDE - 0, Server - 4, Client - 0->1.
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
        read_message(&mut ws_ide).await,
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
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID + MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID + MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );
    */

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Send a `CurrentFile` message from the Client, requesting a binary file that
/// exists on disk, but not in the IDE.
#[actix_web::test]
async fn test_vscode_ide_websocket4a() {
    let connection_id = "test-connection-id4a";
    let (temp_dir, test_dir, mut ws_ide, mut ws_client) = prep_test!(connection_id).await;
    open_client(&mut ws_ide).await;

    // Message ids: IDE - 0, Server - 1, Client - 0->1.
    let hw = "helloworld.pdf";
    let file_path_temp = fs::canonicalize(test_dir.join(hw)).unwrap();
    let file_path = simplified(&file_path_temp);
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(
                format!(
                    "http://localhost:{}/vsc/fs/{connection_id}/{}",
                    *IP_PORT,
                    file_path.to_slash().unwrap()
                ),
                None,
            ),
        },
    )
    .await;

    assert_eq!(
        read_message(&mut ws_ide).await,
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

    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );

    // The Client should send a GET request for this file.
    let mut test_dir_thread = test_dir.clone();
    let join_handle = thread::spawn(move || {
        // Read the file.
        let response = minreq::get(format!(
            "http://localhost:{}/vsc/fs/{connection_id}/{}/{hw}",
            *IP_PORT,
            test_dir_thread.to_slash().unwrap(),
        ))
        .send()
        .unwrap();
        assert_eq!(response.status_code, 200);
        // Since this isn't a project, the response should be just the image.
        test_dir_thread.push(hw);
        let mut helloworld_pdf_data = vec![];
        File::open(test_dir_thread)
            .unwrap()
            .read_to_end(&mut helloworld_pdf_data)
            .unwrap();
        assert_eq!(response.as_bytes().to_vec(), helloworld_pdf_data);
    });

    // This should produce a `LoadFile` message.
    //
    // Message ids: IDE - 0, Server - 1->2, Client - 1.
    let em = read_message(&mut ws_ide).await;
    let (msg, is_current) = cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(fs::canonicalize(&msg).unwrap(), file_path_temp);
    assert_eq!(is_current, true);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);

    // Reply to the `LoadFile` message: the IDE doesn't have the file.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::LoadFile(None))),
        },
    )
    .await;
    join_handle.join().unwrap();

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Send a `CurrentFile` message from the Client, requesting a PDF that exists
/// on disk, but not in the IDE, inside a project.
#[actix_web::test]
async fn test_vscode_ide_websocket4b() {
    let connection_id = "test-connection-id4b";
    let (temp_dir, test_dir, mut ws_ide, mut ws_client) = prep_test!(connection_id).await;
    open_client(&mut ws_ide).await;

    // Message ids: IDE - 0, Server - 1, Client - 0->1.
    let hw = "helloworld.pdf";
    let file_path_temp = fs::canonicalize(test_dir.join(hw)).unwrap();
    let file_path = simplified(&file_path_temp);
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(
                format!(
                    "http://localhost:{}/vsc/fs/{connection_id}/{}",
                    *IP_PORT,
                    file_path.to_slash().unwrap()
                ),
                None,
            ),
        },
    )
    .await;

    assert_eq!(
        read_message(&mut ws_ide).await,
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

    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );

    // The Client should send a GET request for this file.
    let mut test_dir_thread = test_dir.clone();
    let join_handle = thread::spawn(move || {
        // Read the file.
        let response = minreq::get(format!(
            "http://localhost:{}/vsc/fs/{connection_id}/{}/{hw}",
            *IP_PORT,
            test_dir_thread.to_slash().unwrap(),
        ))
        .send()
        .unwrap();
        assert_eq!(response.status_code, 200);
        // This is a project; the response should be a Client Simple Viewer.
        assert_contains!(
            response.as_str().unwrap(),
            r#"<iframe src="/static/pdfjs-main.html?"#
        );

        // Now, request the PDF as a raw file.
        let response = minreq::get(format!(
            "http://localhost:{}/vsc/fs/{connection_id}/{}/{hw}?raw",
            *IP_PORT,
            test_dir_thread.to_slash().unwrap(),
        ))
        .send()
        .unwrap();
        assert_eq!(response.status_code, 200);
        test_dir_thread.push(hw);
        let mut helloworld_pdf_data = vec![];
        File::open(test_dir_thread)
            .unwrap()
            .read_to_end(&mut helloworld_pdf_data)
            .unwrap();
        assert_eq!(response.as_bytes(), helloworld_pdf_data);
    });

    // This should produce a `LoadFile` message.
    //
    // Message ids: IDE - 0, Server - 1->2, Client - 1.
    let em = read_message(&mut ws_ide).await;
    let (msg, is_current) = cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(fs::canonicalize(&msg).unwrap(), file_path_temp);
    assert_eq!(is_current, true);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);

    // Reply to the `LoadFile` message: the IDE doesn't have the file.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::LoadFile(None))),
        },
    )
    .await;
    join_handle.join().unwrap();

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Send a `RequestClose` message to the Client, then close the Client.
#[actix_web::test]
async fn test_vscode_ide_websocket5() {
    let connection_id = "test-connection-id5";
    let (temp_dir, _, mut ws_ide, mut ws_client) = prep_test!(connection_id).await;
    open_client(&mut ws_ide).await;

    // Message ids: IDE - 4->7, Server - 3, Client - 2.
    //
    // Send the `RequestClose` message.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: 4.0,
            message: EditorMessageContents::RequestClose,
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: 4.0,
            message: EditorMessageContents::RequestClose
        }
    );
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: 4.0,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_ide).await,
        EditorMessage {
            id: 4.0,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        }
    );

    // Close the Client websocket.
    ws_client.close(None).await.unwrap();
    loop {
        match ws_ide.next().await.unwrap().unwrap() {
            Message::Ping(data) => ws_ide.send(Message::Pong(data)).await.unwrap(),
            Message::Close(_) => break,
            _ => panic!("Unexpected message."),
        }
    }

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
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

/// Start a `CodeChatEditorServer`, then open the Client in the VSCode browser
/// through it, as `open_client` does through the IDE websocket. This doesn't
/// connect a Client websocket. It returns the temporary directory holding the
/// Server's capture spool, the Server, and the raw connection ID which a Client
/// websocket connects with. (rustfmt moves a return-value comment placed in an
/// empty parameter list onto the signature's first line.)
async fn prep_ide_test() -> (TempDir, CodeChatEditorServer, String) {
    configure_testing_logger();
    // The Server finds its bundled files using the root path this sets.
    init_server(&test_root_path(), log::LevelFilter::Debug).unwrap();
    let temp_dir = TempDir::new().unwrap();
    let ide = CodeChatEditorServer::new_with_capture_spool(&temp_dir.path().join("capture-spool"))
        .unwrap();

    let opened_id = ide.send_message_opened(true).await.unwrap();
    assert_eq!(
        read_ide(&ide).await,
        EditorMessage {
            id: opened_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        }
    );
    let em = read_ide(&ide).await;
    assert_eq!(em.id, RESERVED_MESSAGE_ID);
    let client_html = cast!(&em.message, EditorMessageContents::ClientHtml);
    ide.send_result(em.id, None).await.unwrap();

    // The `ClientHtml` is the only place the Server reports the connection ID:
    // its iframe loads `/vsc/cf/{connection_id_raw}`.
    let (_, after_prefix) = client_html.split_once("/vsc/cf/").unwrap();
    let connection_id_raw = after_prefix.split_once('"').unwrap().0.to_string();
    (temp_dir, ide, connection_id_raw)
}

/// Verify that `wait_request_close` reports a timeout when no Client replies,
/// even though nothing calls `get_message`.
#[actix_web::test]
async fn test_wait_request_close_timeout() {
    // Don't connect a Client websocket, so the `RequestClose` goes unanswered.
    let (temp_dir, ide, _) = prep_ide_test().await;

    assert!(ide.stop_server().await.is_err());

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Close the IDE.
#[actix_web::test]
async fn test_vscode_ide_websocket9() {
    let connection_id = "test-connection-id9";
    let (temp_dir, _, mut ws_ide, mut ws_client) = prep_test!(connection_id).await;
    open_client(&mut ws_ide).await;

    ws_ide.close(None).await.unwrap();
    loop {
        match ws_client.next().await.unwrap().unwrap() {
            Message::Ping(data) => ws_client.send(Message::Pong(data)).await.unwrap(),
            Message::Close(_) => break,
            _ => panic!("Unexpected message."),
        }
    }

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
    let connection_id = "test-connection-id10";
    let (temp_dir, test_dir, mut ws_ide, mut ws_client) = prep_test!(connection_id).await;
    open_client(&mut ws_ide).await;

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
                format!(
                    "http://localhost:{}/vsc/fs/{connection_id}/{}",
                    *IP_PORT,
                    file_path.to_slash().unwrap()
                ),
                None,
            ),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_ide).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(file_path_str.clone(), Some(true))
        }
    );
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );

    // Fetch the current file, which the IDE doesn't have, so the Server reads
    // it from disk.
    let test_dir_thread = test_dir.clone();
    let join_handle = thread::spawn(move || {
        assert_eq!(
            minreq::get(format!(
                "http://localhost:{}/vsc/fs/{connection_id}/{}/test.py",
                *IP_PORT,
                test_dir_thread.to_slash().unwrap(),
            ))
            .send()
            .unwrap()
            .status_code,
            200
        );
    });
    let em = read_message(&mut ws_ide).await;
    cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::LoadFile(None))),
        },
    )
    .await;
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
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_ide).await,
        EditorMessage {
            id: INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        }
    );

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
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_MESSAGE_ID + 3.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_ide).await,
        EditorMessage {
            id: INITIAL_MESSAGE_ID + 3.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        }
    );

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Have the Client acknowledge a message from the Server, then verify that the
/// Server forwards the acknowledgement to the IDE.
async fn acknowledge<S: AsyncRead + AsyncWrite + Unpin>(
    // The Client's websocket.
    ws_client: &mut WebSocketStream<S>,
    // The IDE's websocket.
    ws_ide: &mut WebSocketStream<S>,
    // The id of the message to acknowledge.
    id: f64,
) {
    let result = EditorMessage {
        id,
        message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
    };
    send_message(ws_client, &result).await;
    assert_eq!(read_message(ws_ide).await, result);
}

/// Fetch the TOC as the Client's sidebar does. The IDE reports that it doesn't
/// have the TOC, so the Server reads it from disk.
async fn fetch_sidebar_toc<S: AsyncRead + AsyncWrite + Unpin>(
    // The IDE's websocket.
    ws_ide: &mut WebSocketStream<S>,
    // The connection whose Client fetches the TOC.
    connection_id: &str,
    // The directory containing the TOC.
    test_dir: &Path,
    // The id of the `LoadFile` message the Server sends to the IDE.
    load_file_id: f64,
    // The body of the response: the page showing the TOC.
) -> String {
    let url = format!(
        "http://localhost:{}/vsc/fs/{connection_id}/{}/toc.md?mode=toc",
        *IP_PORT,
        test_dir.to_slash().unwrap()
    );
    let join_handle = thread::spawn(move || {
        let response = minreq::get(url).send().unwrap();
        assert_eq!(response.status_code, 200);
        response.as_str().unwrap().to_string()
    });
    let em = read_message(ws_ide).await;
    let (_path, is_current) = cast!(
        em.message,
        EditorMessageContents::LoadFile,
        path,
        is_current
    );
    assert!(!is_current);
    assert_eq!(em.id, load_file_id);
    send_message(
        ws_ide,
        &EditorMessage {
            id: load_file_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::LoadFile(None))),
        },
    )
    .await;
    join_handle.join().unwrap()
}

/// Build an `Update` carrying the full text of a file, as the IDE sends it.
fn ide_update(
    // The file's path.
    file_path: &str,
    // The file's lexer.
    mode: &str,
    // The file's new text.
    doc: &str,
    // The file's new version.
    version: f64,
    // The `Update` message.
) -> EditorMessageContents {
    EditorMessageContents::Update(UpdateMessageContents {
        file_path: file_path.to_string(),
        cursor_position: None,
        scroll_position: None,
        is_re_translation: false,
        contents: Some(CodeChatForWeb {
            metadata: SourceFileMetadata {
                mode: mode.to_string(),
            },
            source: CodeMirrorDiffable::Plain(CodeMirror {
                doc: doc.to_string(),
                doc_blocks: vec![],
            }),
            version,
        }),
    })
}

/// Verify that the Server refreshes the TOC in the Client's sidebar when its
/// project's cache reports the TOC outdated -- the TOC cross-references a
/// heading in the current file, which the IDE then renames -- or changed on
/// disk.
#[actix_web::test]
async fn test_vscode_ide_websocket11() {
    let connection_id = "test-connection-id11";
    let (temp_dir, test_dir, mut ws_ide, mut ws_client) = prep_test!(connection_id).await;
    open_client(&mut ws_ide).await;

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
                format!(
                    "http://localhost:{}/vsc/fs/{connection_id}/{}",
                    *IP_PORT,
                    file_path.to_slash().unwrap()
                ),
                None,
            ),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_ide).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(file_path_str.clone(), Some(true))
        }
    );
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );
    let test_dir_thread = test_dir.clone();
    let join_handle = thread::spawn(move || {
        assert_eq!(
            minreq::get(format!(
                "http://localhost:{}/vsc/fs/{connection_id}/{}/test.py",
                *IP_PORT,
                test_dir_thread.to_slash().unwrap(),
            ))
            .send()
            .unwrap()
            .status_code,
            200
        );
    });
    let em = read_message(&mut ws_ide).await;
    cast!(em.message, EditorMessageContents::LoadFile, a, b);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::LoadFile(None))),
        },
    )
    .await;
    join_handle.join().unwrap();
    let em = read_message(&mut ws_client).await;
    cast!(em.message, EditorMessageContents::Update);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT);
    acknowledge(
        &mut ws_client,
        &mut ws_ide,
        INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
    )
    .await;

    // The sidebar's TOC shows the heading's text.
    let toc_page = fetch_sidebar_toc(
        &mut ws_ide,
        connection_id,
        &test_dir,
        INITIAL_MESSAGE_ID + 3.0 * MESSAGE_ID_INCREMENT,
    )
    .await;
    assert_contains!(toc_page, "<a href=test.py#foo>Foo</a>");

    // Rename the heading in the IDE. The Client receives the edit...
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
            message: ide_update(&file_path_str, "python", "# <h1 id=\"foo\">Bar</h1>\n", 1.0),
        },
    )
    .await;
    let em = read_message(&mut ws_client).await;
    cast!(em.message, EditorMessageContents::Update);
    assert_eq!(em.id, INITIAL_IDE_MESSAGE_ID);
    acknowledge(&mut ws_client, &mut ws_ide, INITIAL_IDE_MESSAGE_ID).await;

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
    acknowledge(
        &mut ws_client,
        &mut ws_ide,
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
    let em = read_message(&mut ws_ide).await;
    let (path, is_current) = cast!(
        em.message,
        EditorMessageContents::LoadFile,
        path,
        is_current
    );
    assert_eq!(path.file_name().unwrap(), "toc.md");
    assert!(!is_current);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + 5.0 * MESSAGE_ID_INCREMENT);
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_MESSAGE_ID + 5.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::LoadFile(None))),
        },
    )
    .await;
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
    acknowledge(
        &mut ws_client,
        &mut ws_ide,
        INITIAL_MESSAGE_ID + 6.0 * MESSAGE_ID_INCREMENT,
    )
    .await;

    check_logger_errors(0);
    // Report any errors produced when removing the temporary directory.
    temp_dir.close().unwrap();
}

/// Verify that editing the TOC, from either the IDE or the Client, refreshes
/// the TOC in the Client's sidebar, unless the edit leaves its rendering
/// unchanged.
#[actix_web::test]
async fn test_vscode_ide_websocket12() {
    let connection_id = "test-connection-id12";
    let (temp_dir, test_dir, mut ws_ide, mut ws_client) = prep_test!(connection_id).await;
    open_client(&mut ws_ide).await;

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
                format!(
                    "http://localhost:{}/vsc/fs/{connection_id}/{}",
                    *IP_PORT,
                    file_path.to_slash().unwrap()
                ),
                None,
            ),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_ide).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::CurrentFile(file_path_str.clone(), Some(true))
        }
    );
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
    )
    .await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );
    let test_dir_thread = test_dir.clone();
    let join_handle = thread::spawn(move || {
        assert_eq!(
            minreq::get(format!(
                "http://localhost:{}/vsc/fs/{connection_id}/{}/toc.md",
                *IP_PORT,
                test_dir_thread.to_slash().unwrap(),
            ))
            .send()
            .unwrap()
            .status_code,
            200
        );
    });
    let em = read_message(&mut ws_ide).await;
    let (_path, is_current) = cast!(
        em.message,
        EditorMessageContents::LoadFile,
        path,
        is_current
    );
    assert!(is_current);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT);
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_MESSAGE_ID + MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::LoadFile(None))),
        },
    )
    .await;
    join_handle.join().unwrap();
    let em = read_message(&mut ws_client).await;
    cast!(em.message, EditorMessageContents::Update);
    assert_eq!(em.id, INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT);
    acknowledge(
        &mut ws_client,
        &mut ws_ide,
        INITIAL_MESSAGE_ID + 2.0 * MESSAGE_ID_INCREMENT,
    )
    .await;
    let toc_page = fetch_sidebar_toc(
        &mut ws_ide,
        connection_id,
        &test_dir,
        INITIAL_MESSAGE_ID + 3.0 * MESSAGE_ID_INCREMENT,
    )
    .await;
    assert_contains!(toc_page, "<h1>Contents</h1>");

    // Edit the TOC in the IDE. The Client receives the edit, then the sidebar's
    // new rendering of it.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID,
            message: ide_update(&file_path_str, "markdown", "# Contents\n\nMore\n", 1.0),
        },
    )
    .await;
    let em = read_message(&mut ws_client).await;
    cast!(em.message, EditorMessageContents::Update);
    assert_eq!(em.id, INITIAL_IDE_MESSAGE_ID);
    acknowledge(&mut ws_client, &mut ws_ide, INITIAL_IDE_MESSAGE_ID).await;
    assert_eq!(
        read_message(&mut ws_client).await,
        EditorMessage {
            id: INITIAL_MESSAGE_ID + 4.0 * MESSAGE_ID_INCREMENT,
            message: EditorMessageContents::UpdateToc("<h1>Contents</h1><p>More".to_string()),
        }
    );
    acknowledge(
        &mut ws_client,
        &mut ws_ide,
        INITIAL_MESSAGE_ID + 4.0 * MESSAGE_ID_INCREMENT,
    )
    .await;

    // An edit which doesn't change the TOC's rendering doesn't refresh the
    // sidebar; otherwise, an `UpdateToc` would precede the one checked below.
    send_message(
        &mut ws_ide,
        &EditorMessage {
            id: INITIAL_IDE_MESSAGE_ID + MESSAGE_ID_INCREMENT,
            message: ide_update(&file_path_str, "markdown", "# Contents\n\nMore\n\n", 2.0),
        },
    )
    .await;
    let em = read_message(&mut ws_client).await;
    cast!(em.message, EditorMessageContents::Update);
    assert_eq!(em.id, INITIAL_IDE_MESSAGE_ID + MESSAGE_ID_INCREMENT);
    acknowledge(
        &mut ws_client,
        &mut ws_ide,
        INITIAL_IDE_MESSAGE_ID + MESSAGE_ID_INCREMENT,
    )
    .await;

    // Edit the TOC in the Client. The sidebar receives the new rendering, while
    // the IDE receives the edit.
    send_message(
        &mut ws_client,
        &EditorMessage {
            id: INITIAL_CLIENT_MESSAGE_ID + MESSAGE_ID_INCREMENT,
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
    let em = read_message(&mut ws_ide).await;
    cast!(em.message, EditorMessageContents::Update);
    assert_eq!(em.id, INITIAL_CLIENT_MESSAGE_ID + MESSAGE_ID_INCREMENT);
    let result = EditorMessage {
        id: INITIAL_CLIENT_MESSAGE_ID + MESSAGE_ID_INCREMENT,
        message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
    };
    send_message(&mut ws_ide, &result).await;
    assert_eq!(read_message(&mut ws_client).await, result);
    acknowledge(
        &mut ws_client,
        &mut ws_ide,
        INITIAL_MESSAGE_ID + 5.0 * MESSAGE_ID_INCREMENT,
    )
    .await;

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
