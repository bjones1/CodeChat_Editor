# This is a standalone implementation of the YAML front matter rules in
# `yaml-spec.md`. It intentionally performs no YAML parsing or validation.

from __future__ import annotations

import argparse
import html as html_module
import re
from html.parser import HTMLParser
from pathlib import Path
from typing import Iterable


ASCII_WHITESPACE = " \t\f\r\n"
YAML_TYPE = "application/yaml"


class YamlFrontMatterError(ValueError):
    """An explicit YAML front matter conversion error."""


def normalize_line_endings(text: str) -> str:
    return text.replace("\r\n", "\n").replace("\r", "\n")


def _split_lines(text: str) -> list[str]:
    normalized = normalize_line_endings(text)
    return normalized.split("\n")


def _payload_is_forbidden(payload: str) -> str | None:
    lowered = payload.lower()
    if "</script" in lowered:
        return "payload contains </script"
    if "<!--" in payload:
        return "payload contains <!--"
    if "\0" in payload:
        return "payload contains a NUL character"
    return None


def _validate_html_payload(payload: str) -> None:
    if payload == "":
        raise YamlFrontMatterError("YAML payload is empty")

    lines = _split_lines(payload)
    if lines[0].strip(" \t") == "":
        raise YamlFrontMatterError("YAML payload starts with a blank line")

    for line in lines:
        if re.fullmatch(r"(?:---|\.\.\.) *", line):
            raise YamlFrontMatterError(
                "YAML payload contains a closing-delimiter line"
            )


def extract_markdown_front_matter(markdown: str) -> tuple[str, str]:
    """Return the YAML payload and remaining Markdown.

    An absent, empty, or blank-leading metadata block produces an empty payload
    and leaves the original Markdown unchanged.
    """

    normalized = normalize_line_endings(markdown)
    if not normalized.startswith("---\n"):
        return "", normalized

    lines = normalized.split("\n")
    payload_lines: list[str] = []
    closing_index: int | None = None

    for index in range(1, len(lines)):
        if re.fullmatch(r"(?:---|\.\.\.) *", lines[index]):
            closing_index = index
            break
        payload_lines.append(lines[index])

    if closing_index is None:
        return "", normalized

    payload = "\n".join(payload_lines)
    if payload == "" or payload.split("\n", 1)[0].strip(" \t") == "":
        return "", normalized

    forbidden = _payload_is_forbidden(payload)
    if forbidden is not None:
        raise YamlFrontMatterError(forbidden)

    body = "\n".join(lines[closing_index + 1:])
    if body.startswith("\n"):
        body = body[1:]
    return payload, body


def markdown_document_to_html(markdown: str) -> tuple[str, str]:
    """Convert a Markdown document to a YAML element and ordinary HTML body."""

    payload, body = extract_markdown_front_matter(markdown)
    yaml_element = ""
    if payload:
        yaml_element = (
            '<script type="application/yaml">'
            f"{payload}"
            "</script>"
        )
    return yaml_element, markdown_to_html(body)


def markdown_to_html(markdown: str) -> str:
    """Render the small Markdown subset needed for ordinary document conversion."""

    text = normalize_line_endings(markdown)
    if not text:
        return ""

    output: list[str] = []
    paragraphs: list[str] = []

    def flush_paragraph() -> None:
        if paragraphs:
            output.append("<p>" + " ".join(paragraphs) + "</p>\n")
            paragraphs.clear()

    lines = text.split("\n")
    index = 0
    while index < len(lines):
        line = lines[index]
        if line.strip() == "":
            flush_paragraph()
        elif re.fullmatch(r"(?:---+|===+)", line.strip()):
            flush_paragraph()
            output.append("<hr />\n")
        elif line.startswith("# ") or line.startswith("## "):
            flush_paragraph()
            level = 2 if line.startswith("## ") else 1
            output.append(f"<h{level}>{html_module.escape(line[level + 1:].strip())}</h{level}>\n")
        elif index + 1 < len(lines) and re.fullmatch(r"=+", lines[index + 1].strip()):
            flush_paragraph()
            output.append(f"<h1>{html_module.escape(line)}</h1>\n")
            index += 1
        elif index + 1 < len(lines) and re.fullmatch(r"-+", lines[index + 1].strip()):
            flush_paragraph()
            output.append(f"<h2>{html_module.escape(line)}</h2>\n")
            index += 1
        else:
            paragraphs.append(html_module.escape(line))
        index += 1

    flush_paragraph()
    return "".join(output)


