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

# ### Third-party
from fastapi import Request
from pydantic import Field, field_validator
from pydantic_settings import BaseSettings, NoDecode, SettingsConfigDict

# ### Local
from .models import normalize_user_id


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
        if not value.startswith("/") or value.startswith("//"):
            raise ValueError("must be a path on this site, such as /sign-in")
        return value


# FastAPI dependency: the settings `main.create_app` stored in `app.state`.
def get_settings(
    # The current request.
    request: Request,
) -> Settings:
    return request.app.state.settings
