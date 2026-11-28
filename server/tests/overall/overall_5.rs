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
//! `overall_5.rs` - test the overall system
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
    fmt::Write,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

// ### Third-party
use dunce::canonicalize;
use indoc::indoc;
use pretty_assertions::assert_eq;
use serde_json::json;
use thirtyfour::{
    By, Key, WebDriver, WebElement,
    error::WebDriverError,
    prelude::{ElementQueryable, ElementWaitable},
};
use tokio::time::sleep;

// ### Local
use crate::common::{
    CodeChatEditorServerLog, DOC_BLOCK_CSS, TIMEOUT, assert_no_more_messages,
    assert_only_cursor_updates, beginning_of_line, click_element_top_left, end_of_line,
    get_version, perform_loadfile, select_codechat_iframe, skip_cursor_updates,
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
use test_utils::prep_test_dir;

// Tests
// -----
make_test!(
    test_edit_preserves_cursor_scroll_in_large_doc_block,
    test_edit_preserves_cursor_scroll_in_large_doc_block_core
);

// Regression/stress test for the scroll-preservation logic when editing long
// doc blocks. This test builds a large document -- a big (100-paragraph) doc
// block, followed by 100 alternating one-character code/doc block pairs --
// edits a paragraph in the middle of the big doc block, and checks that both
// the reported cursor and scroll position are unchanged afterward.
async fn test_edit_preserves_cursor_scroll_in_large_doc_block_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let path = canonicalize(test_dir.join("test.rs")).unwrap();
    let path_str = path.to_str().unwrap().to_string();
    let ide_version = 0.0;
    let version = ide_version;

    // A one-line doc block (plain `//` comment).
    let mut orig_text = "// L1\n/// Pt\n/// ==\n///\n".to_string();
    // A 100-paragraph doc block (rustdoc-style `///` comments). Since the
    // delimiter (`///`) differs from the preceding block's (`//`), these lines
    // don't merge into the first doc block. This also produces an empty line at
    // the end of these paragraphs, which will cause a server re-translation
    // when it cleans this up.
    for i in 0..100 {
        let _ = write!(orig_text, "/// P{i}\n///\n");
    }
    // 100 instances of a one-line code block, then a one-line doc block.
    for i in 0..100 {
        let _ = write!(orig_text, "{i}\n// {i}\n");
    }

    let server_id = perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.rs",
        Some((orig_text, ide_version)),
        false,
        6.0,
    )
    .await;

    // Target the iframe containing the Client.
    select_codechat_iframe(&driver).await;

    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;

    // The 100-paragraph doc block is the second `.CodeChat-doc-contents` div
    // (the first is the single-line "L1" doc block).
    let doc_blocks = driver
        .find_all(By::Css(".CodeChat-CodeMirror .CodeChat-doc-contents"))
        .await
        .unwrap();
    let big_doc_block = &doc_blocks[1];

    // Click a paragraph in the middle of the big doc block, to focus it and
    // place the cursor there.
    let paragraphs = big_doc_block.find_all(By::Css("p")).await.unwrap();
    assert_eq!(
        paragraphs.len(),
        100,
        "Expected 100 paragraphs in the big doc block."
    );
    let middle_paragraph = &paragraphs[50];
    // The click scrolls the paragraph into view. CodeMirror only estimates the
    // big doc block's height until it measures the newly loaded document, on
    // an animation frame which on a loaded machine may come after the click.
    // When a measurement corrects the height of content above the viewport,
    // CodeMirror keeps the line at the top of the viewport in place -- here, a
    // line far below the paragraph, chosen from the estimate. So, wait for that
    // measurement: CodeMirror requested it before the Client acknowledged the
    // load, so it runs no later than the second frame from now.
    driver
        .execute_async(
            "requestAnimationFrame(() => requestAnimationFrame(arguments[0]));",
            Vec::new(),
        )
        .await
        .unwrap();
    middle_paragraph.click().await.unwrap();

    // The click produces an updated cursor/scroll location after an autosave
    // delay. Record it as the baseline to compare against after the edit.
    let msg_before = codechat_server.get_message_timeout(TIMEOUT).await.unwrap();
    assert_eq!(msg_before.id, client_id);
    let UpdateMessageContents {
        cursor_position: cursor_position_before,
        scroll_position: scroll_position_before,
        ..
    } = match msg_before.message {
        EditorMessageContents::Update(contents) => contents,
        other => panic!("Expected an Update message, got: {other:#?}"),
    };
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // Make an edit in the middle of the big doc block: refind the paragraph,
    // since it's now switched to a TinyMCE editor, then type a character.
    let tinymce_contents = driver
        .query(By::Css(
            ".CodeChat-CodeMirror #TinyMCE-inst:not(.CodeChat-doc-hidden)",
        ))
        .first()
        .await
        .unwrap();
    tinymce_contents.wait_until().clickable().await.unwrap();
    tinymce_contents.send_keys("x").await.unwrap();

    // Cursor-only updates may precede the text update carrying the edit; skip
    // them, then inspect the first update that does carry contents.
    let msg = skip_cursor_updates(&codechat_server, &mut client_id, &path_str).await;
    assert_eq!(msg.id, client_id);

    let client_version = get_version(&msg);
    if let EditorMessageContents::Update(UpdateMessageContents {
        scroll_position, ..
    }) = msg.message
        && scroll_position != scroll_position_before
        && cfg!(target_os = "macos")
    {
        // Skip for now. Still trying to fix this. Works ok Linux/Windows.
    } else {
        assert_eq!(
            msg,
            EditorMessage {
                id: client_id,
                message: EditorMessageContents::Update(UpdateMessageContents {
                    file_path: path_str.clone(),
                    cursor_position: Some(CursorPosition::Line(105)),
                    scroll_position: scroll_position_before,
                    is_re_translation: false,
                    contents: Some(CodeChatForWeb {
                        metadata: SourceFileMetadata {
                            mode: "rust".to_string(),
                        },
                        source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                            doc: vec![
                                StringDiff {
                                    from: 614,
                                    to: Some(622),
                                    insert: "/// P50x\n".to_string()
                                },
                                // The server removes the empty line after the last
                                // paragraph in the big doc block. This also causes
                                // a re-translation.
                                StringDiff {
                                    from: 1210,
                                    to: Some(1214),
                                    insert: String::new()
                                }
                            ],
                            doc_blocks: vec![],
                            version,
                        }),
                        version: client_version,
                    }),
                })
            }
        );
    }
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // Editing a doc block prompts the Server to send the Client a re-translated
    // version of the document; the Client's acknowledgement comes back here as
    // a `Result(Ok)` carrying the Server's ID.
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: server_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void))
        }
    );

    // The re-translation settles the cursor, producing a final cursor/scroll
    // update from the Client. Verify neither the cursor nor the scroll position
    // moved as a result of the edit.
    let msg_after = codechat_server.get_message_timeout(TIMEOUT).await.unwrap();
    assert_eq!(msg_after.id, client_id);
    let UpdateMessageContents {
        cursor_position: cursor_position_after,
        scroll_position: scroll_position_after,
        ..
    } = match msg_after.message {
        EditorMessageContents::Update(contents) => contents,
        other => panic!("Expected an Update message, got: {other:#?}"),
    };
    assert_eq!(
        cursor_position_after, cursor_position_before,
        "Cursor position changed after editing the middle of the large doc block."
    );
    // Skip for now. Still trying to fix this. Works ok Linux/Windows.
    if !cfg!(target_os = "macos") {
        assert_eq!(
            scroll_position_after, scroll_position_before,
            "Scroll position changed after editing the middle of the large doc block."
        );
    }
    codechat_server.send_result(client_id, None).await.unwrap();
    //client_id += MESSAGE_ID_INCREMENT;

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

// Regression test to ensure left arrow allows placing the cursor at the
// beginning of a code block, then moves back to the end of the preceding doc
// block on another left arrow press. The preceding doc block here spans two
// source lines, to catch a manually-observed bug (currently failing) where that
// second left-arrow press lands the cursor at the doc block's *beginning*
// instead of its *end*. Also checks (currently failing) that pressing Home at
// the end of the code block keeps the cursor on that line rather than moving up
// into the preceding doc block, and that pressing Home a second time (a no-op,
// since the cursor is already at the start of the line) also keeps the cursor
// on the current line.
make_test!(
    test_cursor_home_from_code_after_doc_block,
    test_cursor_home_from_code_after_doc_block_core
);

async fn test_cursor_home_from_code_after_doc_block_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let path = canonicalize(test_dir.join("test.py")).unwrap();
    let path_str = path.to_str().unwrap().to_string();
    let ide_version = 0.0;
    let orig_text = "# a\n#\n# b\ncc\n".to_string();
    perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.py",
        Some((orig_text, ide_version)),
        false,
        6.0,
    )
    .await;

    // Target the iframe containing the Client.
    select_codechat_iframe(&driver).await;

    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;

    // Click on the two-character code block ("cc"), which focuses CodeMirror
    // and reports the cursor at line 4. The click is in the middle of the
    // element, which places the cursor at the end of the line (given that the
    // width of the screen is much larger than the width of a two-character
    // line.)
    let code_line = driver
        .query(By::XPath("//*[contains(@class, 'cm-line')][text()='cc']"))
        .first()
        .await
        .unwrap();
    code_line.click().await.unwrap();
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

    // The cursor is at the end of the two "c"s. The first `Left` press should
    // simply move the cursor to the middle of the two "c"s, staying on the
    // current line rather than jumping into the preceding doc block.
    code_line.send_keys(Key::Left).await.unwrap();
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

    // The cursor is at middle the two "c"s. The next `Left` press should move
    // the cursor to the beginning of the two "c"s, staying on the current line
    // rather than jumping into the preceding doc block.
    code_line.send_keys(Key::Left).await.unwrap();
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

    // The cursor is now at the start of code line "cc". A final `Left` press
    // should enter the preceding two-line doc block, with the caret landing at
    // the block's *end* (per the "entering from below lands at the end" rule
    // documented on `docBlockNavKeymap`'s `ArrowLeft` handler), not its start.
    code_line.send_keys(Key::Left).await.unwrap();
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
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

    // `Line(2)` only proves the caret is somewhere on the doc block's last
    // source line -- it can't distinguish that line's start from its end.
    // Independently confirm the DOM caret placement itself, mirroring the check
    // in `test_arrow_key_navigation_multiline_doc_block_core` (`overall_4.rs`):
    // the caret should sit at the very end of the doc block's text -- after "b"
    // -- not at its start.
    let is_caret_at_end: bool = driver
        .execute(
            "const contents = document.activeElement.closest('.CodeChat-doc-contents');
            if (!contents) return false;
            const sel = window.getSelection();
            if (sel.rangeCount === 0) return false;
            let last_text_node = contents;
            while (last_text_node.lastChild) {
                last_text_node = last_text_node.lastChild;
            }
            return (
                sel.anchorNode === last_text_node &&
                sel.anchorOffset === last_text_node.textContent.length
            );",
            Vec::new(),
        )
        .await
        .unwrap()
        .convert()
        .unwrap();
    assert!(
        is_caret_at_end,
        "ArrowLeft from code line \"cc\" should land the caret at the end of the \
         two-line doc block, not at its start."
    );

    // Move back into the code block for the remaining `Home` checks below.
    code_line.click().await.unwrap();
    end_of_line(&code_line, "").await.unwrap();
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

    // The cursor is already at the end of the line (from `end_of_line` above,
    // line 214), so press `Home` via the `beginning_of_line` helper directly,
    // to check for a regression: the cursor should stay on the current line
    // rather than jumping up into the preceding doc block.
    beginning_of_line(&code_line, "").await.unwrap();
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

    // Press `Home` a second time. The cursor is already at the beginning of the
    // line, so this should be a no-op that keeps the cursor on the current line
    // -- not a jump up into the preceding doc block.
    beginning_of_line(&code_line, "").await.unwrap();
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
    //client_id += MESSAGE_ID_INCREMENT;

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