class _HtmlFrontMatterParser(HTMLParser):
    def __init__(self) -> None:
        super().__init__(convert_charrefs=False)
        self.events: list[tuple[str, str, dict[str, str | None]]] = []
        self._tag_depth = 0
        self._script_depth = 0
        self._script_payload: list[str] | None = None
        self._matching_script = False
        self.matching_elements: list[dict[str, object]] = []
        self.at_start = True

    def _mark_nonallowed_content(self) -> None:
        if self.at_start:
            self.at_start = False

    def handle_decl(self, decl: str) -> None:
        if self.at_start and decl.strip().lower() == "doctype html":
            return
        self._mark_nonallowed_content()

    def unknown_decl(self, data: str) -> None:
        self._mark_nonallowed_content()

    def handle_comment(self, data: str) -> None:
        self.events.append(("comment", f"<!--{data}-->", {}))

    def handle_data(self, data: str) -> None:
        if self._script_payload is not None:
            self._script_payload.append(data.replace("\0", "\N{REPLACEMENT CHARACTER}"))
            return

        if data and data.strip(ASCII_WHITESPACE) == "":
            if self.at_start:
                data_without_bom = data.lstrip("\N{BOM}")
                if data_without_bom.strip(ASCII_WHITESPACE) == "":
                    self.events.append(("text", data, {}))
                    return
        self.events.append(("text", data, {}))
        if data.lstrip("\N{BOM}").strip(ASCII_WHITESPACE) != "":
            self._mark_nonallowed_content()

    def handle_entityref(self, name: str) -> None:
        text = f"&{name};"
        if self._script_payload is not None:
            self._script_payload.append(text)
        else:
            self.events.append(("text", text, {}))

    def handle_charref(self, name: str) -> None:
        text = f"&#{name};"
        if self._script_payload is not None:
            self._script_payload.append(text)
        else:
            self.events.append(("text", text, {}))

    def handle_starttag(
        self, tag: str, attrs: list[tuple[str, str | None]]
    ) -> None:
        attrs_dict = {name: value for name, value in attrs}
        if tag.lower() == "script":
            script_type = attrs_dict.get("type")
            matching = script_type == YAML_TYPE
            if matching:
                self.matching_elements.append(
                    {
                        "at_start": self.at_start and self._tag_depth == 0,
                        "depth": self._tag_depth,
                        "payload": None,
                    }
                )
                self._script_payload = []
                self._matching_script = True
            self._script_depth += 1
        else:
            if self.at_start:
                self._mark_nonallowed_content()
            self.events.append(("start", tag, attrs_dict))
        self._tag_depth += 1

    def handle_startendtag(
        self, tag: str, attrs: list[tuple[str, str | None]]
    ) -> None:
        attrs_dict = {name: value for name, value in attrs}
        if tag.lower() == "script":
            script_type = attrs_dict.get("type")
            if script_type == YAML_TYPE:
                self.matching_elements.append(
                    {
                        "at_start": self.at_start and self._tag_depth == 0,
                        "depth": self._tag_depth,
                        "payload": "",
                    }
                )
        elif self.at_start:
            self._mark_nonallowed_content()

    def handle_endtag(self, tag: str) -> None:
        if tag.lower() == "script" and self._script_depth > 0:
            self._script_depth -= 1
            if self._matching_script:
                payload = "".join(self._script_payload or [])
                payload = payload.replace("\r\n", "\n").replace("\r", "\n")
                for element in reversed(self.matching_elements):
                    if element["payload"] is None:
                        element["payload"] = payload
                        break
                self._script_payload = None
                self._matching_script = False
            if self._tag_depth > 0:
                self._tag_depth -= 1
            return

        if tag.lower() not in {"br", "img", "meta", "link", "hr", "input"}:
            self.events.append(("end", tag, {}))
        if self._tag_depth > 0:
            self._tag_depth -= 1


def _leading_prefix_is_allowed(html: str) -> tuple[bool, str]:
    """Check whether leading prefix contains only BOM, whitespace, comments, or doctype."""

    remaining = html
    position = 0
    allowed = True

    while remaining:
        if remaining[0] in ASCII_WHITESPACE or remaining[0] == "\N{BOM}":
            position += 1
            remaining = remaining[1:]
            continue
        comment = re.match(r"<!--.*?-->", remaining, flags=re.DOTALL)
        if comment:
            position += len(comment.group(0))
            remaining = remaining[len(comment.group(0)):]
            continue
        doctype = re.match(r"(?is)<!doctype\s+html\s*>", remaining)
        if doctype:
            position += len(doctype.group(0))
            remaining = remaining[len(doctype.group(0)):]
            continue
        allowed = False
        break

    return allowed, remaining


