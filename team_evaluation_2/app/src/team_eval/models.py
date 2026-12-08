# `models.py` -- Entities and integrity rules of the data model
# =============================================================
#
# Every entity of [section 7](../../../spec.md) is a table here. The database
# declares the rules it can check on a single row or table: uniqueness, value
# ranges, and the cascades of `DATA-3`. The cross-row rules of `DATA-1`, which
# depend on the roster, are checked by `check_response_integrity`; the code
# which saves a response calls it inside the same `atomic` block (`DATA-2`).
#
# All times are timezone-aware and stored as UTC (`NFR-4`); pages convert them
# to the viewer's time zone.
#
# Imports
# -------
#
# ### Standard library
import secrets
from datetime import UTC, datetime
from decimal import Decimal
from enum import StrEnum

# ### Third-party
from sqlalchemy import (
    CheckConstraint,
    DateTime,
    Dialect,
    Enum,
    ForeignKey,
    Integer,
    String,
    Text,
    TypeDecorator,
    UniqueConstraint,
    event,
    select,
)
from sqlalchemy.engine import Connection
from sqlalchemy.orm import (
    DeclarativeBase,
    Mapped,
    Mapper,
    Session,
    mapped_column,
    relationship,
    validates,
)


# Column types and helpers
# ------------------------
#
# The current time, as a timezone-aware UTC value.
def utc_now() -> datetime:
    return datetime.now(UTC)


# SQLite has no time zone support, so this type stores naive UTC values and
# hands back aware ones. Naive values are refused rather than guessed at: a
# naive `closes_at` would silently shift a run's deadline by the server's UTC
# offset.
# <fragment id="cc-dkeE8w49mK"></fragment>
class UtcDateTime(TypeDecorator[datetime]):
    impl = DateTime
    cache_ok = True

    def process_bind_param(
        self,
        # The aware datetime being written, or `None`.
        value: datetime | None,
        # Unused; required by `TypeDecorator`.
        dialect: Dialect,
        # The same instant as a naive UTC value.
    ) -> datetime | None:
        if value is None:
            return None
        if value.tzinfo is None:
            raise ValueError("naive datetimes cannot be stored; add a tzinfo")
        return value.astimezone(UTC).replace(tzinfo=None)

    def process_result_value(
        self,
        # The naive UTC value read from the database, or `None`.
        value: datetime | None,
        # Unused; required by `TypeDecorator`.
        dialect: Dialect,
        # The same instant, marked as UTC.
    ) -> datetime | None:
        return None if value is None else value.replace(tzinfo=UTC)


# Rating points are decimals with at most two places (`VAL-2`). SQLite would
# store a `Numeric` as a binary float, so this type stores an exact integer
# number of hundredths and reads it back as a `Decimal` with two places
# (`12.5` → `1250` → `Decimal("12.50")`). The range 0–100 is a `CHECK`
# constraint on the `Rating` table.
# <fragment id="cc-MGTtLl5iXg"></fragment>
class Points(TypeDecorator[Decimal]):
    impl = Integer
    cache_ok = True

    def process_bind_param(
        self,
        # The points as a `Decimal`, `int` or decimal string. Floats are
        # refused: `0.1` has no exact binary value.
        value: Decimal | int | str | None,
        # Unused; required by `TypeDecorator`.
        dialect: Dialect,
        # The points in hundredths.
    ) -> int | None:
        if value is None:
            return None
        if isinstance(value, float):
            raise TypeError("points must be a Decimal, int or str, not float")
        hundredths = Decimal(value) * 100
        if hundredths != hundredths.to_integral_value():
            raise ValueError(f"points {value} have more than two decimals")
        return int(hundredths)

    def process_result_value(
        self,
        # The stored hundredths, or `None`.
        value: int | None,
        # Unused; required by `TypeDecorator`.
        dialect: Dialect,
        # The points with exactly two decimal places.
    ) -> Decimal | None:
        return None if value is None else Decimal(value).scaleb(-2)


# User IDs are compared case-insensitively after trimming spaces (`AUTH-3`),
# so they are stored in this form. Sign-in, roster import and the organizer
# list all normalize through this function.
def normalize_user_id(
    # A user ID as typed or received.
    user_id: str,
    # The stored form.
) -> str:
    return user_id.strip().lower()


