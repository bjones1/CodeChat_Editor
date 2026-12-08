# `test_app_smoke.py` -- The app starts, signs in and signs out
# =============================================================
#
# Imports
# -------
#
# ### Third-party
import pytest
from fastapi.testclient import TestClient
from pydantic import ValidationError

# ### Local
from team_eval.config import Settings
from team_eval.main import create_app


def make_settings(
    # The test's database.
    database_url: str,
    # Whether `/dev-login` exists.
    dev_login: bool,
) -> Settings:
    return Settings(
        _env_file=None,  # pyright: ignore[reportCallIssue]
        database_url=database_url,
        session_secret="test-secret-of-enough-length",
        sign_in_path="/dev-login",
        dev_login=dev_login,
    )


def test_dev_login_round_trip(database_url: str) -> None:
    app = create_app(make_settings(database_url, dev_login=True))
    with TestClient(app, follow_redirects=False) as client:
        response = client.get("/?tab=1")
        assert response.status_code == 303
        assert response.headers["location"] == "/dev-login?next=%2F%3Ftab%3D1"

        response = client.post(
            "/dev-login",
            data={
                "user_id": " Ann@Uni.edu ",
                "display_name": "Ann",
                "next": "/?tab=1",
            },
        )
        assert response.headers["location"] == "/?tab=1"

        page = client.get("/").text
        assert "Ann (ann@uni.edu)" in page
        assert 'href="/sign-out"' in page
        assert "Development login is enabled" in page

        response = client.get("/sign-out")
        assert response.headers["location"] == "/dev-login"
        assert client.get("/").status_code == 303


def test_dev_login_does_not_redirect_off_site(database_url: str) -> None:
    app = create_app(make_settings(database_url, dev_login=True))
    with TestClient(app, follow_redirects=False) as client:
        response = client.post(
            "/dev-login",
            data={"user_id": "ann@uni.edu", "next": "//evil.example"},
        )
        assert response.headers["location"] == "/"


def test_dev_login_is_absent_unless_enabled(database_url: str) -> None:
    app = create_app(make_settings(database_url, dev_login=False))
    with TestClient(app, follow_redirects=False) as client:
        assert client.get("/dev-login").status_code == 404
        assert (
            client.post("/dev-login", data={"user_id": "a"}).status_code == 404
        )


@pytest.mark.parametrize("path", ["C:/Program Files/Git/dev-login", "//x.org"])
def test_sign_in_path_must_be_local(database_url: str, path: str) -> None:
    with pytest.raises(ValidationError, match="path on this site"):
        Settings(
            _env_file=None,  # pyright: ignore[reportCallIssue]
            session_secret="test-secret-of-enough-length",
            sign_in_path=path,
        )
