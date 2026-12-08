# `auth.py` -- Microsoft OpenID Connect sign-in
# ============================================
#
# Authlib performs the authorization-code/PKCE exchange and validates the
# signed ID token using tenant discovery and JWKS. This module additionally
# binds the validated Microsoft identity to one immutable Person (`AUTH-3`).
# See https://docs.authlib.org/en/latest/client/starlette.html and Microsoft's
# identity-platform/v2-protocols-oidc documentation.
#
# Imports
# -------
#
# ### Standard library
from collections.abc import Mapping
from typing import Annotated, Any
from urllib.parse import parse_qs, urlsplit
from uuid import UUID

# ### Third-party
from authlib.integrations.base_client import OAuthError
from authlib.integrations.starlette_client import OAuth
from fastapi import APIRouter, Depends, Request
from fastapi.responses import HTMLResponse, RedirectResponse
from httpx import HTTPError
from joserfc.errors import JoseError
from sqlalchemy import select
from sqlalchemy.orm import Session

# ### Local
from .config import Settings, get_settings
from .current_user import remember_person, safe_next_url
from .db import atomic, get_session
from .models import Person, normalize_user_id
from .templating import templates

router = APIRouter()
IDENTITY_ERROR = (
    "Your Microsoft account could not be matched. Contact your instructor."
)


# Provider configuration
# ----------------------
#
# Fixed tenant and callback URLs prevent an incoming Host header or login
# parameter from selecting another issuer or callback (`AUTH-1`, `AUTH-2`).
# <fragment id="cc-9NC8wLleeX"></fragment>
def make_oauth(
    # The deployment's Entra application registration.
    settings: Settings,
    # An OAuth registry; an absent configuration registers no provider.
) -> OAuth:
    oauth = OAuth()
    if settings.microsoft_configured:
        oauth.register(
            "microsoft",
            client_id=settings.ms_client_id,
            client_secret=settings.ms_client_secret,
            server_metadata_url=(
                "https://login.microsoftonline.com/"
                f"{settings.ms_tenant_id}/v2.0/"
                ".well-known/openid-configuration"
            ),
            client_kwargs={
                "scope": "openid profile email",
                "code_challenge_method": "S256",
                "timeout": 15,
            },
        )
    return oauth


# A failed provider or identity check never echoes external descriptions or
# tokens into HTML. Missing deployment configuration also fails closed.
# <fragment id="cc-X6ZwaYvm8o"></fragment>
def auth_error(
    # The request whose sign-in failed.
    request: Request,
    # A safe message written by this application.
    message: str,
    # The HTTP failure status.
    status_code: int = 400,
    # A sign-in page with no authenticated user.
) -> HTMLResponse:
    return templates.TemplateResponse(
        request,
        "sign_in.html",
        {"user": None, "next": "/", "error": message},
        status_code=status_code,
    )


# Identity binding
# ----------------
#
# Tenant validation happens before any identity lookup. An existing sign-in
# name and object ID must name the same Person; neither side can be silently
# reassigned. The write lock also serializes concurrent first sign-ins.
# <fragment id="cc-2nuPUpldrJ"></fragment>
def resolve_microsoft_person(
    # The request's database session.
    session: Session,
    # Claims already validated cryptographically by Authlib.
    claims: Mapping[str, Any],
    # The deployment's allowed tenant.
    settings: Settings,
    # The existing or newly persisted immutable identity.
) -> Person:
    if claims.get("tid") != settings.ms_tenant_id:
        raise ValueError(
            "This app accepts only accounts from the configured organization."
        )
    user_id = claims.get("preferred_username")
    object_id = claims.get("oid")
    if not isinstance(user_id, str) or not isinstance(object_id, str):
        raise ValueError(IDENTITY_ERROR)
    normalized = normalize_user_id(user_id)
    if (
        normalized.count("@") != 1
        or any(character.isspace() for character in normalized)
        or any(not part for part in normalized.split("@"))
        or len(normalized) > 320
    ):
        raise ValueError(IDENTITY_ERROR)
    try:
        immutable_id = str(UUID(object_id))
    except ValueError as exc:
        raise ValueError(IDENTITY_ERROR) from exc
    with atomic(session):
        by_name = session.scalar(
            select(Person).where(Person.user_id == normalized)
        )
        by_object = session.scalar(
            select(Person).where(Person.microsoft_object_id == immutable_id)
        )
        if by_name is None and by_object is None:
            name = claims.get("name")
            person = Person(
                user_id=normalized,
                microsoft_object_id=immutable_id,
                display_name=(
                    name[:200]
                    if isinstance(name, str) and name.strip()
                    else normalized
                ),
            )
            session.add(person)
            session.flush()
        elif by_name is not None and by_object is by_name:
            person = by_name
        else:
            raise ValueError(IDENTITY_ERROR)
    return person


