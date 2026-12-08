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
//! `overall_1.rs` - test the overall system
//! ========================================
//!
//! These are functional tests of the overall system, performed by attaching a
//! testing IDE to generate commands then observe results, along with a browser
//! tester.
// Imports
// -------
//
// ### Standard library
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

// ### Third-party
use dunce::canonicalize;
use indoc::indoc;
use pretty_assertions::assert_eq;
use thirtyfour::{
    By, Key, WebDriver, WebElement, error::WebDriverError, prelude::ElementQueryable,
};
use tokio::time::sleep;

// ### Local
use crate::common::{
    CodeChatEditorServerLog, DOC_BLOCK_CSS, ExpectedMessages, TIMEOUT, assert_no_more_messages,
    beginning_of_line, get_version, goto_line, optional_message, perform_loadfile,
    select_codechat_iframe,
};
use crate::make_test;
use code_chat_editor::{
    lexer::supported_languages::MARKDOWN_MODE,
    processing::{
        CodeChatForWeb, CodeMirrorDiff, CodeMirrorDiffable, SourceFileMetadata, StringDiff,
    },
    webserver::{
        CursorPosition, EditorMessage, EditorMessageContents, INITIAL_CLIENT_MESSAGE_ID,
        MESSAGE_ID_INCREMENT, ResultOkTypes, UpdateMessageContents,
    },
};
use test_utils::{cast, prep_test_dir};

// Tests
// -----
//
// ### Server-side test
//
// Perform most functions a user would: open/switch documents (Markdown,
// CodeChat, plain, PDF), use hyperlinks, perform edits on code and doc blocks.
make_test!(test_server, test_server_core);

// Verify TinyMCE search, caret restoration, and export around line markers.
make_test!(
    test_search_across_line_marker,
    test_search_across_line_marker_core
);

async fn test_search_across_line_marker_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.md",
        Some(("First line\nsecond line\n".to_string(), 1.0)),
        true,
        6.0,
    )
    .await;
    select_codechat_iframe(&driver).await;
    let content = driver.query(By::Css(DOC_BLOCK_CSS)).first().await?;
    content.click().await?;
    let result = driver
        .execute(
            r#"
            const editor = window.tinymce.get(0);
            const body = editor.getBody();
            const search = editor.plugins.searchreplace;
            const marker = [...body.querySelectorAll("l-n")]
                .find(node => node.textContent === "2");
            if (!marker) throw new Error("Second-line marker missing");

            const markerMatches = search.find("2", true, false);
            search.done(false);
            const phraseMatches = search.find("line second", true, false);
            if (phraseMatches === 1) search.replace("replacement", true, true);
            search.done(false);
            return {
                markerMatches,
                phraseMatches,
                text: body.innerText.trim(),
                marker: body.contains(marker) ? marker.textContent : null,
            };
            "#,
            vec![],
        )
        .await?;
    assert_eq!(
        result.json(),
        &serde_json::json!({
            "markerMatches": 0,
            "phraseMatches": 1,
            "text": "First replacement line",
            "marker": "2",
        })
    );

    let result = driver
        .execute_async(
            r#"
            const done = arguments[0];
            const editor = window.tinymce.get(0);
            const body = editor.getBody();
            const setDocument = (doc, isReTranslation) =>
                window.CodeChatEditor.openLp({
                    metadata: { mode: "markdown" },
                    version: 1,
                    source: { Plain: { doc, doc_blocks: [] } },
                }, isReTranslation);
            (async () => {
                await setDocument("<p>one <em>two</em></p>", false);
                editor.focus();
                editor.selection.setCursorLocation(body.querySelector("em").firstChild, 1);
                await setDocument("<p><l-n>1</l-n>one <em>two</em></p>", true);
                const caret = window.getSelection();
                const nestedCaret = [caret.anchorNode.nodeValue, caret.anchorOffset];

                await setDocument("<p>one two</p>", false);
                editor.selection.setCursorLocation(body.querySelector("p").firstChild, 5);
                await setDocument("<p>one <l-n>2</l-n>two</p>", true);
                const splitCaret = [caret.anchorNode.nodeValue, caret.anchorOffset];

                const clipboard = editor.dispatch("GetContent", {
                    content: "one&nbsp;<l-n>2</l-n>two", selection: true, format: "html",
                }).content;
                const saved = editor.dispatch("GetContent", {
                    content: "one&nbsp;<l-n>2</l-n>two", selection: false, format: "html",
                }).content;
                const split = document.createElement("div");
                split.innerHTML = "<p><l-n>1</l-n>one<l-n>2</l-n><br><l-n>3</l-n></p><p>two</p>";
                editor.dispatch("NewBlock", { newBlock: split.lastElementChild });
                const marker = (block) => [...block.querySelectorAll("l-n")].map(n => n.textContent);
                done({ nestedCaret, splitCaret, clipboard, saved,
                    beforeSplit: marker(split.firstElementChild),
                    afterSplit: marker(split.lastElementChild) });
            })().catch(error => done({ error: String(error) }));
            "#,
            vec![],
        )
        .await?;
    assert_eq!(
        result.json(),
        &serde_json::json!({
            "nestedCaret": ["two", 1],
            "splitCaret": ["two", 1],
            "clipboard": "one&nbsp;two",
            "saved": "one <l-n>2</l-n>two",
            "beforeSplit": ["1"],
            "afterSplit": ["2", "3"],
        })
    );
    Ok(())
}

