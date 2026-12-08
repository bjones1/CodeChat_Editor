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

# ### Third-party
from fastapi import FastAPI
from starlette.middleware.sessions import SessionMiddleware

# ### Local
from . import current_user, dev_login
from .config import Settings
from .db import create_tables, make_engine, make_session_factory
from .routes import home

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

    app = FastAPI(title="Team evaluation", lifespan=lifespan)
    app.state.settings = settings
    app.state.session_factory = make_session_factory(engine)

    # TODO: add `https_only=True` once Microsoft sign-in is deployed behind
    # HTTPS (`NFR-1`); until then, local runs use plain HTTP.
    app.add_middleware(
        SessionMiddleware, secret_key=settings.session_secret, same_site="lax"
    )
    app.add_exception_handler(
        current_user.SignInRequired, current_user.redirect_to_sign_in
    )

    app.include_router(current_user.router)
    if settings.dev_login:
        logger.warning("Development login is enabled: anyone can sign in.")
        app.include_router(dev_login.router)
    app.include_router(home.router)
    return app
