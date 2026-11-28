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
//! `overall_2.rs` - test the overall system
//! ========================================
//!
//! These are functional tests of the overall system, performed by attaching a
//! testing IDE to generate commands then observe results, along with a browser
//! tester.
// Imports
// -------
//
// ### Standard library
use std::path::{Path, PathBuf};

// ### Third-party
use dunce::canonicalize;
use indoc::indoc;
use pretty_assertions::assert_eq;
use thirtyfour::{
    By, Key, WebDriver,
    error::WebDriverError,
    extensions::query::{ElementQueryable, ElementWaitable},
};

// ### Local
use crate::common::{
    CodeChatEditorServerLog, DOC_BLOCK_CSS, TIMEOUT, assert_no_more_messages,
    assert_only_cursor_updates, beginning_of_document, beginning_of_line, click_element_top_left,
    get_version, optional_message, perform_loadfile, select_codechat_iframe, skip_cursor_updates,
    type_text,
};
use crate::make_test;
use code_chat_editor::{
    processing::{
        CodeChatForWeb, CodeMirrorDiff, CodeMirrorDiffable, SourceFileMetadata, StringDiff,
    },
    webserver::{
        CursorPosition, EditorMessage, EditorMessageContents, INITIAL_CLIENT_MESSAGE_ID,
        MESSAGE_ID_INCREMENT, ResultOkTypes, UpdateMessageContents,
    },
};
use test_utils::prep_test_dir;

make_test!(test_4, test_4_core);

// Tests
// -----
async fn test_4_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let path = canonicalize(test_dir.join("test.py")).unwrap();
    let path_str = path.to_str().unwrap().to_string();
    let ide_version = 0.0;
    perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.py",
        Some((
            indoc!(
                "
                    # 1
                    2
                    # 3
                    4
                    # 5
                    "
            )
            .to_string(),
            ide_version,
        )),
        false,
        6.0,
    )
    .await;

    // Target the iframe containing the Client.
    select_codechat_iframe(&driver).await;

    // Switch from one doc block to another. It should produce an update with
    // only cursor/scroll info (no contents).
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;
    let doc_blocks = driver.find_all(By::Css(".CodeChat-doc")).await.unwrap();
    doc_blocks[0].click().await.unwrap();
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

    doc_blocks[1].click().await.unwrap();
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
    assert_eq!(
        msg,
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(3)),
                scroll_position: Some(1.0),
                is_re_translation: false,
                contents: None,
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    doc_blocks[2].click().await.unwrap();
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(5)),
                scroll_position: Some(1.0),
                is_re_translation: false,
                contents: None,
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    //client_id += MESSAGE_ID_INCREMENT;

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

make_test!(test_5, test_5_core);

// Verify that newlines in Mermaid and Graphviz diagrams aren't removed, and
// that equations aren't munged.
async fn test_5_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let path = canonicalize(test_dir.join("test.py")).unwrap();
    let path_str = path.to_str().unwrap().to_string();
    let version = 0.0;
    let orig_text = indoc!(
        "
        # Test.
        #
        # ```graphviz
        # digraph g {
        #   A -> B
        # }
        # ```
        #
        # ```mermaid
        # graph TD
        #   A --> B
        # ```
        #
        # $x$
        "
    )
    .to_string();
    let _server_id = perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.py",
        Some((orig_text.clone(), version)),
        false,
        6.0,
    )
    .await;

    // Target the iframe containing the Client.
    select_codechat_iframe(&driver).await;

    // Focus it. Click its contents, not the enclosing `.CodeChat-doc`, whose
    // top left is covered by the empty indent on most platforms; see
    // `test_xref_optional_content_round_trip_core` in
    // [overall\_5.rs](overall_5.rs).
    let doc_block_contents = driver
        .query(By::Css(".CodeChat-doc-contents"))
        .first()
        .await
        .unwrap();
    click_element_top_left(&driver, &doc_block_contents)
        .await
        .unwrap();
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
    // Wait for it to become clickable before interacting with it, since the
    // switch from the doc block to the TinyMCE editor can leave the element
    // briefly present but not yet interactable.
    tinymce_contents.wait_until().clickable().await.unwrap();
    // Make an edit at the start of the line, since where the click places the
    // caret depends on the font.
    beginning_of_line(&tinymce_contents, "foo").await.unwrap();

    // Verify the updated text.
    //
    // Update the version from the value provided by the client, which varies
    // randomly.
    let msg = skip_cursor_updates(&codechat_server, &mut client_id, &path_str).await;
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
                            to: Some(8),
                            insert: "# fooTest.\n".to_string(),
                        },],
                        doc_blocks: vec![],
                        version,
                    }),
                    version: client_version,
                }),
            })
        }
    );
    let version = client_version;
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // Send new text, which turns into a diff.
    let ide_id = codechat_server
        .send_message_update_plain(path_str.clone(), Some((orig_text, version)), Some(1), None)
        .await
        .unwrap();
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: ide_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );

    // Make another edit, to push any corrupted text back.
    type_text(&driver, &tinymce_contents, "", "bar")
        .await
        .unwrap();
    // Verify the updated text.
    //
    // Update the version from the value provided by the client, which varies
    // randomly. There may be a cursor update preceding it.
    let msg = skip_cursor_updates(&codechat_server, &mut client_id, &path_str).await;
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
                            to: Some(8),
                            insert: "# Tesbart.\n".to_string(),
                        },],
                        doc_blocks: vec![],
                        version,
                    }),
                    version: client_version,
                }),
            })
        }
    );
    //let version = client_version;
    codechat_server.send_result(client_id, None).await.unwrap();
    //client_id += MESSAGE_ID_INCREMENT;

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

