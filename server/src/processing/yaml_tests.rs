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
//
// `yaml_tests.rs` - Tests for YAML front matter
// =============================================
//
// Each test implements the case with the same number in the
// [YAML test specification](../../../YAML%20team%202%20specification/yaml-support.tests.md).
//
// Imports
// -------
use std::path::Path;

use pretty_assertions::assert_eq;

use super::{
    CodeChatForWeb, CodeMirror, CodeMirrorDiffable, CodechatForWebToSourceError,
    HtmlToMarkdownWrappedError, SourceFileMetadata, SourceToCodeChatForWebError,
    codechat_for_web_to_source, doc_block_html_to_markdown, markdown_document_to_html,
    markdown_to_html, source_to_codechat_for_web, split_yaml_element,
};
use crate::lexer::{CodeDocBlock, DocBlock, supported_languages::MARKDOWN_MODE};

// Utilities
// ---------
//
// Markdown to HTML, before minification: the YAML element, then the HTML of the
// rest of the document.
fn md_to_html(markdown: &str) -> (String, String) {
    markdown_document_to_html(markdown).unwrap()
}

// Markdown to HTML and back, through the same steps the editor uses.
fn round_trip(markdown: &str) -> String {
    let codechat_for_web =
        source_to_codechat_for_web(markdown, Path::new("test.md"), 0.0, false, None).unwrap();
    codechat_for_web_to_source(&codechat_for_web).unwrap()
}

// A Markdown document's HTML to Markdown.
fn html_to_md(html: &str) -> Result<String, CodechatForWebToSourceError> {
    codechat_for_web_to_source(&CodeChatForWeb {
        metadata: SourceFileMetadata {
            mode: MARKDOWN_MODE.to_string(),
        },
        source: CodeMirrorDiffable::Plain(CodeMirror {
            doc: html.to_string(),
            doc_blocks: vec![],
        }),
        version: 0.0,
    })
}

// True if this conversion reported a YAML front matter error.
fn is_yaml_error(result: &Result<String, CodechatForWebToSourceError>) -> bool {
    matches!(
        result,
        Err(CodechatForWebToSourceError::HtmlToMarkdownFailed(
            HtmlToMarkdownWrappedError::YamlFrontMatter(_)
        ))
    )
}