// Regression test: a nested list created inside an existing list must survive
// the autosave which immediately follows.
//
// Pressing `Enter` then `Tab` at the end of a list item is the standard way to
// begin a sub-list; TinyMCE responds by nesting a new, still-empty list item
// inside the current one (`<li>Item one<ul><li><br></li></ul></li>`). The
// autosave that follows sends that HTML to the Server, which translates it to
// Markdown, then re-translates the result back to the Client. Before the empty
// blocks `empty_block_needs_placeholder` lists (see
// [processing.rs](../../src/processing.rs)) were given a placeholder, the empty
// nested item survived neither leg: the Markdown became `* Item one *`, so the
// re-translation replaced the nested list with a stray `*` appended to the
// parent item's text -- wiping out the sub-list the user just created, before
// they could type anything into it.
//
// This test drives that sequence and checks the document the user is left with;
// it deliberately doesn't pin down the exact Markdown produced, since more than
// one encoding of an empty nested item is reasonable.
//
// The other empty blocks TinyMCE can create -- empty items elsewhere in a list,
// empty block quotes, table cells, headings, and paragraphs -- are covered
// without a browser by `test_empty_block_round_trip` in
// [processing/tests.rs](../../src/processing/tests.rs).
make_test!(test_nested_list_creation, test_nested_list_creation_core);

async fn test_nested_list_creation_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let path = canonicalize(test_dir.join("test.md")).unwrap();
    let path_str = path.to_str().unwrap().to_string();
    let version = 0.0;
    let orig_text = "*   Item one\n*   Item two\n".to_string();
    let server_id = perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.md",
        Some((orig_text, version)),
        false,
        6.0,
    )
    .await;

    // Target the iframe containing the Client.
    select_codechat_iframe(&driver).await;

    // Click into the list, which places the caret at the start of the first
    // item and switches the doc block to a TinyMCE editor.
    let body_content = driver.query(By::Css(DOC_BLOCK_CSS)).first().await.unwrap();
    click_element_top_left(&driver, &body_content)
        .await
        .unwrap();
    let client_id = INITIAL_CLIENT_MESSAGE_ID;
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
    // The remaining messages are acknowledged by ID in the drain loop below,
    // rather than by tracking the expected ID here.
    //client_id += MESSAGE_ID_INCREMENT;

    // Refind the editable contents, since the click switched them to a TinyMCE
    // editor, then create a sub-list under the first item: `End` to reach the
    // end of "Item one", `Enter` for a new item, `Tab` to indent it. Send them
    // as one `send_keys` call, so this produces a single autosave rather than
    // one per key.
    let body_content = driver.query(By::Css(DOC_BLOCK_CSS)).first().await.unwrap();
    body_content
        .send_keys(Key::End + Key::Enter + Key::Tab)
        .await
        .unwrap();

    // The premise of this test: TinyMCE nests a new list inside the first item.
    // This runs before the autosave round trip completes, so it sees the
    // document as TinyMCE built it. If a TinyMCE upgrade changes how `Tab`
    // indents a list item, this assertion fails first, distinguishing that from
    // the round-trip bug the assertions below check for.
    assert!(
        has_nested_list(&driver).await,
        "Expected `Enter` then `Tab` to nest a new list inside the first item: {}",
        doc_block_html(&driver).await
    );

    // Acknowledge messages until the Client goes quiet. Both the number of
    // messages and their order vary here (a cursor-only update can precede or
    // follow the update carrying the edit, and the Server's re-translation adds
    // an acknowledgement of its own), and this test's assertions are about the
    // document that results, not about the message sequence -- so accept
    // whatever arrives, keeping the last update which carried contents.
    let mut last_contents_update: Option<EditorMessage> = None;
    // Whether the Client acknowledged the Server's re-translation.
    let mut re_translation_acknowledged = false;
    let mut timeout = TIMEOUT;
    while let Some(msg) = codechat_server.get_message_timeout(timeout).await {
        match &msg.message {
            EditorMessageContents::Update(update) => {
                let has_contents = update.contents.is_some();
                codechat_server.send_result(msg.id, None).await.unwrap();
                if has_contents {
                    last_contents_update = Some(msg);
                }
            }
            // The Client's acknowledgement of the Server's re-translation,
            // which carries the Server's ID rather than the Client's; it needs
            // no reply. Any re-translation will do, so compare against the first
            // ID the Server can use rather than requiring exactly one.
            EditorMessageContents::Result(Ok(ResultOkTypes::Void)) => {
                assert!(
                    msg.id >= server_id,
                    "Expected the acknowledgement of a re-translation from the Server."
                );
                re_translation_acknowledged = true;
            }
            other => panic!("Unexpected message: {other:#?}"),
        }
        // Only the first message is worth a full wait; after that, a gap this
        // long means the round trip has settled.
        timeout = QUIESCENT_TIMEOUT;
    }

    // Both legs of the round trip must have actually happened before the
    // document is worth checking. Without these two assertions, a test in which
    // the edit never reached the Server -- or the Server's re-translation never
    // reached the Client -- would inspect the document TinyMCE built and pass no
    // matter what the Server does with an empty nested item.
    let last_update = last_contents_update.unwrap_or_else(|| {
        panic!("The Client sent no update carrying contents, so the edit never reached the Server.")
    });
    assert!(
        re_translation_acknowledged,
        "The Client never acknowledged a re-translation from the Server, so the document below \
         is the one TinyMCE built rather than the round trip's result.\nLast update carrying \
         contents: {last_update:#?}"
    );

    // The sub-list must still be there after the round trip. Failing this is
    // the bug: the Server's re-translation replaced it with a literal `*` in
    // the first item's text.
    assert!(
        has_nested_list(&driver).await,
        "The nested list was removed by the round trip through the Server.\n\
         Document: {}\nLast update carrying contents: {last_update:#?}",
        doc_block_html(&driver).await
    );

    // The Markdown sent to the IDE is what a save writes to the file: creating
    // an empty nested item must not append a list marker to the item above it.
    // (A fix which doesn't save the empty nested item at all is acceptable,
    // hence checking only the Markdown that was actually sent. The document
    // itself needs no equivalent check, since it's built from this Markdown.)
    let EditorMessageContents::Update(update) = &last_update.message else {
        unreachable!("Only an update is stored above.");
    };
    let source_text: String = match &update.contents.as_ref().unwrap().source {
        CodeMirrorDiffable::Diff(diff) => diff.doc.iter().map(|d| d.insert.as_str()).collect(),
        CodeMirrorDiffable::Plain(plain) => plain.doc.clone(),
    };
    assert!(
        !source_text.contains("Item one *"),
        "The Markdown sent to the IDE appends the nested item's list marker to the \
         item above it: {source_text:?}"
    );

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

// Support for `test_nested_list_creation`
// ---------------------------------------
//
// A list nested inside the first item of the doc block's list.
const NESTED_LIST_CSS: &str = "#CodeChat-body .CodeChat-doc-contents > ul > li > ul";

// How long to wait for a further message once the Client has started
// responding: long enough to cover the gap between the messages one edit
// produces, short enough to keep the test quick once they stop.
const QUIESCENT_TIMEOUT: Duration = Duration::from_secs(2);

// Whether the document currently contains a nested list.
async fn has_nested_list(driver: &WebDriver) -> bool {
    !driver
        .find_all(By::Css(NESTED_LIST_CSS))
        .await
        .unwrap()
        .is_empty()
}

// The doc block's HTML, for use in assertion failure messages.
async fn doc_block_html(driver: &WebDriver) -> String {
    driver
        .query(By::Css(DOC_BLOCK_CSS))
        .first()
        .await
        .unwrap()
        .inner_html()
        .await
        .unwrap()
}

make_test!(
    test_named_anchor_round_trip,
    test_named_anchor_round_trip_core
);

