# `student_validation.py` -- Validate a whole student's response
# ==============================================================
#
# Validation builds values for persistence without changing the database.
# The route saves them only after every question passes. Question and roster
# IDs come from the server; form keys are never treated as authority.
#
# Imports
# -------
#
# ### Standard library
import re
from dataclasses import dataclass, field
from decimal import Decimal

# ### Third-party
from starlette.datastructures import FormData

# ### Local
from .models import QuestionType, RunQuestion

_NUMBER = re.compile(r"(?:[0-9]+(?:[.,][0-9]{1,2})?|[.,][0-9]{1,2})\Z")
_CONTROLS = {"csrf_token", "confirm_sums", "edit"}


@dataclass
class ValidatedAnswer:
    question_id: int
    text: str | None = None
    ratings: dict[int, Decimal] = field(default_factory=dict)
    justification: str | None = None


@dataclass
class Validation:
    answers: list[ValidatedAnswer] = field(default_factory=list)
    values: dict[str, str] = field(default_factory=dict)
    errors: dict[str, str] = field(default_factory=dict)
    warnings: list[dict[str, str | int]] = field(default_factory=list)


# `VAL-1`--`VAL-7`: validate each answered question independently. Optional
# unanswered questions have no Answer, matching the data model's contract.
#
# For normalized percentages, the spread is (max(raw)-min(raw))/sum(raw)*100.
# Comparing (max(raw)-min(raw))*100 with sum(raw) is exactly the same test
# against one percentage point, without rounding a division (`VAL-6`).
# <fragment id="cc-9RSd0jEV9C"></fragment>
def validate_answers(
    # The immutable question snapshot for this run.
    questions: list[RunQuestion],
    # The current student's teammates, excluding the student themselves.
    teammate_ids: set[int],
    # All submitted fields, retaining duplicate keys for tampering checks.
    form: FormData,
    # Parsed answers, preserved strings, inline errors and sum warnings.
) -> Validation:
    result = Validation()
    allowed = set(_CONTROLS)
    for question in questions:
        if question.type is QuestionType.TEXT:
            allowed.add(f"text_{question.id}")
        else:
            allowed.update(
                f"rating_{question.id}_{member}" for member in teammate_ids
            )
            if question.justification_prompt:
                allowed.add(f"justification_{question.id}")
    for key, value in form.multi_items():
        if (
            key not in allowed
            or len(form.getlist(key)) != 1
            or not isinstance(value, str)
        ):
            result.errors["global"] = (
                "Your answers could not be saved because the team list has "
                "changed. Reload the page."
            )
        elif key not in _CONTROLS:
            result.values[key] = value
    if result.errors:
        return result
    for question in questions:
        qid = str(question.id)
        if question.type is QuestionType.TEXT:
            value = result.values.get(f"text_{qid}", "")
            if len(value) > 5000:
                result.errors[f"text_{qid}"] = (
                    "Use no more than 5000 characters."
                )
            elif not value.strip():
                if question.required:
                    result.errors[f"text_{qid}"] = "This answer is required."
            else:
                result.answers.append(ValidatedAnswer(question.id, text=value))
            continue
        raw = {
            member: result.values.get(f"rating_{qid}_{member}", "").strip()
            for member in teammate_ids
        }
        justification = result.values.get(f"justification_{qid}", "")
        filled = sum(bool(value) for value in raw.values())
        if not filled and not question.required:
            if justification.strip():
                result.errors[qid] = "Enter ratings or clear the explanation."
            continue
        if filled != len(teammate_ids) or not teammate_ids:
            result.errors[qid] = "Give points to every teammate."
            continue
        points: dict[int, Decimal] = {}
        for member, value in raw.items():
            # Leading zeroes do not change a value or spend conversion work.
            decimal = value.lstrip("0").replace(",", ".") or "0"
            if (
                len(decimal) > 6
                or not _NUMBER.fullmatch(value)
                or Decimal(decimal) > 100
            ):
                result.errors[f"rating_{qid}_{member}"] = (
                    "Enter a number from 0 to 100 with at most 2 decimals."
                )
            else:
                points[member] = Decimal(decimal)
        if len(points) != len(teammate_ids):
            continue
        total = sum(points.values(), Decimal(0))
        if not total:
            result.errors[qid] = "The total must be more than 0."
            continue
        if len(justification) > 5000:
            result.errors[f"justification_{qid}"] = (
                "Use no more than 5000 characters."
            )
        elif (
            question.justification_prompt
            and (max(points.values()) - min(points.values())) * 100 > total
            and not justification.strip()
        ):
            result.errors[f"justification_{qid}"] = (
                "Explain why your points are not equal."
            )
        if abs(total - 100) > Decimal("0.5"):
            result.warnings.append({"id": question.id, "sum": str(total)})
        result.answers.append(
            ValidatedAnswer(
                question.id,
                ratings=points,
                justification=justification or None,
            )
        )
    return result
