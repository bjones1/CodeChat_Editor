# `test_models.py` -- Tests of the data model (spec section 7)
# ============================================================
#
# Imports
# -------
#
# ### Standard library
import threading
import time
from datetime import UTC, datetime, timedelta, timezone
from decimal import Decimal

# ### Third-party
import pytest
from sqlalchemy import delete, func, select, text
from sqlalchemy.exc import IntegrityError, StatementError
from sqlalchemy.orm import Session, sessionmaker

# ### Local
from conftest import NOW, SmallRun, make_small_run
from team_eval.db import atomic
from team_eval.models import (
    Answer,
    Evaluation,
    Person,
    Question,
    QuestionType,
    Rating,
    Response,
    ResponseIntegrityError,
    RosterEntry,
    Run,
    RunQuestion,
    RunStatus,
    check_response_integrity,
    run_closed_at,
    run_is_open,
)


# Helpers
# -------
#
# Add a response by `evaluator` with a text answer and the given ratings.
def add_response(
    # The session to add to; nothing is flushed.
    session: Session,
    # The run's fixture objects.
    small: SmallRun,
    # Who answers.
    evaluator: RosterEntry,
    # Evaluatee → points for the rating question.
    ratings: dict[RosterEntry, str],
    # The new response.
) -> Response:
    response = Response(
        run=small.run,
        evaluator=evaluator,
        first_submitted_at=NOW,
        last_submitted_at=NOW,
    )
    Answer(response=response, question=small.text_question, text="Fine.")
    Answer(
        response=response,
        question=small.rating_question,
        justification="Because.",
        ratings=[
            Rating(evaluatee=evaluatee, points=Decimal(points))
            for evaluatee, points in ratings.items()
        ],
    )
    session.add(response)
    return response


def count(
    # The session to query.
    session: Session,
    # The entity whose rows to count.
    entity: type,
) -> int:
    return session.scalar(select(func.count()).select_from(entity)) or 0


# User IDs
# --------
def test_user_ids_are_trimmed_and_lower_cased(small_run: SmallRun) -> None:
    person = Person(
        user_id="  Alice@Uni.EDU ", microsoft_object_id="x", display_name="A"
    )
    entry = RosterEntry(run=small_run.run, user_id=" BOB@uni.edu", team="T")
    assert person.user_id == "alice@uni.edu"
    assert entry.user_id == "bob@uni.edu"


def test_user_id_uniqueness_ignores_case(session: Session) -> None:
    session.add_all(
        [
            Person(
                user_id="a@uni.edu", microsoft_object_id="1", display_name="A"
            ),
            Person(
                user_id="A@UNI.EDU", microsoft_object_id="2", display_name="B"
            ),
        ]
    )
    with pytest.raises(IntegrityError):
        session.flush()


def test_database_rejects_a_user_id_not_in_normal_form(
    session: Session,
) -> None:
    with pytest.raises(IntegrityError):
        session.execute(
            text(
                "INSERT INTO person (user_id, microsoft_object_id,"
                " display_name, created_at, updated_at)"
                " VALUES ('Mixed@Uni.edu', 'x', 'X', :now, :now)"
            ),
            {"now": NOW.replace(tzinfo=None).isoformat(" ")},
        )


def test_microsoft_object_id_is_unique(session: Session) -> None:
    session.add_all(
        [
            Person(
                user_id="a@uni.edu", microsoft_object_id="1", display_name="A"
            ),
            Person(
                user_id="b@uni.edu", microsoft_object_id="1", display_name="B"
            ),
        ]
    )
    with pytest.raises(IntegrityError):
        session.flush()


# Uniqueness
# ----------
def test_question_position_is_unique_within_an_evaluation(
    session: Session, small_run: SmallRun
) -> None:
    other = Evaluation(owner=small_run.owner, title="Other")
    for evaluation in (small_run.evaluation, small_run.evaluation, other):
        session.add(
            Question(
                evaluation=evaluation,
                position=1,
                type=QuestionType.TEXT,
                prompt="?",
                required=False,
            )
        )
    with pytest.raises(IntegrityError, match="UNIQUE"):
        session.flush()