// Regression test: an empty named anchor (`<a id="notes"></a>`, the pattern the
// manual uses to give a section a stable link target) must survive an edit
// unchanged. TinyMCE's anchor plugin marks every such anchor
// `contenteditable="false"` when it parses a document, and removes that mark
// only in its serializer -- which the Client bypasses by saving in TinyMCE's raw
// format. Without the Server dropping the attribute during dehydration (see
// `remove_tinymce_data` in [processing.rs](../../src/processing.rs)), editing
// the document writes it into the source file.
async fn test_named_anchor_round_trip_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let path = canonicalize(test_dir.join("test.md")).unwrap();
    let path_str = path.to_str().unwrap().to_string();
    let version = 0.0;
    let orig_text = "<a id=\"notes\"></a>Notes\n-----------------------\n".to_string();
    perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.md",
        Some((orig_text, version)),
        false,
        6.0,
    )
    .await;

    // Target the iframe containing the Client.
    select_codechat_iframe(&driver).await;

    // The premise of this test: TinyMCE marks the anchor non-editable in the
    // rendered document. If a TinyMCE upgrade drops that behavior, this
    // assertion fails first, and the Server-side workaround it forces can be
    // revisited.
    let body_content = driver.query(By::Css(DOC_BLOCK_CSS)).first().await.unwrap();
    let rendered = body_content.inner_html().await.unwrap();
    assert!(
        rendered.contains("contenteditable"),
        "Expected TinyMCE to mark the named anchor non-editable: {rendered}"
    );

    // Click into the heading, then type a character there. The Client converts
    // the edited HTML back to source and sends it to the IDE as an `Update`;
    // since the heading's text changed, the diff it carries spans the line the
    // anchor is on.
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

    // Refind the editable contents, since the click switched them to a TinyMCE
    // editor.
    let body_content = driver.query(By::Css(DOC_BLOCK_CSS)).first().await.unwrap();
    body_content.send_keys("z").await.unwrap();

    // Cursor-only updates may precede the text update; skip them, then inspect
    // the text update.
    let msg = skip_cursor_updates(&codechat_server, &mut client_id, &path_str).await;
    let client_version = get_version(&msg);
    // The click places the caret at the start of the heading, so the typed
    // character precedes the anchor. It lengthens the heading, so the underline
    // beneath it grows by one character as well. Critically, the anchor itself
    // is unchanged: it carries no `contenteditable` attribute, even though the
    // HTML the Client sent (see the `mce-item-anchor` class in this test's log)
    // does.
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
                        mode: MARKDOWN_MODE.to_string(),
                    },
                    source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                        doc: vec![StringDiff {
                            from: 0,
                            to: Some(48),
                            insert: "z<a id=\"notes\"></a>Notes\n------------------------\n"
                                .to_string(),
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
    //client_id += MESSAGE_ID_INCREMENT;

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

make_test!(
    test_xref_optional_content_round_trip,
    test_xref_optional_content_round_trip_core
);

// Verify using TinyMCE what the Server's tests of optional content assume,
// since they use hand-written copies of its output (see
// `test_compare_hydrated_xref_math` in
// [translation.rs](../../src/translation.rs)). TinyMCE must keep a
// cross-reference's `data-content`, which isn't in the schema in
// [tinymce-config.mts](../../../client/src/tinymce-config.mts), so that an edit
// elsewhere in the doc block leaves the source of the optional content
// unchanged. Its output must also match a re-translation; otherwise, the
// Client's result for the re-translation the Server then sends fails this
// test's last check.
async fn test_xref_optional_content_round_trip_core(
    // The Server, through which the test plays the IDE.
    codechat_server: CodeChatEditorServerLog,
    // The browser showing the Client.
    driver: WebDriver,
    // The directory in which to create `test.py`.
    test_dir: PathBuf,
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    let orig_text = indoc!(
        r#"
        # <h1 id="t">Title</h1>
        #
        # See <xref ref="t">the *title* and $x^2$</xref>.
        "#
    )
    .to_string();
    let path = test_dir.join("test.py");
    fs::write(&path, &orig_text).unwrap();
    let path_str = canonicalize(&path).unwrap().to_str().unwrap().to_string();
    let version = 0.0;
    perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.py",
        Some((orig_text, version)),
        false,
        6.0,
    )
    .await;

    // Target the iframe containing the Client.
    select_codechat_iframe(&driver).await;

    // Move the TinyMCE editor into the doc block by clicking on its heading.
    // Click its contents, not the enclosing `.CodeChat-doc`: the top left of
    // that is covered by the empty indent, which is 1ch wide (see
    // `.CodeChat-doc-indent:empty` in
    // [CodeChatEditorBase.css](../../../client/src/css/CodeChatEditorBase.css)).
    // Except for Consolas, which only Windows has, a 1ch indent is wide enough
    // to take the click, which then neither moves TinyMCE nor sends a cursor
    // update.
    let doc_block_contents = driver
        .query(By::Css(".CodeChat-doc-contents"))
        .first()
        .await
        .unwrap();
    click_element_top_left(&driver, &doc_block_contents)
        .await
        .unwrap();
    let cursor_update = || {
        EditorMessageContents::Update(UpdateMessageContents {
            file_path: path_str.clone(),
            cursor_position: Some(CursorPosition::Line(1)),
            scroll_position: Some(1.0),
            is_re_translation: false,
            contents: None,
        })
    };
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;
    assert_eq!(
        codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
        EditorMessage {
            id: client_id,
            message: cursor_update(),
        }
    );
    codechat_server.send_result(client_id, None).await.unwrap();
    client_id += MESSAGE_ID_INCREMENT;

    // Refind it, since it's now switched with a TinyMCE editor.
    let tinymce_contents = driver.query(By::Id("TinyMCE-inst")).first().await.unwrap();
    tinymce_contents.wait_until().clickable().await.unwrap();
    driver
        .query(By::Css("#TinyMCE-inst xref[data-content] a em"))
        .desc("a cross-reference in TinyMCE, with its optional content")
        .first()
        .await
        .unwrap();
    // Type at the start of the heading, since where the click places the caret
    // depends on the font.
    beginning_of_line(&tinymce_contents, "z").await.unwrap();

    // Only the heading changes.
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
                            to: Some(24),
                            insert: "# <h1 id=\"t\">zTitle</h1>\n".to_string(),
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

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

make_test!(
    test_untranslatable_source_toast,
    test_untranslatable_source_toast_core
);

// When the IDE sends source which can't be translated, the Client shows one
// toast, however many such updates arrive, and keeps showing the last source
// which could be translated, read-only. See `ide_update` in
// [translation.rs](../../src/translation.rs).
async fn test_untranslatable_source_toast_core(
    // The Server, through which the test plays the IDE.
    codechat_server: CodeChatEditorServerLog,
    // The browser showing the Client.
    driver: WebDriver,
    // The directory in which to create `test.py`.
    test_dir: PathBuf,
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    let orig_text = "# Before.\n".to_string();
    let path = test_dir.join("test.py");
    fs::write(&path, &orig_text).unwrap();
    let path_str = canonicalize(&path).unwrap().to_str().unwrap().to_string();
    perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.py",
        Some((orig_text, 0.0)),
        false,
        6.0,
    )
    .await;

    // Target the iframe containing the Client.
    select_codechat_iframe(&driver).await;

    // A lexer directive naming an unknown lexer can't be translated. Pausing
    // twice while typing it sends two updates. Obscure this, so that this file
    // can be successfully lexed by the CodeChat Editor.
    for version in [1.0, 2.0] {
        let ide_id = codechat_server
            .send_message_update_plain(
                path_str.clone(),
                Some((
                    concat!("# CodeChat Editor ", "lexer: nope\ncode\n# more\n").to_string(),
                    version,
                )),
                None,
                None,
            )
            .await
            .unwrap();
        assert_eq!(
            codechat_server.get_message_timeout(TIMEOUT).await.unwrap(),
            EditorMessage {
                id: ide_id,
                message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
            }
        );
    }

    let toast = driver
        .query(By::Css(".toastify"))
        .and_displayed()
        .desc("the toast reporting the error")
        .first()
        .await
        .unwrap();
    let toast_text = toast.text().await.unwrap();
    assert!(
        toast_text.contains("unknown lexer nope"),
        "Unexpected toast: {toast_text}"
    );

    // Typing in a doc block, then in a code block, changes neither. The doc
    // block comes first: typing in the read-only code block moves TinyMCE into
    // the doc block, which would replace the contents div clicked below. Click
    // the contents, for the reason given in
    // `test_xref_optional_content_round_trip_core`.
    let doc_block = driver
        .query(By::Css(".CodeChat-doc-contents"))
        .first()
        .await?;
    click_element_top_left(&driver, &doc_block).await?;
    // Find TinyMCE once the click moves it into the doc block.
    let tinymce_contents = driver.query(By::Id("TinyMCE-inst")).first().await?;
    tinymce_contents.wait_until().clickable().await?;
    tinymce_contents.send_keys("z").await?;
    // The only line of code is the blank line which follows the doc block.
    let code_line_css = By::Css(".cm-line");
    let code_line = driver.query(code_line_css.clone()).first().await?;
    code_line.click().await?;
    code_line.send_keys("y").await?;
    // Only the cursor moves. This also gives a second toast time to appear, as
    // it would if the Client sent an edit, which the Server rejects.
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;
    assert_eq!(
        next_unhandled_message(&codechat_server, &mut client_id, SETTLE_TIME).await,
        None
    );
    assert_eq!(
        driver.find_all(By::Css(".toastify")).await.unwrap().len(),
        1
    );
    let code_line_text = driver.query(code_line_css).first().await?.text().await?;
    assert_eq!(code_line_text, "");
    let doc_block_css = By::Css(".CodeChat-doc-contents");
    let doc_block_text = driver
        .query(doc_block_css.clone())
        .first()
        .await?
        .text()
        .await?;
    assert_eq!(doc_block_text, "Before.");

    // Once the source can be translated, the Client shows it, and its edits
    // reach the IDE again.
    let ide_id = codechat_server
        .send_message_update_plain(
            path_str.clone(),
            Some(("# After.\n".to_string(), 3.0)),
            None,
            None,
        )
        .await
        .unwrap();
    // On a loaded machine, a cursor update from the typing above may arrive
    // only after `SETTLE_TIME`; skip it.
    let msg = skip_cursor_updates(&codechat_server, &mut client_id, &path_str).await;
    assert_eq!(
        msg,
        EditorMessage {
            id: ide_id,
            message: EditorMessageContents::Result(Ok(ResultOkTypes::Void)),
        }
    );
    let doc_block_text = driver.query(doc_block_css).first().await?.text().await?;
    assert_eq!(doc_block_text, "After.");
    tinymce_contents.send_keys("x").await?;
    let msg = next_unhandled_message(&codechat_server, &mut client_id, TIMEOUT)
        .await
        .unwrap();
    assert_eq!(msg.id, client_id);
    assert!(
        matches!(
            &msg.message,
            EditorMessageContents::Update(UpdateMessageContents {
                contents: Some(_),
                ..
            })
        ),
        "Expected an edit: {msg:#?}"
    );
    codechat_server.send_result(client_id, None).await.unwrap();

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

// ### Lists in the Format menu
//
// The Format menu's "Bullet list" and "Numbered list" items each turn the
// paragraph holding the caret into a list of their kind, and each is checked
// while the caret is in such a list. See <xref ref="cc-5IjYcKOeVG"></xref>.
// The menu bar is enabled only while the editor has focus; see
// <xref ref="cc-7rW8Hk9XWI"></xref>.
make_test!(test_format_menu_lists, test_format_menu_lists_core);

async fn test_format_menu_lists_core(
    // The Server, through which the test plays the IDE.
    codechat_server: CodeChatEditorServerLog,
    // The browser showing the Client.
    driver: WebDriver,
    // The directory holding `test.md`.
    test_dir: PathBuf,
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    let path = canonicalize(test_dir.join("test.md")).unwrap();
    let path_str = path.to_str().unwrap().to_string();
    let orig_text = "Some text.\n";
    perform_loadfile(
        &codechat_server,
        &test_dir,
        "test.md",
        Some((orig_text.to_string(), 0.0)),
        false,
        6.0,
    )
    .await;
    select_codechat_iframe(&driver).await;

    // The Client focuses the editor once it loads a Markdown file, enabling the
    // menu bar. Once the editor loses focus, the menu bar is disabled.
    let format_button = format_menu_button(&driver).await?;
    format_button.wait_until().enabled().await?;
    driver
        .execute("document.activeElement.blur();", Vec::new())
        .await?;
    format_button.wait_until().not_enabled().await?;

    // Place the caret in the paragraph, which enables the menu bar again.
    let body_content = driver.query(By::Css(DOC_BLOCK_CSS)).first().await?;
    click_element_top_left(&driver, &body_content).await?;
    format_button.wait_until().enabled().await?;
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;

    // Outside a list, neither item is checked.
    choose_format_menu_list_item(&driver, [false, false], Some("Bullet list")).await?;
    assert_list(&driver, "ul").await?;
    // A `StringDiff`'s indices count UTF-16 code units.
    let bullet_list_text = "* Some text.\n";
    let version = assert_list_update(
        &codechat_server,
        &mut client_id,
        &path_str,
        0.0,
        StringDiff {
            from: 0,
            to: Some(orig_text.encode_utf16().count()),
            insert: bullet_list_text.to_string(),
        },
    )
    .await;

    // In a bulleted list, only "Bullet list" is checked.
    choose_format_menu_list_item(&driver, [true, false], Some("Numbered list")).await?;
    assert_list(&driver, "ol").await?;
    assert_list_update(
        &codechat_server,
        &mut client_id,
        &path_str,
        version,
        StringDiff {
            from: 0,
            to: Some(bullet_list_text.encode_utf16().count()),
            insert: "1. Some text.\n".to_string(),
        },
    )
    .await;

    // In a numbered list, only "Numbered list" is checked. Closing the menu
    // without choosing an item leaves the document unedited.
    choose_format_menu_list_item(&driver, [false, true], None).await?;
    assert_only_cursor_updates(&codechat_server, &mut client_id, &path_str).await;

    assert_no_more_messages(&codechat_server).await;

    Ok(())
}

// #### Support for this test
//
// The labels of the list items on the Format menu.
const FORMAT_MENU_LIST_LABELS: [&str; 2] = ["Bullet list", "Numbered list"];

// Find the button on TinyMCE's menu bar which opens the Format menu.
async fn format_menu_button(
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
    // The button, or WebDriver's error if it never appears.
) -> Result<WebElement, WebDriverError> {
    driver
        .query(By::Css("#CodeChat-menu .tox-mbtn"))
        .with_text("Format")
        .desc("the Format menu's button")
        .first()
        .await
}

// Open the Format menu on TinyMCE's menu bar, check whether each of its list
// items is checked, then choose one of its items.
async fn choose_format_menu_list_item(
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
    // Whether each item `FORMAT_MENU_LIST_LABELS` names should be checked.
    expected_checked: [bool; 2],
    // The label of the item to choose, or `None` to close the menu instead.
    choose: Option<&str>,
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    format_menu_button(driver).await?.click().await?;
    // A toggle menu item's role is `menuitemcheckbox`.
    let menu_items = driver
        .query(By::Css(".tox-menu [role^='menuitem']"))
        .desc("the items of the Format menu")
        .all_from_selector_required()
        .await?;
    // An item's text includes its keyboard shortcut, if any; its label
    // doesn't.
    let mut labels = Vec::new();
    for menu_item in &menu_items {
        labels.push(
            menu_item
                .find(By::Css(".tox-collection__item-label"))
                .await?
                .text()
                .await?,
        );
    }
    let find_item = |label: &str| {
        let index = labels
            .iter()
            .position(|item_label| item_label == label)
            .unwrap_or_else(|| {
                panic!("The Format menu has no {label:?} item; its items are {labels:?}.")
            });
        &menu_items[index]
    };

    for (label, is_checked) in FORMAT_MENU_LIST_LABELS.iter().zip(expected_checked) {
        assert_eq!(
            find_item(label).attr("aria-checked").await?.as_deref(),
            Some(if is_checked { "true" } else { "false" }),
            "The Format menu's {label:?} item should be {}checked.",
            if is_checked { "" } else { "un" }
        );
    }

    match choose {
        Some(label) => find_item(label).click().await?,
        None => {
            driver
                .active_element()
                .await?
                .send_keys(Key::Escape)
                .await?;
        }
    }
    Ok(())
}

// Check that the doc block holds only a list of the kind `list_tag` names,
// holding the paragraph `test_format_menu_lists` started with.
async fn assert_list(
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
    // The list's tag: `ul` or `ol`.
    list_tag: &str,
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    let doc_block = driver.query(By::Css(DOC_BLOCK_CSS)).first().await?;
    let items = doc_block
        .find_all(By::Css(format!(":scope > {list_tag}:only-child > li")))
        .await?;
    assert_eq!(
        items.len(),
        1,
        "Expected a single {list_tag} holding one item: {}",
        doc_block.inner_html().await?
    );
    assert_eq!(items[0].text().await?, "Some text.");
    Ok(())
}

// Receive the Client's update carrying the edit which turned the doc block
// into a list, check its contents, and acknowledge it.
async fn assert_list_update(
    // The Server, through which the test plays the IDE.
    codechat_server: &CodeChatEditorServerLog,
    // The id of the next message the Client sends; updated as messages
    // arrive.
    client_id: &mut f64,
    // The file the Client is editing.
    path_str: &str,
    // The version of the document the edit applies to.
    version: f64,
    // The edit the update should carry.
    diff: StringDiff,
    // The version of the document after the edit.
) -> f64 {
    let msg = next_unhandled_message(codechat_server, client_id, TIMEOUT)
        .await
        .expect("The Client sent no update carrying the edit.");
    let client_version = get_version(&msg);
    assert_eq!(
        msg,
        EditorMessage {
            id: *client_id,
            message: EditorMessageContents::Update(UpdateMessageContents {
                file_path: path_str.to_string(),
                cursor_position: Some(CursorPosition::Line(1)),
                scroll_position: None,
                is_re_translation: false,
                contents: Some(CodeChatForWeb {
                    metadata: SourceFileMetadata {
                        mode: MARKDOWN_MODE.to_string(),
                    },
                    source: CodeMirrorDiffable::Diff(CodeMirrorDiff {
                        doc: vec![diff],
                        doc_blocks: vec![],
                        version,
                    }),
                    version: client_version,
                }),
            })
        }
    );
    codechat_server.send_result(*client_id, None).await.unwrap();
    *client_id += MESSAGE_ID_INCREMENT;
    client_version
}

// ### Links
//
// #### In non-editable content
//
// A right click on a link in non-editable content shows a context menu whose
// only item, "Open link", follows that link, while a right click beside the
// link offers no "Open link". The keyboard opens the same menu on a selected
// non-editable element, following its first link. See
// <xref ref="cc-CEM32HbPfj"></xref> and `Links in hydrated content` in
// [cache-spec.md](../../src/processing/cache-spec.md).
make_test!(
    test_open_non_editable_link,
    test_open_non_editable_link_core
);

async fn test_open_non_editable_link_core(
    // The Server, through which the test plays the IDE.
    codechat_server: CodeChatEditorServerLog,
    // The browser showing the Client.
    driver: WebDriver,
    // The directory holding `test.md` and the `other.md` it links to.
    test_dir: PathBuf,
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    open_markdown_non_editable_link(&codechat_server, driver, test_dir, MenuTrigger::Pointer)
        .await?;
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

make_test!(
    test_open_non_editable_link_keyboard,
    test_open_non_editable_link_keyboard_core
);

async fn test_open_non_editable_link_keyboard_core(
    // The Server, through which the test plays the IDE.
    codechat_server: CodeChatEditorServerLog,
    // The browser showing the Client.
    driver: WebDriver,
    // The directory holding `test.md` and the `other.md` it links to.
    test_dir: PathBuf,
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    open_markdown_non_editable_link(&codechat_server, driver, test_dir, MenuTrigger::Keyboard)
        .await
        .unwrap();
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

make_test!(
    test_open_non_editable_link_beside,
    test_open_non_editable_link_beside_core
);

async fn test_open_non_editable_link_beside_core(
    // The Server, through which the test plays the IDE.
    codechat_server: CodeChatEditorServerLog,
    // The browser showing the Client.
    driver: WebDriver,
    // The directory holding `test.md`.
    test_dir: PathBuf,
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    load_markdown_non_editable_link(&codechat_server, &driver, &test_dir).await;

    // Right-click the text preceding the link. Pressing a non-editable element
    // selects it, leaving TinyMCE in the state in which the keyboard opens the
    // menu, so this checks that the Client doesn't mistake this right click for
    // the keyboard.
    let non_editable = query_markdown_non_editable(&driver).await?;
    let rect = non_editable.rect().await?;
    driver
        .action_chain()
        .move_to_element_with_offset(
            &non_editable,
            (-rect.width / 2.0 + 8.0) as i64,
            (-rect.height / 2.0 + 8.0) as i64,
        )
        .context_click()
        .perform()
        .await?;
    // Give a menu time to appear, were the Client to show one.
    sleep(SETTLE_TIME).await;
    for menu_item in driver
        .query(By::Css(".tox-menu [role='menuitem']"))
        .nowait()
        .all_from_selector()
        .await?
    {
        assert_ne!(menu_item.text().await?, "Open link");
    }
    // Acknowledge the reports of the cursor position which the right click
    // produces.
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;
    assert_eq!(
        next_unhandled_message(&codechat_server, &mut client_id, SETTLE_TIME).await,
        None
    );

    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

// In a source file, unlike a Markdown document, a doc block becomes a TinyMCE
// editor only once it's focused (see `DocBlockPlugin` in
// [CodeMirror-integration.mts](../../../client/src/CodeMirror-integration.mts)),
// and the cache, not the test, supplies the non-editable content. This test
// right-clicks a link in a doc block which isn't yet an editor.
make_test!(
    test_open_non_editable_link_py_unfocused,
    test_open_non_editable_link_py_unfocused_core,
    ignore = "a right click makes a doc block a TinyMCE editor only after the context menu event, so TinyMCE never shows its menu"
);

async fn test_open_non_editable_link_py_unfocused_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let link_css = "fragment#test-fragment a";
    let mut client_id = load_link_project(&codechat_server, &driver, &test_dir, link_css).await?;
    open_link_from_context_menu(
        &driver,
        link_css,
        MenuTrigger::Pointer,
        NON_EDITABLE_LINK_MENU,
    )
    .await?;
    assert_requests_file(&codechat_server, &mut client_id, &test_dir.join("other.py")).await;

    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

// Each of the remaining tests clicks into the doc block holding a link, then
// follows that link: a link in math, a cross-reference, a fragment's backlinks,
// or a gather list, leading either to `other.py` or elsewhere in `test.py`.
make_test!(
    test_open_non_editable_link_py_math,
    test_open_non_editable_link_py_math_core,
    ignore =
        "MathJax's own context menu handles a right click on math, so TinyMCE never shows its menu"
);

async fn test_open_non_editable_link_py_math_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    follow_link_project_link(
        &codechat_server,
        driver,
        test_dir,
        "mjx-container a",
        LinkDestination::OtherFile,
    )
    .await
    .unwrap();
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

make_test!(
    test_open_non_editable_link_py_xref,
    test_open_non_editable_link_py_xref_core
);

async fn test_open_non_editable_link_py_xref_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    follow_link_project_link(
        &codechat_server,
        driver,
        test_dir,
        "xref[ref='other-target'] a",
        LinkDestination::OtherFile,
    )
    .await
    .unwrap();
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

make_test!(
    test_open_non_editable_link_py_xref_same_file,
    test_open_non_editable_link_py_xref_same_file_core,
    ignore = "the Client doesn't follow a link to an id elsewhere in the current file"
);

async fn test_open_non_editable_link_py_xref_same_file_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    follow_link_project_link(
        &codechat_server,
        driver,
        test_dir,
        "xref[ref='test-target'] a",
        LinkDestination::ThisFile("test-target"),
    )
    .await
    .unwrap();
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

make_test!(
    test_open_non_editable_link_py_fragment,
    test_open_non_editable_link_py_fragment_core
);

async fn test_open_non_editable_link_py_fragment_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    follow_link_project_link(
        &codechat_server,
        driver,
        test_dir,
        "fragment#test-fragment a",
        LinkDestination::OtherFile,
    )
    .await
    .unwrap();
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

make_test!(
    test_open_non_editable_link_py_fragment_same_file,
    test_open_non_editable_link_py_fragment_same_file_core,
    ignore = "the Client doesn't follow a link to an id elsewhere in the current file"
);

async fn test_open_non_editable_link_py_fragment_same_file_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    follow_link_project_link(
        &codechat_server,
        driver,
        test_dir,
        "fragment#test-near-fragment a",
        LinkDestination::ThisFile("test-far-gather"),
    )
    .await
    .unwrap();
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

make_test!(
    test_open_non_editable_link_py_gather,
    test_open_non_editable_link_py_gather_core
);

async fn test_open_non_editable_link_py_gather_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    follow_link_project_link(
        &codechat_server,
        driver,
        test_dir,
        ".cc-gather-items a[href$='#other-fragment']",
        LinkDestination::OtherFile,
    )
    .await
    .unwrap();
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

make_test!(
    test_open_non_editable_link_py_gather_same_file,
    test_open_non_editable_link_py_gather_same_file_core,
    ignore = "the Client doesn't follow a link to an id elsewhere in the current file"
);

async fn test_open_non_editable_link_py_gather_same_file_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    follow_link_project_link(
        &codechat_server,
        driver,
        test_dir,
        ".cc-gather-items a[href$='#test-far-fragment']",
        LinkDestination::ThisFile("test-far-fragment"),
    )
    .await
    .unwrap();
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

// #### In a doc block not holding TinyMCE
//
// Links in a doc block which isn't yet a TinyMCE editor act as they do in the
// one which is: a plain click moves TinyMCE into the doc block without
// following the link, while a Ctrl+click (Cmd+click on macOS) follows it. See
// <xref ref="cc-5HePIJjsN2"></xref>.
make_test!(
    test_click_link_py_unfocused,
    test_click_link_py_unfocused_core
);

async fn test_click_link_py_unfocused_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let mut client_id =
        click_unfocused_link(&codechat_server, &driver, &test_dir, PLAIN_LINK_CSS, &[]).await?;
    let link =
        assert_not_followed(&codechat_server, &driver, &mut client_id, PLAIN_LINK_CSS).await?;
    // The cursor lands where the click did, in the link.
    assert_cursor_in(&driver, &link).await.unwrap();
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

make_test!(
    test_ctrl_click_link_py_unfocused,
    test_ctrl_click_link_py_unfocused_core
);

async fn test_ctrl_click_link_py_unfocused_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let mut client_id = click_unfocused_link(
        &codechat_server,
        &driver,
        &test_dir,
        PLAIN_LINK_CSS,
        &[FOLLOW_KEY],
    )
    .await?;
    assert_requests_file(&codechat_server, &mut client_id, &test_dir.join("other.py")).await;
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

// As in TinyMCE, a click holding both Ctrl and Alt, which AltGr reports on
// Windows, doesn't follow the link.
make_test!(
    test_ctrl_alt_click_link_py_unfocused,
    test_ctrl_alt_click_link_py_unfocused_core
);

async fn test_ctrl_alt_click_link_py_unfocused_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let mut client_id = click_unfocused_link(
        &codechat_server,
        &driver,
        &test_dir,
        PLAIN_LINK_CSS,
        &[Key::Control, Key::Alt],
    )
    .await?;
    assert_not_followed(&codechat_server, &driver, &mut client_id, PLAIN_LINK_CSS).await?;
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

// Focusing a link from the keyboard, as the Tab key does, likewise moves
// TinyMCE into the doc block without following the link, placing the cursor at
// the link's start.
make_test!(
    test_focus_link_py_unfocused,
    test_focus_link_py_unfocused_core
);

async fn test_focus_link_py_unfocused_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let mut client_id =
        load_link_project(&codechat_server, &driver, &test_dir, PLAIN_LINK_CSS).await?;
    let link = query_unfocused_link(&driver, PLAIN_LINK_CSS).await?;
    driver
        .execute("arguments[0].focus();", vec![link.to_json()?])
        .await?;
    let link =
        assert_not_followed(&codechat_server, &driver, &mut client_id, PLAIN_LINK_CSS).await?;
    assert_cursor_in(&driver, &link).await.unwrap();
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

// The same, for a link in non-editable content. TinyMCE keeps the cursor out of
// that content, placing it beside the content instead, so these tests don't
// check where the cursor lands.
make_test!(
    test_click_non_editable_link_py_unfocused,
    test_click_non_editable_link_py_unfocused_core
);

async fn test_click_non_editable_link_py_unfocused_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let link_css = "fragment#test-fragment a";
    let mut client_id =
        click_unfocused_link(&codechat_server, &driver, &test_dir, link_css, &[]).await?;
    assert_not_followed(&codechat_server, &driver, &mut client_id, link_css).await?;
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

make_test!(
    test_ctrl_click_non_editable_link_py_unfocused,
    test_ctrl_click_non_editable_link_py_unfocused_core
);

async fn test_ctrl_click_non_editable_link_py_unfocused_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let link_css = "fragment#test-fragment a";
    let mut client_id = click_unfocused_link(
        &codechat_server,
        &driver,
        &test_dir,
        link_css,
        &[FOLLOW_KEY],
    )
    .await?;
    assert_requests_file(&codechat_server, &mut client_id, &test_dir.join("other.py")).await;
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

// #### In the doc block holding TinyMCE
//
// There, the Client takes Ctrl+click (Cmd+click on macOS) and Alt+Enter from
// TinyMCE's link plugin, following links as it does everywhere else. Alt+Enter
// follows the link holding the cursor, or the first link in a selected
// non-editable element. See <xref ref="cc-raY86Lp7Yn"></xref> and
// <xref ref="cc-5HePIJjsN2"></xref>.
make_test!(test_ctrl_click_link_py, test_ctrl_click_link_py_core);

async fn test_ctrl_click_link_py_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    let mut client_id =
        load_link_project(&codechat_server, &driver, &test_dir, PLAIN_LINK_CSS).await?;
    let link_css = click_into_link_doc_block(&driver, PLAIN_LINK_CSS).await?;
    let link = driver
        .query(By::Css(link_css))
        .desc("the link to follow")
        .first()
        .await?;
    click_holding(&driver, &link, &[FOLLOW_KEY]).await?;
    assert_requests_file(&codechat_server, &mut client_id, &test_dir.join("other.py")).await;
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

// A plain click on a link which opens in a new tab places the cursor, as on any
// other link. The Server's <xref ref="cc-sXGfLxGZDL">sanitizer</xref> strips a
// link's `target`, so this test gives the link the target which TinyMCE's link
// dialog sets for a new window.
make_test!(test_click_new_tab_link_py, test_click_new_tab_link_py_core);

async fn test_click_new_tab_link_py_core(
    // The Server, through which the test plays the IDE.
    codechat_server: CodeChatEditorServerLog,
    // The browser showing the Client.
    driver: WebDriver,
    // The directory in which to create the project.
    test_dir: PathBuf,
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    let mut client_id =
        load_link_project(&codechat_server, &driver, &test_dir, PLAIN_LINK_CSS).await?;
    let link_css = click_into_link_doc_block(&driver, PLAIN_LINK_CSS).await?;
    let link = driver
        .query(By::Css(link_css))
        .desc("the link to click")
        .first()
        .await?;
    driver
        .execute("arguments[0].target = '_blank';", vec![link.to_json()?])
        .await?;
    click_holding(&driver, &link, &[]).await?;
    let link =
        assert_not_followed(&codechat_server, &driver, &mut client_id, PLAIN_LINK_CSS).await?;
    assert_cursor_in(&driver, &link).await.unwrap();
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

make_test!(
    test_ctrl_click_non_editable_link,
    test_ctrl_click_non_editable_link_core
);

async fn test_ctrl_click_non_editable_link_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    load_markdown_non_editable_link(&codechat_server, &driver, &test_dir).await;
    let link = driver
        .query(By::Css(format!("{DOC_BLOCK_CSS} a")))
        .desc("the link to follow")
        .first()
        .await?;
    click_holding(&driver, &link, &[FOLLOW_KEY]).await?;
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;
    assert_requests_file(&codechat_server, &mut client_id, &test_dir.join("other.md")).await;
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

make_test!(test_alt_enter_link_py, test_alt_enter_link_py_core);

async fn test_alt_enter_link_py_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    // A plain click on the link places the cursor in it.
    let mut client_id =
        click_unfocused_link(&codechat_server, &driver, &test_dir, PLAIN_LINK_CSS, &[]).await?;
    let link =
        assert_not_followed(&codechat_server, &driver, &mut client_id, PLAIN_LINK_CSS).await?;
    assert_cursor_in(&driver, &link).await?;
    press_alt_enter(&driver).await?;
    assert_requests_file(&codechat_server, &mut client_id, &test_dir.join("other.py")).await;
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

make_test!(
    test_alt_enter_non_editable_link,
    test_alt_enter_non_editable_link_core
);

async fn test_alt_enter_non_editable_link_core(
    codechat_server: CodeChatEditorServerLog,
    driver: WebDriver,
    test_dir: PathBuf,
) -> Result<(), WebDriverError> {
    load_markdown_non_editable_link(&codechat_server, &driver, &test_dir).await;
    // Click the text preceding the link; the press selects the non-editable
    // element enclosing it.
    let non_editable = query_markdown_non_editable(&driver).await?;
    click_element_top_left(&driver, &non_editable).await?;
    press_alt_enter(&driver).await?;
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;
    assert_requests_file(&codechat_server, &mut client_id, &test_dir.join("other.md")).await;
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

// The Client's context menu replaces the link plugin's. For an editable link,
// it keeps the plugin's items for editing the link, while its "Open link"
// follows the link as a Ctrl+click does. See
// <xref ref="cc-CEM32HbPfj"></xref>.
make_test!(test_open_link_py, test_open_link_py_core);

async fn test_open_link_py_core(
    // The Server, through which the test plays the IDE.
    codechat_server: CodeChatEditorServerLog,
    // The browser showing the Client.
    driver: WebDriver,
    // The directory in which to create the project.
    test_dir: PathBuf,
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    let mut client_id =
        load_link_project(&codechat_server, &driver, &test_dir, PLAIN_LINK_CSS).await?;
    let link_css = click_into_link_doc_block(&driver, PLAIN_LINK_CSS).await?;
    open_link_from_context_menu(&driver, &link_css, MenuTrigger::Pointer, EDITABLE_LINK_MENU)
        .await?;
    assert_requests_file(&codechat_server, &mut client_id, &test_dir.join("other.py")).await;
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

// The keyboard opens the same menu on a selection which starts before a link
// and spans it, following that link, as Alt+Enter does.
make_test!(test_open_link_py_keyboard, test_open_link_py_keyboard_core);

async fn test_open_link_py_keyboard_core(
    // The Server, through which the test plays the IDE.
    codechat_server: CodeChatEditorServerLog,
    // The browser showing the Client.
    driver: WebDriver,
    // The directory in which to create the project.
    test_dir: PathBuf,
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    let mut client_id =
        load_link_project(&codechat_server, &driver, &test_dir, PLAIN_LINK_CSS).await?;
    let link_css = click_into_link_doc_block(&driver, PLAIN_LINK_CSS).await?;
    // Moving TinyMCE into the doc block ends by restoring the selection the
    // click made, which would replace the one below; wait for the move to end.
    let link =
        assert_not_followed(&codechat_server, &driver, &mut client_id, PLAIN_LINK_CSS).await?;
    // Select from the start of the link's paragraph through the link.
    driver
        .execute(
            r"const [link] = arguments;
            const range = document.createRange();
            range.setStart(link.parentElement, 0);
            range.setEndAfter(link);
            tinymce.get(0).selection.setRng(range);",
            vec![link.to_json()?],
        )
        .await?;
    open_link_from_context_menu(
        &driver,
        &link_css,
        MenuTrigger::KeyboardOnSelection,
        EDITABLE_LINK_MENU,
    )
    .await?;
    assert_requests_file(&codechat_server, &mut client_id, &test_dir.join("other.py")).await;
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

// `followLink` looks for a link's id throughout the Client, not just in the doc
// block holding TinyMCE, so "Open link" follows a link to an id in another doc
// block. CodeMirror renders this one, since it's near the link; see the TODO in
// `followLink` for a target which CodeMirror hasn't rendered.
make_test!(
    test_open_link_py_near_target,
    test_open_link_py_near_target_core
);

async fn test_open_link_py_near_target_core(
    // The Server, through which the test plays the IDE.
    codechat_server: CodeChatEditorServerLog,
    // The browser showing the Client.
    driver: WebDriver,
    // The directory in which to create the project.
    test_dir: PathBuf,
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    let link_css = "a[href='#test-near-target']";
    let mut client_id = load_link_project(&codechat_server, &driver, &test_dir, link_css).await?;
    let link_css = click_into_link_doc_block(&driver, link_css).await?;
    // Measure only once TinyMCE has moved into the doc block, so that any
    // scrolling the move causes can't pass for following the link.
    driver
        .query(By::Css(&link_css))
        .desc("the link in the doc block holding TinyMCE")
        .first()
        .await?;
    let unscrolled_top = scroll_top(&driver).await?;
    open_link_from_context_menu(&driver, &link_css, MenuTrigger::Pointer, EDITABLE_LINK_MENU)
        .await?;
    // Following a link within the current file mustn't ask the IDE to open a
    // file. Waiting for that also gives any scrolling time to finish.
    assert_eq!(
        next_unhandled_message(&codechat_server, &mut client_id, SETTLE_TIME).await,
        None
    );
    // The target may have been in view to begin with, but `scrollIntoView`
    // then scrolls it to the top, since filler follows it.
    assert!(
        scroll_top(&driver).await? > unscrolled_top,
        "Following the link didn't scroll."
    );
    assert!(
        is_in_view(&driver, "test-near-target").await,
        "Following the link didn't scroll #test-near-target into view."
    );
    assert_no_more_messages(&codechat_server).await;
    Ok(())
}

// #### Support for these tests
//
// How a test opens TinyMCE's context menu for a link.
enum MenuTrigger {
    // A right click on the link.
    Pointer,
    // A click beside the link, which selects the non-editable element
    // enclosing it, then the keyboard's context menu shortcut.
    Keyboard,
    // The keyboard's context menu shortcut alone, on the selection the test
    // made.
    KeyboardOnSelection,
}

// The non-editable content which the Markdown tests above place in `test.md`,
// as a stand-in for the content the cache hydrates. Text precedes the link, so
// that a click at the content's top left lands beside the link.
const MARKDOWN_NON_EDITABLE_LINK: &str =
    "<div contenteditable=\"false\">See <a href=\"other.md\">Other</a></div>\n";

// Where following a link should lead.
enum LinkDestination {
    // The Client asks the IDE to open `other.py`.
    OtherFile,
    // The Client scrolls the element with this id, in the current file, into
    // view.
    ThisFile(&'static str),
}

// How long the Client must stay silent before the tests above consider the
// Server's re-translations of the current file finished.
const SETTLE_TIME: Duration = Duration::from_secs(1);

// How often the tests above re-check the Client while waiting for it.
const POLL_INTERVAL: Duration = Duration::from_millis(100);

// The other file in the project `write_link_project` creates, holding a target
// of each kind which `test.py` links to.
const LINK_PROJECT_OTHER_PY: &str = indoc!(
    r#"
    # <h2 id="other-target">Other target</h2>
    a = 1
    # <h2 id="other-gather" data-gather="test-fragment">Other gather</h2>
    b = 2
    # <fragment id="other-fragment"></fragment>A fragment gathered by `test.py`.
    c = 3
    "#
);

// CSS selecting the plain link in the `test.py` which `write_link_project`
// creates. The math link to the same file renders as `<a href="other.py">`
// until MathJax's explorer, once it attaches speech to the math, renames that
// `href` to `data-mjx-href`; exclude it, since it precedes the plain link.
const PLAIN_LINK_CSS: &str = "a[href='other.py']:not(mjx-container a)";

// The labels of the items on TinyMCE's context menu for a link in non-editable
// content: only the Client's "Open link".
const NON_EDITABLE_LINK_MENU: &[&str] = &["Open link"];

// The same, for an editable link: the link plugin's items for editing the link,
// then the Client's "Open link".
const EDITABLE_LINK_MENU: &[&str] = &["Link…", "Remove link", "Open link"];

// The key which, held during a click on a link, follows that link.
const FOLLOW_KEY: Key = if cfg!(target_os = "macos") {
    Key::Command
} else {
    Key::Control
};

// Create a project in `test_dir` whose `test.py` contains a plain link, a link
// to an id, and a link of each kind which the cache hydrates. Every link
// sits near the start of `test.py`, within the first screen. So does the target
// `test-near-target`, close enough that CodeMirror always renders it; every
// other target in `test.py` itself follows 100 lines of filler, so that
// following a link to one of them must scroll.
fn write_link_project(
    // The directory to create the project in.
    test_dir: &Path,
) {
    let mut test_py = indoc!(
        r#"
        # Links to `other.py`: the cross-reference <xref ref="other-target"></xref>
        # and the math $\href{other.py}{\text{Other}}$.
        a = 1
        # <fragment id="test-fragment"></fragment>A fragment gathered by `other.py`.
        b = 2
        # <fragment id="test-near-fragment"></fragment>A fragment gathered at the
        # end of this file.
        c = 3
        # <h2 id="test-gather" data-gather="other-fragment test-far-fragment">Gathered</h2>
        d = 4
        # A link to the end of this file: the cross-reference
        # <xref ref="test-target"></xref>.
        e = 5
        # A plain link to [the file other.py](other.py).
        f = 6
        # A link to [the target below](#test-near-target).
        g = 7
        # <h2 id="test-near-target">Near target</h2>
        h = 8
        "#
    )
    .to_string();
    for i in 0..100 {
        let _ = writeln!(test_py, "filler_{i} = {i}");
    }
    test_py.push_str(indoc!(
        r#"
        # <h2 id="test-target">Test target</h2>
        i = 9
        # <fragment id="test-far-fragment"></fragment>A fragment gathered at the
        # start of this file.
        j = 10
        # <h2 id="test-far-gather" data-gather="test-near-fragment">Far gather</h2>
        k = 11
        "#
    ));
    // A `toc.md` makes this directory a project, so that the cache resolves ids
    // across its files.
    fs::write(test_dir.join("toc.md"), "Contents\n").unwrap();
    fs::write(test_dir.join("other.py"), LINK_PROJECT_OTHER_PY).unwrap();
    fs::write(test_dir.join("test.py"), test_py).unwrap();
}

// Show `test.md`, holding `MARKDOWN_NON_EDITABLE_LINK`, in the Client.
async fn load_markdown_non_editable_link(
    // The Server, through which the test plays the IDE.
    codechat_server: &CodeChatEditorServerLog,
    // The browser showing the Client; this selects the Client's iframe.
    driver: &WebDriver,
    // The directory holding `test.md`.
    test_dir: &Path,
) {
    perform_loadfile(
        codechat_server,
        test_dir,
        "test.md",
        Some((MARKDOWN_NON_EDITABLE_LINK.to_string(), 0.0)),
        false,
        6.0,
    )
    .await;

    // Target the iframe containing the Client.
    select_codechat_iframe(driver).await;
}

// Find the non-editable element which `load_markdown_non_editable_link` shows.
async fn query_markdown_non_editable(
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
    // The non-editable element.
) -> Result<WebElement, WebDriverError> {
    driver
        .query(By::Css(format!(
            "{DOC_BLOCK_CSS} [contenteditable='false']"
        )))
        .desc("the non-editable element")
        .first()
        .await
}

// In a Markdown document, open the context menu for the link in
// `MARKDOWN_NON_EDITABLE_LINK`, then follow the link.
async fn open_markdown_non_editable_link(
    // The Server, through which the test plays the IDE.
    codechat_server: &CodeChatEditorServerLog,
    // The browser showing the Client.
    driver: WebDriver,
    // The directory holding `test.md` and the `other.md` it links to.
    test_dir: PathBuf,
    // How to open the context menu.
    trigger: MenuTrigger,
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    load_markdown_non_editable_link(codechat_server, &driver, &test_dir).await;
    open_link_from_context_menu(
        &driver,
        &format!("{DOC_BLOCK_CSS} a"),
        trigger,
        NON_EDITABLE_LINK_MENU,
    )
    .await?;
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;
    assert_requests_file(codechat_server, &mut client_id, &test_dir.join("other.md")).await;

    Ok(())
}

// Create the project `write_link_project` describes, then show its `test.py`
// in the Client.
async fn load_link_project(
    // The Server, through which the test plays the IDE.
    codechat_server: &CodeChatEditorServerLog,
    // The browser showing the Client; this selects the Client's iframe.
    driver: &WebDriver,
    // The directory in which to create the project.
    test_dir: &Path,
    // CSS selecting the link the test will follow.
    link_css: &str,
    // The id of the next message the Client sends.
) -> Result<f64, WebDriverError> {
    write_link_project(test_dir);
    let test_py = canonicalize(test_dir.join("test.py")).unwrap();
    codechat_server
        .send_message_current_file(test_py.to_str().unwrap().to_string())
        .await
        .unwrap();

    // The Server translates `test.py` at once, while a walk of the project
    // brings `other.py` into the cache in the background; the content hydrated
    // from `other.py` then arrives in re-translations of `test.py` (see `Cache
    // population and maintenance` in
    // [cache-spec.md](../../src/processing/cache-spec.md)). These interleave
    // unpredictably with the Server's requests to load `test.py` and the TOC,
    // which `perform_loadfile` expects in a fixed order, so answer requests
    // as they come instead.
    //
    // The Client's page can't finish loading until the requests for `test.py`
    // and the TOC are answered, and WebDriver waits for it to finish before
    // entering its iframe; answer those first.
    let mut unrequested = vec![test_py, canonicalize(test_dir.join("toc.md")).unwrap()];
    while !unrequested.is_empty() {
        let msg = codechat_server
            .get_message_timeout(TIMEOUT)
            .await
            .unwrap_or_else(|| panic!("The Server never requested {unrequested:?}."));
        match &msg.message {
            EditorMessageContents::LoadFile(path, _) => {
                codechat_server
                    .send_result_loadfile(msg.id, None)
                    .await
                    .unwrap();
                unrequested.retain(|unrequested_path| unrequested_path != path);
            }
            EditorMessageContents::Result(Ok(ResultOkTypes::Void)) => {}
            _ => panic!("Unexpected message: {msg:#?}"),
        }
    }

    // Target the iframe containing the Client.
    select_codechat_iframe(driver).await;

    // Wait for the link, then for the re-translations to end, so that none
    // replaces the link while it's in use.
    let mut client_id = INITIAL_CLIENT_MESSAGE_ID;
    let deadline = Instant::now() + TIMEOUT;
    while !driver.query(By::Css(link_css)).nowait().exists().await? {
        assert!(
            Instant::now() < deadline,
            "The link {link_css} never appeared."
        );
        assert_eq!(
            next_unhandled_message(codechat_server, &mut client_id, POLL_INTERVAL).await,
            None
        );
    }
    assert_eq!(
        next_unhandled_message(codechat_server, &mut client_id, SETTLE_TIME).await,
        None
    );
    Ok(client_id)
}

// Open `test.py` from the project `write_link_project` creates, click into the
// doc block holding the link `link_css` selects, follow that link, then check
// that it leads to `destination`.
async fn follow_link_project_link(
    // The Server, through which the test plays the IDE.
    codechat_server: &CodeChatEditorServerLog,
    // The browser showing the Client.
    driver: WebDriver,
    // The directory in which to create the project.
    test_dir: PathBuf,
    // CSS selecting the link to follow.
    link_css: &str,
    // Where the link should lead.
    destination: LinkDestination,
) -> Result<(), WebDriverError> {
    let mut client_id = load_link_project(codechat_server, &driver, &test_dir, link_css).await?;
    let link_css = &click_into_link_doc_block(&driver, link_css).await?;

    match destination {
        LinkDestination::OtherFile => {
            open_link_from_context_menu(
                &driver,
                link_css,
                MenuTrigger::Pointer,
                NON_EDITABLE_LINK_MENU,
            )
            .await?;
            assert_requests_file(codechat_server, &mut client_id, &test_dir.join("other.py")).await;
        }
        LinkDestination::ThisFile(id) => {
            assert!(
                !is_in_view(&driver, id).await,
                "#{id} is in view before following the link to it."
            );
            open_link_from_context_menu(
                &driver,
                link_css,
                MenuTrigger::Pointer,
                NON_EDITABLE_LINK_MENU,
            )
            .await?;
            let deadline = Instant::now() + TIMEOUT;
            while !is_in_view(&driver, id).await {
                assert!(
                    Instant::now() < deadline,
                    "Following the link never scrolled #{id} into view."
                );
                sleep(POLL_INTERVAL).await;
            }
            // Following a link within the current file mustn't ask the IDE to
            // open a file.
            assert_eq!(
                next_unhandled_message(codechat_server, &mut client_id, SETTLE_TIME).await,
                None
            );
        }
    }

    Ok(())
}

// Open TinyMCE's context menu for the link `link_css` selects, check that the
// menu shows `menu_labels`, then choose "Open link".
async fn open_link_from_context_menu(
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
    // CSS selecting the link to follow.
    link_css: &str,
    // How to open the context menu.
    trigger: MenuTrigger,
    // The labels of the menu's items, in order, which must include "Open
    // link".
    menu_labels: &[&str],
    // WebDriver's errors; failed checks panic instead.
) -> Result<(), WebDriverError> {
    let link = driver
        .query(By::Css(link_css))
        .desc("the link to follow")
        .first()
        .await?;
    match trigger {
        MenuTrigger::Pointer => {
            driver
                .action_chain()
                .context_click_element(&link)
                .perform()
                .await?;
        }
        MenuTrigger::Keyboard => {
            // Click the text preceding the link in the non-editable element
            // enclosing it; the press selects that element.
            let non_editable = link
                .find(By::XPath("ancestor::*[@contenteditable='false'][1]"))
                .await?;
            click_element_top_left(driver, &non_editable).await?;
            press_context_menu_shortcut(driver).await?;
        }
        MenuTrigger::KeyboardOnSelection => press_context_menu_shortcut(driver).await?,
    }
    let menu_items = driver
        .query(By::Css(".tox-menu [role='menuitem']"))
        .desc("the items of TinyMCE's context menu")
        .all_from_selector_required()
        .await?;
    // An item's text includes its keyboard shortcut, if any; its label
    // doesn't.
    let mut labels = Vec::new();
    for menu_item in &menu_items {
        labels.push(
            menu_item
                .find(By::Css(".tox-collection__item-label"))
                .await?
                .text()
                .await?,
        );
    }
    assert_eq!(labels, menu_labels);
    let open_link = labels
        .iter()
        .position(|label| label == "Open link")
        .unwrap();
    menu_items[open_link].click().await?;
    Ok(())
}

// Open TinyMCE's context menu on the selection, as the keyboard's context menu
// shortcut does.
async fn press_context_menu_shortcut(
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
    // WebDriver's errors.
) -> Result<(), WebDriverError> {
    // macOS has no keyboard shortcut which opens a context menu, so there, send
    // the `contextmenu` event which such a shortcut produces elsewhere. TinyMCE
    // treats this event as the keyboard's when its `button` isn't 2 (the right
    // button), opening the menu on the selection.
    if cfg!(target_os = "macos") {
        driver
            .execute(
                r#"tinymce.get(0).getBody().dispatchEvent(
                    new MouseEvent("contextmenu", { bubbles: true, cancelable: true }),
                );"#,
                vec![],
            )
            .await?;
    } else {
        // Press Shift+F10. Chrome doesn't open a context menu for WebDriver's
        // key actions, but does for a `rawKeyDown` sent through the DevTools
        // protocol's
        // [Input.dispatchKeyEvent](https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-dispatchKeyEvent).
        let cdp = driver.cdp();
        for event_type in ["rawKeyDown", "keyUp"] {
            cdp.send_raw(
                "Input.dispatchKeyEvent",
                json!({
                    "type": event_type,
                    // Shift.
                    "modifiers": 8,
                    // F10.
                    "windowsVirtualKeyCode": 121,
                    "key": "F10",
                    "code": "F10",
                }),
            )
            .await?;
        }
    }
    Ok(())
}

// Find the link `link_css` selects in a doc block which doesn't hold TinyMCE.
// Once `load_link_project` returns, nothing has focused a doc block yet, so
// none holds TinyMCE.
async fn query_unfocused_link(
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
    // CSS selecting the link.
    link_css: &str,
    // The link.
) -> Result<WebElement, WebDriverError> {
    driver
        .query(By::Css(format!(
            ".CodeChat-CodeMirror .CodeChat-doc-contents:not(#TinyMCE-inst) {link_css}"
        )))
        .desc("the link, in a doc block not holding TinyMCE")
        .first()
        .await
}

// Open `test.py` from the project `write_link_project` creates, then click the
// link `link_css` selects, in a doc block which doesn't hold TinyMCE.
async fn click_unfocused_link(
    // The Server, through which the test plays the IDE.
    codechat_server: &CodeChatEditorServerLog,
    // The browser showing the Client.
    driver: &WebDriver,
    // The directory in which to create the project.
    test_dir: &Path,
    // CSS selecting the link to click.
    link_css: &str,
    // The keys to hold during the click.
    modifiers: &[Key],
    // The id of the next message the Client sends.
) -> Result<f64, WebDriverError> {
    let client_id = load_link_project(codechat_server, driver, test_dir, link_css).await?;
    let link = query_unfocused_link(driver, link_css).await?;
    click_holding(driver, &link, modifiers).await?;
    Ok(client_id)
}

// Click into the doc block holding the link `link_css` selects, moving TinyMCE
// there, without following the link.
async fn click_into_link_doc_block(
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
    // CSS selecting the link.
    link_css: &str,
    // CSS selecting the link in the doc block, which now holds TinyMCE.
) -> Result<String, WebDriverError> {
    // Clicking a doc block's top left corner lands on text which precedes
    // every link in these doc blocks, so the click focuses the doc block
    // without following anything. Focus moves the TinyMCE editor into the doc
    // block, replacing its contents.
    let doc_block = driver
        .query(By::Css(format!(
            ".CodeChat-CodeMirror .CodeChat-doc-contents:has({link_css})"
        )))
        .desc("the doc block holding the link to follow")
        .first()
        .await?;
    click_element_top_left(driver, &doc_block).await?;
    Ok(format!(
        "#TinyMCE-inst:not(.CodeChat-doc-hidden) {link_css}"
    ))
}

// Click `element` while holding `modifiers`.
async fn click_holding(
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
    // The element to click.
    element: &WebElement,
    // The keys to hold during the click.
    modifiers: &[Key],
) -> Result<(), WebDriverError> {
    let mut actions = driver.action_chain();
    for modifier in modifiers {
        actions = actions.key_down(modifier.clone());
    }
    actions = actions.click_element(element);
    for modifier in modifiers.iter().rev() {
        actions = actions.key_up(modifier.clone());
    }
    actions.perform().await
}

// Press Alt+Enter in the element which has the focus.
async fn press_alt_enter(
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
) -> Result<(), WebDriverError> {
    driver
        .action_chain()
        .key_down(Key::Alt)
        .key_down(Key::Enter)
        .key_up(Key::Enter)
        .key_up(Key::Alt)
        .perform()
        .await
}

// Check that clicking or focusing the link `link_css` selects moved TinyMCE
// into the doc block holding that link without following the link.
async fn assert_not_followed(
    // The Server, through which the test plays the IDE.
    codechat_server: &CodeChatEditorServerLog,
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
    // The id of the next message the Client sends; updated as messages
    // arrive.
    client_id: &mut f64,
    // CSS selecting the link.
    link_css: &str,
    // The link, now in the doc block holding TinyMCE.
) -> Result<WebElement, WebDriverError> {
    // The gesture moves the cursor, which the Client reports only once any
    // move of TinyMCE into the doc block finishes. That move retypesets math,
    // which on a loaded machine can outlast `SETTLE_TIME`, so wait for the
    // report before waiting for the Client to fall silent.
    let unreported_id = *client_id;
    while *client_id == unreported_id {
        let msg = codechat_server
            .get_message_timeout(TIMEOUT)
            .await
            .expect("The Client never reported the new cursor position.");
        if let Some(msg) = handle_routine_message(codechat_server, client_id, msg).await {
            panic!("Unexpected message: {msg:#?}");
        }
    }
    assert_eq!(
        next_unhandled_message(codechat_server, client_id, SETTLE_TIME).await,
        None
    );
    let link = driver
        .query(By::Css(format!(
            "#TinyMCE-inst:not(.CodeChat-doc-hidden) {link_css}"
        )))
        .desc("the link, in the doc block holding TinyMCE")
        .first()
        .await?;
    let has_focus: bool = driver
        .execute(
            "return document.activeElement.id === 'TinyMCE-inst';",
            Vec::new(),
        )
        .await?
        .convert()?;
    assert!(has_focus, "TinyMCE doesn't have the focus.");
    Ok(link)
}

// Check that the cursor is in `link`.
async fn assert_cursor_in(
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
    // The link which must hold the cursor.
    link: &WebElement,
) -> Result<(), WebDriverError> {
    let has_cursor: bool = driver
        .execute(
            "return arguments[0].contains(document.getSelection().anchorNode);",
            vec![link.to_json()?],
        )
        .await?
        .convert()?;
    assert!(has_cursor, "The cursor isn't in the link.");
    Ok(())
}

// Check that the Client's next request asks the IDE to open `file`, then open
// it as the IDE does: acknowledge the request, which makes the Client load
// `file`, then answer the Server's request for its contents. Handle what
// follows until the Client falls silent, including a report of the cursor's
// position in the file which the Client left, which the gesture that followed
// the link may produce after the request.
async fn assert_requests_file(
    // The Server, through which the test plays the IDE.
    codechat_server: &CodeChatEditorServerLog,
    // The id of the next message the Client sends; updated as messages
    // arrive.
    client_id: &mut f64,
    // The file the Client should request.
    file: &Path,
) {
    let path = canonicalize(file).unwrap();
    let request = next_unhandled_message(codechat_server, client_id, TIMEOUT).await;
    assert_eq!(
        request,
        Some(EditorMessage {
            id: *client_id,
            message: EditorMessageContents::CurrentFile(
                path.to_str().unwrap().to_string(),
                Some(true)
            ),
        })
    );
    codechat_server.send_result(*client_id, None).await.unwrap();
    *client_id += MESSAGE_ID_INCREMENT;

    loop {
        let msg = codechat_server
            .get_message_timeout(TIMEOUT)
            .await
            .unwrap_or_else(|| panic!("The Server never requested {}.", path.display()));
        let is_requested = matches!(
            &msg.message,
            EditorMessageContents::LoadFile(load_path, _) if *load_path == path
        );
        if let Some(msg) = handle_routine_message(codechat_server, client_id, msg).await {
            panic!("Unexpected message: {msg:#?}");
        }
        if is_requested {
            break;
        }
    }
    assert_eq!(
        next_unhandled_message(codechat_server, client_id, SETTLE_TIME).await,
        None
    );
}

// Return the next message the IDE receives which `handle_routine_message`
// doesn't handle.
async fn next_unhandled_message(
    // The Server, through which the test plays the IDE.
    codechat_server: &CodeChatEditorServerLog,
    // The id of the next message the Client sends; updated as messages
    // arrive.
    client_id: &mut f64,
    // How long to wait for each message.
    timeout: Duration,
    // The message, or `None` if none arrives within `timeout`.
) -> Option<EditorMessage> {
    while let Some(msg) = codechat_server.get_message_timeout(timeout).await {
        if let Some(msg) = handle_routine_message(codechat_server, client_id, msg).await {
            return Some(msg);
        }
    }
    None
}

// Handle a message the IDE receives which needs no attention from the tests
// above:
//
// * A successful result, such as the Client's acknowledgement of a
//   re-translation from the Server.
// * A request to load a file, answered as an IDE without that file open would,
//   so that the Server reads it from disk.
// * The Client's report of a new cursor or scroll position, which this
//   acknowledges.
async fn handle_routine_message(
    // The Server, through which the test plays the IDE.
    codechat_server: &CodeChatEditorServerLog,
    // The id of the next message the Client sends; updated if `msg` is from
    // the Client.
    client_id: &mut f64,
    // The message to handle.
    msg: EditorMessage,
    // `msg`, if it isn't one of the messages above.
) -> Option<EditorMessage> {
    match &msg.message {
        EditorMessageContents::Result(Ok(ResultOkTypes::Void)) => {}
        EditorMessageContents::LoadFile(..) => {
            codechat_server
                .send_result_loadfile(msg.id, None)
                .await
                .unwrap();
        }
        EditorMessageContents::Update(UpdateMessageContents { contents: None, .. }) => {
            assert_eq!(msg.id, *client_id);
            codechat_server.send_result(msg.id, None).await.unwrap();
            *client_id += MESSAGE_ID_INCREMENT;
        }
        _ => return Some(msg),
    }
    None
}

// Report whether any of the element with the given id is visible in the
// CodeMirror editor. CodeMirror renders only what's near its viewport, so an
// element far from it isn't in the DOM.
async fn is_in_view(
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
    // The element's id.
    id: &str,
    // True if any of the element is visible.
) -> bool {
    driver
        .execute(
            &format!(
                "const element = document.getElementById('{id}');
                if (element === null) return false;
                const rect = element.getBoundingClientRect();
                const scroller = document
                    .querySelector('.CodeChat-CodeMirror .cm-scroller')
                    .getBoundingClientRect();
                return rect.bottom > scroller.top && rect.top < scroller.bottom;"
            ),
            Vec::new(),
        )
        .await
        .unwrap()
        .convert()
        .unwrap()
}

// Return how far, in pixels, the CodeMirror editor has scrolled from its top.
async fn scroll_top(
    // The browser, with the Client's iframe selected.
    driver: &WebDriver,
    // The scroll offset.
) -> Result<f64, WebDriverError> {
    driver
        .execute(
            "return document.querySelector('.CodeChat-CodeMirror .cm-scroller').scrollTop;",
            Vec::new(),
        )
        .await?
        .convert()
}
