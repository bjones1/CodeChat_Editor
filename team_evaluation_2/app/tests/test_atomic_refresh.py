# `test_atomic_refresh.py` -- Fresh state inside atomic writes
# ==========================================================
#
# Imports
# -------
#
# ### Third-party
from sqlalchemy.orm import Session, sessionmaker

# ### Local
from conftest import NOW, SmallRun
from team_eval.db import atomic
from team_eval.models import Run, RunStatus, run_is_open


# A request may cache an open run before another request closes it. The write
# lock must refresh that same object before the first request decides whether
# to save a response.
def test_atomic_reloads_a_run_closed_by_another_session(
    session: Session,
    session_factory: sessionmaker[Session],
    small_run: SmallRun,
) -> None:
    session.commit()
    run_id = small_run.run.id

    with session_factory() as reader:
        cached_run = reader.get_one(Run, run_id)
        assert run_is_open(cached_run, NOW)

        with session_factory() as writer, atomic(writer):
            writer.get_one(Run, run_id).close(NOW)

        assert cached_run.status is RunStatus.OPEN
        with atomic(reader):
            refreshed_run = reader.get_one(Run, run_id)
            assert refreshed_run is cached_run
            assert refreshed_run.status is RunStatus.CLOSED
            assert refreshed_run.closed_at == NOW
            assert not run_is_open(refreshed_run, NOW)