def test_only_rating_questions_have_a_justification_prompt(
    session: Session, small_run: SmallRun
) -> None:
    session.add(
        Question(
            evaluation=small_run.evaluation,
            position=1,
            type=QuestionType.TEXT,
            prompt="?",
            required=False,
            justification_prompt="Why?",
        )
    )
    with pytest.raises(IntegrityError, match="justification"):
        session.flush()


def test_run_question_position_is_unique_within_a_run(
    session: Session, small_run: SmallRun
) -> None:
    session.add(
        RunQuestion(
            run=small_run.run,
            position=1,
            type=QuestionType.TEXT,
            prompt="?",
            required=False,
        )
    )
    with pytest.raises(IntegrityError, match="UNIQUE"):
        session.flush()


def test_run_tokens_are_long_random_and_unique(session: Session) -> None:
    first = make_small_run(session, "1").run
    second = make_small_run(session, "2").run
    # 32 random bytes in URL-safe base64 are 43 characters: 256 bits.
    assert len(first.token) == 43
    assert first.token != second.token
    second.token = first.token
    with pytest.raises(IntegrityError, match="UNIQUE"):
        session.flush()


def test_roster_user_id_is_unique_within_a_run(session: Session) -> None:
    small = make_small_run(session, "1")
    other = make_small_run(session, "2")
    session.add(RosterEntry(run=other.run, user_id="ann1@uni.edu", team="X"))
    session.flush()
    session.add(RosterEntry(run=small.run, user_id="ANN1@uni.edu", team="X"))
    with pytest.raises(IntegrityError, match="UNIQUE"):
        session.flush()


def test_one_response_per_roster_entry(
    session: Session, small_run: SmallRun
) -> None:
    for _ in range(2):
        session.add(
            Response(
                run=small_run.run,
                evaluator=small_run.ann,
                first_submitted_at=NOW,
                last_submitted_at=NOW,
            )
        )
    with pytest.raises(IntegrityError, match="UNIQUE"):
        session.flush()


def test_one_answer_per_question(session: Session, small_run: SmallRun) -> None:
    response = add_response(session, small_run, small_run.ann, {})
    response.answers.append(
        Answer(question=small_run.text_question, text="Again.")
    )
    with pytest.raises(IntegrityError, match="UNIQUE"):
        session.flush()


# Run owner
# ---------
def test_run_owner_is_copied_from_the_evaluation(
    session: Session, small_run: SmallRun
) -> None:
    assert small_run.run.owner_id == small_run.owner.id
    session.expire(small_run.run)
    assert small_run.run.owner is small_run.owner


def test_run_owner_ignores_a_different_owner_given_by_the_caller(
    session: Session, small_run: SmallRun
) -> None:
    other = Person(
        user_id="x@uni.edu", microsoft_object_id="x", display_name="X"
    )
    session.add(other)
    session.flush()
    run = Run(
        evaluation=small_run.evaluation,
        owner_id=other.id,
        name="Run 2",
        roster_file_name="r.csv",
        roster_uploaded_at=NOW,
    )
    session.add(run)
    session.flush()
    assert run.owner_id == small_run.owner.id


# Value types
# -----------
def test_points_are_stored_as_exact_hundredths(
    session: Session, small_run: SmallRun
) -> None:
    add_response(session, small_run, small_run.ann, {small_run.bob: "12.5"})
    session.flush()
    assert session.scalar(text("SELECT points_hundredths FROM rating")) == 1250
    session.expire_all()
    rating = session.scalars(select(Rating)).one()
    assert rating.points == Decimal("12.50")
    assert str(rating.points) == "12.50"


def test_points_above_100_are_rejected(
    session: Session, small_run: SmallRun
) -> None:
    add_response(session, small_run, small_run.ann, {small_run.bob: "100.01"})
    with pytest.raises(IntegrityError, match="rating_points_in_range"):
        session.flush()


def test_points_with_three_decimals_are_rejected(
    session: Session, small_run: SmallRun
) -> None:
    add_response(session, small_run, small_run.ann, {small_run.bob: "1.005"})
    with pytest.raises(StatementError, match="more than two decimals"):
        session.flush()