// Some of the thirtyfour calls are marked as deprecated, though they aren't
// marked that way in the Selenium docs.
#[allow(deprecated)]
async fn test_server_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let mut expected_messages = ExpectedMessages::new();
    let path = canonicalize(test_dir.join("test.py")).unwrap();
    let path_str = path.to_str().unwrap().to_string();
    let mut version = 1.0;
    let mut server_id = perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.py",
        Some(("# Test\ncode()".to_string(), version)),
        true,
        6.0,
    )
    .await;

    // ### Tests on source code
    //
    // #### Doc block tests
    //
    // Verify the first doc block.
    let codechat_iframe = select_codechat_iframe(&driver).await;
    let indent_css = ".CodeChat-CodeMirror .CodeChat-doc-indent";
    let doc_block_indent = driver.query(By::Css(indent_css)).first().await.unwrap();
    assert_eq!(doc_block_indent.inner_html().await.unwrap(), "");
    let contents_css = ".CodeChat-CodeMirror .CodeChat-doc-contents";
    let doc_block_contents = driver.query(By::Css(contents_css)).first().await.unwrap();
    assert_eq!(
        doc_block_contents.inner_html().await.unwrap(),
        "<p><l-n>1</l-n>Test</p>"
    );

    // Focus it.
    doc_block_contents.click().await.unwrap();
    // The click produces an updated cursor/scroll location after an autosave
    // delay.
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(1)),
                scroll_position: Some(1.0),
                is_re_translation: false,
                contents: None,
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // Refind it, since it's now switched with a TinyMCE editor.
    let tinymce_contents = driver.query(By::Id("TinyMCE-inst")).first().await.unwrap();
    // Make an edit.
    tinymce_contents.send_keys("foo").await.unwrap();

    // Verify the updated text.
    //
    // Update the version from the value provided by the client, which varies
    // randomly.
    let msg = optional_message(
        &codechat_server,
        &mut client_id,
        EditorMessageContents::Update(UpdateMessageContents {
            file_path: path_str.clone(),
            cursor_position: Some(CursorPosition::Line(1)),
            scroll_position: Some(1.0),
            is_re_translation: false,
            contents: None,
        }),
    )
    .await;
    let client_version = get_version(&msg);
    assert_eq!(
        msg,
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(1)),
                scroll_position: Some(1.0),
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                        doc: vec![StringDiff {
                            from: 0,
                            to: Some(7),
                            insert: "# Testfoo\n".to_string()
                        }],
                        doc_blocks: vec![],
                        version,
                    }),
                    version: client_version,
                }),
            })
        }
    );
    version = client_version;
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // Edit the indent. It should only allow spaces and tabs, rejecting other
    // edits. Click it first, since the indent is only editable while
    // focused; see the inline `onmousedown` handler on
    // `.CodeChat-doc-indent` in `CodeMirror-integration.mts`, which makes it
    // editable on click.
    doc_block_indent.click().await.unwrap();
    doc_block_indent.send_keys("  123").await.unwrap();
    let msg = optional_message(
        &codechat_server,
        &mut client_id,
        EditorMessageContents::Update(UpdateMessageContents {
            file_path: path_str.clone(),
            cursor_position: Some(CursorPosition::Line(1)),
            scroll_position: Some(1.0),
            is_re_translation: false,
            contents: None,
        }),
    )
    .await;
    let client_version = get_version(&msg);
    assert_eq!(
        msg,
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(1)),
                scroll_position: Some(1.0),
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                        doc: vec![StringDiff {
                            from: 0,
                            to: Some(10),
                            insert: "  # Testfoo\n".to_string(),
                        }],
                        doc_blocks: vec![],
                        version,
                    }),
                    version: client_version,
                }),
            }),
        }
    );
    version = client_version;
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // #### Code block tests
    //
    // Verify the first line of code.
    let code_line_css = ".CodeChat-CodeMirror .cm-line";
    let code_line = driver.query(By::Css(code_line_css)).first().await.unwrap();
    assert_eq!(code_line.inner_html().await.unwrap(), "code()");

    // A click will update the current position and focus the code block.
    code_line.click().await.unwrap();
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(2)),
                scroll_position: Some(1.0),
                is_re_translation: false,
                contents: None,
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // Moving left should move us back to the doc block.
    beginning_of_line(&code_line, Key::Left).await.unwrap();
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(1)),
                scroll_position: Some(1.0),
                is_re_translation: false,
                contents: None,
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // Make an edit to the code. This should also produce a client diff.
    code_line.send_keys("bar").await.unwrap();

    // Verify the updated text.
    let msg = optional_message(
        &codechat_server,
        &mut client_id,
        EditorMessageContents::Update(UpdateMessageContents {
            file_path: path_str.clone(),
            cursor_position: Some(CursorPosition::Line(1)),
            scroll_position: Some(1.0),
            is_re_translation: false,
            contents: None,
        }),
    )
    .await;
    let client_version = get_version(&msg);
    assert_eq!(
        msg,
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(2)),
                scroll_position: Some(1.0),
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                        doc: vec![StringDiff {
                            from: 12,
                            to: Some(18),
                            insert: "code()bar".to_string()
                        }],
                        doc_blocks: vec![],
                        version,
                    }),
                    version: client_version,
                }),
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // #### IDE edits
    //
    // Perform IDE edits.
    version = 2.0;
    let ide_id = codechat_server
        .send_message_update_plain(
            path_str.clone(),
            Some(("  # Testfood\ncode()bark".to_string(), version)),
            Some(1),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: ide_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );

    // Verify them.
    let doc_block_indent = driver.query(By::Css(indent_css)).first().await.unwrap();
    assert_eq!(doc_block_indent.inner_html().await.unwrap(), "  ");
    let doc_block_contents = driver.query(By::Css(contents_css)).first().await.unwrap();
    assert_eq!(
        doc_block_contents.inner_html().await.unwrap(),
        "<p><l-n>1</l-n>Testfood</p>"
    );
    let code_line = driver.query(By::Css(code_line_css)).first().await.unwrap();
    assert_eq!(code_line.inner_html().await.unwrap(), "code()bark");

    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(1)),
                scroll_position: Some(1.0),
                is_re_translation: false,
                contents: None
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    /*x TODO: these tests fail, since the Client sends an unnecessary OutOfSync message. How to test sending a diff to the client?
       // Perform a second edit and verification, to produce a diff sent to the
       // Client.
       version = 3.0;
       let ide_id = codechat_server
           .send_message_update_plain(
               path_str.clone(),
               Some((" # food\nbark".to_string(), version)),
               Some(1),
               None,
           )
           .await
           .unwrap();
       assert_eq!(
           codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
           EditorMessage {
               id: ide_id,
               message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
           }
       );
       let doc_block_indent = driver.query(By::Css(indent_css)).first().await.unwrap();
       assert_eq!(doc_block_indent.inner_html().await.unwrap(), " ");
       let doc_block_contents = driver.query(By::Css(contents_css)).first().await.unwrap();
       assert_eq!(
           doc_block_contents.inner_html().await.unwrap(),
           "<p>food</p>"
       );
       let code_line = driver.query(By::Css(code_line_css)).first().await.unwrap();
       assert_eq!(code_line.inner_html().await.unwrap(), "bark");
    */
    // ### Document-only tests
    let toc_path = canonicalize(test_dir.join("toc.md")).unwrap();
    server_id = perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.md",
        Some(("A **markdown** file.".to_string(), version)),
        true,
        server_id,
    )
    .await;

    // Check the content.
    let body_content = driver.query(By::Css(DOC_BLOCK_CSS)).first().await.unwrap();
    assert_eq!(
        body_content.inner_html().await.unwrap(),
        "<p><l-n>1</l-n>A <strong>markdown</strong> file.</p>"
    );

    // Perform edits.
    body_content.send_keys("foo ").await.unwrap();
    let md_path = canonicalize(test_dir.join("test.md")).unwrap();
    let md_path_str = md_path.to_str().unwrap().to_string();
    // Sometimes, a cursor update gets sent before the edit.
    let msg = optional_message(
        &codechat_server,
        &mut client_id,
        EditorMessageContents::Update(UpdateMessageContents {
            file_path: md_path_str.clone(),
            cursor_position: Some(CursorPosition::Line(1)),
            scroll_position: None,
            is_re_translation: false,
            contents: None,
        }),
    )
    .await;
    let client_version = get_version(&msg);
    assert_eq!(
        msg,
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: md_path_str.clone(),
                cursor_position: Some(CursorPosition::Line(1)),
                scroll_position: None,
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: MARKDOWN_MODE.to_string()
                    },
                    source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                        doc: vec![StringDiff {
                            from: 0,
                            to: Some(20),
                            insert: format!(
                                "foo A **markdown** file.{}",
                                if cfg!(windows) { "\r\n" } else { "\n" }
                            ),
                        }],
                        doc_blocks: vec![],
                        version,
                    }),
                    version: client_version,
                }),
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // Perform an IDE edit.
    version = 5.0;
    let ide_id = codechat_server
        .send_message_update_plain(
            md_path_str.clone(),
            Some(("food A **markdown** file.".to_string(), version)),
            Some(1),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: ide_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );
    assert_eq!(
        body_content.inner_html().await.unwrap(),
        "<p><l-n>1</l-n>food A <strong>markdown</strong> file.</p>"
    );

    // Wait for a cursor update produced by the edit.
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: md_path_str.clone(),
                cursor_position: Some(CursorPosition::Line(1)),
                scroll_position: None,
                is_re_translation: false,
                contents: None,
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // ### Unsupported document
    let txt_path = canonicalize(test_dir.join("test.txt")).unwrap();
    let txt_path_str = txt_path.to_str().unwrap().to_string();
    let current_file_id = codechat_server
        .send_message_current_file(txt_path_str.clone())
        .await
        .unwrap();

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
            message: EditorMessageContents::LoadFile(txt_path.clone(), true),
        },
        false,
    );
    expected_messages
        .assert_all_messages(&codechat_server, TIMEOUT)
        .await;
    codechat_server.send_result(client_id, None).await.unwrap();

    // Ask the server to load the file from disk.
    codechat_server
        .send_result_loadfile(server_id, None)
        .await
        .unwrap();
    server_id += MESSAGE_ID_INCREMENT;
    // There's a second request for this file, made by the iframe, plus a
    // request for the TOC. The ordering isn't fixed; accommodate this.
    let msg = codechat_server.get_message_timeout(TIMEOUT).await.unwrap();
    assert_eq!(msg.id, server_id);
    let (msg_contents, is_current) = cast!(msg.message, EditorMessageContents::LoadFile, a, b);
    let (next_path, next_is_current) = if msg_contents == toc_path.clone() {
        assert_eq!(is_current, false);
        (txt_path.clone(), false)
    } else if msg_contents == txt_path.clone() {
        assert_eq!(is_current, false);
        (toc_path.clone(), false)
    } else {
        panic!("Unexpected path \"{}\".", msg_contents.display());
    };
    codechat_server
        .send_result_loadfile(server_id, None)
        .await
        .unwrap();
    server_id += MESSAGE_ID_INCREMENT;
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: server_id,
            message: EditorMessageContents::LoadFile(next_path, next_is_current),
        }
    );
    codechat_server
        .send_result_loadfile(server_id, None)
        .await
        .unwrap();
    server_id += MESSAGE_ID_INCREMENT;

    // Look at the content, which should be an iframe.
    let plain_content = driver
        .query(By::Css("#CodeChat-contents"))
        .first()
        .await
        .unwrap();
    assert!(
        plain_content
            .outer_html()
            .await
            .unwrap()
            .starts_with("<iframe src=\"test.txt?raw")
    );

    // #### PDF viewer
    //
    // Click on the link for the PDF to test.
    let toc_iframe = driver
        .query(By::Css("#CodeChat-sidebar"))
        .first()
        .await
        .unwrap();
    toc_iframe.enter_frame().await.unwrap();
    let test_pdf = driver
        .query(By::LinkText("test.pdf"))
        .first()
        .await
        .unwrap();
    test_pdf.click().await.unwrap();

    // Respond to the current file, then load requests for the PDf and the TOC.
    let pdf_path = canonicalize(test_dir.join("test.pdf")).unwrap();
    let pdf_path_str = pdf_path.to_str().unwrap().to_string();
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::CurrentFile(pdf_path_str, Some(true))
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    //client_id += MESSAGE_ID_INCREMENT;
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: server_id,
            message: EditorMessageContents::LoadFile(pdf_path.clone(), true)
        }
    );
    codechat_server
        .send_result_loadfile(server_id, None)
        .await
        .unwrap();
    server_id += MESSAGE_ID_INCREMENT;
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: server_id,
            message: EditorMessageContents::LoadFile(toc_path, false)
        }
    );
    codechat_server
        .send_result_loadfile(server_id, None)
        .await
        .unwrap();
    server_id += MESSAGE_ID_INCREMENT;
    // Another load is sent for the actual PDF contents.
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: server_id,
            message: EditorMessageContents::LoadFile(pdf_path, false)
        }
    );
    codechat_server
        .send_result_loadfile(server_id, None)
        .await
        .unwrap();
    //server_id += MESSAGE_ID_INCREMENT;

    // Check that the PDF viewer was sent.
    //
    // Target the iframe containing the Client.
    codechat_iframe.clone().enter_frame().await.unwrap();
    let plain_content = driver
        .query(By::Css("#CodeChat-contents"))
        .first()
        .await
        .unwrap();
    assert!(
        plain_content
            .outer_html()
            .await
            .unwrap()
            .starts_with("<iframe src=\"/static/pdfjs-main.html?")
    );

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

