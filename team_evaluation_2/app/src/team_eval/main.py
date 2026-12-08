# `main.py` -- The application factory
# ====================================
#
# Run with `uvicorn team_eval.main:create_app --factory`. Tests call
# `create_app` with their own `Settings`, so each gets its own database.
#
# Imports
# -------
#
# ### Standard library
import logging
from collections.abc import AsyncIterator
from contextlib import asynccontextmanager
from pathlib import Path

# ### Third-party
from fastapi import FastAPI
from fastapi.staticfiles import StaticFiles
from starlette.middleware.sessions import SessionMiddleware

# ### Local
from . import auth, current_user, dev_login
from .config import Settings
from .db import create_tables, make_engine, make_session_factory
from .routes import home, student

logger = logging.getLogger(__name__)


# Build the app. The engine, session factory and settings go in `app.state`,
# where `db.get_session` and `config.get_settings` find them.
def create_app(
    # The settings to use; read from the environment and `.env` if omitted.
    settings: Settings | None = None,
) -> FastAPI:
    if settings is None:
        settings = Settings()
    engine = make_engine(settings.database_url)

    @asynccontextmanager
    async def lifespan(app: FastAPI) -> AsyncIterator[None]:
        create_tables(engine)
        yield
        engine.dispose()

    app = FastAPI(
        title="Team evaluation",
        lifespan=lifespan,
        docs_url=None,
        redoc_url=None,
        openapi_url=None,
    )
    app.state.settings = settings
    app.state.session_factory = make_session_factory(engine)
    app.state.oauth = auth.make_oauth(settings)

    # Production cookies require HTTPS. Only the explicitly enabled local
    # development login relaxes transport security (`NFR-1`).
    # <fragment id="cc-qv4GezxEzg"></fragment>
    app.add_middleware(
        SessionMiddleware,
        secret_key=settings.session_secret,
        same_site="lax",
        https_only=not settings.dev_login,
        max_age=settings.session_max_age,
    )
    app.add_exception_handler(
        current_user.SignInRequired, current_user.redirect_to_sign_in
    )

    app.include_router(current_user.router)
    app.include_router(auth.router)
    if settings.dev_login:
        logger.warning("Development login is enabled: anyone can sign in.")
        app.include_router(dev_login.router)
    app.include_router(home.router)
    app.include_router(student.router)
    app.mount(
        "/static",
        StaticFiles(directory=Path(__file__).parent / "static"),
        name="static",
    )
    return app