def test_times_round_trip_as_aware_utc(
    session: Session, small_run: SmallRun
) -> None:
    plus_five = timezone(timedelta(hours=5))
    small_run.run.closes_at = datetime(2026, 12, 20, 15, 30, tzinfo=plus_five)
    session.flush()
    session.expire_all()
    closes_at = session.get_one(Run, small_run.run.id).closes_at
    assert closes_at == datetime(2026, 12, 20, 10, 30, tzinfo=UTC)
    assert closes_at is not None and closes_at.tzinfo is UTC
    assert small_run.run.created_at.tzinfo is UTC


def test_naive_times_are_rejected(
    session: Session, small_run: SmallRun
) -> None:
    small_run.run.closes_at = datetime(2026, 12, 20, 15, 30)
    with pytest.raises(StatementError, match="naive"):
        session.flush()


# Run state
# ---------
#
# All of these use a run with a deadline one hour after `NOW`.
DEADLINE = NOW + timedelta(hours=1)


@pytest.fixture
def run(small_run: SmallRun) -> Run:
    small_run.run.closes_at = DEADLINE
    return small_run.run


def test_open_run_without_deadline_is_open(small_run: SmallRun) -> None:
    assert run_is_open(small_run.run, NOW + timedelta(days=365))
    assert run_closed_at(small_run.run, NOW) is None


def test_run_is_open_until_just_before_its_deadline(run: Run) -> None:
    assert run_is_open(run, DEADLINE - timedelta(microseconds=1))
    assert run_closed_at(run, DEADLINE - timedelta(microseconds=1)) is None


def test_run_is_closed_at_exactly_its_deadline(run: Run) -> None:
    assert not run_is_open(run, DEADLINE)
    assert run_closed_at(run, DEADLINE) == DEADLINE


def test_closed_status_closes_the_run(run: Run) -> None:
    run.close(NOW)
    assert run.status is RunStatus.CLOSED
    assert not run_is_open(run, NOW)
    assert run_closed_at(run, NOW) == NOW


def test_manual_close_keeps_its_time_after_the_deadline_passes(
    run: Run,
) -> None:
    run.close(NOW)
    later = DEADLINE + timedelta(hours=1)
    assert run_closed_at(run, later) == NOW


def test_closing_again_changes_nothing(run: Run) -> None:
    run.close(NOW)
    run.close(NOW + timedelta(minutes=5))
    assert run.closed_at == NOW


def test_closing_after_the_deadline_keeps_the_deadline(run: Run) -> None:
    later = DEADLINE + timedelta(hours=1)
    run.close(later)
    assert run.closed_at is None
    assert run_closed_at(run, later) == DEADLINE


def test_reopening_clears_the_deadline(run: Run) -> None:
    run.close(NOW)
    run.reopen(NOW + timedelta(minutes=5))
    assert run.status is RunStatus.OPEN
    assert run.closes_at is None
    assert run.closed_at == NOW
    assert run_is_open(run, DEADLINE + timedelta(days=1))


def test_reopening_after_the_deadline_records_it_as_closed_at(
    run: Run,
) -> None:
    run.reopen(DEADLINE + timedelta(hours=1))
    assert run.closed_at == DEADLINE
    assert run.closes_at is None
    assert run_is_open(run, DEADLINE + timedelta(hours=2))


def test_reopening_an_open_run_keeps_its_deadline(run: Run) -> None:
    run.reopen(NOW)
    assert run.closes_at == DEADLINE


# Cascades and deletion (`DATA-3`, `DATA-4`)
# ------------------------------------------
RUN_CHILDREN = (RunQuestion, RosterEntry, Response, Answer, Rating)


@pytest.mark.parametrize("how", ["orm", "sql"])
def test_deleting_a_run_deletes_everything_under_it(
    session: Session, how: str
) -> None:
    small = make_small_run(session, "1")
    other = make_small_run(session, "2")
    for each in (small, other):
        add_response(session, each, each.ann, {each.bob: "50", each.cat: "50"})
    session.commit()
    before = {entity: count(session, entity) for entity in RUN_CHILDREN}

    if how == "orm":
        session.delete(small.run)
    else:
        session.execute(delete(Run).where(Run.id == small.run.id))
    session.commit()

    for entity in RUN_CHILDREN:
        assert count(session, entity) == before[entity] / 2, entity
    assert count(session, Run) == 1
    assert count(session, Evaluation) == 2
    assert count(session, Person) == 2