// ### Client tests
//
// This simply runs client-side tests written in TypeScript, verifying that they
// all pass.
make_test!(test_client, test_client_core);

// Some of the thirtyfour calls are marked as deprecated, though they aren't
// marked that way in the Selenium docs.
#[allow(deprecated)]
async fn test_client_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let mut server_id =
        perform_loadfile(&codechat_server, &test_dir, "test.py", None, true, 6.0).await;
    let path = canonicalize(test_dir.join("test.py")).unwrap();
    let path_str = path.to_str().unwrap().to_string();

    // Target the iframe containing the Client.
    let codechat_iframe = select_codechat_iframe(&driver).await;

    // Click on the link for the PDF to test.
    let toc_iframe = driver
        .query(By::Css("#CodeChat-sidebar"))
        .first()
        .await
        .unwrap();
    toc_iframe.enter_frame().await.unwrap();
    let test_py = driver.query(By::LinkText("test.py")).first().await.unwrap();
    test_py.click().await.unwrap();

    // Respond to the current file, then load requests for the PDF and the TOC.
    let client_id = INITIAL_CLIENT_MESSAGE_ID;
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::CurrentFile(path_str.clone(), Some(true))
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: server_id,
            message: EditorMessageContents::LoadFile(path.clone(), true)
        }
    );
    codechat_server
        .send_result_loadfile(server_id, None)
        .await
        .unwrap();
    server_id += MESSAGE_ID_INCREMENT * 2.0;
    let toc_path = canonicalize(test_dir.join("toc.md")).unwrap();
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: server_id,
            message: EditorMessageContents::LoadFile(toc_path, false)
        }
    );
    codechat_server
        .send_result_loadfile(server_id, None)
        .await
        .unwrap();

    // Look for the test results.
    codechat_iframe.clone().enter_frame().await.unwrap();
    wait_for_mocha_success(&driver).await.unwrap();

    // The Client acknowledges the Server's last request; along with it, the
    // gathered-fragment layout tests focus a doc block, which promotes it to an
    // editor and reports the resulting cursor position to the IDE. Where that
    // cursor lands and how many such updates arrive depend on the browser's
    // timing, so accept any number of them, in any order, and stop once the
    // Client falls silent.
    server_id -= MESSAGE_ID_INCREMENT;
    let mut result_seen = false;
    while let Some(message) = codechat_server
        .get_message_timeout(if result_seen {
            Duration::from_millis(500)
        } else {
            TIMEOUT
        })
        .await
    {
        match &message.message {
            EditorMessageContents::Result(Ok(ResultOkTypes::Void)) if !result_seen => {
                assert_eq!(message.id, server_id);
                result_seen = true;
            }
            // A cursor-position update carries a cursor position and no file
            // contents. Requiring both keeps this from also absorbing an update
            // which reports neither -- that would be a regression in cursor
            // reporting, not the timing variation this loop tolerates.
            EditorMessageContents::Update(update)
                if update.contents.is_none() && update.cursor_position.is_some() =>
            {
                assert_eq!(update.file_path, path_str);
                codechat_server.send_result(message.id, None).await.unwrap();
            }
            _ => panic!("Unprocessed message: {message:#?}"),
        }
    }
    assert!(
        result_seen,
        "The Client never acknowledged the last request."
    );

    Ok(())
}