make_test!(test_ide_update_not_echoed, test_ide_update_not_echoed_core);

// Verify that text the IDE sends to the doc block TinyMCE is editing isn't sent
// back as an edit when the cursor moves afterwards. TinyMCE records content it
// didn't produce as an undo level on the next navigation key, marking itself
// dirty; see `setTinymceContent` in `CodeChatEditor.mts`. Math, whose
// typesetting also changes TinyMCE's content, has its own test,
// `test_math_not_echoed`.
async fn test_ide_update_not_echoed_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let path = canonicalize(test_dir.join("test.py")).unwrap();
    let path_str = path.to_str().unwrap().to_string();
    let _server_id = perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.py",
        Some(("# Before.\n".to_string(), 0.0)),
        false,
        6.0,
    )
    .await;

    // Target the iframe containing the Client.
    select_codechat_iframe(&driver).await;

    // Focus the doc block, which moves TinyMCE into it. As in `test_5_core`,
    // click its contents rather than the enclosing `.CodeChat-doc`.
    let doc_block_contents = driver
        .query(By::Css(".CodeChat-doc-contents"))
        .first()
        .await
        .unwrap();
    click_element_top_left(&driver, &doc_block_contents)
        .await
        .unwrap();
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
    let tinymce_contents = driver.query(By::Id("TinyMCE-inst")).first().await.unwrap();
    tinymce_contents.wait_until().clickable().await.unwrap();

    // Replace the doc block's text from the IDE, then wait for TinyMCE to show
    // it. The click above may produce more than one cursor-only update; on a
    // loaded machine, the autosave delay may not merge them, so the Client may
    // send another before its reply.
    let ide_id = codechat_server
        .send_message_update_plain(
            path_str.clone(),
            Some(("# After.\n".to_string(), 1.0)),
            None,
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        skip_cursor_updates(&codechat_server, &mut client_id, &path_str).await,
        EditorMessage {
            id: ide_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );
    tinymce_contents
        .wait_until()
        .has_text("After.")
        .await
        .unwrap();

    // Move the cursor without editing. Only the cursor's position should come
    // back.
    tinymce_contents.send_keys(Key::Right).await.unwrap();
    assert_only_cursor_updates(&codechat_server, &mut client_id, &path_str).await;

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

make_test!(
    test_ide_update_not_echoed_doc_only,
    test_ide_update_not_echoed_doc_only_core
);

// The same as `test_ide_update_not_echoed`, but for a CodeChat Editor document,
// where TinyMCE edits the entire file.
async fn test_ide_update_not_echoed_doc_only_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let path = canonicalize(test_dir.join("test.md")).unwrap();
    let path_str = path.to_str().unwrap().to_string();
    perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.md",
        Some(("Before.\n".to_string(), 0.0)),
        false,
        6.0,
    )
    .await;

    // Target the iframe containing the Client.
    select_codechat_iframe(&driver).await;

    // Place the cursor in the document.
    let body_content = driver.query(By::Css(DOC_BLOCK_CSS)).first().await.unwrap();
    click_element_top_left(&driver, &body_content)
        .await
        .unwrap();
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(1)),
                scroll_position: None,
                is_re_translation: false,
                contents: None,
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // Replace the document's text from the IDE, then wait for TinyMCE to show
    // it. As in `test_ide_update_not_echoed_core`, cursor-only updates from the
    // click may precede the Client's reply.
    let ide_id = codechat_server
        .send_message_update_plain(
            path_str.clone(),
            Some(("After.\n".to_string(), 1.0)),
            None,
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        skip_cursor_updates(&codechat_server, &mut client_id, &path_str).await,
        EditorMessage {
            id: ide_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );
    body_content.wait_until().has_text("After.").await.unwrap();

    // Move the cursor without editing. Only the cursor's position should come
    // back.
    body_content.send_keys(Key::Right).await.unwrap();
    assert_only_cursor_updates(&codechat_server, &mut client_id, &path_str).await;

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

make_test!(test_math_not_echoed, test_math_not_echoed_core);

// Verify that typesetting the math TinyMCE holds isn't sent back as an edit, and
// that undoing an edit restores the math's source. TinyMCE records its undo
// levels from its DOM, where math is typeset, so the Client replaces the typeset
// math in each level with its source; see `keepMathUntypesetInUndo` in
// `CodeMirror-integration.mts`. Otherwise, typesetting looks like a change the
// next time TinyMCE records an undo level, such as on a blur or a navigation
// key, and an undo restores MathJax's output, which the Client can't untypeset.
// The Client typesets the contents TinyMCE receives as it moves into a doc
// block, from the IDE, after each save, and after an undo, so this checks all
// four.
async fn test_math_not_echoed_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    assert_math_not_echoed(
        &codechat_server,
        &driver,
        &test_dir,
        "test.py",
        "# ",
        "#TinyMCE-inst",
    )
    .await
}

