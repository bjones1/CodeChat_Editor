// Copyright (C) 2026 Bryan A. Jones.
//
// This file is part of the CodeChat Editor. The CodeChat Editor is free
// software: you can redistribute it and/or modify it under the terms of the GNU
// General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// The CodeChat Editor is distributed in the hope that it will be useful, but
// WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
// FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more
// details.
//
// You should have received a copy of the GNU General Public License along with
// the CodeChat Editor. If not, see
// [http://www.gnu.org/licenses](http://www.gnu.org/licenses).
//
// `student.js` -- Live guidance without replacing server validation
// ================================================================
//
// No answers are stored in the browser. The form works without JavaScript;
// this module adds sum guidance, local-time display and a faster Go back.

"use strict";

// Rating guidance
// ---------------
//
// Hundredths keep the 99.5–100.5 sum tolerance and the equality boundary
// exact. For a positive sum S, the normalized percentage range is
// (maximum - minimum) / S * 100; comparing (maximum - minimum) * 100 to S
// avoids rounding the percentages before VAL-6 is checked.
// <fragment id="cc-0AR7xqD7tb"></fragment>

function pointsInHundredths(
  // A numeric field's untrusted text, including an optional decimal comma.
  text
  // Integer hundredths, null for an empty field, or NaN for invalid input.
) {
  const value = text.trim();
  if (!value) return null;
  if (!/^(?:\d+(?:[.,]\d{1,2})?|[.,]\d{1,2})$/.test(value)) return NaN;
  const [whole, fraction = ""] = value.replace(",", ".").split(".");
  const points = Number(whole || "0") * 100
    + Number(fraction.padEnd(2, "0"));
  return Number.isSafeInteger(points) && points <= 10000 ? points : NaN;
}

function updateRatingGroup(
  // The fieldset for one question; its controls never affect another one.
  group,
  // Closed-run forms show the stored values without changing validity.
  closed
  // No return value; guidance and browser validity are updated in place.
) {
  const inputs = [...group.querySelectorAll("[data-rating]")];
  const values = inputs.map((input) => pointsInHundredths(input.value));
  const optionalEmpty = group.dataset.required !== "true"
    && values.every((value) => value === null);
  const validValues = values.filter((value) => Number.isFinite(value));
  const sum = validValues.reduce((total, value) => total + value, 0);
  const complete = values.length > 0
    && values.every((value) => Number.isFinite(value));
  const sumText = new Intl.NumberFormat("en", {
    maximumFractionDigits: 2
  }).format(sum / 100);
  group.querySelector("[data-rating-total]").textContent = sumText;

  const warning = group.querySelector("[data-sum-warning]");
  const invalid = values.some((value) => Number.isNaN(value));
  warning.hidden = optionalEmpty || invalid || Math.abs(sum - 10000) <= 50;
  warning.textContent = `The total should be 100 (currently ${sumText}).`;

  if (closed) return;
  for (let index = 0; index < inputs.length; index += 1) {
    const input = inputs[index];
    input.required = group.dataset.required === "true" || !optionalEmpty;
    input.setCustomValidity(Number.isNaN(values[index])
      ? "Enter a number from 0 to 100 with at most two decimal places."
      : "");
  }

  const justification = group.querySelector("[data-justification]");
  if (justification) {
    const unequal = complete && sum > 0
      && (Math.max(...values) - Math.min(...values)) * 100 > sum;
    justification.required = unequal;
    group.querySelector("[data-justification-note]").textContent = unequal
      ? "An explanation is required for this distribution."
      : "Required if your points are not distributed equally.";
  }
}

// Saved-time and confirmation behavior
// ------------------------------------
//
// Go back does not save a response. The ordinary Submit button asks the
// server to validate again, while Submit anyway explicitly acknowledges the
// non-100 total. Editing any field dismisses a stale confirmation panel.
// <fragment id="cc-BPT1NWFsQV"></fragment>

function dismissConfirmation(
  // The evaluation form containing the two submission states.
  form
  // No return value; switch back to the editable, unconfirmed state.
) {
  const panel = form.querySelector("[data-confirmation-panel]");
  if (panel) {
    panel.hidden = true;
    for (const control of panel.querySelectorAll("button, input")) {
      control.disabled = true;
    }
  }
  const standard = form.querySelector("[data-standard-submit]");
  if (standard) standard.hidden = false;
}

for (const time of document.querySelectorAll("time[data-local-time]")) {
  const instant = new Date(time.dateTime);
  if (!Number.isNaN(instant.getTime())) {
    time.textContent = new Intl.DateTimeFormat(undefined, {
      dateStyle: "medium",
      timeStyle: "long"
    }).format(instant);
  }
}

const form = document.querySelector("#student-form");
if (form) {
  const closed = form.dataset.closed === "true";
  for (const group of form.querySelectorAll("[data-rating-group]")) {
    updateRatingGroup(group, closed);
  }
  if (!closed) {
    form.addEventListener("input", (event) => {
      dismissConfirmation(form);
      const group = event.target.closest("[data-rating-group]");
      if (group) updateRatingGroup(group, false);
    });
    const back = form.querySelector("[data-go-back]");
    if (back) {
      back.addEventListener("click", (event) => {
        event.preventDefault();
        dismissConfirmation(form);
        const first = form.querySelector("textarea, [data-rating]");
        if (first) first.focus();
      });
    }
  }
}
