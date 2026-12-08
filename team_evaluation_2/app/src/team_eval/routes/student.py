# `student.py` -- The student's form and atomic response submission
# ================================================================
#
# Both reads and writes identify the student from the authenticated Person,
# never a form field. Validation and saving happen under the same write lock
# as the current roster/deadline check.
#
# Imports
# -------
#
# ### Standard library
import logging
from typing import Annotated, Any

# ### Third-party
from fastapi import APIRouter, Depends, HTTPException, Request
from fastapi.responses import HTMLResponse, RedirectResponse
from sqlalchemy import select
from sqlalchemy.exc import SQLAlchemyError
from sqlalchemy.orm import Session

# ### Local
from ..current_user import csrf_token, get_current_user, verify_csrf
from ..db import atomic, get_session
from ..markdown import render_markdown
from ..models import (
    Answer,
    Person,
    Rating,
    Response,
    ResponseIntegrityError,
    RosterEntry,
    Run,
    check_response_integrity,
    run_closed_at,
    run_is_open,
    utc_now,
)
from ..student_validation import Validation, validate_answers
from ..templating import templates

router = APIRouter()
logger = logging.getLogger(__name__)


class _ClosedDuringSave(Exception):
    pass


def _message(
    # The request whose student link could not be opened.
    request: Request,
    # The authenticated Person; the page can still offer sign-out.
    user: Person,
    # A safe application-written message, without another team's data.
    error: HTTPException,
) -> HTMLResponse:
    return templates.TemplateResponse(
        request,
        "student_message.html",
        {"user": user, "message": error.detail},
        status_code=error.status_code,
        headers={"Cache-Control": "no-store"},
    )


# No team names are included in rejection messages (`ACC-1`, `ACC-2`).
def _access_run(
    # The request's transaction.
    session: Session,
    # The opaque link token; possessing it does not grant access.
    token: str,
    # The signed-in student's normalized user ID.
    user_id: str,
    # A run and its authenticated roster member, or an HTTP error.
) -> tuple[Run, RosterEntry]:
    run = session.scalar(select(Run).where(Run.token == token))
    if run is None:
        raise HTTPException(
            404,
            "This evaluation link is not valid. Check the link or contact "
            "your instructor.",
        )
    member = session.scalar(
        select(RosterEntry).where(
            RosterEntry.run_id == run.id, RosterEntry.user_id == user_id
        )
    )
    if member is None:
        raise HTTPException(
            403,
            "You are not on the list of participants for this evaluation. "
            "If you think this is wrong, contact your instructor.",
        )
    return run, member


# CSV names take precedence; users who have not signed in still have a
# usable label. The same order applies to forms and reports (`REP-2`).
def _teammates(
    # The request's transaction.
    session: Session,
    # The authenticated roster entry.
    member: RosterEntry,
    # Other members of exactly this team, with resolved display names.
) -> list[dict[str, Any]]:
    rows = session.execute(
        select(RosterEntry, Person.display_name)
        .outerjoin(Person, Person.user_id == RosterEntry.user_id)
        .where(
            RosterEntry.run_id == member.run_id,
            RosterEntry.team == member.team,
            RosterEntry.id != member.id,
        )
    ).all()
    members = [
        {
            "id": entry.id,
            "name": entry.name or display_name or entry.user_id,
            "user_id": entry.user_id,
        }
        for entry, display_name in rows
    ]
    return sorted(members, key=lambda item: (item["name"], item["user_id"]))


# Build the page from only this member's previous response (`STU-5`,
# `STU-8`, `STU-9`). Posted values take precedence after a failed validation.
# <fragment id="cc-EPT2eu40kr"></fragment>
def _render(
    # The current request, used by Jinja and the CSRF cookie session.
    request: Request,
    # The request's database session.
    session: Session,
    # The signed-in Person.
    user: Person,
    # The authorized run and member.
    run: Run,
    member: RosterEntry,
    # Posted values and messages; None loads the previous saved values.
    validation: Validation | None = None,
    # A successful post-redirect-get confirmation.
    saved: bool = False,
    # HTTP status when the form reports a problem.
    status: int = 200,
) -> HTMLResponse:
    response = session.scalar(
        select(Response).where(Response.evaluator_id == member.id)
    )
    values: dict[str, str] = {}
    if response is not None:
        for answer in response.answers:
            qid = answer.question_id
            if answer.text is not None:
                values[f"text_{qid}"] = answer.text
            for rating in answer.ratings:
                values[f"rating_{qid}_{rating.evaluatee_id}"] = str(
                    rating.points
                )
            if answer.justification is not None:
                values[f"justification_{qid}"] = answer.justification
    if validation is not None:
        values = validation.values
    now = utc_now()
    return templates.TemplateResponse(
        request,
        "student.html",
        {
            "user": user,
            "run": run,
            "run_description": render_markdown(run.description),
            "member": member,
            "member_name": member.name or user.display_name or member.user_id,
            "teammates": _teammates(session, member),
            "questions": [
                {
                    "id": question.id,
                    "type": question.type.value,
                    "prompt": render_markdown(question.prompt),
                    "required": question.required,
                    "justification_prompt": (
                        render_markdown(question.justification_prompt)
                        if question.justification_prompt
                        else None
                    ),
                }
                for question in run.questions
            ],
            "values": values,
            "errors": validation.errors if validation else {},
            "warning_questions": validation.warnings if validation else [],
            "csrf_token": csrf_token(request),
            "saved_at": response.last_submitted_at if response else None,
            "saved": saved and response is not None,
            "closed": not run_is_open(run, now),
            "closed_at": run_closed_at(run, now),
        },
        status_code=status,
        headers={"Cache-Control": "no-store"},
    )


