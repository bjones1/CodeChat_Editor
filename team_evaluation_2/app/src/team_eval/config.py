# `config.py` -- Deployment settings
# ==================================
#
# Settings come from environment variables prefixed with `TEAM_EVAL_`, or from
# a `.env` file in the directory the server starts in; `.env.example` lists
# them all.
#
# Imports
# -------
#
# ### Standard library
from typing import Annotated
from urllib.parse import urlsplit
from uuid import UUID

# ### Third-party
from fastapi import Request
from pydantic import Field, field_validator
from pydantic_settings import BaseSettings, NoDecode, SettingsConfigDict

# ### Local
from .models import normalize_user_id


# <fragment id="cc-mmu8cF6nM3"></fragment>
class Settings(BaseSettings):
    model_config = SettingsConfigDict(env_prefix="TEAM_EVAL_", env_file=".env")

    database_url: str = "sqlite:///./team_eval.db"
    # Signs the session cookie.
    session_secret: str = Field(min_length=16)
    # User IDs of organizers (`ROLE-2`), comma-separated in the environment.
    organizers: Annotated[list[str], NoDecode] = []
    # Where `current_user.get_current_user` sends visitors who are not signed
    # in. Every sign-in method (the development login now, Microsoft sign-in
    # later) is reached through this one path.
    sign_in_path: str = "/sign-in"
    # Enables `/dev-login`, where anyone can sign in as any user ID.
    dev_login: bool = False
    # Microsoft Entra ID application, for Microsoft sign-in (`AUTH-1`,
    # `AUTH-2`).
    ms_tenant_id: str | None = None
    ms_client_id: str | None = None
    ms_client_secret: str | None = None
    # Fixed, registered callback: never derive it from an untrusted Host header.
    ms_redirect_uri: str | None = None
    # Local development explicitly opts out through `dev_login`.
    session_max_age: int = Field(default=8 * 60 * 60, ge=60)

    @field_validator("organizers", mode="before")
    @classmethod
    def _split_organizers(
        cls,
        # A comma-separated string from the environment, or a list.
        value: str | list[str],
        # Normalized user IDs, without empty entries.
    ) -> list[str]:
        items = value.split(",") if isinstance(value, str) else value
        return [normalize_user_id(item) for item in items if item.strip()]

    # Git Bash rewrites environment values such as `/dev-login` into Windows
    # paths before Windows programs see them; refusing anything but a local
    # path turns that into a startup error rather than a broken redirect.
    @field_validator("sign_in_path")
    @classmethod
    def _require_local_path(
        cls,
        # The configured path.
        value: str,
        # The same path, if it is local.
    ) -> str:
        if (
            not value.startswith("/")
            or value.startswith("//")
            or "\\" in value
            or any(ord(character) <= 32 for character in value)
        ):
            raise ValueError("must be a path on this site, such as /sign-in")
        return value

    @field_validator("ms_tenant_id", "ms_client_id")
    @classmethod
    def _microsoft_guid(
        cls,
        # Tenant and application IDs from the Entra registration.
        value: str | None,
        # A canonical GUID, or absent configuration.
    ) -> str | None:
        if not value or not value.strip():
            return None
        return str(UUID(value.strip()))

    @field_validator("ms_client_secret", "ms_redirect_uri", mode="before")
    @classmethod
    def _blank_is_absent(
        cls,
        # Optional values read from environment or an explicit Settings.
        value: str | None,
        # Empty configuration is unavailable rather than usable credentials.
    ) -> str | None:
        return value.strip() if value and value.strip() else None

    @field_validator("ms_redirect_uri")
    @classmethod
    def _registered_callback(
        cls,
        # The absolute callback registered in Microsoft Entra.
        value: str | None,
        # The callback, restricted to HTTPS or local development HTTP.
    ) -> str | None:
        if value is None:
            return None
        parsed = urlsplit(value)
        local_http = parsed.scheme == "http" and parsed.hostname in {
            "localhost",
            "127.0.0.1",
            "::1",
        }
        if (
            not parsed.hostname
            or (parsed.scheme != "https" and not local_http)
            or parsed.username
            or parsed.password
            or parsed.query
            or parsed.fragment
            or parsed.path != "/auth/callback"
        ):
            raise ValueError("must be an HTTPS /auth/callback URL")
        return value

    @property
    def microsoft_configured(self) -> bool:
        return all(
            (
                self.ms_tenant_id,
                self.ms_client_id,
                self.ms_client_secret,
                self.ms_redirect_uri,
            )
        )


# FastAPI dependency: the settings `main.create_app` stored in `app.state`.
def get_settings(
    # The current request.
    request: Request,
) -> Settings:
    return request.app.state.settings