def html_to_markdown(html: str) -> str:
    """Convert HTML to Markdown and preserve an allowed leading YAML element."""

    parser = _HtmlFrontMatterParser()
    parser.feed(html)
    parser.close()

    if not parser.matching_elements:
        return _ordinary_html_to_markdown(html)

    if len(parser.matching_elements) != 1:
        raise YamlFrontMatterError("a second YAML element is not allowed")

    element = parser.matching_elements[0]
    if not element["at_start"]:
        raise YamlFrontMatterError("YAML element is not at the start of the document")

    payload = element["payload"]
    if not isinstance(payload, str):
        raise YamlFrontMatterError("unterminated YAML element")
    _validate_html_payload(payload)

    payload = normalize_line_endings(payload)
    payload = payload.replace("\0", "\N{REPLACEMENT CHARACTER}")

    prefix_allowed, remaining = _leading_prefix_is_allowed(html)
    if not prefix_allowed:
        pass

    ordinary_source = re.sub(
        r"<script\b[^>]*\btype\s*=\s*[\"']application/yaml[\"'][^>]*>"
        r".*?</script\s*>",
        "",
        html,
        count=1,
        flags=re.DOTALL,
    )

    prefix = ""
    remaining_source = ordinary_source
    while remaining_source:
        if remaining_source[0] in ASCII_WHITESPACE or remaining_source[0] == "\N{BOM}":
            remaining_source = remaining_source[1:]
            continue
        doctype = re.match(r"(?is)<!doctype\s+html\s*>", remaining_source)
        if doctype:
            remaining_source = remaining_source[len(doctype.group(0)):]
            continue
        break
    ordinary_source = remaining_source

    front_matter = "---\n" + payload
    if not payload.endswith("\n"):
        front_matter += "\n"
    front_matter += "---\n"

    ordinary = _ordinary_html_to_markdown(ordinary_source)
    if ordinary:
        return front_matter + "\n" + ordinary
    return front_matter


def _ordinary_html_to_markdown(html: str) -> str:
    """Convert the ordinary HTML subset used when no front matter is present."""

    class _MarkdownConverter(HTMLParser):
        def __init__(self) -> None:
            super().__init__(convert_charrefs=False)
            self.output: list[str] = []
            self._block_tags = {"p", "div", "section", "article", "table", "tr"}
            self._heading_tags = {"h1", "h2", "h3", "h4", "h5", "h6"}

        def handle_comment(self, data: str) -> None:
            self.output.append(f"<!--{data}-->")

        def handle_decl(self, decl: str) -> None:
            self.output.append(f"<!{decl}>")

        def handle_entityref(self, name: str) -> None:
            self.output.append(f"&{name};")

        def handle_charref(self, name: str) -> None:
            self.output.append(f"&#{name};")

        def handle_data(self, data: str) -> None:
            self.output.append(data)

        def handle_starttag(
            self, tag: str, attrs: list[tuple[str, str | None]]
        ) -> None:
            if tag.lower() in {"br"}:
                self.output.append("\n")
            elif tag.lower() in self._block_tags:
                if self.output and not "".join(self.output).endswith("\n"):
                    self.output.append("\n")
            elif tag.lower() in self._heading_tags:
                if self.output and not "".join(self.output).endswith("\n"):
                    self.output.append("\n")
            elif tag.lower() == "script":
                self.output.append("")

        def handle_endtag(self, tag: str) -> None:
            if tag.lower() in self._block_tags:
                self.output.append("\n")
            elif tag.lower() in self._heading_tags:
                self.output.append("\n")

    converter = _MarkdownConverter()
    converter.feed(html)
    converter.close()

    text = "".join(converter.output)
    text = normalize_line_endings(text)
    text = re.sub(r"\n{3,}", "\n\n", text)
    text = text.strip("\n")
    if text:
        text += "\n"
    return text


def source_to_codechat_for_web(markdown: str) -> tuple[str, str]:
    """Alias for Markdown-to-HTML conversion."""

    return markdown_document_to_html(markdown)


def codechat_for_web_to_source(html: str) -> str:
    """Alias for HTML-to-Markdown conversion."""

    return html_to_markdown(html)


def main(argv: Iterable[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Implement YAML front matter Markdown/HTML conversion."
    )
    parser.add_argument("input", type=Path)
    parser.add_argument("--html-to-markdown", action="store_true")
    args = parser.parse_args(argv)

    text = args.input.read_text(encoding="utf-8")
    if args.html_to_markdown:
        print(html_to_markdown(text), end="")
    else:
        yaml_element, body = markdown_document_to_html(text)
        print(yaml_element, end="")
        print(body, end="")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
