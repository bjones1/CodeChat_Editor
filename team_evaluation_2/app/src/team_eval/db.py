# `db.py` -- Engine, sessions and atomic operations
# =================================================
#
# The app stores everything in one SQLite file. Each request gets its own
# session through `get_session`. Anything that writes uses `atomic`, which
# makes the whole operation one transaction (`DATA-2`, `RUN-3`, `RUN-6`,
# `RUN-7`).
#
# Imports
# -------
#
# ### Standard library
from collections.abc import Iterator
from contextlib import contextmanager
from sqlite3 import Connection as SQLiteConnection
from typing import Any

# ### Third-party
from fastapi import Request
from sqlalchemy import Engine, create_engine, event
from sqlalchemy.engine import Connection
from sqlalchemy.orm import Session, SessionTransaction, sessionmaker

# ### Local
from .models import Base

# The execution option `atomic` sets to make the next `BEGIN` immediate.
_BEGIN_MODE_OPTION = "team_eval_begin_mode"
# Set in `Session.info` while the current transaction has flushed writes.
_HAS_FLUSHED_KEY = "team_eval_has_flushed"


# Engine
# ------
#
# Create the engine for a SQLite database URL and configure every connection
# it opens.
#
# * SQLite enforces foreign keys, and so the `ON DELETE CASCADE` rules of
#   `DATA-3`, only after `PRAGMA foreign_keys = ON` on each connection.
# * WAL journaling lets requests read while another request writes.
# * `timeout` makes a writer wait up to that many seconds for the write lock
#   instead of failing at once.
# * `check_same_thread` is off because FastAPI runs synchronous dependencies
#   and routes on a thread pool; a connection is still used by one thread at a
#   time.
#
# The Python `sqlite3` driver normally starts transactions itself, with a
# plain (deferred) `BEGIN`, and only before a write. `atomic` needs `BEGIN
# IMMEDIATE` instead, so the driver's own transaction handling is switched
# off (`isolation_level = None`) and the `begin` hook issues the `BEGIN`.
# This is the recipe from the SQLAlchemy SQLite dialect documentation,
# section "Serializable isolation / Savepoints / Transactional DDL".
# <fragment id="cc-p2e6m370TI"></fragment>
def make_engine(
    # A `sqlite:///path` URL.
    database_url: str,
    # Seconds a writer waits for another writer to finish.
    lock_timeout: float = 30,
) -> Engine:
    engine = create_engine(
        database_url,
        connect_args={"check_same_thread": False, "timeout": lock_timeout},
    )

    @event.listens_for(engine, "connect")
    def configure_connection(
        dbapi_connection: SQLiteConnection, connection_record: Any
    ) -> None:
        dbapi_connection.isolation_level = None
        cursor = dbapi_connection.cursor()
        cursor.execute("PRAGMA foreign_keys = ON")
        cursor.execute("PRAGMA journal_mode = WAL")
        cursor.close()

    @event.listens_for(engine, "begin")
    def begin_transaction(connection: Connection) -> None:
        mode = connection.get_execution_options().get(
            _BEGIN_MODE_OPTION, "DEFERRED"
        )
        connection.exec_driver_sql(f"BEGIN {mode}")

    return engine


# Create every table that does not exist yet. The spec needs no schema
# migrations in this version.
def create_tables(
    # The engine for the app's database.
    engine: Engine,
) -> None:
    Base.metadata.create_all(engine)


# Sessions
# --------
#
# Objects stay usable after a commit (`expire_on_commit=False`), since pages
# render them after the work is saved.
#
# The factory's sessions also record whether their current transaction has
# flushed any writes. `Session.new`, `dirty` and `deleted` are empty again
# after a flush, so without this `atomic` could not tell a read-only
# transaction from one holding uncommitted writes.
def make_session_factory(
    # The engine for the app's database.
    engine: Engine,
) -> sessionmaker[Session]:
    factory = sessionmaker(engine, expire_on_commit=False)

    @event.listens_for(factory, "after_flush")
    def note_flush(session: Session, flush_context: Any) -> None:
        session.info[_HAS_FLUSHED_KEY] = True

    @event.listens_for(factory, "after_transaction_end")
    def forget_flush(session: Session, transaction: SessionTransaction) -> None:
        if transaction.parent is None:
            session.info.pop(_HAS_FLUSHED_KEY, None)

    return factory


# FastAPI dependency: a session for one request, closed when the response has
# been sent. Closing rolls back anything not committed through `atomic`.
# `main.create_app` stores the factory in `app.state`.
def get_session(
    # The current request.
    request: Request,
    # The session, open until the response is sent.
) -> Iterator[Session]:
    with request.app.state.session_factory() as session:
        yield session


# Atomic operations
# -----------------
#
# Run a block as one transaction: it commits if the block finishes, and rolls
# back, saving nothing, if it raises.
#
# The transaction starts with `BEGIN IMMEDIATE`, which takes SQLite's write
# lock up front. A second `atomic` block on another connection therefore waits
# until the first commits, then runs on its result. Two simultaneous
# submissions of the same response thus apply one after the other, and the
# later one replaces the earlier one completely (`DATA-2`). With a deferred
# `BEGIN`, both could read first and the second would fail when it tried to
# write.
#
# A request usually reads before it writes (for example, `get_current_user`
# loads the Person), so the session may already be in a read-only
# transaction. That transaction is ended first. Decisions must be based on
# data read *inside* the block: anything read before it may have changed by
# the time the lock is granted. Expire the session's cached objects after
# taking the lock so those reads reload the committed state.
# <fragment id="cc-jjx7ZMWNjz"></fragment>
@contextmanager
def atomic(
    # A session from `make_session_factory`, holding no unsaved or
    # uncommitted changes.
    session: Session,
    # The same session, inside the transaction.
) -> Iterator[Session]:
    if session.in_transaction():
        if (
            session.new
            or session.dirty
            or session.deleted
            or session.info.get(_HAS_FLUSHED_KEY)
        ):
            raise RuntimeError(
                "atomic() needs a session without unsaved changes; make "
                "the changes inside the block"
            )
        session.commit()
    with session.begin():
        session.connection(execution_options={_BEGIN_MODE_OPTION: "IMMEDIATE"})
        session.expire_all()
        yield session
