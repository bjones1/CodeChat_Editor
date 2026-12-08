# `test_auth.py` -- OIDC verification and authorization boundaries
# ================================================================
#
# Microsoft is represented by an in-process HTTP transport and a real RSA
# signing key. Authlib still performs discovery, code exchange, signature and
# claim verification; these tests never claim a live university login.
#
# Imports
# -------
#
# ### Standard library
import time
from dataclasses import dataclass, field
from typing import Any
from urllib.parse import parse_qs, urlsplit

# ### Third-party
import httpx
import pytest
from fastapi import HTTPException, Request
from fastapi.testclient import TestClient
from joserfc import jwt
from joserfc.jwk import RSAKey
from sqlalchemy import func, select

# ### Local
from team_eval.config import Settings
from team_eval.current_user import (
    csrf_token,
    is_organizer,
    remember_person,
    require_organizer,
    require_owned_run,
    safe_next_url,
    verify_csrf,
)
from team_eval.main import create_app
from team_eval.models import Person

TENANT = "11111111-1111-1111-1111-111111111111"
CLIENT_ID = "22222222-2222-2222-2222-222222222222"
OBJECT_ID = "33333333-3333-3333-3333-333333333333"
OTHER_ID = "44444444-4444-4444-4444-444444444444"
ISSUER = f"https://login.microsoftonline.com/{TENANT}/v2.0"


def settings_for(database_url: str, **changes: Any) -> Settings:
    values = {
        "database_url": database_url,
        "session_secret": "test-secret-of-enough-length",
        "ms_tenant_id": TENANT,
        "ms_client_id": CLIENT_ID,
        "ms_client_secret": "test-client-secret",
        "ms_redirect_uri": "https://testserver/auth/callback",
    }
    return Settings(_env_file=None, **(values | changes))


# Discovery/JWKS and token responses go through Authlib's actual HTTP client.
# Its local transport refuses unanticipated calls, catching accidental access
# to an external identity service during the tests.
@dataclass
class MicrosoftProvider:
    key: RSAKey = field(
        default_factory=lambda: RSAKey.generate_key(auto_kid=True)
    )
    nonce: str = ""
    changes: dict[str, Any] = field(default_factory=dict)
    omitted: tuple[str, ...] = ()
    bad_signature: bool = False
    omit_id_token: bool = False
    token_calls: int = 0

    def respond(self, request: httpx.Request) -> httpx.Response:
        path = request.url.path
        if path.endswith("/.well-known/openid-configuration"):
            return httpx.Response(
                200,
                json={
                    "issuer": ISSUER,
                    "authorization_endpoint": ISSUER + "/authorize",
                    "token_endpoint": ISSUER + "/token",
                    "jwks_uri": ISSUER + "/keys",
                    "id_token_signing_alg_values_supported": ["RS256"],
                },
            )
        if path.endswith("/keys"):
            return httpx.Response(200, json={"keys": [self.key.as_dict()]})
        if path.endswith("/token"):
            self.token_calls += 1
            body = parse_qs(request.content.decode())
            assert body["grant_type"] == ["authorization_code"]
            assert body["code"] == ["local-test-code"]
            assert body["code_verifier"][0]
            now = int(time.time())
            claims = {
                "iss": ISSUER,
                "aud": CLIENT_ID,
                "sub": "pairwise-subject",
                "iat": now,
                "exp": now + 3600,
                "nonce": self.nonce,
                "tid": TENANT,
                "oid": OBJECT_ID,
                "preferred_username": " Ann@Uni.edu ",
                "name": "Ann",
            } | self.changes
            for claim in self.omitted:
                claims.pop(claim, None)
            signing_key = (
                RSAKey.generate_key() if self.bad_signature else self.key
            )
            encoded = jwt.encode(
                {"alg": "RS256", "kid": self.key.kid}, claims, signing_key
            )
            response = {
                "access_token": "test-access-token",
                "token_type": "Bearer",
            }
            if not self.omit_id_token:
                response["id_token"] = encoded
            return httpx.Response(200, json=response)
        raise AssertionError(
            f"Unexpected identity-provider request: {request.url}"
        )


def begin_login(client: TestClient, provider: MicrosoftProvider, next_url="/"):
    response = client.get("/auth/login", params={"next": next_url})
    assert response.status_code == 302
    query = parse_qs(urlsplit(response.headers["location"]).query)
    assert query["response_type"] == ["code"]
    assert query["code_challenge_method"] == ["S256"]
    assert query["prompt"] == ["select_account"]
    provider.nonce = query["nonce"][0]
    return query["state"][0]


