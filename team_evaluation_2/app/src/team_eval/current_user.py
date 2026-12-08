# `current_user.py` -- Sessions, permissions and request integrity
# ================================================================
#
# Authenticated pages resolve their Person from a signed session. OAuth tokens
# are never retained in that cookie. The object-ID binding also invalidates a
# session after an operator reconciles an account identity (`AUTH-3`).
#
# Imports
# -------
#
# ### Standard library
import secrets
from typing import Annotated
from urllib.parse import unquote, urlencode, urlsplit

# ### Third-party
from fastapi import APIRouter, Depends, HTTPException, Request
from fastapi.responses import RedirectResponse
from sqlalchemy.orm import Session

# ### Local
from .config import Settings, get_settings
from .db import get_session
from .models import Person, Run

_PERSON_ID_KEY = "person_id"
_OBJECT_ID_KEY = "person_object_id"
_CSRF_KEY = "csrf_token"
router = APIRouter()


# Signing in
# ----------
#
# `main.create_app` maps this exception to the configured sign-in page.
class SignInRequired(Exception):
    def __init__(
        self,
        # The local URL to resume after authentication.
        next_url: str,
    ) -> None:
        super().__init__(next_url)
        self.next_url = next_url


# Preserve a student link across the Microsoft redirect (`AUTH-4`).
# <fragment id="cc-dxOHQynf3b"></fragment>
async def redirect_to_sign_in(
    # The request that needs an authenticated Person.
    request: Request,
    # The exception carrying the return path.
    exc: Exception,
    # A redirect to the configured sign-in page.
) -> RedirectResponse:
    assert isinstance(exc, SignInRequired)
    settings: Settings = request.app.state.settings
    query = urlencode({"next": safe_next_url(exc.next_url)})
    return RedirectResponse(f"{settings.sign_in_path}?{query}", status_code=303)


# Browsers normalize backslashes and encoded separators differently. Reject
# them before redirecting so a return path cannot become another origin.
# <fragment id="cc-3qUYVxAANx"></fragment>
def safe_next_url(
    # A return path from the query string or form.
    next_url: str | None,
    # The local path, or the home page for an unsafe value.
) -> str:
    if not next_url:
        return "/"
    decoded = unquote(next_url)
    try:
        parsed = urlsplit(decoded)
    except ValueError:
        return "/"
    if (
        not decoded.startswith("/")
        or decoded.startswith("//")
        or "\\" in decoded
        or any(ord(character) <= 32 for character in decoded)
        or parsed.scheme
        or parsed.netloc
    ):
        return "/"
    return next_url


# Start a fresh session after either sign-in method. Rotating its CSRF token
# prevents a form opened before sign-in from authorizing later writes.
# <fragment id="cc-pyzYmmkEwi"></fragment>
def remember_person(
    # The request whose session will be replaced.
    request: Request,
    # The authenticated, persisted Person.
    person: Person,
) -> None:
    request.session.clear()
    request.session[_PERSON_ID_KEY] = person.id
    request.session[_OBJECT_ID_KEY] = person.microsoft_object_id
    csrf_token(request)


# Every protected route independently resolves the signed-in identity
# (`AUTH-6`). A removed or reconciled identity requires a new sign-in.
# <fragment id="cc-Mfg6YMJeEx"></fragment>
def get_current_user(
    # The current request.
    request: Request,
    # The request's database session.
    session: Annotated[Session, Depends(get_session)],
    # The signed-in Person, or a sign-in redirect through the handler.
) -> Person:
    person_id = request.session.get(_PERSON_ID_KEY)
    person = session.get(Person, person_id) if person_id is not None else None
    settings: Settings = request.app.state.settings
    if (
        person is None
        or request.session.get(_OBJECT_ID_KEY) != person.microsoft_object_id
        or (
            not settings.dev_login
            and person.microsoft_object_id.startswith("dev:")
        )
    ):
        request.session.clear()
        next_url = request.url.path
        if request.url.query:
            next_url += "?" + request.url.query
        raise SignInRequired(next_url)
    return person


# Permissions
# -----------
#
# Role membership grants capabilities in addition to, never in place of,
# roster membership. Ownership remains necessary on organizer resources.
# <fragment id="cc-YU0M3lIU9h"></fragment>
def is_organizer(
    # The authenticated account.
    user: Person,
    # The deployment's organizer list.
    settings: Settings,
    # Whether organizer actions are allowed (`ROLE-2`).
) -> bool:
    return user.user_id in settings.organizers


# <fragment id="cc-3Q2cOnUkjZ"></fragment>
def require_organizer(
    # The authenticated account.
    user: Person,
    # The deployment's organizer list.
    settings: Settings,
    # The same Person, or an explicit capability denial.
) -> Person:
    if not is_organizer(user, settings):
        raise HTTPException(
            status_code=403,
            detail="You do not have permission to create evaluations.",
        )
    return user


# Hide both missing runs and another organizer's runs (`ROLE-3`, `ACC-3`).
# <fragment id="cc-yamrKLSq3e"></fragment>
def require_owned_run(
    # The requested run, if it exists.
    run: Run | None,
    # The authenticated account.
    user: Person,
    # The deployment's organizer list.
    settings: Settings,
    # The same run after both capability and ownership checks.
) -> Run:
    if (
        run is None
        or not is_organizer(user, settings)
        or run.owner_id != user.id
    ):
        raise HTTPException(status_code=404, detail="Not found")
    return run


# Request integrity
# -----------------
#
# Signed cookies are readable by their owner, so the CSRF token is a separate
# random secret that a cross-site form cannot read. Templates put it in a
# hidden field; write routes call `verify_csrf` before changing data.
# <fragment id="cc-LDVjUcDAjk"></fragment>
def csrf_token(
    # The request carrying the signed browser session.
    request: Request,
    # A session-bound token for forms on this site.
) -> str:
    token = request.session.get(_CSRF_KEY)
    if not isinstance(token, str) or not token:
        token = secrets.token_urlsafe(32)
        request.session[_CSRF_KEY] = token
    return token


# <fragment id="cc-RKt0MRfRRk"></fragment>
def verify_csrf(
    # The request carrying the signed browser session.
    request: Request,
    # The hidden field submitted by a form.
    token: str | None,
    # Nothing; invalid or absent tokens abort the request.
) -> None:
    expected = request.session.get(_CSRF_KEY)
    if (
        not isinstance(expected, str)
        or not isinstance(token, str)
        or not secrets.compare_digest(expected.encode(), token.encode())
    ):
        raise HTTPException(
            status_code=403, detail="This form expired. Reload and try again."
        )


# Signing out
# -----------
#
# The existing sign-out link clears only this application's session. It is
# available on every page (`AUTH-7`); Microsoft sign-in still asks the user to
# select an account rather than silently reusing a prior browser account.
# <fragment id="cc-nduDScq96n"></fragment>
@router.get("/sign-out")
def sign_out(
    # The current request.
    request: Request,
    # The deployment's sign-in path.
    settings: Annotated[Settings, Depends(get_settings)],
    # A redirect after dropping all local identity and OAuth state.
) -> RedirectResponse:
    request.session.clear()
    return RedirectResponse(settings.sign_in_path, status_code=303)