async fn wait_for_mocha_success(driver: &WebDriver) -> Result<(), WebDriverError> {
    const MOCHA_TEST_TIMEOUT: Duration = Duration::from_secs(30);

    let mocha_results = driver
        .query(By::Css("#mocha-stats .result"))
        .wait(MOCHA_TEST_TIMEOUT, Duration::from_millis(200))
        .with_filter(|element: WebElement| async move {
            let result = element.inner_html().await?;
            Ok(result == "✓" || result == "✖")
        })
        .first()
        .await?;
    let result = mocha_results.inner_html().await?;
    if result == "✓" {
        Ok(())
    } else {
        panic!(
            "Browser Mocha tests failed:\n{}",
            mocha_failure_text(driver).await
        );
    }
}

async fn mocha_failure_text(driver: &WebDriver) -> String {
    // Read the report with JavaScript instead of `WebElement::text`, which
    // reports only *rendered* text: a test which rearranges the page (the
    // gathered-fragment tests turn a doc block into an editor, which moves the
    // editor's div to the end of the body) can leave the report unrendered,
    // reducing a failure to "no details found".
    let failure_text = driver
        .execute(
            "return Array.from(document.querySelectorAll('#mocha-report .fail'))
                .map((failure) => failure.textContent)
                .join('\\n\\n');",
            vec![],
        )
        .await
        .ok()
        .and_then(|result| result.json().as_str().map(str::to_string))
        .unwrap_or_default();
    if failure_text.trim().is_empty() {
        "Mocha reported a failure, but no failure details were found.".to_string()
    } else {
        failure_text
    }
}

