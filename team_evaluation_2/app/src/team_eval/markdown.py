# `markdown.py` -- Render question Markdown without executable content
# ===================================================================
#
# Imports
# -------
#
# ### Third-party
import bleach
from markdown_it import MarkdownIt
from markupsafe import Markup

_MARKDOWN = MarkdownIt("commonmark", {"html": False}).enable(
    ["table", "strikethrough"]
)
_TAGS = {
    "p",
    "br",
    "hr",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "blockquote",
    "ul",
    "ol",
    "li",
    "strong",
    "em",
    "s",
    "a",
    "img",
    "pre",
    "code",
    "table",
    "thead",
    "tbody",
    "tr",
    "th",
    "td",
}


# `Q-4`: only prompts are Markdown. Answers remain autoescaped plain text.
# A final sanitizer limits URL protocols, then external links are isolated
# from their opener. Raw HTML never enters the rendered Markdown DOM.
# <fragment id="cc-o6KDhAhxvC"></fragment>
def render_markdown(
    # A stored Markdown description or prompt.
    source: str,
    # Safe markup suitable for an autoescaped Jinja template.
) -> Markup:
    rendered = bleach.clean(
        _MARKDOWN.render(source),
        tags=_TAGS,
        attributes={"a": ["href", "title"], "img": ["src", "alt", "title"]},
        protocols={"http", "https", "mailto"},
        strip=True,
    )
    return Markup(
        rendered.replace("<a ", '<a target="_blank" rel="noopener noreferrer" ')
    )