# A safety net for rows written without the ORM validators below. SQLite's
# `lower` changes only ASCII letters, but it is applied to a value that Python
# has already lower-cased, so the two agree.
_USER_ID_IS_NORMALIZED = "user_id = lower(trim(user_id)) AND user_id <> ''"


class QuestionType(StrEnum):
    TEXT = "text"
    RATING = "rating"


class RunStatus(StrEnum):
    OPEN = "open"
    CLOSED = "closed"


# An enum column stored as its string value, with a `CHECK` constraint that
# rejects any other string.
def _enum_column(
    # The `StrEnum` whose values the column accepts.
    enum_class: type[StrEnum],
    # A column type for `mapped_column`.
) -> Enum:
    return Enum(
        enum_class,
        native_enum=False,
        create_constraint=True,
        length=16,
        values_callable=lambda members: [member.value for member in members],
    )


# A random run token (`AUTH-5`): 32 bytes, so 256 bits of randomness.
def _new_run_token() -> str:
    return secrets.token_urlsafe(32)


# Entities
# --------
#
class Base(DeclarativeBase):
    pass


# Every entity has an `id` and creation and modification times (section 7).
# <fragment id="cc-F6jRCyfGdE"></fragment>
class Entity(Base):
    __abstract__ = True

    id: Mapped[int] = mapped_column(primary_key=True)
    created_at: Mapped[datetime] = mapped_column(UtcDateTime, default=utc_now)
    updated_at: Mapped[datetime] = mapped_column(
        UtcDateTime, default=utc_now, onupdate=utc_now
    )


# ### Person
#
# Created on first sign-in. Organizer status comes from configuration
# (`ROLE-2`), so nothing here records it. Evaluations and runs refer to their
# owner with `RESTRICT`: the app never deletes a Person (`DATA-4`).
# <fragment id="cc-PL51klviiG"></fragment>
class Person(Entity):
    __tablename__ = "person"
    __table_args__ = (
        CheckConstraint(
            _USER_ID_IS_NORMALIZED, name="person_user_id_normalized"
        ),
    )

    user_id: Mapped[str] = mapped_column(String(320), unique=True)
    microsoft_object_id: Mapped[str] = mapped_column(String(64), unique=True)
    display_name: Mapped[str] = mapped_column(String(200))

    @validates("user_id")
    def _normalize_user_id(
        self,
        # The attribute name, `user_id`.
        key: str,
        # The value being assigned.
        user_id: str,
        # The value actually stored.
    ) -> str:
        return normalize_user_id(user_id)


# ### Evaluation
#
# A reusable template. Deleting it deletes its questions; it cannot be deleted
# while it has runs (`ORG-3`, `DATA-3`), which the `RESTRICT` foreign key on
# `Run.evaluation_id` enforces. `passive_deletes="all"` keeps the ORM from
# trying to detach those runs first, so the database's refusal surfaces as an
# `IntegrityError`.
# <fragment id="cc-c8ljTXD8EM"></fragment>
class Evaluation(Entity):
    __tablename__ = "evaluation"

    owner_id: Mapped[int] = mapped_column(
        ForeignKey("person.id", ondelete="RESTRICT"), index=True
    )
    title: Mapped[str] = mapped_column(String(200))
    # Markdown.
    description: Mapped[str] = mapped_column(Text, default="")

    owner: Mapped[Person] = relationship()
    questions: Mapped[list["Question"]] = relationship(
        back_populates="evaluation",
        cascade="all, delete-orphan",
        passive_deletes=True,
        order_by="Question.position",
    )
    runs: Mapped[list["Run"]] = relationship(
        back_populates="evaluation", passive_deletes="all"
    )


# ### Question
#
# Reordering rewrites `position`. SQLite checks the uniqueness of
# (`evaluation_id`, `position`) after every row, not at commit, so a swap must
# pass through positions which are not in use (for example negative ones).
# <fragment id="cc-Sphi9BY2ub"></fragment>
class Question(Entity):
    __tablename__ = "question"
    __table_args__ = (
        UniqueConstraint("evaluation_id", "position"),
        CheckConstraint(
            "justification_prompt IS NULL OR type = 'rating'",
            name="question_justification_only_for_rating",
        ),
    )

    evaluation_id: Mapped[int] = mapped_column(
        ForeignKey("evaluation.id", ondelete="CASCADE")
    )
    position: Mapped[int]
    type: Mapped[QuestionType] = mapped_column(_enum_column(QuestionType))
    # Markdown.
    prompt: Mapped[str] = mapped_column(Text)
    required: Mapped[bool]
    # Markdown; only for `rating` questions, and optional there.
    justification_prompt: Mapped[str | None] = mapped_column(Text)

    evaluation: Mapped[Evaluation] = relationship(back_populates="questions")