make_test!(test_client_updates, test_client_updates_core);

async fn test_client_updates_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let ide_version = 0.0;
    let orig_text = indoc!(
        "
        # Test updates in the client that modify the client after appending to a line.
        def foo():
            A comment
            print()
        "
    )
    .to_string();
    let mut server_id = perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.py",
        Some((orig_text.clone(), ide_version)),
        true,
        6.0,
    )
    .await;

    let path = canonicalize(test_dir.join("test.py")).unwrap();
    let path_str = path.to_str().unwrap().to_string();

    // Target the iframe containing the Client.
    select_codechat_iframe(&driver).await;

    // Focus the doc block, then wait for the async handoff to the shared inline
    // TinyMCE editor before typing. Otherwise WebDriver can type into the
    // transient contenteditable div, moving the cursor without marking the doc
    // block dirty on macOS Chrome.
    let contents_css = ".CodeChat-CodeMirror .CodeChat-doc-contents";
    let doc_block_contents = driver.query(By::Css(contents_css)).first().await.unwrap();
    doc_block_contents.click().await.unwrap();
    let doc_block_contents = driver
        .query(By::Css(
            ".CodeChat-CodeMirror #TinyMCE-inst:not(.CodeChat-doc-hidden)",
        ))
        .first()
        .await
        .unwrap();

    // Add to the line, causing a word wrap.
    doc_block_contents
        .send_keys(Key::End + " testing")
        .await
        .unwrap();

    // Get the next message, which could be cursor updates followed by a text
    // update, or just the text update.
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;
    let mut msg = codechat_server
        .get_message_timeout(TIMEOUT)
        .await
        .expect("expected client update after editing doc block");
    while let EditorMessageContents::Update(ref update) = msg.message
        && update.contents.is_none()
    {
        // Sometimes, we get cursor-only updates. If so, verify and acknowledge
        // them, then keep waiting for the text update.
        assert_eq!(msg.id, client_id);
        assert_eq!(update.file_path, path_str);
        assert!(!update.is_re_translation);
        assert!(
            update.cursor_position.is_some() || update.scroll_position.is_some(),
            "cursor-only update must include cursor or scroll state: {msg:#?}",
        );
        codechat_server.send_result(client_id, None).await.unwrap();
        client_id += MESSAGE_ID_INCREMENT;
        msg = codechat_server
            .get_message_timeout(TIMEOUT)
            .await
            .expect("expected content update after cursor-only update");
    }

    // Verify the updated text.
    let client_version = get_version(&msg);
    assert_eq!(
        msg,
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(2)),
                scroll_position: Some(1.0),
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                        doc: vec![StringDiff {
                            from: 79,
                            to: None,
                            insert: "# testing\n".to_string()
                        }],
                        doc_blocks: vec![],
                        version: ide_version,
                    }),
                    version: client_version,
                }),
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;
    assert!(client_id >= 7.0);

    // The Server sends the Client a wrapped version of the text; the Client
    // replies with a Result(Ok).
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: server_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );
    server_id += MESSAGE_ID_INCREMENT;

    goto_line(&codechat_server, &driver, &mut client_id, &path_str, 4)
        .await
        .unwrap();

    // Add an indented comment.
    let code_line_css = ".CodeChat-CodeMirror .cm-line";
    let code_line = driver.query(By::Css(code_line_css)).first().await.unwrap();
    beginning_of_line(&code_line, "# ").await.unwrap();
    // This should edit the (new) third line of the file after word wrap: `def
    // foo():`.
    let msg = optional_message(
        &codechat_server,
        &mut client_id,
        EditorMessageContents::Update(UpdateMessageContents {
            file_path: path_str.clone(),
            cursor_position: Some(CursorPosition::Line(1)),
            scroll_position: Some(1.0),
            is_re_translation: false,
            contents: None,
        }),
    )
    .await;
    let new_client_version = get_version(&msg);
    assert_eq!(
        msg,
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(4)),
                scroll_position: Some(1.0),
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                        doc: vec![StringDiff {
                            from: 100,
                            to: Some(114),
                            insert: "    # A comment\n".to_string()
                        }],
                        doc_blocks: vec![],
                        version: client_version,
                    }),
                    version: new_client_version,
                }),
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // The Server sends the Client a re-translated version of the text with the
    // new doc block; the Client replies with a Result(Ok).
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: server_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );

    // The Client sends an cursor position update.
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(4)),
                scroll_position: Some(1.0),
                is_re_translation: false,
                contents: None,
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // Send the original text back, to ensure the re-translation correctly
    // updated the Client.
    let ide_version = 1.0;
    let ide_id = codechat_server
        .send_message_update_plain(
            path_str.clone(),
            Some((orig_text, ide_version)),
            Some(1),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: ide_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );
    // Trigger a client edit to send the Client contents back.
    let code_line = driver.query(By::Css(code_line_css)).first().await.unwrap();
    code_line.send_keys(" ").await.unwrap();

    let msg = optional_message(
        &codechat_server,
        &mut client_id,
        EditorMessageContents::Update(UpdateMessageContents {
            file_path: path_str.clone(),
            cursor_position: Some(CursorPosition::Line(1)),
            scroll_position: Some(1.0),
            is_re_translation: false,
            contents: None,
        }),
    )
    .await;
    let new_client_version = get_version(&msg);
    assert_eq!(
        msg,
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(2)),
                scroll_position: Some(1.0),
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "python".to_string(),
                    },
                    source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                        doc: vec![StringDiff {
                            from: 79,
                            to: Some(90),
                            insert: "def foo(): \n".to_string()
                        }],
                        doc_blocks: vec![],
                        version: ide_version,
                    }),
                    version: new_client_version,
                }),
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