// The YAML element for this payload.
fn yaml(payload: &str) -> String {
    format!(r#"<script type="application/yaml">{payload}</script>"#)
}

// Markdown to HTML and back (tests 1-12)
// --------------------------------------
#[test]
fn test_yaml_1_simple_payload() {
    assert_eq!(md_to_html("---\na\n---\n"), (yaml("a"), String::new()));
    assert_eq!(round_trip("---\na\n---\n"), "---\na\n---\n");
}

#[test]
fn test_yaml_2_payload_and_body() {
    assert_eq!(
        md_to_html("---\na\n---\n\nHello\n"),
        (yaml("a"), "<p>Hello</p>\n".to_string())
    );
    assert_eq!(
        round_trip("---\na\n---\n\nHello\n"),
        "---\na\n---\n\nHello\n"
    );
}

#[test]
fn test_yaml_3_multiline_payload() {
    let markdown = "---\nitems:\n  - one\n\n  # keep\n---\n";
    assert_eq!(md_to_html(markdown).0, yaml("items:\n  - one\n\n  # keep"));
    assert_eq!(round_trip(markdown), markdown);
}

#[test]
fn test_yaml_4_alternate_closing_delimiter() {
    assert_eq!(md_to_html("---\na\n...\n").0, yaml("a"));
    assert_eq!(round_trip("---\na\n...\n"), "---\na\n---\n");
}

#[test]
fn test_yaml_5_missing_final_source_newline() {
    assert_eq!(md_to_html("---\na\n---").0, yaml("a"));
    assert_eq!(round_trip("---\na\n---"), "---\na\n---\n");
}

#[test]
fn test_yaml_6_ordinary_ampersand() {
    let markdown = "---\nname: A & B\n---\n";
    assert_eq!(md_to_html(markdown).0, yaml("name: A & B"));
    assert_eq!(round_trip(markdown), markdown);
}

#[test]
fn test_yaml_7_entity_like_text() {
    let markdown = "---\nvalue: &lt;tag&gt;\n---\n";
    assert_eq!(md_to_html(markdown).0, yaml("value: &lt;tag&gt;"));
    assert_eq!(round_trip(markdown), markdown);
}

#[test]
fn test_yaml_8_script_end_tag_comment_or_nul() {
    for markdown in [
        "---\nvalue: </SCRIPT>\n---\n",
        "---\nnote: <!-- <script>\n---\n",
        "---\na\0b\n---\n",
    ] {
        assert!(matches!(
            markdown_document_to_html(markdown),
            Err(SourceToCodeChatForWebError::ParseFailed(_))
        ));
        assert!(matches!(
            source_to_codechat_for_web(markdown, Path::new("test.md"), 0.0, false, None),
            Err(SourceToCodeChatForWebError::ParseFailed(_))
        ));
    }
}

#[test]
fn test_yaml_9_empty_looking_block() {
    assert_eq!(
        md_to_html("---\n---\n"),
        (String::new(), "<hr />\n<hr />\n".to_string())
    );
}

#[test]
fn test_yaml_10_blank_first_payload_line() {
    assert_eq!(
        md_to_html("---\n\na\n---\n"),
        (String::new(), "<hr />\n<h2>a</h2>\n".to_string())
    );
}

#[test]
fn test_yaml_11_unterminated_block() {
    assert_eq!(
        md_to_html("---\na\n"),
        (String::new(), "<hr />\n<p>a</p>\n".to_string())
    );
}

#[test]
fn test_yaml_12_preceded_metadata_like_text() {
    assert_eq!(
        md_to_html("Text\n\n---\na\n---\n"),
        (
            String::new(),
            "<p>Text</p>\n<pre><code>---\na\n---\n</code></pre>\n".to_string()
        )
    );
    let markdown = "---\nfirst\n---\n\nText\n\n---\n<b>second</b>\n...\n\nAfter\n";
    let converted = round_trip(markdown);
    assert!(converted.starts_with("---\nfirst\n---\n\nText"));
    assert!(converted.contains("---\n<b>second</b>\n..."));
    assert!(converted.ends_with("After\n"));
}

// HTML to Markdown (tests 13-28)
// ------------------------------
#[test]
fn test_yaml_13_permitted_preceding_content() {
    let ordinary = html_to_md("<!-- c --> <p>x</p>").unwrap();
    assert_eq!(ordinary, "<!-- c -->\n\nx\n");
    assert_eq!(
        html_to_md(&format!("<!-- c --> {}<p>x</p>", yaml("a"))).unwrap(),
        format!("---\na\n---\n\n{ordinary}")
    );

    let adjacent_text = "tail<p>x</p>";
    assert_eq!(
        html_to_md(&format!("{}{}", yaml("a"), adjacent_text)).unwrap(),
        format!("---\na\n---\n\n{}", html_to_md(adjacent_text).unwrap())
    );
}

#[test]
fn test_yaml_14_doctype_and_bom() {
    for html in [
        format!("\u{FEFF}<!doctype html>{}", yaml("a")),
        format!("<!doctype html>\u{FEFF}{}", yaml("a")),
    ] {
        assert_eq!(html_to_md(&html).unwrap(), "---\na\n---\n");
    }
    for html in [
        format!("<!-- c -->\u{FEFF}{}", yaml("a")),
        format!("\u{FEFF}<!-- c -->{}", yaml("a")),
    ] {
        let markdown = html_to_md(&html).unwrap();
        assert!(markdown.starts_with("---\na\n---\n"));
        assert!(markdown.contains("<!-- c -->"));
    }
    for prefix in ["<!-- c -->\u{FEFF}\u{FEFF}", "<p>x</p>\u{FEFF}"] {
        let markdown = html_to_md(&format!("{prefix}{}", yaml("a"))).unwrap();
        assert!(markdown.contains(&yaml("a")));
    }
}

#[test]
fn test_yaml_15_non_ascii_whitespace() {
    let markdown = html_to_md(&format!("\u{A0}{}", yaml("a"))).unwrap();
    assert!(markdown.contains(&yaml("a")));
}

#[test]
fn test_yaml_16_earlier_content() {
    let markdown = html_to_md(&format!("<p>x</p>{}", yaml("a"))).unwrap();
    assert_eq!(markdown, format!("x\n\n{}\n", yaml("a")));
}

#[test]
fn test_yaml_17_nested_yaml_element() {
    let html = format!("<div>{}</div>", yaml("a"));
    assert!(html_to_md(&html).unwrap().contains(&yaml("a")));
}

#[test]
fn test_yaml_18_additional_yaml_element() {
    let html = format!("{}{}", yaml("a"), yaml("b"));
    assert_eq!(
        html_to_md(&html).unwrap(),
        format!("---\na\n---\n\n{}\n", yaml("b"))
    );
}

#[test]
fn test_yaml_19_mime_type() {
    let uppercase = r#"<script type="APPLICATION/YAML">a</script>"#;
    let whitespace = r#"<script type="application/yaml ">a</script>"#;
    assert_eq!(html_to_md(uppercase).unwrap(), "---\na\n---\n");
    assert_eq!(html_to_md(whitespace).unwrap(), format!("{whitespace}\n"));
}

#[test]
fn test_yaml_20_extra_attributes() {
    assert_eq!(
        html_to_md(r#"<script type="application/yaml" class="metadata" data-x="1">a</script>"#)
            .unwrap(),
        "---\na\n---\n"
    );
}

#[test]
fn test_yaml_21_crlf_payload() {
    assert_eq!(html_to_md(&yaml("a\r\nb\r\n")).unwrap(), "---\na\nb\n---\n");
}

#[test]
fn test_yaml_mixed_payload_line_endings() {
    for (payload, expected) in [
        ("a\r\nb", "---\na\nb\n---\n"),
        ("a\rb", "---\na\nb\n---\n"),
        ("a\r\nb\rc\n", "---\na\nb\nc\n---\n"),
        ("a", "---\na\n---\n"),
        ("a\n", "---\na\n---\n"),
    ] {
        assert_eq!(html_to_md(&yaml(payload)).unwrap(), expected);
    }
}

#[test]
fn test_yaml_markdown_mixed_line_endings() {
    for markdown in [
        "---\r\nname: demo\r\n---\r\n\r\nBody\r\n",
        "---\rname: demo\r---\r\rBody\r",
        "---\r\nname: demo\r---\n\nBody\n",
    ] {
        assert_eq!(
            round_trip(markdown),
            "---\nname: demo\n---\n\nBody\n",
            "markdown {markdown:?}"
        );
    }
}

#[test]
fn test_yaml_22_internal_and_trailing_boundaries() {
    assert_eq!(html_to_md(&yaml("a\n\nb\n")).unwrap(), "---\na\n\nb\n---\n");
}

#[test]
fn test_yaml_23_blank_first_payload_line() {
    for payload in ["\na", " \na", "\t\na", " \t\n a", "\r\na", "\ra"] {
        assert!(
            is_yaml_error(&html_to_md(&yaml(payload))),
            "payload {payload:?} should be rejected"
        );
    }
}

#[test]
fn test_yaml_dom_namespace_and_attribute_variants() {
    for html in [
        r#"<SCRIPT TYPE=application/yaml>a</SCRIPT>"#,
        r#"<script class="metadata" type="application/yaml" data-x="1">a</script>"#,
        r#"<script type=application/yaml>a</script>"#,
        r#"<script   type = application/yaml >a</script>"#,
        r#"<script type="application/yaml" type="other">a</script>"#,
    ] {
        assert_eq!(html_to_md(html).unwrap(), "---\na\n---\n");
    }
    let duplicate_other = r#"<script type="other" type="application/yaml">a</script>"#;
    assert_eq!(
        html_to_md(duplicate_other).unwrap(),
        "<script type=\"other\">a</script>\n"
    );
    assert_eq!(
        html_to_md(r#"<svg><script type="application/yaml">a</script></svg>"#).unwrap(),
        r#"<svg><script type="application/yaml">a</script></svg>"#.to_string() + "\n"
    );
}

#[test]
fn test_yaml_24_empty_payload() {
    assert!(is_yaml_error(&html_to_md(&yaml(""))));
}

#[test]
fn test_yaml_25_delimiter_like_payload_lines() {
    assert!(is_yaml_error(&html_to_md(&yaml("a\n---  \nb"))));
    assert!(is_yaml_error(&html_to_md(&yaml("a\n... \nc"))));
    assert_eq!(
        html_to_md(&yaml("a\n---\tb\n")).unwrap(),
        "---\na\n---\tb\n---\n"
    );
}

#[test]
fn test_yaml_26_no_yaml_element() {
    assert_eq!(html_to_md("<p>x</p>").unwrap(), "x\n");
}

#[test]
fn test_yaml_27_ampersands_and_entity_like_text() {
    assert_eq!(
        html_to_md(&yaml("a &amp; &lt;tag&gt; &text")).unwrap(),
        "---\na &amp; &lt;tag&gt; &text\n---\n"
    );
}

#[test]
fn test_yaml_28_control_characters_and_nul() {
    assert_eq!(
        html_to_md(&yaml("a\u{1}b\0c")).unwrap(),
        "---\na\u{1}b\u{FFFD}c\n---\n"
    );
}

// Sanitization and editor integration (test 29; test 30 runs in the editor)
// -------------------------------------------------------------------------
#[test]
fn test_yaml_29_unrelated_script() {
    let html = |markdown: &str| {
        let CodeMirrorDiffable::Plain(code_mirror) =
            source_to_codechat_for_web(markdown, Path::new("test.md"), 0.0, false, None)
                .unwrap()
                .source
        else {
            panic!("expected plain HTML");
        };
        code_mirror.doc
    };
    // A script in the body is untrusted even if its type matches front matter.
    for script in [
        "<script>alert(1)</script>",
        r#"<script type="text/javascript">alert(1)</script>"#,
        r#"<script type="application/yaml">untrusted</script>"#,
    ] {
        assert_eq!(html(script), "");
        let rendered = html(&format!("---\na\n---\n\n{script}\n"));
        assert_eq!(rendered, yaml("a"));
    }
}

// Doc blocks in source files (scope; HTML to Markdown rule 3)
// -----------------------------------------------------------
#[test]
fn test_yaml_doc_blocks() {
    // A `---` block in a doc block is ordinary Markdown.
    assert_eq!(markdown_to_html("---\na\n---\n"), "<hr />\n<h2>a</h2>\n");
    let blocks = doc_block_html_to_markdown(
        vec![CodeDocBlock::DocBlock(DocBlock {
            indent: String::new(),
            delimiter: "#".to_string(),
            contents: yaml("a"),
            lines: 0,
        })],
        None,
    )
    .unwrap();
    let CodeDocBlock::DocBlock(block) = &blocks[0] else {
        panic!()
    };
    assert_eq!(block.contents, format!("{}\n", yaml("a")));
}

// Foreign-content `script` elements are not HTML scripts, so they are neither
// YAML front matter nor an error.
#[test]
fn test_yaml_foreign_namespace_script() {
    // An HTML `<script>` at the start is still front matter.
    assert_eq!(
        html_to_md(r#"<script type="application/yaml">a</script>"#).unwrap(),
        "---\na\n---\n"
    );
    // SVG and MathML `<script>` elements convert as ordinary HTML.
    let svg_script = r#"<svg><script type="application/yaml">a</script></svg>"#;
    let mathml_script = r#"<math><script type="application/yaml">a</script></math>"#;
    assert_eq!(
        html_to_md(svg_script).unwrap(),
        "<svg><script type=\"application/yaml\">a</script></svg>\n"
    );
    assert_eq!(
        html_to_md(mathml_script).unwrap(),
        "<math><script type=\"application/yaml\">a</script></math>\n"
    );
    // Ordinary foreign content still converts.
    assert_eq!(
        html_to_md(r#"<svg><text>x</text></svg>"#).unwrap(),
        "<svg><text>x</text></svg>\n"
    );
    assert_eq!(
        html_to_md(r#"<math><mi>x</mi></math>"#).unwrap(),
        "<math><mi>x</mi></math>\n"
    );
    // A doc block has the same behavior.
    assert!(
        doc_block_html_to_markdown(
            vec![CodeDocBlock::DocBlock(DocBlock {
                indent: String::new(),
                delimiter: "/*".to_string(),
                contents: svg_script.to_string(),
                lines: 0,
            })],
            None
        )
        .is_ok()
    );
}

#[test]
fn test_yaml_template_contents() {
    let html = format!("<template>{}</template>", yaml("a"));
    let markdown = html_to_md(&html).unwrap();
    assert!(!markdown.starts_with("---"));
    assert!(
        doc_block_html_to_markdown(
            vec![CodeDocBlock::DocBlock(DocBlock {
                indent: String::new(),
                delimiter: "/*".to_string(),
                contents: html,
                lines: 0,
            })],
            None,
        )
        .is_ok()
    );
}

// Cursor locations (the Client keeps the YAML element out of TinyMCE)
// --------------------------------------------------------------------
#[test]
fn test_yaml_split_yaml_element() {
    assert_eq!(
        split_yaml_element(&format!("{}<p>x</p>", yaml("a\nb"))),
        ("a\nb".to_string(), "<p>x</p>".to_string())
    );
    assert_eq!(
        split_yaml_element("<p>x</p>"),
        (String::new(), "<p>x</p>".to_string())
    );
    assert_eq!(
        split_yaml_element(r#"<script class="x" TYPE=application/yaml>a</script><p>x</p>"#),
        ("a".to_string(), "<p>x</p>".to_string())
    );
}