# ### Run
#
# One use of an evaluation. Its owner always equals the evaluation's owner, so
# `owner_id` is not set by callers: it is copied from the evaluation when the
# run is inserted (see the `before_insert` hook below), and `owner` is
# read-only.
#
# Whether a run is open depends on the clock as well as on `status`; use
# `run_is_open` and `run_closed_at` rather than reading the columns. `close`
# and `reopen` apply the section 7 rules for changing them.
#
# Deleting a run deletes everything under it (`DATA-3`). Each child
# relationship below cascades in the ORM, and each foreign key cascades in
# the database, so a bulk `DELETE` gives the same result.
# <fragment id="cc-a59LSoccDJ"></fragment>
class Run(Entity):
    __tablename__ = "run"

    evaluation_id: Mapped[int] = mapped_column(
        ForeignKey("evaluation.id", ondelete="RESTRICT"), index=True
    )
    owner_id: Mapped[int] = mapped_column(
        ForeignKey("person.id", ondelete="RESTRICT"), index=True
    )
    name: Mapped[str] = mapped_column(String(200))
    token: Mapped[str] = mapped_column(
        String(64), unique=True, default=_new_run_token
    )
    # Markdown, copied from the evaluation when the run starts (`RUN-3`).
    description: Mapped[str] = mapped_column(Text, default="")
    status: Mapped[RunStatus] = mapped_column(
        _enum_column(RunStatus), default=RunStatus.OPEN
    )
    closes_at: Mapped[datetime | None] = mapped_column(UtcDateTime)
    # The time of the last closing; see `close` and `reopen`.
    closed_at: Mapped[datetime | None] = mapped_column(UtcDateTime)
    roster_file_name: Mapped[str] = mapped_column(String(255))
    roster_uploaded_at: Mapped[datetime] = mapped_column(UtcDateTime)

    evaluation: Mapped[Evaluation] = relationship(back_populates="runs")
    owner: Mapped[Person] = relationship(viewonly=True)
    questions: Mapped[list["RunQuestion"]] = relationship(
        back_populates="run",
        cascade="all, delete-orphan",
        passive_deletes=True,
        order_by="RunQuestion.position",
    )
    roster: Mapped[list["RosterEntry"]] = relationship(
        back_populates="run",
        cascade="all, delete-orphan",
        passive_deletes=True,
    )
    responses: Mapped[list["Response"]] = relationship(
        back_populates="run",
        cascade="all, delete-orphan",
        passive_deletes=True,
    )

    # Close the run (`RUN-4`). Closing a run which is already closed, by hand
    # or because its `closes_at` has passed, changes nothing, so it keeps its
    # original closing time.
    def close(
        self,
        # The current time.
        now: datetime,
    ) -> None:
        if run_is_open(self, now):
            self.status = RunStatus.CLOSED
            self.closed_at = now

    # Reopen a closed run (`RUN-4`); reopening an open run changes nothing.
    # Reopening clears `closes_at`. If the run had closed because its
    # `closes_at` passed, that time is first recorded as `closed_at`, which
    # always holds the last closing.
    def reopen(
        self,
        # The current time.
        now: datetime,
    ) -> None:
        if run_is_open(self, now):
            return
        if self.status is RunStatus.OPEN:
            self.closed_at = self.closes_at
        self.status = RunStatus.OPEN
        self.closes_at = None


# Copy the run's owner from its evaluation. By the time this runs, the unit of
# work has already inserted a new evaluation and set `evaluation_id`, so the
# query sees it.
# <fragment id="cc-TACnsVjG2u"></fragment>
@event.listens_for(Run, "before_insert")
def _copy_owner_from_evaluation(
    # Unused; required by the event.
    mapper: Mapper[Run],
    # The connection running the flush.
    connection: Connection,
    # The run being inserted.
    run: Run,
) -> None:
    run.owner_id = connection.scalar(
        select(Evaluation.owner_id).where(Evaluation.id == run.evaluation_id)
    )