make_test!(
    test_math_not_echoed_doc_only,
    test_math_not_echoed_doc_only_core
);

// The same as `test_math_not_echoed`, but for a CodeChat Editor document, where
// TinyMCE edits the entire file and receives its first contents as it
// initializes rather than as it moves.
async fn test_math_not_echoed_doc_only_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    assert_math_not_echoed(
        &codechat_server,
        &driver,
        &test_dir,
        "test.md",
        "",
        DOC_BLOCK_CSS,
    )
    .await
}

// ### Support for these tests
//
// Load a file holding one line of text with math, then check that TinyMCE
// doesn't send it back as an edit after each of the typesets which
// `test_math_not_echoed` lists.
async fn assert_math_not_echoed(
    // The Server, through which the test plays the IDE.
    codechat_server: &CodeChatEditorServerLog,
    // The browser showing the Client.
    driver: &WebDriver,
    // The directory holding the file.
    test_dir: &Path,
    // The file to load, whose extension selects the Client's mode.
    file_name: &str,
    // The text preceding each line of the file: a comment delimiter, which
    // makes the line a doc block, or nothing in a CodeChat Editor document.
    line_prefix: &str,
    // CSS selecting TinyMCE once it holds the file's text.
    tinymce_css: &str,
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    let path = canonicalize(test_dir.join(file_name)).unwrap();
    let path_str = path.to_str().unwrap().to_string();
    perform_loadfile(
        codechat_server,
        test_dir,
        file_name,
        Some((format!("{line_prefix}Before $x^2$.\n"), 0.0)),
        false,
        6.0,
    )
    .await;
    select_codechat_iframe(driver).await;

    // Place the cursor in the text. In a source file, this moves TinyMCE into
    // the doc block, which typesets its math. Waiting for the Client's report
    // of the cursor's position also waits for that move to finish; see
    // `isDocBlockPending` in `CodeMirror-integration.mts`.
    let contents = driver
        .query(By::Css(".CodeChat-doc-contents"))
        .first()
        .await?;
    click_element_top_left(driver, &contents).await?;
    let tinymce = driver.query(By::Css(tinymce_css)).first().await?;
    tinymce
        .query(By::Css("mjx-container"))
        .desc("the typeset math")
        .first()
        .await?;
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;
    assert_only_cursor_updates(codechat_server, &mut client_id, &path_str).await;
    // Leaving TinyMCE sends only the cursor's position.
    blur_active_element(driver).await?;
    assert_only_cursor_updates(codechat_server, &mut client_id, &path_str).await;

    // Replace the text from the IDE. Only the new text has emphasis, which
    // identifies the math to wait for.
    let ide_id = codechat_server
        .send_message_update_plain(
            path_str.clone(),
            Some((format!("{line_prefix}*After* $y^2$.\n"), 1.0)),
            None,
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        skip_cursor_updates(codechat_server, &mut client_id, &path_str).await,
        EditorMessage {
            id: ide_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );
    tinymce
        .query(By::Css("em ~ * mjx-container"))
        .desc("the new text's typeset math")
        .first()
        .await?;
    assert_only_cursor_updates(codechat_server, &mut client_id, &path_str).await;
    // Moving the cursor without editing sends only its position.
    tinymce.send_keys(Key::Right).await?;
    assert_only_cursor_updates(codechat_server, &mut client_id, &path_str).await;

    // Edit, which the Client saves; saving untypesets, then retypesets, the
    // math.
    tinymce.send_keys("z").await?;
    let msg = skip_cursor_updates(codechat_server, &mut client_id, &path_str).await;
    let edited = edited_text(&msg);
    assert_eq!(msg.id, client_id);
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;
    assert_only_cursor_updates(codechat_server, &mut client_id, &path_str).await;
    // Leaving TinyMCE again sends only the cursor's position.
    blur_active_element(driver).await?;
    assert_only_cursor_updates(codechat_server, &mut client_id, &path_str).await;

    // Undo the edit, which restores the text the IDE sent; the Client saves
    // this, then typesets its math.
    let undo_modifier = if cfg!(target_os = "macos") {
        Key::Command
    } else {
        Key::Control
    };
    tinymce.send_keys(undo_modifier + "z").await?;
    let msg = skip_cursor_updates(codechat_server, &mut client_id, &path_str).await;
    assert_eq!(edited_text(&msg), edited.replacen('z', "", 1));
    assert_eq!(msg.id, client_id);
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;
    tinymce
        .query(By::Css("em ~ * mjx-container"))
        .desc("the restored text's typeset math")
        .first()
        .await?;
    assert_only_cursor_updates(codechat_server, &mut client_id, &path_str).await;
    // Leaving TinyMCE after the undo sends only the cursor's position.
    blur_active_element(driver).await?;
    assert_only_cursor_updates(codechat_server, &mut client_id, &path_str).await;

    assert_no_more_messages(codechat_server).await;

    Ok(())
}

// Return the text which an edit from the Client gives the IDE: the whole file,
// or the text which its diff inserts.
fn edited_text(
    // The Client's `Update` holding the edit.
    msg: &EditorMessage,
    // That text. This panics if `msg` holds no edit.
) -> String {
    let EditorMessageContents::Update(UpdateMessageContents {
        contents: Some(CodeChatForWeb { source, .. }),
        ..
    }) = &msg.message
    else {
        panic!("Expected an edit: {msg:#?}");
    };
    match source {
        CodeMirrorDiffable::Plain(plain) => plain.doc.clone(),
        CodeMirrorDiffable::Diff(diff) => diff
            .doc
            .iter()
            .map(|change| change.insert.as_str())
            .collect(),
    }
}

// Move the focus out of the element holding it. Leaving TinyMCE makes it record
// an undo level.
async fn blur_active_element(
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
    // WebDriver's errors.
) -> Result<(), WebDriverError> {
    driver
        .execute("document.activeElement.blur();", Vec::new())
        .await?;
    Ok(())
}

make_test!(test_6, test_6_core);

// Verify that edits in document-only mode don't result in data corruption.
async fn test_6_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let path = canonicalize(test_dir.join("test.md")).unwrap();
    let path_str = path.to_str().unwrap().to_string();
    let version = 0.0;
    let orig_text = indoc!(
        "
        * a

        b
        "
    )
    .to_string();
    perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.md",
        Some((orig_text.clone(), version)),
        false,
        6.0,
    )
    .await;

    // Target the iframe containing the Client.
    select_codechat_iframe(&driver).await;

    // Check the content.
    let body_content = driver.query(By::Css(DOC_BLOCK_CSS)).first().await.unwrap();
    click_element_top_left(&driver, &body_content)
        .await
        .unwrap();
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(1)),
                scroll_position: None,
                is_re_translation: false,
                contents: None,
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // Perform edits at the beginning of the document. See
    // `overall_common::beginning_of_document` for why this can't just be a
    // plain OS-specific key combo on macOS.
    beginning_of_document(&body_content, "a").await.unwrap();
    // Sometimes, cursor updates get sent before the edit.
    let msg = skip_cursor_updates(&codechat_server, &mut client_id, &path_str).await;
    let client_version = get_version(&msg);
    assert_eq!(
        msg,
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(1)),
                scroll_position: None,
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: "markdown".to_string(),
                    },
                    source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                        doc: vec![StringDiff {
                            from: 0,
                            to: Some(4),
                            insert: "* aa\n".to_string(),
                        },],
                        doc_blocks: vec![],
                        version,
                    }),
                    version: client_version,
                }),
            })
        }
    );
    let version = client_version;
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // Send new text, which turns into a diff.
    let ide_id = codechat_server
        .send_message_update_plain(
            path_str.clone(),
            Some((
                indoc!(
                    "
                    * aaa

                    b
                    "
                )
                .to_string(),
                version,
            )),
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
    //ide_id += MESSAGE_ID_INCREMENT;

    // Verify the updated text.
    assert_eq!(
        body_content.inner_html().await.unwrap(),
        "<ul><li>aaa</li></ul><p>b</p>"
    );

    // Get a final cursor update.
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.clone(),
                cursor_position: Some(CursorPosition::Line(1)),
                scroll_position: None,
                is_re_translation: false,
                contents: None,
            })
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    //client_id += MESSAGE_ID_INCREMENT;

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}