// ### TOC tests
//
// Verify that the sidebar shows the TOC the Server re-renders after a change
// outdates it -- here, renaming a heading which the TOC cross-references -- and
// that the sidebar updates in place rather than reloading.
make_test!(test_toc_update, test_toc_update_core);

// Some of the thirtyfour calls are marked as deprecated, though they aren't
// marked that way in the Selenium docs.
#[allow(deprecated)]
async fn test_toc_update_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let path = canonicalize(test_dir.join("test.py")).unwrap();
    let path_str = path.to_str().unwrap().to_string();
    let server_id = perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.py",
        Some(("# <h1 id=\"foo\">Foo</h1>\n".to_string(), 1.0)),
        true,
        6.0,
    )
    .await;

    // The TOC shows the heading's text. Mark the sidebar's window, in order to
    // detect a reload, which would replace it.
    select_codechat_iframe(&driver).await;
    let toc_iframe = driver
        .query(By::Css("#CodeChat-sidebar"))
        .first()
        .await
        .unwrap();
    toc_iframe.enter_frame().await.unwrap();
    let toc_link = driver
        .query(By::Css(".CodeChat-TOC a"))
        .first()
        .await
        .unwrap();
    assert_eq!(toc_link.text().await.unwrap(), "Foo");
    driver
        .execute("window.unreloaded = true;", vec![])
        .await
        .unwrap();

    // Rename the heading in the IDE. The Client acknowledges both the edit and
    // the TOC update which the edit produces.
    let ide_id = codechat_server
        .send_message_update_plain(
            path_str,
            Some(("# <h1 id=\"foo\">Bar</h1>\n".to_string(), 2.0)),
            None,
            None,
        )
        .await
        .unwrap();
    let mut expected_messages = ExpectedMessages::new();
    for id in [ide_id, server_id] {
        expected_messages.insert(
            EditorMessage {
                id,
                message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
            },
            false,
        );
    }
    expected_messages
        .assert_all_messages(&codechat_server, TIMEOUT)
        .await;

    // The sidebar shows the new text, without having reloaded.
    let toc_link = driver
        .query(By::Css(".CodeChat-TOC a"))
        .first()
        .await
        .unwrap();
    assert_eq!(toc_link.text().await.unwrap(), "Bar");
    assert_eq!(
        driver
            .execute("return window.unreloaded === true;", vec![])
            .await
            .unwrap()
            .json()
            .as_bool(),
        Some(true)
    );

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