def test_an_evaluation_with_runs_cannot_be_deleted(
    session: Session, small_run: SmallRun
) -> None:
    session.commit()
    session.delete(small_run.evaluation)
    with pytest.raises(IntegrityError, match="FOREIGN KEY"):
        session.commit()


def test_deleting_an_evaluation_deletes_its_questions(session: Session) -> None:
    owner = Person(
        user_id="o@uni.edu", microsoft_object_id="o", display_name="O"
    )
    evaluation = Evaluation(owner=owner, title="T")
    for position in (1, 2):
        Question(
            evaluation=evaluation,
            position=position,
            type=QuestionType.TEXT,
            prompt="?",
            required=False,
        )
    session.add(evaluation)
    session.commit()
    session.delete(evaluation)
    session.commit()
    assert count(session, Question) == 0
    assert count(session, Person) == 1


def test_deleting_a_question_does_not_affect_runs(
    session: Session, small_run: SmallRun
) -> None:
    question = Question(
        evaluation=small_run.evaluation,
        position=1,
        type=QuestionType.TEXT,
        prompt="?",
        required=False,
    )
    session.add(question)
    session.commit()
    session.delete(question)
    session.commit()
    assert count(session, RunQuestion) == 2


def test_a_person_who_owns_evaluations_cannot_be_deleted(
    session: Session, small_run: SmallRun
) -> None:
    session.commit()
    with pytest.raises(IntegrityError, match="FOREIGN KEY"):
        session.execute(delete(Person).where(Person.id == small_run.owner.id))


# Response integrity (`DATA-1`)
# -----------------------------
def test_a_complete_response_passes(
    session: Session, small_run: SmallRun
) -> None:
    s = small_run
    response = add_response(session, s, s.ann, {s.bob: "60", s.cat: "40"})
    check_response_integrity(session, response)


def test_a_response_by_someone_from_another_run_fails(
    session: Session,
) -> None:
    small = make_small_run(session, "1")
    other = make_small_run(session, "2")
    response = add_response(session, small, other.ann, {})
    with pytest.raises(ResponseIntegrityError, match="not on this run"):
        check_response_integrity(session, response)


def test_an_answer_to_another_runs_question_fails(session: Session) -> None:
    small = make_small_run(session, "1")
    other = make_small_run(session, "2")
    response = add_response(
        session, small, small.ann, {small.bob: "50", small.cat: "50"}
    )
    response.answers.append(Answer(question=other.text_question, text="Hi."))
    with pytest.raises(ResponseIntegrityError, match="another run"):
        check_response_integrity(session, response)


def test_a_text_answer_without_text_fails(
    session: Session, small_run: SmallRun
) -> None:
    s = small_run
    response = add_response(session, s, s.ann, {s.bob: "50", s.cat: "50"})
    response.answers[0].text = " \n\t"
    with pytest.raises(ResponseIntegrityError, match="no text"):
        check_response_integrity(session, response)


def test_an_answer_of_the_wrong_type_fails(
    session: Session, small_run: SmallRun
) -> None:
    s = small_run
    response = add_response(session, s, s.ann, {s.bob: "50", s.cat: "50"})
    response.answers[1].text = "Text for a rating question."
    response.answers[0].justification = "Justification for a text question."
    with pytest.raises(ResponseIntegrityError) as error:
        check_response_integrity(session, response)
    assert len(error.value.problems) == 2


@pytest.mark.parametrize(
    "rated",
    [
        pytest.param(("bob", "cat", "ann"), id="self"),
        pytest.param(("bob", "cat", "dan"), id="other-team"),
    ],
)
def test_rating_someone_who_is_not_a_teammate_fails(
    session: Session, small_run: SmallRun, rated: tuple[str, ...]
) -> None:
    ratings = {getattr(small_run, name): "30" for name in rated}
    response = add_response(session, small_run, small_run.ann, ratings)
    with pytest.raises(ResponseIntegrityError, match="not a teammate"):
        check_response_integrity(session, response)