@router.get("/evaluate/{token}", response_class=HTMLResponse)
def student_form(
    # The opaque student link.
    token: str,
    # The current request.
    request: Request,
    # Authentication is resolved before any run details are looked up.
    user: Annotated[Person, Depends(get_current_user)],
    # The request's database session.
    session: Annotated[Session, Depends(get_session)],
    # Set only by a successful submission redirect.
    saved: bool = False,
) -> HTMLResponse:
    try:
        run, member = _access_run(session, token, user.user_id)
    except HTTPException as error:
        return _message(request, user, error)
    return _render(request, session, user, run, member, saved=saved)


# Under the write lock, refresh the run and roster before deciding whether
# the request may save. Replacing answers keeps the original Response and
# first_submitted_at, while cascade deletion removes all obsolete ratings.
# The model's integrity check is the last guard before commit (`DATA-2`).
# <fragment id="cc-qREVyZsn8s"></fragment>
@router.post("/evaluate/{token}", response_model=None)
async def submit_response(
    # The opaque student link.
    token: str,
    # The current request.
    request: Request,
    # The authenticated Person, independent of submitted fields.
    user: Annotated[Person, Depends(get_current_user)],
    # The request's database session.
    session: Annotated[Session, Depends(get_session)],
    # A fresh form on failure, or the saved-response confirmation.
) -> HTMLResponse | RedirectResponse:
    form = await request.form(max_fields=10000, max_part_size=65536)
    verify_csrf(request, form.get("csrf_token"))
    try:
        with atomic(session):
            run, member = _access_run(session, token, user.user_id)
            teammates = _teammates(session, member)
            validation = validate_answers(
                list(run.questions),
                {person["id"] for person in teammates},
                form,
            )
            if not run_is_open(run, utc_now()):
                validation.errors["global"] = (
                    "This evaluation is closed. Your changes were not saved."
                )
                validation.warnings = []
                return _render(
                    request, session, user, run, member, validation, status=409
                )
            if form.get("edit") == "1":
                validation.warnings = []
                return _render(request, session, user, run, member, validation)
            if validation.errors:
                validation.warnings = []
                return _render(
                    request, session, user, run, member, validation, status=400
                )
            if validation.warnings and form.get("confirm_sums") != "1":
                return _render(request, session, user, run, member, validation)
            now = utc_now()
            response = session.scalar(
                select(Response).where(Response.evaluator_id == member.id)
            )
            if response is None:
                response = Response(
                    run=run,
                    evaluator=member,
                    first_submitted_at=now,
                    last_submitted_at=now,
                )
                session.add(response)
                session.flush()
            else:
                response.answers.clear()
                session.flush()
                response.last_submitted_at = now
            for parsed in validation.answers:
                answer = Answer(
                    response=response,
                    question_id=parsed.question_id,
                    text=parsed.text,
                    justification=parsed.justification,
                )
                answer.ratings = [
                    Rating(evaluatee_id=member_id, points=points)
                    for member_id, points in parsed.ratings.items()
                ]
                session.add(answer)
            check_response_integrity(session, response)
            if not run_is_open(run, utc_now()):
                raise _ClosedDuringSave
    except _ClosedDuringSave:
        run, member = _access_run(session, token, user.user_id)
        validation.errors["global"] = (
            "This evaluation is closed. Your changes were not saved."
        )
        validation.warnings = []
        return _render(
            request, session, user, run, member, validation, status=409
        )
    except HTTPException as error:
        return _message(request, user, error)
    except (SQLAlchemyError, ResponseIntegrityError) as exc:
        # SQL exception strings may contain bound answer text (`NFR-1`).
        logger.error("Response save failed: %s", type(exc).__name__)
        return _message(
            request,
            user,
            HTTPException(
                503,
                "Something went wrong. Your answers were not saved. "
                "Please try again.",
            ),
        )
    return RedirectResponse(f"/evaluate/{token}?saved=true", status_code=303)
