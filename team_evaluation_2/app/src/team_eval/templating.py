# `templating.py` -- The Jinja2 environment shared by all pages
# =============================================================
#
# Templates live in `templates/` and extend `base.html`. Autoescaping is on
# for `.html` files, so values are inserted as text unless a template marks
# them safe. Every template also receives the app's `settings`, which
# `base.html` uses to show the development-login warning.
#
# Imports
# -------
#
# ### Standard library
from pathlib import Path
from typing import Any

# ### Third-party
from fastapi import Request
from fastapi.templating import Jinja2Templates


def _settings_context(
    # The request being rendered.
    request: Request,
    # Extra template variables.
) -> dict[str, Any]:
    return {"settings": request.app.state.settings}


templates = Jinja2Templates(
    directory=Path(__file__).parent / "templates",
    context_processors=[_settings_context],
)
