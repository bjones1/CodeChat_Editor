# `conftest.py` -- Shared fixtures
# ================================
#
# Each test gets a fresh SQLite file in its own temporary directory, so tests
# never share state, and tests that need two connections (see the
# concurrency test in `test_models.py`) get real locking.
#
# Imports
# -------
#
# ### Standard library
from collections.abc import Iterator
from dataclasses import dataclass
from datetime import UTC, datetime
from pathlib import Path

# ### Third-party
import pytest
from sqlalchemy import Engine
from sqlalchemy.orm import Session, sessionmaker

# ### Local
from team_eval.db import create_tables, make_engine, make_session_factory
from team_eval.models import (
    Evaluation,
    Person,
    QuestionType,
    RosterEntry,
    Run,
    RunQuestion,
)

# A fixed "now" for tests which do not care about the clock.
NOW = datetime(2026, 12, 1, 12, 0, tzinfo=UTC)


# Database fixtures
# -----------------
@pytest.fixture
def database_url(tmp_path: Path) -> str:
    return f"sqlite:///{(tmp_path / 'test.db').as_posix()}"


@pytest.fixture
def engine(database_url: str) -> Iterator[Engine]:
    engine = make_engine(database_url, lock_timeout=10)
    create_tables(engine)
    yield engine
    engine.dispose()


@pytest.fixture
def session_factory(engine: Engine) -> sessionmaker[Session]:
    return make_session_factory(engine)


@pytest.fixture
def session(session_factory: sessionmaker[Session]) -> Iterator[Session]:
    with session_factory() as session:
        yield session


# A small run
# -----------
#
# One evaluation with a text question and a rating question, and a run of it
# whose roster has team `Red` (Ann, Bob, Cat) and team `Blue` (Dan).
@dataclass
class SmallRun:
    owner: Person
    evaluation: Evaluation
    run: Run
    text_question: RunQuestion
    rating_question: RunQuestion
    ann: RosterEntry
    bob: RosterEntry
    cat: RosterEntry
    dan: RosterEntry


def make_small_run(
    # The session to add the rows to; they are flushed, not committed.
    session: Session,
    # Distinguishes the people and run when one test needs several.
    suffix: str = "",
) -> SmallRun:
    owner = Person(
        user_id=f"owner{suffix}@uni.edu",
        microsoft_object_id=f"oid-owner{suffix}",
        display_name="Owner",
    )
    evaluation = Evaluation(owner=owner, title="Sprint 1")
    run = Run(
        evaluation=evaluation,
        name="Sprint 1 run",
        roster_file_name="roster.csv",
        roster_uploaded_at=NOW,
    )
    text_question = RunQuestion(
        run=run,
        position=1,
        type=QuestionType.TEXT,
        prompt="What went well?",
        required=True,
    )
    rating_question = RunQuestion(
        run=run,
        position=2,
        type=QuestionType.RATING,
        prompt="Rate your teammates.",
        required=True,
        justification_prompt="Explain unequal ratings.",
    )
    people = {
        name: RosterEntry(
            run=run, user_id=f"{name}{suffix}@uni.edu", team=team, name=name
        )
        for name, team in [
            ("ann", "Red"),
            ("bob", "Red"),
            ("cat", "Red"),
            ("dan", "Blue"),
        ]
    }
    session.add(run)
    session.flush()
    return SmallRun(
        owner, evaluation, run, text_question, rating_question, **people
    )


@pytest.fixture
def small_run(session: Session) -> SmallRun:
    return make_small_run(session)