// ### Raw file tests
//
// The browser itself renders a file which the Client can't edit, such as a
// text file: in a project, it shows the file in the simple viewer's contents
// iframe, beside the TOC; otherwise, the page itself shows the file. Verify
// that an IDE edit to such a file reloads the document showing it, which
// leaves the rest of the page in place and renders the file according to its
// type, so that a text file keeps its line breaks.
make_test!(test_simple_viewer_update, test_simple_viewer_update_core);

async fn test_simple_viewer_update_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let path = canonicalize(test_dir.join("test.txt")).unwrap();
    let toc_path = canonicalize(test_dir.join("toc.md")).unwrap();
    let mut server_id = load_raw_file(&codechat_server, &path, 6.0).await;
    // The simple viewer requests the file's text, for its contents iframe, and
    // the TOC, in either order.
    let mut requested_paths = vec![];
    for _ in 0..2 {
        let msg = codechat_server.get_message_timeout(TIMEOUT).await.unwrap();
        assert_eq!(msg.id, server_id);
        let (requested_path, is_current) = cast!(
            msg.message,
            EditorMessageContents::LoadFile,
            requested_path,
            is_current
        );
        assert!(!is_current);
        let contents = (requested_path == path).then(|| (RAW_TEXT.to_string(), 1.0));
        codechat_server
            .send_result_loadfile(server_id, contents)
            .await
            .unwrap();
        server_id += MESSAGE_ID_INCREMENT;
        requested_paths.push(requested_path);
    }
    requested_paths.sort();
    let mut expected_paths = vec![path.clone(), toc_path];
    expected_paths.sort();
    assert_eq!(requested_paths, expected_paths);
    assert!(wait_for_shown_text(&driver, RAW_TEXT).await);

    // Reloading the contents iframe requests the file's text, though not as
    // the current file, since the request is for the iframe's raw contents.
    edit_raw_file(&codechat_server, &path, false, server_id).await;
    assert!(wait_for_shown_text(&driver, EDITED_RAW_TEXT).await);

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