# Browser routes
# --------------
#
# A student arrives here with a local run link. Missing credentials expose a
# usable error page rather than falling back to the development login.
# <fragment id="cc-OaV5oyZfsF"></fragment>
@router.get("/sign-in", response_class=HTMLResponse)
def sign_in(
    # The current request.
    request: Request,
    # The path to resume after authentication.
    next: str = "/",
    # The Microsoft sign-in page.
) -> HTMLResponse:
    settings: Settings = request.app.state.settings
    if not settings.microsoft_configured:
        return auth_error(
            request,
            "Microsoft sign-in is not configured. Contact your instructor.",
            status_code=503,
        )
    return templates.TemplateResponse(
        request,
        "sign_in.html",
        {"user": None, "next": safe_next_url(next), "error": None},
    )


# Authlib generates state, nonce and PKCE verifier and stores the temporary
# exchange state in the signed session. Associate the local return URL with
# that particular state so concurrent sign-in tabs cannot swap destinations.
# <fragment id="cc-iCn9XWXAP8"></fragment>
@router.get("/auth/login", response_model=None)
async def login(
    # The current request.
    request: Request,
    # The app's configured tenant and callback.
    settings: Annotated[Settings, Depends(get_settings)],
    # The path to resume after authentication.
    next: str = "/",
    # The Microsoft authorize redirect, or a safe failure page.
) -> RedirectResponse | HTMLResponse:
    if not settings.microsoft_configured:
        return auth_error(
            request,
            "Microsoft sign-in is not configured. Contact your instructor.",
            status_code=503,
        )
    provider = request.app.state.oauth.create_client("microsoft")
    try:
        response = await provider.authorize_redirect(
            request, settings.ms_redirect_uri, prompt="select_account"
        )
    except (OAuthError, HTTPError, ValueError):
        return auth_error(
            request,
            "Microsoft sign-in is unavailable. Try again.",
            status_code=503,
        )
    state = parse_qs(urlsplit(response.headers["location"]).query)["state"][0]
    request.session[f"auth_return:{state}"] = safe_next_url(next)
    return response


# Only Authlib's verified `userinfo` is used: never accept browser-provided
# identity fields or decode an unverified JWT. The library checks state,
# signature, issuer, audience, nonce and token times before returning it.
# <fragment id="cc-C50r4hm5PM"></fragment>
@router.get("/auth/callback", response_model=None)
async def callback(
    # The redirect carrying the authorization code and state.
    request: Request,
    # The app's configured tenant and callback.
    settings: Annotated[Settings, Depends(get_settings)],
    # The request's database session.
    session: Annotated[Session, Depends(get_session)],
    # The original local destination, or a safe failure page.
) -> RedirectResponse | HTMLResponse:
    if not settings.microsoft_configured:
        return auth_error(request, "Microsoft sign-in is not configured.", 503)
    state = request.query_params.get("state", "")
    next_url = safe_next_url(request.session.pop(f"auth_return:{state}", "/"))
    provider = request.app.state.oauth.create_client("microsoft")
    issuer = f"https://login.microsoftonline.com/{settings.ms_tenant_id}/v2.0"
    try:
        token = await provider.authorize_access_token(
            request,
            claims_options={
                "iss": {"essential": True, "value": issuer},
                "aud": {"essential": True, "value": settings.ms_client_id},
                "nonce": {"essential": True},
            },
            leeway=30,
        )
        claims = token.get("userinfo")
        if not isinstance(claims, Mapping):
            raise ValueError("missing validated ID token")
    except (OAuthError, JoseError, HTTPError, ValueError, KeyError):
        request.session.clear()
        return auth_error(
            request,
            "Microsoft sign-in could not be verified. Please try again.",
        )
    try:
        person = resolve_microsoft_person(session, claims, settings)
    except ValueError as exc:
        request.session.clear()
        return auth_error(request, str(exc), status_code=403)
    remember_person(request, person)
    return RedirectResponse(next_url, status_code=303)