def attach_provider(app, provider: MicrosoftProvider) -> None:
    remote = app.state.oauth.create_client("microsoft")
    remote.client_kwargs["transport"] = httpx.MockTransport(provider.respond)


def test_verified_oidc_login_preserves_local_link(database_url: str) -> None:
    app = create_app(settings_for(database_url))
    provider = MicrosoftProvider()
    attach_provider(app, provider)
    with TestClient(
        app, base_url="https://testserver", follow_redirects=False
    ) as client:
        state = begin_login(client, provider, "/student/secret-token?tab=1")
        response = client.get(
            "/auth/callback", params={"state": state, "code": "local-test-code"}
        )
        assert response.status_code == 303
        assert response.headers["location"] == "/student/secret-token?tab=1"
        cookie = response.headers["set-cookie"].lower()
        assert "secure" in cookie and "httponly" in cookie
        assert "samesite=lax" in cookie and "max-age=28800" in cookie
        assert client.get("/").status_code == 200
        with app.state.session_factory() as session:
            person = session.scalar(select(Person))
            assert person.user_id == "ann@uni.edu"
            assert person.microsoft_object_id == OBJECT_ID
        # A consumed state cannot authenticate again or replace the Person.
        assert (
            client.get(
                "/auth/callback",
                params={"state": state, "code": "local-test-code"},
            ).status_code
            == 400
        )
        assert provider.token_calls == 1


@pytest.mark.parametrize(
    "changes,omitted,bad_signature,expected",
    [
        ({"iss": "https://wrong.example"}, (), False, 400),
        ({"aud": "wrong-client"}, (), False, 400),
        ({"nonce": "wrong-nonce"}, (), False, 400),
        ({"exp": 1}, (), False, 400),
        ({}, ("nonce",), False, 400),
        ({}, (), True, 400),
        ({"tid": OTHER_ID}, (), False, 403),
        ({}, ("oid",), False, 403),
        ({}, ("preferred_username",), False, 403),
        ({"oid": "dev:ann@uni.edu"}, (), False, 403),
    ],
)
def test_bad_oidc_tokens_cannot_create_a_person(
    database_url: str,
    changes: dict,
    omitted: tuple,
    bad_signature: bool,
    expected: int,
) -> None:
    app = create_app(settings_for(database_url))
    provider = MicrosoftProvider(
        changes=changes, omitted=omitted, bad_signature=bad_signature
    )
    attach_provider(app, provider)
    with TestClient(
        app, base_url="https://testserver", follow_redirects=False
    ) as client:
        state = begin_login(client, provider)
        response = client.get(
            "/auth/callback", params={"state": state, "code": "local-test-code"}
        )
        assert response.status_code == expected
        assert client.get("/").status_code == 303
        with app.state.session_factory() as session:
            assert session.scalar(select(func.count()).select_from(Person)) == 0


@pytest.mark.parametrize("bad_state", [None, "wrong-state"])
def test_callback_requires_original_state(database_url: str, bad_state) -> None:
    app = create_app(settings_for(database_url))
    provider = MicrosoftProvider()
    attach_provider(app, provider)
    with TestClient(
        app, base_url="https://testserver", follow_redirects=False
    ) as client:
        begin_login(client, provider)
        query = {"code": "local-test-code"}
        if bad_state is not None:
            query["state"] = bad_state
        assert client.get("/auth/callback", params=query).status_code == 400
        assert provider.token_calls == 0


@pytest.mark.parametrize(
    "user_id,object_id",
    [("ann@uni.edu", OTHER_ID), ("renamed@uni.edu", OBJECT_ID)],
)
def test_identity_binding_refuses_both_mismatch_directions(
    database_url: str, user_id: str, object_id: str
) -> None:
    app = create_app(settings_for(database_url))
    provider = MicrosoftProvider()
    attach_provider(app, provider)
    with TestClient(
        app, base_url="https://testserver", follow_redirects=False
    ) as client:
        with app.state.session_factory.begin() as session:
            session.add(
                Person(
                    user_id=user_id,
                    microsoft_object_id=object_id,
                    display_name="Existing",
                )
            )
        state = begin_login(client, provider)
        response = client.get(
            "/auth/callback", params={"state": state, "code": "local-test-code"}
        )
        assert response.status_code == 403
        assert "could not be matched" in response.text
        with app.state.session_factory() as session:
            people = session.scalars(select(Person)).all()
            assert len(people) == 1
            assert people[0].user_id == user_id
            assert people[0].microsoft_object_id == object_id


def test_missing_configuration_fails_closed(database_url: str) -> None:
    app = create_app(settings_for(database_url, ms_client_secret=None))
    with TestClient(app, follow_redirects=False) as client:
        for path in ["/sign-in", "/auth/login", "/auth/callback"]:
            assert client.get(path).status_code == 503
        assert client.get("/dev-login").status_code == 404
        assert client.get("/").status_code == 303