# #### Run state
#
# A run is open if `status` is `open` and `closes_at` is unset or still in the
# future. It counts as closed from exactly `closes_at`, even though nothing
# writes `status` at that moment.
# <fragment id="cc-bssG2bxcfY"></fragment>
def run_is_open(
    # The run to check.
    run: Run,
    # The current time.
    now: datetime,
    # True while students may submit or change responses.
) -> bool:
    return run.status is RunStatus.OPEN and (
        run.closes_at is None or now < run.closes_at
    )


# When the run closed: the stored time of a manual close, which stands even if
# a `closes_at` set earlier passes later; otherwise `closes_at` once it has
# passed.
def run_closed_at(
    # The run to check.
    run: Run,
    # The current time.
    now: datetime,
    # The closing time, or `None` while the run is open.
) -> datetime | None:
    if run.status is RunStatus.CLOSED:
        return run.closed_at
    if run.closes_at is not None and now >= run.closes_at:
        return run.closes_at
    return None


# ### RunQuestion
#
# A snapshot of a Question, taken when the run starts (`RUN-3`). There is
# deliberately no link back to the Question: editing or deleting questions
# never affects runs (`DATA-3`). Answers refer only to these.
# <fragment id="cc-mMutFQp7zk"></fragment>
class RunQuestion(Entity):
    __tablename__ = "run_question"
    __table_args__ = (
        UniqueConstraint("run_id", "position"),
        CheckConstraint(
            "justification_prompt IS NULL OR type = 'rating'",
            name="run_question_justification_only_for_rating",
        ),
    )

    run_id: Mapped[int] = mapped_column(
        ForeignKey("run.id", ondelete="CASCADE")
    )
    position: Mapped[int]
    type: Mapped[QuestionType] = mapped_column(_enum_column(QuestionType))
    prompt: Mapped[str] = mapped_column(Text)
    required: Mapped[bool]
    justification_prompt: Mapped[str | None] = mapped_column(Text)

    run: Mapped[Run] = relationship(back_populates="questions")


# ### RosterEntry
#
# A team is the set of entries with the same `run` and `team`.
# <fragment id="cc-SCs15CaX8P"></fragment>
class RosterEntry(Entity):
    __tablename__ = "roster_entry"
    __table_args__ = (
        UniqueConstraint("run_id", "user_id"),
        CheckConstraint(
            _USER_ID_IS_NORMALIZED, name="roster_entry_user_id_normalized"
        ),
    )

    run_id: Mapped[int] = mapped_column(
        ForeignKey("run.id", ondelete="CASCADE")
    )
    user_id: Mapped[str] = mapped_column(String(320))
    team: Mapped[str] = mapped_column(String(200))
    name: Mapped[str | None] = mapped_column(String(200))

    run: Mapped[Run] = relationship(back_populates="roster")

    @validates("user_id")
    def _normalize_user_id(
        self,
        # The attribute name, `user_id`.
        key: str,
        # The value being assigned.
        user_id: str,
        # The value actually stored.
    ) -> str:
        return normalize_user_id(user_id)


# ### Response
#
# At most one per roster entry, enforced by the unique `evaluator_id`.
# Resubmitting replaces the answers but keeps the Response, and with it
# `first_submitted_at` (`STU-7`).
# <fragment id="cc-IPtD5Iga9K"></fragment>
class Response(Entity):
    __tablename__ = "response"

    run_id: Mapped[int] = mapped_column(
        ForeignKey("run.id", ondelete="CASCADE"), index=True
    )
    evaluator_id: Mapped[int] = mapped_column(
        ForeignKey("roster_entry.id", ondelete="CASCADE"), unique=True
    )
    first_submitted_at: Mapped[datetime] = mapped_column(UtcDateTime)
    last_submitted_at: Mapped[datetime] = mapped_column(UtcDateTime)

    run: Mapped[Run] = relationship(back_populates="responses")
    evaluator: Mapped[RosterEntry] = relationship()
    answers: Mapped[list["Answer"]] = relationship(
        back_populates="response",
        cascade="all, delete-orphan",
        passive_deletes=True,
    )


