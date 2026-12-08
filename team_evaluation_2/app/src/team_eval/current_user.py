# `current_user.py` -- Who is signed in, and signing out
# ======================================================
#
# The session cookie holds the signed-in Person's `id`; nothing else about the
# user is kept in it. A sign-in method (the development login now, Microsoft
# sign-in later) calls `remember_person` once it has found or created the
# Person, and every page that needs a user depends on `get_current_user`.
#
# Imports
# -------
#
# ### Standard library
from typing import Annotated
from urllib.parse import urlencode

# ### Third-party
from fastapi import APIRouter, Depends, Request
from fastapi.responses import RedirectResponse
from sqlalchemy.orm import Session

# ### Local
from .config import Settings, get_settings
from .db import get_session
from .models import Person

_PERSON_ID_KEY = "person_id"

router = APIRouter()


# Signing in
# ----------
#
# Raised by `get_current_user` when nobody is signed in; `main.create_app`
# registers `redirect_to_sign_in` to handle it.
class SignInRequired(Exception):
    def __init__(
        self,
        # The local URL to return to after signing in (`AUTH-4`).
        next_url: str,
    ) -> None:
        super().__init__(next_url)
        self.next_url = next_url


# Send the visitor to the configured sign-in path, carrying the page they
# asked for in `next`.
async def redirect_to_sign_in(
    # The request that needed a user.
    request: Request,
    # The exception carrying the page to return to.
    exc: Exception,
) -> RedirectResponse:
    assert isinstance(exc, SignInRequired)
    settings: Settings = request.app.state.settings
    query = urlencode({"next": exc.next_url})
    return RedirectResponse(f"{settings.sign_in_path}?{query}", status_code=303)


# The `next` value a sign-in page may redirect to. Only local paths are
# allowed; `//host` and `/\host` are treated by browsers as other sites.
def safe_next_url(
    # The `next` value from the query string or form.
    next_url: str | None,
    # `next_url` if it is a local path, otherwise `/`.
) -> str:
    if (
        next_url
        and next_url.startswith("/")
        and not next_url.startswith(("//", "/\\"))
    ):
        return next_url
    return "/"


# Record in the session that `person` is signed in.
def remember_person(
    # The request whose session to update.
    request: Request,
    # The Person who has just signed in.
    person: Person,
) -> None:
    request.session.clear()
    request.session[_PERSON_ID_KEY] = person.id


# FastAPI dependency: the signed-in Person. Raises `SignInRequired` when the
# session has no Person, or names one that no longer exists.
def get_current_user(
    # The current request.
    request: Request,
    # The request's database session.
    session: Annotated[Session, Depends(get_session)],
    # The signed-in Person.
) -> Person:
    person_id = request.session.get(_PERSON_ID_KEY)
    person = session.get(Person, person_id) if person_id is not None else None
    if person is None:
        next_url = request.url.path
        if request.url.query:
            next_url += "?" + request.url.query
        raise SignInRequired(next_url)
    return person


# Signing out
# -----------
#
# Linked from the base template, so it is reachable from every page
# (`AUTH-7`).
@router.get("/sign-out")
def sign_out(
    # The current request.
    request: Request,
    # The app's settings.
    settings: Annotated[Settings, Depends(get_settings)],
    # A redirect to the sign-in path.
) -> RedirectResponse:
    request.session.clear()
    return RedirectResponse(settings.sign_in_path, status_code=303)