def test_dev_login_cannot_impersonate_real_identity(database_url: str) -> None:
    app = create_app(settings_for(database_url, dev_login=True))
    with TestClient(app, follow_redirects=False) as client:
        with app.state.session_factory.begin() as session:
            session.add(
                Person(
                    user_id="ann@uni.edu",
                    microsoft_object_id=OBJECT_ID,
                    display_name="Ann",
                )
            )
        response = client.post("/dev-login", data={"user_id": "ann@uni.edu"})
        assert response.status_code == 403
        assert "separate development user ID" in response.text
        assert client.get("/").status_code == 303


@pytest.mark.parametrize(
    "value",
    [
        "https://evil.example",
        "//evil.example",
        "/\\evil.example",
        "/%2f%2fevil.example",
        "/%5cevil.example",
        "/\r\nevil.example",
    ],
)
def test_return_url_is_local(value: str) -> None:
    assert safe_next_url(value) == "/"


def test_roles_require_organizer_capability_and_run_ownership(
    small_run,
) -> None:
    settings = settings_for("sqlite://", organizers=[small_run.owner.user_id])
    assert is_organizer(small_run.owner, settings)
    assert (
        require_owned_run(small_run.run, small_run.owner, settings)
        is small_run.run
    )
    outsider = Person(
        id=999,
        user_id="other@uni.edu",
        microsoft_object_id=OTHER_ID,
        display_name="Other",
    )
    with pytest.raises(HTTPException) as denied:
        require_organizer(outsider, settings)
    assert denied.value.status_code == 403
    settings.organizers.append(outsider.user_id)
    with pytest.raises(HTTPException) as hidden:
        require_owned_run(small_run.run, outsider, settings)
    assert hidden.value.status_code == 404
    settings.organizers.remove(small_run.owner.user_id)
    with pytest.raises(HTTPException) as revoked:
        require_owned_run(small_run.run, small_run.owner, settings)
    assert revoked.value.status_code == 404


def test_csrf_is_session_bound_and_rotated_on_sign_in() -> None:
    request = Request({"type": "http", "session": {}})
    first = csrf_token(request)
    verify_csrf(request, first)
    for invalid in [None, "wrong", "非ascii"]:
        with pytest.raises(HTTPException) as error:
            verify_csrf(request, invalid)
        assert error.value.status_code == 403
    remember_person(request, Person(id=1, microsoft_object_id=OBJECT_ID))
    assert csrf_token(request) != first
    with pytest.raises(HTTPException):
        verify_csrf(request, first)


# An access token alone is never an identity assertion. Provider errors are
# rendered without reflecting untrusted descriptions or granting a session.
def test_missing_id_token_and_provider_denial_fail_closed(
    database_url: str,
) -> None:
    app = create_app(settings_for(database_url))
    provider = MicrosoftProvider(omit_id_token=True)
    attach_provider(app, provider)
    with TestClient(
        app, base_url="https://testserver", follow_redirects=False
    ) as client:
        state = begin_login(client, provider)
        assert (
            client.get(
                "/auth/callback",
                params={"state": state, "code": "local-test-code"},
            ).status_code
            == 400
        )
        state = begin_login(client, provider)
        response = client.get(
            "/auth/callback",
            params={
                "state": state,
                "error": "access_denied",
                "error_description": "untrusted-provider-details",
            },
        )
        assert response.status_code == 400
        assert "untrusted-provider-details" not in response.text
        assert client.get("/").status_code == 303
        with app.state.session_factory() as session:
            assert session.scalar(select(func.count()).select_from(Person)) == 0


def test_repeated_verified_login_reuses_the_bound_person(
    database_url: str,
) -> None:
    app = create_app(settings_for(database_url))
    provider = MicrosoftProvider()
    attach_provider(app, provider)
    with TestClient(
        app, base_url="https://testserver", follow_redirects=False
    ) as client:
        for _ in range(2):
            state = begin_login(client, provider, "//evil.example")
            response = client.get(
                "/auth/callback",
                params={"state": state, "code": "local-test-code"},
            )
            assert response.status_code == 303
            assert response.headers["location"] == "/"
        with app.state.session_factory() as session:
            assert session.scalar(select(func.count()).select_from(Person)) == 1


def test_public_api_docs_are_disabled(database_url: str) -> None:
    app = create_app(settings_for(database_url))
    with TestClient(app, follow_redirects=False) as client:
        for path in ["/docs", "/redoc", "/openapi.json"]:
            assert client.get(path).status_code == 404
