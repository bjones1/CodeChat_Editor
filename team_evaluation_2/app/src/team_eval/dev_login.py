# `dev_login.py` -- Temporary development sign-in
# ===============================================
#
# Lets anyone sign in as any user ID, so pages and tests can be built before
# Microsoft sign-in exists. `main.create_app` mounts this router only when the
# `dev_login` setting is on; set `sign_in_path` to `/dev-login` to use it.
#
# The Person it creates gets the object ID `dev:<user ID>`, which no real
# Microsoft account has, so real and development identities never match each
# other under the `AUTH-3` binding rules.
#
# This explicitly enabled local test path refuses a Person already bound to
# a real Microsoft object ID. It cannot convert real identities into test
# accounts or impersonate them.
#
# Imports
# -------
#
# ### Standard library
from typing import Annotated

# ### Third-party
from fastapi import APIRouter, Depends, Form, Request
from fastapi.responses import HTMLResponse, RedirectResponse
from sqlalchemy import select
from sqlalchemy.orm import Session

# ### Local
from .current_user import remember_person, safe_next_url
from .db import atomic, get_session
from .models import Person, normalize_user_id
from .templating import templates

router = APIRouter()


@router.get("/dev-login", response_class=HTMLResponse)
def dev_login_form(
    # The current request.
    request: Request,
    # The page to return to after signing in.
    next: str = "/",
) -> HTMLResponse:
    return templates.TemplateResponse(
        request,
        "dev_login.html",
        {"user": None, "next": safe_next_url(next), "error": None},
    )


# <fragment id="cc-56xIelW8Nc"></fragment>
@router.post("/dev-login", response_model=None)
def dev_login(
    # The current request.
    request: Request,
    # The request's database session.
    session: Annotated[Session, Depends(get_session)],
    # The user ID to sign in as.
    user_id: Annotated[str, Form()],
    # Used only when this creates the Person; defaults to the user ID.
    display_name: Annotated[str, Form()] = "",
    # The page to return to after signing in.
    next: Annotated[str, Form()] = "/",
    # A redirect to `next`, or the form again with an error.
) -> RedirectResponse | HTMLResponse:
    normalized = normalize_user_id(user_id)
    if not normalized:
        return templates.TemplateResponse(
            request,
            "dev_login.html",
            {
                "user": None,
                "next": safe_next_url(next),
                "error": "Enter a user ID.",
            },
            status_code=400,
        )
    with atomic(session):
        person = session.scalar(
            select(Person).where(Person.user_id == normalized)
        )
        if person is None:
            person = Person(
                user_id=normalized,
                microsoft_object_id=f"dev:{normalized}",
                display_name=display_name.strip() or normalized,
            )
            session.add(person)
            session.flush()
        elif person.microsoft_object_id != f"dev:{normalized}":
            return templates.TemplateResponse(
                request,
                "dev_login.html",
                {
                    "user": None,
                    "next": safe_next_url(next),
                    "error": "This account belongs to Microsoft sign-in. "
                    "Use a separate development user ID.",
                },
                status_code=403,
            )
    remember_person(request, person)
    return RedirectResponse(safe_next_url(next), status_code=303)
