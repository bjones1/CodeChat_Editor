# `test_student.py` -- Student access, validation and atomic submissions
# =====================================================================
#
# Imports
# -------
#
# ### Standard library
import re
from datetime import timedelta
from decimal import Decimal
from urllib.parse import urlencode

# ### Third-party
import pytest
from fastapi.testclient import TestClient
from sqlalchemy import select
from sqlalchemy.orm import Session

# ### Local
from conftest import SmallRun
from team_eval.config import Settings
from team_eval.main import create_app
from team_eval.models import (
    Answer,
    QuestionType,
    Response,
    RunQuestion,
    RunStatus,
    utc_now,
)
from team_eval.routes import student


@pytest.fixture
def client(database_url: str, session: Session, small_run: SmallRun):
    session.commit()
    app = create_app(
        Settings(
            _env_file=None,
            database_url=database_url,
            session_secret="student-tests-secret-long-enough",
            dev_login=True,
            sign_in_path="/dev-login",
        )
    )
    with TestClient(app, follow_redirects=False) as client:
        client.post("/dev-login", data={"user_id": small_run.ann.user_id})
        yield client


def form_url(small_run: SmallRun) -> str:
    return f"/evaluate/{small_run.run.token}"


def payload(client: TestClient, small_run: SmallRun) -> dict[str, str]:
    page = client.get(form_url(small_run))
    csrf = re.search(r'name="csrf_token"\s+value="([^"]+)"', page.text)
    assert csrf is not None, page.text
    qid = small_run.rating_question.id
    return {
        "csrf_token": csrf.group(1),
        f"text_{small_run.text_question.id}": "Our team worked well.",
        f"rating_{qid}_{small_run.bob.id}": "50",
        f"rating_{qid}_{small_run.cat.id}": "50",
        f"justification_{qid}": "",
    }


def saved_response(session: Session, small_run: SmallRun) -> Response | None:
    # End the observer's previous WAL read snapshot before checking a write
    # committed by the app's independent request session.
    session.rollback()
    return session.scalar(
        select(Response).where(Response.evaluator_id == small_run.ann.id)
    )


def test_access_requires_sign_in_and_own_roster(
    client: TestClient, small_run: SmallRun
) -> None:
    page = client.get(form_url(small_run))
    assert page.status_code == 200
    assert "bob" in page.text and "cat" in page.text
    assert "dan@uni.edu" not in page.text
    assert client.get("/evaluate/missing-token").status_code == 404
    client.get("/sign-out")
    redirect = client.get(form_url(small_run))
    assert redirect.status_code == 303
    assert "next=" in redirect.headers["location"]
    client.post("/dev-login", data={"user_id": "outsider@uni.edu"})
    denied = client.get(form_url(small_run))
    assert denied.status_code == 403
    assert "bob" not in denied.text and "Red" not in denied.text


def test_save_then_replace_preserves_first_timestamp(
    client: TestClient, session: Session, small_run: SmallRun
) -> None:
    data = payload(client, small_run)
    assert client.post(form_url(small_run), data=data).status_code == 303
    response = saved_response(session, small_run)
    assert response is not None
    first = response.first_submitted_at
    response_id = response.id
    data = payload(client, small_run)
    data[f"text_{small_run.text_question.id}"] = "Revised answer"
    data[f"rating_{small_run.rating_question.id}_{small_run.bob.id}"] = "60"
    data[f"rating_{small_run.rating_question.id}_{small_run.cat.id}"] = "40"
    data[f"justification_{small_run.rating_question.id}"] = "More design work"
    assert client.post(form_url(small_run), data=data).status_code == 303
    response = saved_response(session, small_run)
    assert response.id == response_id
    assert response.first_submitted_at == first
    assert response.last_submitted_at >= first
    assert len(response.answers) == 2
    rating = next(a for a in response.answers if a.ratings)
    assert sorted(r.points for r in rating.ratings) == [
        Decimal("40"),
        Decimal("60"),
    ]
    page = client.get(form_url(small_run)).text
    assert "Revised answer" in page
    assert "Last saved" in page


@pytest.mark.parametrize("bad", ["-1", "101", "NaN", "inf", "12.555", "abc"])
def test_invalid_rating_keeps_existing_response(
    client: TestClient, session: Session, small_run: SmallRun, bad: str
) -> None:
    data = payload(client, small_run)
    client.post(form_url(small_run), data=data)
    data[f"rating_{small_run.rating_question.id}_{small_run.bob.id}"] = bad
    data[f"text_{small_run.text_question.id}"] = "Do not save this"
    page = client.post(form_url(small_run), data=data)
    assert page.status_code == 400
    assert "Do not save this" in page.text
    response = saved_response(session, small_run)
    answer = next(a for a in response.answers if a.text)
    assert answer.text == "Our team worked well."


