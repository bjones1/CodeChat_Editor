# `home.py` -- Placeholder home page
# ==================================
#
# Shows who is signed in, proving that sessions, the database and templates
# work together.
#
# TODO: replace with the organizer's evaluation list (O2) or a student landing
# page once those screens exist.
#
# Imports
# -------
#
# ### Standard library
from typing import Annotated

# ### Third-party
from fastapi import APIRouter, Depends, Request
from fastapi.responses import HTMLResponse

# ### Local
from ..current_user import get_current_user
from ..models import Person
from ..templating import templates

router = APIRouter()


@router.get("/", response_class=HTMLResponse)
def home(
    # The current request.
    request: Request,
    # The signed-in Person.
    user: Annotated[Person, Depends(get_current_user)],
) -> HTMLResponse:
    return templates.TemplateResponse(request, "home.html", {"user": user})