# ### Answer
#
# For a `text` question, `text` holds the answer. For a `rating` question,
# `ratings` holds the points per teammate and `justification` the optional
# explanation. An unanswered optional question has no Answer at all, and text
# with no non-whitespace character counts as unanswered (section 7).
# <fragment id="cc-6GEQ6d8wtq"></fragment>
class Answer(Entity):
    __tablename__ = "answer"
    __table_args__ = (UniqueConstraint("response_id", "question_id"),)

    response_id: Mapped[int] = mapped_column(
        ForeignKey("response.id", ondelete="CASCADE")
    )
    question_id: Mapped[int] = mapped_column(
        ForeignKey("run_question.id", ondelete="CASCADE"), index=True
    )
    text: Mapped[str | None] = mapped_column(Text)
    justification: Mapped[str | None] = mapped_column(Text)

    response: Mapped[Response] = relationship(back_populates="answers")
    question: Mapped[RunQuestion] = relationship()
    ratings: Mapped[list["Rating"]] = relationship(
        back_populates="answer",
        cascade="all, delete-orphan",
        passive_deletes=True,
    )


# ### Rating
#
# The raw points one evaluator gave one teammate; the report normalizes them
# (`REP-3`).
# <fragment id="cc-Rghj84smCx"></fragment>
class Rating(Entity):
    __tablename__ = "rating"
    __table_args__ = (
        UniqueConstraint("answer_id", "evaluatee_id"),
        CheckConstraint(
            "points_hundredths BETWEEN 0 AND 10000",
            name="rating_points_in_range",
        ),
    )

    answer_id: Mapped[int] = mapped_column(
        ForeignKey("answer.id", ondelete="CASCADE")
    )
    evaluatee_id: Mapped[int] = mapped_column(
        ForeignKey("roster_entry.id", ondelete="CASCADE"), index=True
    )
    points: Mapped[Decimal] = mapped_column("points_hundredths", Points)

    answer: Mapped[Answer] = relationship(back_populates="ratings")
    evaluatee: Mapped[RosterEntry] = relationship()


# Response integrity
# ------------------
#
# The rules of `DATA-1` that involve more than one row. The database already
# guarantees at most one Answer per question and one Rating per evaluatee;
# this checks the rest. It overlaps with `VAL-7`, deliberately: validation
# produces the messages a student sees, while this is the last check before a
# response is committed, whatever code path built it.
class ResponseIntegrityError(ValueError):
    def __init__(
        self,
        # One sentence per broken rule.
        problems: list[str],
    ) -> None:
        super().__init__("; ".join(problems))
        self.problems = problems


# Check one saved response. Call it inside the `atomic` block that saves the
# response, after adding its answers, and let the error abort the block. It
# flushes the session and then reads everything back from the database, so it
# works however the rows were built (through relationships or with IDs).
# <fragment id="cc-lTGa7Q8WKb"></fragment>
def check_response_integrity(
    # The session holding the response.
    session: Session,
    # The response to check.
    response: Response,
) -> None:
    session.flush()
    problems: list[str] = []

    evaluator = session.get_one(RosterEntry, response.evaluator_id)
    if evaluator.run_id != response.run_id:
        problems.append("the evaluator is not on this run's roster")
    teammate_ids = set(
        session.scalars(
            select(RosterEntry.id).where(
                RosterEntry.run_id == evaluator.run_id,
                RosterEntry.team == evaluator.team,
                RosterEntry.id != evaluator.id,
            )
        )
    )

    answers = session.scalars(
        select(Answer).where(Answer.response_id == response.id)
    ).all()
    for answer in answers:
        question = session.get_one(RunQuestion, answer.question_id)
        label = f"the answer to question {question.position}"
        if question.run_id != response.run_id:
            problems.append(f"{label} is for a question of another run")
            continue
        evaluatee_ids = list(
            session.scalars(
                select(Rating.evaluatee_id).where(Rating.answer_id == answer.id)
            )
        )
        if question.type is QuestionType.TEXT:
            if answer.text is None or not answer.text.strip():
                problems.append(f"{label} has no text")
            if evaluatee_ids or answer.justification is not None:
                problems.append(f"{label} has ratings or a justification")
            continue
        if answer.text is not None:
            problems.append(f"{label} has text, but the question is a rating")
        rated_ids = set(evaluatee_ids)
        if rated_ids - teammate_ids:
            problems.append(f"{label} rates someone who is not a teammate")
        if teammate_ids - rated_ids:
            problems.append(f"{label} does not rate every teammate")

    if problems:
        raise ResponseIntegrityError(problems)