def test_sum_warning_needs_confirmation_and_keeps_raw_points(
    client: TestClient, session: Session, small_run: SmallRun
) -> None:
    data = payload(client, small_run)
    qid = small_run.rating_question.id
    data[f"rating_{qid}_{small_run.bob.id}"] = "40"
    data[f"rating_{qid}_{small_run.cat.id}"] = "40"
    warning = client.post(form_url(small_run), data=data)
    assert warning.status_code == 200
    assert "Submit anyway" in warning.text
    assert saved_response(session, small_run) is None
    back = client.post(form_url(small_run), data={**data, "edit": "1"})
    assert back.status_code == 200
    assert saved_response(session, small_run) is None
    assert (
        client.post(
            form_url(small_run), data={**data, "confirm_sums": "1"}
        ).status_code
        == 303
    )
    response = saved_response(session, small_run)
    assert [r.points for a in response.answers for r in a.ratings] == [
        Decimal("40"),
        Decimal("40"),
    ]


def test_tiny_unequal_raw_values_require_explanation(
    client: TestClient, session: Session, small_run: SmallRun
) -> None:
    data = payload(client, small_run)
    qid = small_run.rating_question.id
    data[f"rating_{qid}_{small_run.bob.id}"] = "0"
    data[f"rating_{qid}_{small_run.cat.id}"] = "1"
    denied = client.post(form_url(small_run), data=data)
    assert denied.status_code == 400
    assert "Explain why" in denied.text
    assert saved_response(session, small_run) is None


def test_optional_unanswered_and_multiple_rating_questions(
    client: TestClient, session: Session, small_run: SmallRun
) -> None:
    extra = RunQuestion(
        run=small_run.run,
        position=3,
        type=QuestionType.RATING,
        prompt="Optional second rating",
        required=False,
        justification_prompt="Explain",
    )
    session.add(extra)
    session.commit()
    data = payload(client, small_run)
    data[f"justification_{extra.id}"] = "Do not lose this explanation"
    page = client.post(form_url(small_run), data=data)
    assert page.status_code == 400
    assert "Enter ratings or clear the explanation" in page.text
    data[f"justification_{extra.id}"] = ""
    assert client.post(form_url(small_run), data=data).status_code == 303
    assert len(saved_response(session, small_run).answers) == 2
    data[f"rating_{extra.id}_{small_run.bob.id}"] = "50"
    data[f"rating_{extra.id}_{small_run.cat.id}"] = "50"
    assert client.post(form_url(small_run), data=data).status_code == 303
    assert len(saved_response(session, small_run).answers) == 3


@pytest.mark.parametrize(
    "target", ["self", "other_team", "unknown", "duplicate"]
)
def test_altered_rating_targets_never_save(
    client: TestClient, session: Session, small_run: SmallRun, target: str
) -> None:
    data = payload(client, small_run)
    qid = small_run.rating_question.id
    person_id = {
        "self": small_run.ann.id,
        "other_team": small_run.dan.id,
        "unknown": 999999,
        "duplicate": small_run.bob.id,
    }[target]
    items = [*data.items(), (f"rating_{qid}_{person_id}", "5")]
    result = client.post(
        form_url(small_run),
        content=urlencode(items),
        headers={"content-type": "application/x-www-form-urlencoded"},
    )
    assert result.status_code == 400
    assert saved_response(session, small_run) is None


def test_csrf_required(client: TestClient, small_run: SmallRun) -> None:
    data = payload(client, small_run)
    data["csrf_token"] = "wrong"
    assert client.post(form_url(small_run), data=data).status_code == 403


@pytest.mark.parametrize("manual", [False, True])
def test_closed_run_is_read_only_and_rejects_post(
    client: TestClient, session: Session, small_run: SmallRun, manual: bool
) -> None:
    data = payload(client, small_run)
    if manual:
        small_run.run.status = RunStatus.CLOSED
        small_run.run.closed_at = utc_now()
    else:
        small_run.run.closes_at = utc_now() - timedelta(seconds=1)
    session.commit()
    page = client.get(form_url(small_run))
    assert page.status_code == 200
    assert "closed" in page.text.lower()
    assert client.post(form_url(small_run), data=data).status_code == 409
    assert saved_response(session, small_run) is None


def test_deadline_during_save_rolls_back(
    client: TestClient, session: Session, small_run: SmallRun, monkeypatch
) -> None:
    data = payload(client, small_run)
    now = utc_now()
    small_run.run.closes_at = now + timedelta(seconds=1)
    session.commit()
    times = iter([now, now, now + timedelta(seconds=2)])
    monkeypatch.setattr(
        student, "utc_now", lambda: next(times, now + timedelta(seconds=2))
    )
    assert client.post(form_url(small_run), data=data).status_code == 409
    assert saved_response(session, small_run) is None


def test_markup_is_sanitized_and_answer_text_is_escaped(
    client: TestClient, session: Session, small_run: SmallRun
) -> None:
    small_run.text_question.prompt = (
        "**Prompt** <script>alert(1)</script> "
        "[bad](javascript:alert(1)) [safe](https://example.com)"
    )
    session.commit()
    data = payload(client, small_run)
    data[f"text_{small_run.text_question.id}"] = "<script>not code</script>"
    assert client.post(form_url(small_run), data=data).status_code == 303
    page = client.get(form_url(small_run)).text
    assert "<strong>Prompt</strong>" in page
    assert "<script>alert(1)</script>" not in page
    assert 'href="javascript:' not in page
    assert 'rel="noopener noreferrer"' in page
    assert "&lt;script&gt;not code&lt;/script&gt;" in page
    assert session.scalar(select(Answer).where(Answer.text.is_not(None)))