make_test!(test_raw_file_update, test_raw_file_update_core);

async fn test_raw_file_update_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let path = canonicalize(test_dir.join("test.txt")).unwrap();
    let server_id = load_raw_file(&codechat_server, &path, 6.0).await;
    assert!(!wait_for_shown_text(&driver, RAW_TEXT).await);

    // Reloading the page requests the current file.
    edit_raw_file(&codechat_server, &path, true, server_id).await;
    assert!(!wait_for_shown_text(&driver, EDITED_RAW_TEXT).await);

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

// The text of the file in the raw file tests, before and after the IDE edits
// it.
const RAW_TEXT: &str = "First line\nSecond line\n";
const EDITED_RAW_TEXT: &str = "Third line\nFourth line\n";

// Make a file which the Client can't edit the current file. The IDE provides
// its text, `RAW_TEXT`.
async fn load_raw_file(
    codechat_server: &CodeChatEditorServerLog,
    // The file to load.
    path: &Path,
    // The id of the `LoadFile` message the Server sends for this file.
    server_id: f64,
    // The id of the Server's next message.
) -> f64 {
    let current_file_id = codechat_server
        .send_message_current_file(path.to_str().unwrap().to_string())
        .await
        .unwrap();
    let mut expected_messages = ExpectedMessages::new();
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
            message: EditorMessageContents::LoadFile(path.to_path_buf(), true),
        },
        false,
    );
    expected_messages
        .assert_all_messages(codechat_server, TIMEOUT)
        .await;
    codechat_server
        .send_result_loadfile(server_id, Some((RAW_TEXT.to_string(), 1.0)))
        .await
        .unwrap();
    server_id + MESSAGE_ID_INCREMENT
}

// Replace the text of a file which the Client can't edit with
// `EDITED_RAW_TEXT`, as the IDE does when the user edits it. The Client
// acknowledges the edit, then reloads the document showing the file, which
// requests the file's text from the IDE.
async fn edit_raw_file(
    codechat_server: &CodeChatEditorServerLog,
    // The file to edit.
    path: &Path,
    // True if the reload requests the file as the current file.
    is_current: bool,
    // The id of the `LoadFile` message which the reload produces.
    server_id: f64,
) {
    let ide_id = codechat_server
        .send_message_update_plain(
            path.to_str().unwrap().to_string(),
            Some((EDITED_RAW_TEXT.to_string(), 2.0)),
            None,
            None,
        )
        .await
        .unwrap();
    let mut expected_messages = ExpectedMessages::new();
    expected_messages.insert(
        EditorMessage {
            id: ide_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        },
        false,
    );
    expected_messages.insert(
        EditorMessage {
            id: server_id,
            message: EditorMessageContents::LoadFile(path.to_path_buf(), is_current),
        },
        false,
    );
    expected_messages
        .assert_all_messages(codechat_server, TIMEOUT)
        .await;
    codechat_server
        .send_result_loadfile(server_id, Some((EDITED_RAW_TEXT.to_string(), 2.0)))
        .await
        .unwrap();
}

// Return the text which the document showing a file the Client can't edit
// displays -- the simple viewer's contents iframe, or else the page itself --
// along with whether the page has a sidebar. This runs in the Framework's
// document, which outlives the reloads of the documents it inspects.
const SHOWN_FILE_JS: &str = r#"
    const page = document.getElementById("CodeChat-iframe").contentDocument;
    const contents = page.getElementById("CodeChat-contents");
    const shown = contents === null ? page : contents.contentDocument;
    return {
        text: shown?.body?.innerText ?? null,
        hasSidebar: page.getElementById("CodeChat-sidebar") !== null,
    };
"#;

// Wait until the document showing a file which the Client can't edit displays
// the provided text.
#[allow(deprecated)]
async fn wait_for_shown_text(
    driver: &WebDriver,
    // The text to wait for.
    text: &str,
    // True if the page shows a sidebar beside the file.
) -> bool {
    driver.enter_default_frame().await.unwrap();
    let deadline = Instant::now() + TIMEOUT;
    loop {
        let script_ret = driver.execute(SHOWN_FILE_JS, vec![]).await.unwrap();
        let shown = script_ret.json();
        if shown["text"] == text {
            return shown["hasSidebar"].as_bool().unwrap();
        }
        assert!(
            Instant::now() < deadline,
            "Timed out waiting for the text {text:?}; the page shows {shown}."
        );
        sleep(Duration::from_millis(100)).await;
    }
}