def test_rating_someone_from_another_run_fails(session: Session) -> None:
    small = make_small_run(session, "1")
    other = make_small_run(session, "2")
    response = add_response(
        session,
        small,
        small.ann,
        {small.bob: "40", small.cat: "40", other.bob: "20"},
    )
    with pytest.raises(ResponseIntegrityError, match="not a teammate"):
        check_response_integrity(session, response)


def test_missing_a_teammate_fails(
    session: Session, small_run: SmallRun
) -> None:
    response = add_response(
        session, small_run, small_run.ann, {small_run.bob: "100"}
    )
    with pytest.raises(ResponseIntegrityError, match="every teammate"):
        check_response_integrity(session, response)


# Atomic saves (`DATA-2`)
# -----------------------
#
# Replace all answers of `response_id` with ratings from `ratings` (user ID →
# points), as a resubmission does. `pause_after_first`, if given, is set once
# the first rating is written and the block then waits, so another thread can
# try to save at the same time.
def resubmit(
    # Makes the session for this save.
    session_factory: sessionmaker[Session],
    # The response to replace.
    response_id: int,
    # Points per evaluatee user ID.
    ratings: dict[str, str],
    # Signalled half-way through the save, if given.
    pause_after_first: threading.Event | None = None,
) -> None:
    with session_factory() as session, atomic(session):
        response = session.get_one(Response, response_id)
        session.execute(delete(Answer).where(Answer.response_id == response_id))
        question = session.scalars(
            select(RunQuestion).where(
                RunQuestion.run_id == response.run_id,
                RunQuestion.type == QuestionType.RATING,
            )
        ).one()
        answer = Answer(response_id=response_id, question_id=question.id)
        session.add(answer)
        session.flush()
        for index, (user_id, points) in enumerate(ratings.items()):
            evaluatee = session.scalars(
                select(RosterEntry).where(
                    RosterEntry.run_id == response.run_id,
                    RosterEntry.user_id == user_id,
                )
            ).one()
            session.add(
                Rating(
                    answer_id=answer.id,
                    evaluatee_id=evaluatee.id,
                    points=Decimal(points),
                )
            )
            session.flush()
            if index == 0 and pause_after_first is not None:
                pause_after_first.set()
                time.sleep(0.5)
        response.last_submitted_at = datetime.now(UTC)


def test_an_exception_inside_atomic_saves_nothing(
    session: Session, small_run: SmallRun
) -> None:
    session.commit()
    with pytest.raises(RuntimeError, match="boom"), atomic(session):
        add_response(session, small_run, small_run.ann, {})
        session.flush()
        raise RuntimeError("boom")
    assert count(session, Response) == 0


def test_atomic_refuses_a_session_with_unsaved_changes(
    session: Session, small_run: SmallRun
) -> None:
    with pytest.raises(RuntimeError, match="unsaved"), atomic(session):
        pass


def test_simultaneous_resubmissions_never_mix(
    session: Session,
    session_factory: sessionmaker[Session],
    small_run: SmallRun,
) -> None:
    s = small_run
    response = add_response(session, s, s.ann, {s.bob: "50", s.cat: "50"})
    session.commit()
    first_is_writing = threading.Event()
    errors: list[BaseException] = []

    def save(ratings: dict[str, str], pause: threading.Event | None) -> None:
        try:
            resubmit(session_factory, response.id, ratings, pause)
        except BaseException as error:  # reported by the main thread
            errors.append(error)

    first = threading.Thread(
        target=save,
        args=({"bob@uni.edu": "10", "cat@uni.edu": "90"}, first_is_writing),
    )
    second = threading.Thread(
        target=save, args=({"bob@uni.edu": "70", "cat@uni.edu": "30"}, None)
    )
    first.start()
    assert first_is_writing.wait(5)
    # The first save now holds the write lock with half its ratings written.
    second.start()
    first.join()
    second.join()
    assert errors == []

    session.expire_all()
    points = {
        rating.evaluatee.user_id: rating.points
        for rating in session.scalars(select(Rating))
    }
    assert points == {
        "bob@uni.edu": Decimal("70"),
        "cat@uni.edu": Decimal("30"),
    }
    assert count(session, Answer) == 1
