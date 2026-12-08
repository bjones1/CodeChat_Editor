Project 2 submission
====================

Team name: Team evaluation 2

The specification consists of the file [spec.md](spec.md).

Draft submission
----------------

### Yuri

GitHub userid: kim0111

#### Contributions

Wrote the initial draft of the whole specification in [spec.md](spec.md) and
own sections 7 (Data model) and 8 (Scoring and reports).

#### Build and run test

LLM: Claude Opus 5.5 (`claude-opus-5-5`), in Claude Code, run in a fresh
clone of the team's fork on Windows.

Prompt: "Verify that you can build and run the project in the current git
repo."

Result: the build and run worked. The LLM found Rust and Node already
installed and ran `./bt install`, which installed pnpm and the JavaScript and
Rust dependencies. Its last step (installing cargo-binstall) failed because
PowerShell 7 (`pwsh`) is not installed, but nothing the build needs depends on
that step. After installing cargo-nextest by hand, `./bt build` exited with
code 0: the Rust code compiled with no errors, the 13 `export_bindings` tests
passed, and the client and VS Code extension bundled with no TypeScript
errors. It then started the standalone server
(`codechat-editor-standalone --port 18080 serve`) and checked it with `curl`:
`/ping` returned `pong`, the file browser and the editor page for `README.md`
loaded, the JavaScript bundle and MathJax were served, and `/stop` shut the
server down cleanly with no errors in its log. Not done: linting
(`./bt flint`) needs tools from the failed `pwsh` step, and the full test
suite (`./bt test`) was not run. The team-evaluation app itself has no
implementation yet; it is part of the final submission.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 12 (2 major, 10 minor) | Required plain-text display of answers in the report, made `status` the only open/closed switch with a recorded `closed_at`, added missing integrity, rounding and sorting rules, and clarified the note on `team_evaluation.md`. |
| 2     | 5 (0 major, 5 minor) | Defined exactly when the automatic close takes effect and that it does not override a manual close, tied a run's owner to its evaluation's owner, and fixed the member order (with a tie-break) in report tables and the rating grid. |

#### Last specification review

LLM: Claude Opus 5.5 (`claude-opus-5-5`), in Claude Code

Prompt:

```
Review sections 7 "Data model" and 8 "Scoring and reports" in spec.md, writing findings to review.md.

Review only those sections. Read the rest of spec.md only to check that they are consistent with it. Look for:
- ambiguities: places where two reasonable implementers could build different things;
- contradictions with other sections, the requirement IDs, or the acceptance examples in section 10;
- missing cases an implementer would need decided (edge cases, empty or invalid data);
- errors in the formulas or the worked example (recompute the numbers).

Rules:
- The spec must stay technology-neutral: do not suggest languages, frameworks, databases or hosting.
- Do not suggest new features or anything beyond the scope of these sections.
- Do not edit spec.md and do not rewrite the sections.

In review.md, number the findings. For each one give: the requirement ID or subsection, a severity (major or minor), the problem in one or two sentences, and a short suggested fix. End with the total number of findings. If there are no real problems, say so; do not invent findings to fill the list.
```

Output (review.md; headings shown in bold here so that they do not break the
structure of this file):

**Review of spec.md sections 7 "Data model" and 8 "Scoring and reports"**

Scope: sections 7 and 8 only. The rest of spec.md was read only to check
consistency.

What was checked and is correct:

* All numbers in the 8.3 worked example were recomputed at full precision.
  The normalized cells (45.5, 27.3), averages (37.73, 35.00, 33.64, 29.09 →
  37.7, 35.0, 33.6, 29.1) and deltas (13.18, 5.00, 0.91, −12.73 → 13.2, 5.0,
  0.9, −12.7) are all correct. "No data" sits in D's column and the diagonal
  is blank. TC-3, TC-25 and TC-26 agree with section 8.
* `REP-3`–`REP-5` are consistent with each other and with `VAL-4` (sum never
  0) and `CSV-6` (N ≥ 2, so 100 / (N − 1) is always defined; with N = 2 every
  normalized rating is 100 % and the delta is 0 %).
* The round-1 fixes are consistent with the rest of the spec: plain-text
  answers, `status` as the only open/closed switch, `closed_at` (used by the
  9.1 message), the description snapshot, lower-case `user_id` in
  RosterEntry, the extended `DATA-1`, `DATA-4`, `REP-6`, the justification
  table, "No data" sorting, and the note on team\_evaluation.md.

**Findings**

1. **Run entity: automatic closing (`RUN-4`)**, minor.
   The Notes say "only `status` decides" and "reaching `closes_at` sets it to
   closed", but not when that change takes effect. If an implementation
   updates `status` some time after `closes_at` (for example on a periodic
   check), a submission received after the deadline is accepted, while
   `RUN-4` says the run closes "at that moment".
   *Fix:* State that a run whose `closes_at` has passed is treated as closed
   from exactly that time, even if `status` has not yet been updated.

2. **Run entity: `closes_at` after a manual close**, minor.
   Only reopening clears `closes_at`. If the organizer closes a run by hand
   before its `closes_at`, the later automatic close may or may not overwrite
   `closed_at`, so the 9.1 message "This evaluation closed at (time)" can
   show either time. The "reopening clears `closes_at`" rule also appears
   only in this table, not in `RUN-4`, so an organizer following section 4
   would not expect the closing date to disappear.
   *Fix:* Say that the automatic close applies only to an open run (or that a
   manual close also clears `closes_at`), and mention the clearing rule in
   `RUN-4`.

3. **Run entity: `owner`**, minor.
   Run has its own `owner` → Person, and so does its Evaluation, but no rule
   says they must be the same. Ownership checks (`ROLE-3`, `ACC-3`) could
   then use either field, and the two could give different answers.
   *Fix:* State that `Run.owner` is always the owner of `Run.evaluation`
   (or remove the field and derive it).

4. **8.2 grid order (`REP-2`)**, minor.
   `REP-2` sorts members "within a team" by display name, but section 8.2 does
   not say that the grid's rows and columns use this order, and no tie-break
   is given for two members with the same display name. Two implementations
   could then put the grid rows in a different order.
   *Fix:* State that grid rows and columns (and every per-member table) use
   the `REP-2` order, with ties broken by user ID.

5. ~~**`REP-6` "full precision"**, minor.
   "Full precision" does not say that the arithmetic must be exact, and ties
   on the half are common because raw points have two decimals. For example,
   7.25 points out of a sum of 100 is exactly 7.25 → 7.3 %, but computed in
   binary floating point it becomes 7.2499… → 7.2 %. Two correct-looking
   implementations would then show different values.
   *Fix:* State that the displayed value must equal the exact decimal result
   rounded half away from zero (e.g. 7.25 of 100 shows 7.3 %).~~

   *(Not fixed: judged irrelevant. A 0.1 % difference in a displayed value
   does not change what the report shows about a team, and requiring exact
   arithmetic would over-specify the implementation.)*

Total: 5 findings (0 major, 5 minor).

### Alibek

GitHub userid: alibekbtu

#### Contributions

Reviewed and refined sections 1–3 and 6 of [spec.md](spec.md), clarifying
combined organizer/student permissions, Microsoft identity binding,
per-question rating validation, normalized-rating equality and consistent
sum warnings, and recorded two review rounds and an attempted build/run
verification.

#### Build and run test

LLM: OpenAI Codex (the exact underlying model identifier and version are not
exposed by this session).

Prompt: "Verify that you can build and run the project in the current git
repo."

Result: the repository contains the CodeChat application, but the separate
team-evaluation app currently has no implementation. Both the standalone
build and startup were attempted and exited with code 127 because `cargo`
is unavailable. Node.js v22.22.2 is available; the Rust toolchain is not.
The application did not start, so no runtime or browser checks were run.
The commands were attempted from the repository root:

```text
$ cargo build --locked -p codechat-editor-standalone
zsh:1: command not found: cargo
Exit code: 127

$ cargo run --locked -p codechat-editor-standalone -- --port 8097 serve
zsh:1: command not found: cargo
Exit code: 127

$ node --version
v22.22.2
Exit code: 0
```

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 5 (5 P2) | Fixed organizer access and combined roles, bound sign-in names to immutable Microsoft identities, applied rating validation per answered question, compared normalized percentages for justification, and aligned live sum warnings with the accepted tolerance. |
| 2 | 0 | Rechecked the five fixes against the other sections and acceptance examples; no additional relevant correctness findings remained. |

#### Last specification review

LLM: OpenAI Codex (the exact underlying model identifier and version are not
exposed by this session); both rounds used the same session's model.

Prompt (exact text):

```text
Review sections 1–3 and 6 of team_evaluation_2/spec.md in /Users/alibekbaisholanov/code/Software Par/CodeChat_Editor-team-evaluation-2.

These are Alibek's owned sections. Read the remaining sections only to check consistency. Do not edit the specification. Look for substantive ambiguities, contradictions with requirements or acceptance examples, missing validation cases, and defects in authorization or identity binding. Check the fixes for normalized-rating equality (including raw 0,0,1), per-question rating validation with optional unanswered questions, combined organizer/student permissions, immutable Microsoft identity checks, and the live sum warning tolerance.

Keep the specification technology-neutral. Do not introduce new features, infrastructure choices, speculative threats or stylistic findings. If there are no relevant correctness findings, say so; do not invent findings. Number each real finding, state its severity, requirement and impact, suggest a concise fix, and give the total count.

Write the exact English review output to /tmp/team-evaluation-alibek-review-round-2.md. This message is the exact review prompt for the submission record.
```

Output (verbatim):

```text
# Alibek specification review — round 2

Scope: sections 1–3 and 6 of `team_evaluation_2/spec.md`. The remaining sections were read only for consistency. The specification was not edited.

No relevant correctness findings remain in the reviewed sections.

The five round-1 findings are addressed:

- `VAL-6` now compares full-precision normalized percentages. Raw ratings `0, 0, 1` normalize to `0%, 0%, 100%`, are unequal, and require a non-whitespace justification when a justification prompt exists. The explicit one-percentage-point tolerance remains consistent with the `33, 33, 34` acceptance example.
- `VAL-7` now applies separately to each answered rating question, permits an optional rating question to remain unanswered, and rejects duplicate, self, unknown, and out-of-team evaluatees. Text answers and other questions are validated independently.
- Section 2 explicitly combines permissions when one account is both organizer and student. The owning organizer can read responses from their own run, while student permissions alone do not reveal other students' answers. `STU-9` states the same distinction.
- `AUTH-3` requires the normalized sign-in name and immutable Microsoft object ID to match the same stored Person in the allowed tenant. Mismatches and missing identity claims fail closed; account-name changes require operator reconciliation rather than automatic transfer of data or ownership.
- `STU-3` uses the same tolerance as `VAL-5` for the live sum warning. A sum of 99.9 therefore produces no warning, consistently with `TC-2`, and an entirely unanswered optional rating question produces no sum warning.

The reviewed fixes remain technology-neutral and do not prescribe infrastructure or introduce new features. This was a specification review, not an execution test of an implementation.

Findings count: **0**.
```

### Kamila

GitHub userid: bagdatkamilla

#### Contributions

Reviewed and refined sections 4 (Organizer workflow) and 5 (Roster CSV
format) of [spec.md](spec.md). Clarified evaluation and question management,
run creation and closing, roster replacement, CSV validation, and error
handling. Checked consistency with the data model, student workflow, access
control, and acceptance examples while keeping the specification
technology-neutral.

#### Build and run test

LLM: GPT-6.2, in ChatGPT.

Prompt: "Verify that you can build and run the project in the current git repo."

Result: the existing CodeChat Editor project built successfully and the
standalone server started and ran without errors during the reported runtime
checks. No blocking issues were identified. The team-evaluation app itself
has not been implemented yet; its implementation is part of the final
submission.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 10 groups | Clarified evaluation title validation, duplication, modification timestamps, justification requirements, question type changes, Markdown safety, run snapshots, automatic closing, concurrent roster replacement, and run deletion. |
| 2     | 5 groups | Clarified run creation validation, CSV error reporting, duplicate column headers, empty and malformed records, user ID format, and display name priority. |
| 3     | 0 additional relevant findings | No changes. Verified consistency with the remaining sections of the specification. |

#### Last specification review

LLM: GPT-6.2, in ChatGPT

Prompt (reconstructed from the original review instructions):

```
Review sections 4 "Organizer workflow" and 5 "Roster CSV format"
of spec.md.

Review only these sections. Read the remaining sections solely
to check consistency.

Look for:
- ambiguous or incomplete requirements;
- contradictions with other sections and acceptance examples;
- missing validation rules and edge cases;
- problems with evaluation management, question editing,
  run creation, closing, reopening, and deletion;
- problems with CSV parsing and roster replacement.

Keep the specification technology-neutral.
Do not introduce new features or unnecessary requirements.
Do not modify sections belonging to other team members.

Report only relevant correctness findings.
If no additional relevant findings remain, state this clearly.
```

Output (summary of the final verification, not a verbatim historical log):

**Review of spec.md sections 4 "Organizer workflow" and 5 "Roster CSV format"**

Scope: sections 4 and 5 only. The remaining sections were reviewed solely to
check consistency.

What was checked:

* `ORG-1`–`ORG-4`: Evaluation creation, editing, duplication, deletion,
  title validation, and modification timestamps are clearly defined.
* `Q-1`–`Q-6`: Question types, required fields, justification prompts,
  question ordering, and Markdown rendering are consistent with the student
  workflow and validation requirements.
* `RUN-1`–`RUN-3`: Run creation includes server-side validation, roster
  confirmation, and an independent snapshot of the evaluation description
  and questions.
* `RUN-4`: Automatic closing takes effect at the specified deadline, even
  if the stored status has not yet been updated. Manual closing and reopening
  are consistent with the data model in section 7.
* `RUN-6`: Roster replacement is atomic and cannot bypass the restriction
  against modifying a roster after the first response.
* `RUN-7`: Run deletion removes associated run data and invalidates the
  student link, consistently with `DATA-3`.
* `CSV-1`–`CSV-7`: CSV encoding, required columns, duplicate recognized
  headers, malformed records, empty records, user ID validation, team
  membership, and display name selection are defined.
* The revised requirements were checked against the relevant acceptance
  examples, including `TC-10`–`TC-15` and `TC-22`–`TC-24`.

Section 9.2 does not provide individual example messages for every newly
clarified CSV validation case. Section 5 identifies the table as a list of
common errors, and additional messages are covered by `ERR-1`. Section 9
was left unchanged because it is jointly owned.

The specification remains technology-neutral. No new features or
implementation-specific requirements were introduced.

**Findings**

No additional relevant correctness findings requiring changes to sections 4
or 5 were identified in the final review.

Total: 0 additional relevant findings.

Final submission
----------------

### Yuri

GitHub userid: kim0111

#### Contributions

Finalized sections 7 (Data model) and 8 (Scoring and reports) of
[spec.md](spec.md) through three LLM review rounds, applying 11 small fixes
and rejecting 17 findings as overspecified, already covered, or outside these
sections.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 13 (0 major, 7 minor, 6 trivial) | Defined when a run is open in one rule, made the Microsoft object ID unique, stated that unanswered optional questions store no Answer, listed report questions in run order regardless of type, and added evaluation deletion to `DATA-3` (6 fixed, 7 rejected). |
| 2     | 12 (0 major, 4 minor, 8 trivial) | Treated whitespace-only text as unanswered, required exactly one rating per teammate in `DATA-1`, and made RunQuestion positions unique within a run (3 fixed, 9 rejected, 7 of them repeats of rejected round-1 findings). |
| 3     | 3 (0 major, 0 minor, 3 trivial) | Named missing answers in the report's "No data" rule and replaced false equalities in the 8.3 worked calculation with approximations (2 fixed, 1 rejected). |

#### Last specification review

LLM: Claude Opus 5.5 (`claude-opus-5-5`), in Claude Code, in a fresh session
for each round.

Prompt (the same in all three rounds):

```
Review sections 7 "Data model" and 8 "Scoring and reports" of team_evaluation_2/spec.md, writing findings to team_evaluation_2/review.md.

Review only those sections. Read the rest of spec.md only to check that they are consistent with it. Look for:
- ambiguities: places where two reasonable implementers could build different things;
- contradictions with other sections, the requirement IDs, or the acceptance examples in section 10;
- missing cases an implementer would need decided (edge cases, empty or invalid data);
- errors in the formulas or the worked example (recompute the numbers).

Rules:
- The spec must stay technology-neutral: do not suggest languages, frameworks, databases or hosting.
- Do not suggest new features or anything beyond the scope of these sections.
- Do not edit spec.md and do not rewrite the sections.

In review.md, number the findings. For each one give: the requirement ID or subsection, a severity (major, minor or trivial), the problem in one or two sentences, and a short suggested fix. End with the total number of findings by severity. If there are no real problems, say so; do not invent findings to fill the list.
```

Output (review.md, round 3; headings shown in bold here so that they do not
break the structure of this file):

**Review of sections 7 and 8 of `spec.md` — round 3**

Scope: section 7 "Data model" and section 8 "Scoring and reports". The rest of
the spec was read only to check consistency with these two sections.

Checked and found correct: every number in the 8.3 worked example, recomputed
with exact fractions. B's normalized ratings are 45.45 / 27.27 / 27.27. The
averages are 37.73, 35.00, 33.64 and 29.09. The deltas are 13.18, 5.00, 0.91
and −12.73. Rounded, these match the grid exactly, and TC-3, TC-25 and TC-26
agree with them. The `VAL-6` remark (A, B and C must justify) is correct.
`REP-3`–`REP-5` are well defined for every valid roster: `VAL-4` keeps the
normalization sum above 0, and `CSV-6` (N ≥ 2) keeps 100 / (N − 1) defined.

Also checked against the rest of the spec, with no problems found: the Run
fields and open/closed rule against `RUN-1`, `RUN-4`, `RUN-6` and the 9.1
"closed at (time)" message; the RunQuestion snapshot against `RUN-3`, `Q-1`
and `Q-2`; Response timestamps against `STU-7` and `RUN-5`; `DATA-1` against
`VAL-7` and `AUTH-6`; `DATA-3` against `RUN-7` and `ORG-3`; and the report's
"No data" rules against `REP-4`, `REP-5` and TC-26.

The round-2 commit rejected nine findings (repeats of rejected round-1
findings, or findings judged already covered or overspecified). They are not
repeated here.

**Findings**

1. **Section 8.1, "No data" for text answers and justifications** (with the
   section 7 Answer note). Severity: **trivial**.
   *Problem:* The report rule covers only "empty or whitespace-only" answers
   and justifications. Under section 7, such text answers are never stored
   (they "count as unanswered" and have no Answer), so the case that actually
   occurs is a *missing* answer: a member who did not submit, or who left an
   optional question unanswered. The rule does not name that case, whereas the
   grid rule in 8.2 does ("did not answer that question").
   *Fix:* Say "missing, empty or whitespace-only answers and justifications
   show No data".

2. **Section 8.3, worked calculation for A**. Severity: **trivial**.
   *Problem:* The text computes with rounded intermediate values and writes
   them as equalities. "(45.45 + 30) / 2 = 37.73" is false (it equals
   37.725). The delta step from 37.73 and 33.33 gives 13.20, but the exact
   value is 13.18. Both round to 13.2 here, but the example demonstrates the
   intermediate rounding that `REP-6` forbids, and someone writing tests from
   it could copy that method.
   *Fix:* Use "≈" for rounded values, or show the exact form: average =
   (500/11 + 30) / 2 ≈ 37.73; delta ≈ 13.18 → 13.2 %.

3. ~~**Section 8.2 display format, 8.3 grid, and TC-3/TC-25**. Severity:
   **trivial**.
   *Problem:* The 8.3 grid writes values as "45.5%" and "−12.7%" (no space,
   Unicode minus sign). The prose, `REP-5`, `REP-6` and TC-3 write "45.5 %"
   and "0.0 %" (with a space). TC-25 asks for "exactly the values in the grid",
   so a string-comparing test cannot tell which form is correct.
   *Fix:* Give one display format in 8.2 (space or no space before `%`, and
   which minus sign) and use it in 8.3 and section 10, or say that TC-25
   compares numeric values only.~~

   *(Not fixed: judged irrelevant. The spacing before `%` and the choice of
   minus sign are typography, not values; TC-25 checks the numbers, and fixing
   a string format would overspecify the report.)*

No major or minor problems were found. The data model supports every field
the other sections use, and the formulas and worked example are correct.

**Totals**

| Severity | Count |
| -------- | ----- |
| Major    | 0     |
| Minor    | 0     |
| Trivial  | 3     |
| **All**  | **3** |

#### Implementation review rounds

(Table showing implementation review rounds)

#### Last implementation review

(LLM and prompt used)

(LLM output, possibly with strikethrough)

### Alibek

GitHub userid: alibekbtu

#### Contributions

Finalized sections 1–3 and 6 of [spec.md](spec.md) and implemented Microsoft
OIDC sign-in, identity/permission/CSRF checks, the student form and atomic
validated response replacement, with tests, browser verification and
CodeChat implementation links.

The visible draft feedback came from CodeRabbit on
[PR #173](https://github.com/bjones1/CodeChat_Editor/pull/173). This work
clarifies `ACC-2` and the dual-role `TC-19` case, rejects explanations without
ratings instead of losing them, and refreshes ORM state after acquiring the
write lock so deadline checks use current data. No instructor-authored
feedback was visible when checked on 2026-12-08.

#### Specification review rounds

These are new final-stage rounds; draft rounds above are not included.

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 0 | Reviewed the final visibility, roles, optional-answer and validation clarifications; no additional corrections were needed. |
| 2 | 0 | Rechecked the final contracts and all 26 implementation gather references; no substantive findings remained. |

#### Last specification review

LLM: OpenAI Codex (the exact underlying model identifier and version are not
exposed by this session).

Prompt (exact text):

```text
Final-stage specification review round 2. Review Alibek's sections 1–3 and 6 of CodeChat_Editor-team-evaluation-2/team_evaluation_2/spec.md, reading the rest only for consistency. The final document now includes CodeChat gather links to the implemented authentication and student form. Verify ACC-2, combined roles/TC-19, optional explanation behavior, normalized equality, input limits and consistency with implementation contracts. Do not edit files, add features or produce review folders. Return exact concise English output with substantive findings and total, including zero if none. This message is the exact final specification-review prompt for submission.md.
```

Output (verbatim):

```text
Final-stage specification review — round 2

Scope: Alibek’s sections 1–3 and 6 of `team_evaluation_2/spec.md`; remaining sections read only for consistency. No files were changed.

No substantive correctness findings remain.

`ACC-2`, combined roles and `TC-19` are consistent. Optional explanations without ratings are rejected while fully empty optional questions remain valid. Normalized equality, sum tolerance, input limits, identity binding and student-validation contracts agree.

All **26** fragment references in Alibek’s implementation gather links resolve to existing, uniquely defined fragments.

This was a specification and contract review, not a live Microsoft authentication test.

Findings count: **0**.
```

#### Implementation review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 1 (P2) | Disabled dismissed confirmation controls and placed ordinary Submit first so Enter cannot acknowledge a changed total implicitly. |
| 2 | 0 | Rechecked authentication, access, validation, atomicity, deadlines and confirmation behavior; no substantive unresolved defects remained. |

#### Last implementation review

LLM: OpenAI Codex (the exact underlying model identifier and version are not
exposed by this session).

Prompt (exact text):

```text
Final-stage implementation review round 2. Review Alibek's authentication/access and student implementation in CodeChat_Editor-team-evaluation-2/team_evaluation_2/app against spec sections 2–3 and 6. Recheck the corrected confirmation behavior (hidden controls disabled and ordinary submit first), OIDC/identity/permissions, optional and multiple questions, tampered fields, atomic replacement and closing deadlines, safe Markdown and value preservation. Root verification: 100 pytest tests passed, Ruff checks passed; Playwright desktop/mobile exercised Go back→Enter posting confirm_sums=0, confirmed raw40/40 save and closed readonly. Build wheel includes templates/static. Do not edit files or create review folders; report only substantive unresolved defects, or explicitly zero. Return exact concise English review output with count. This message is the exact final implementation-review prompt for submission.md.
```

Output (verbatim):

```text
Final-stage implementation review — round 2

Scope: Alibek’s authentication/access and student implementation against specification sections 2–3 and 6. No files were changed.

No substantive unresolved defects were identified.

The confirmation fix disables hidden controls and places ordinary Submit first. OIDC identity binding, permissions, optional/multiple questions, tampered-field rejection, atomic replacement, deadline checks, safe Markdown and validation-value preservation remain consistent with the reviewed contracts.

Reported verification includes **100 passing pytest tests**, passing Ruff checks, desktop/mobile Playwright confirmation and closed-form checks, and packaged templates/static assets. These results do not establish live Microsoft authentication.

Findings count: **0**.
```

#### Verification

From `team_evaluation_2/app`:

```text
.venv/bin/pytest -q
100 passed

.venv/bin/ruff check .
All checks passed!

.venv/bin/ruff format --check .
21 files already formatted

node --check src/team_eval/static/student.js
Exit code: 0

uv build --wheel --out-dir /tmp/team-eval-dist
Successfully built team_eval-0.1.0-py3-none-any.whl
```

The wheel includes the Python application, Jinja templates and static
assets. The combined `uv build` command encountered an sdist-extraction
error in installed uv 0.9.13; direct wheel building succeeded, and Python's
`tarfile` independently read the generated source archive successfully.
The test run emitted dependency deprecation warnings from Starlette/Authlib
about HTTPX compatibility; no tests failed.

The running app was checked with installed Chrome and Playwright at
1440×1000 and 390×844. Browser plugin not available. Checks covered the
correct title and nonblank content, no framework overlay or horizontal
overflow, saved 50/50 answers after reload, the 80-point confirmation,
Go back followed by Enter requesting confirmation again, persistence only
after explicit confirmation, and a read-only closed run. No JavaScript
exceptions or relevant app console errors occurred; the browser's optional
`/favicon.ico` request returned 404. Screenshots and temporary QA scripts
were kept outside the repository.

Microsoft authentication was tested using signed local OIDC responses,
including invalid signature, issuer, audience, nonce, state, expired token,
missing identity claims and mismatched account bindings. Live university
Microsoft sign-in needs the Entra application configuration and was not
performed. The browser check used explicitly enabled development login and
a temporary database. Organizer workflows and report pages remain the other
team members' implementation work.

### Kamila

GitHub userid: bagdatkamilla

#### Contributions

Reviewed and refined sections 4 (Organizer workflow) and 5 (Roster CSV
format) of [spec.md](spec.md), including evaluation and question management,
run creation and closure, snapshots, roster replacement, and CSV validation.
The supplied final-stage review record documents three owned-section rounds
and one full-file round, including proposed or reported changes to the jointly
owned error handling and acceptance examples. Conducted one further review of
the supplied specification to verify those changes and check cross-section
consistency. Several previously recorded fixes were absent from the supplied version.
Restored the 11 grouped findings affecting sections 4–5 and the relevant
jointly owned parts of sections 9–10. The remaining three grouped findings
are for the other section owners and were not edited.

#### Specification review rounds

These are final-stage rounds, separate from the draft rounds above. Rounds
1–4 are taken from the supplied review record; their dispositions are as
reported there, not independently verified historical results. Round 5 is the
additional review of the supplied `spec.md`.

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 13 (0 major, 6 minor, 7 trivial) | Reported clarifications to field limits, evaluation duplication, run defaults and deadlines, run preview, plain-text rendering, CSV header handling and display-name resolution (10 fixed, 3 rejected). |
| 2 | 5 (0 major, 1 minor, 4 trivial) | Reported clarification of review/confirmation conditions and roster/progress ordering (2 fixed, 2 deferred to joint sections, 1 rejected). |
| 3 | 0 | Rechecked sections 4 and 5; no further owned-section findings were reported. Two joint-section items remained deferred. |
| 4 (full file) | 9 (0 major, 4 minor, 5 trivial) | Reported changes to sections 9 and 10, including CSV messages and organizer acceptance examples (4 fixed, 4 referred to section owners, 1 rejected). |
| 5 (final verification) | 14 (0 major, 10 minor, 4 trivial) | Reopened previously reported fixes missing from the supplied version and identified the roster-retention contradiction in `DATA-4`; applied fixes for 11 owned/joint findings; 3 other-owner findings remain for their owners. |

#### Last specification review

LLM: GPT-6.2, in ChatGPT.

Prompt (English reconstruction of the final review instructions):

```text
Conduct one additional final-stage specification review of sections 4
"Organizer workflow" and 5 "Roster CSV format" in spec.md, owned by Kamila.
Use the supplied record of the three previous section-review rounds and the
full-file review as a baseline. Read the remaining sections only to check
cross-section consistency and the related jointly owned requirements.

Check the following:
- Whether all previously accepted fixes are present in the supplied version;
  distinguish missing or reverted fixes from genuinely new findings.
- Evaluation and question management, including field validation, duplication,
  ordering, question types, justification prompts, and safe rendering.
- Run creation, roster preview and confirmation, immutable snapshots,
  automatic and manual closing, reopening, roster replacement, concurrent
  submissions, and deletion.
- CSV parsing and validation, including headers, quoting, empty or malformed
  records, duplicate user IDs, team sizes, display names, and error reporting.
- Consistency with access control, student validation, the data model,
  reporting, error handling, and the acceptance examples in section 10.

Rules:
- Keep the specification technology-neutral and within its existing scope.
- Report only concrete ambiguities, contradictions, and missing cases that
  affect implementation or acceptance testing. Do not invent findings or
  reopen rejected findings without new evidence.
- Do not edit spec.md during the review. Identify findings in other members'
  sections separately and refer them to the relevant owners. Preserve existing
  CodeChat implementation references.
- Do not claim implementation correctness or successful runtime verification
  without the relevant source code and test evidence.

For each finding, provide the requirement ID or subsection, severity (major,
minor, or trivial), a concise explanation of the problem, and a suggested
fix. Summarize the checks that passed and provide the total findings by
severity, distinguishing reopened findings from new ones. Explicitly state
if no substantive findings remain.

Use the review results to update only Kamila's Final submission section in
submission.md, retaining the previous review history and recording this
additional round. Mark implementation review as not performed if the
implementation source and verification evidence are unavailable.
```

Output (verbatim from the additional review, before the fixes were applied):

```text
# Kamila specification review — final-stage round 5

Scope: sections 4 (Organizer workflow) and 5 (Roster CSV format) of the supplied `spec.md`, read together with the rest of the file for consistency. The previous three section-review rounds and one full-file round were used as a baseline. This is one additional specification review, not an implementation review. No specification files were edited.

The supplied file does not contain several changes recorded as fixed in the previous review. These are reopened findings, not newly introduced requirements. The review does not establish whether a newer version in the repository already contains the fixes.

## Findings

1. **`ORG-1`, `ORG-2`, `Q-1`, `CSV-4` — trivial.** The earlier decisions on trimming before title-length validation, preserving the copy suffix, copy ownership and all copied question fields, the 10,000-character description and justification-prompt limits, and the 200-character roster-name limit are not fully present. Restore these previously agreed rules; do not introduce additional limits.
2. **`RUN-1` — minor.** The run name is only required to be non-blank; its previously agreed 200-character limit and default-name truncation/date time zone are missing. The phrase "at least one valid question" also leaves room to accept an evaluation containing another invalid question. Restore the agreed name rules and require at least one question, with every question satisfying `Q-1`.
3. **`RUN-3` — minor.** The condition "if the evaluation or roster has changed since review" does not identify what is compared or guarantee that confirmation uses the exact reviewed roster. Require the same validated roster and re-review if the evaluation description or questions change, as agreed previously.
4. **`RUN-4` — minor.** Reopening clears the closing date, but the file does not say whether a deadline may be assigned or changed after creation. Restore the decision that deadlines are set only at creation and that a reopened run stays open until manually closed.
5. **`RUN-5` / O6 / section 2 — minor.** The permission table allows an organizer to preview a run's form, but `Q-3` defines only an evaluation-template preview. Define a run-page preview using the run snapshot, not the current evaluation.
6. **`Q-4`, `CSV-4`, `CSV-7` — minor.** The safe-rendering requirements cover Markdown fields but not evaluation titles, run names, team names, or display names. Explicitly require these non-Markdown fields to be displayed as plain text in every view.
7. **`CSV-2`, `CSV-3`, section 9.2 — minor.** The earlier rule that the header is the first non-blank line is missing, and section 9.2 still requires a line number for every problem and assumes the header is on line 1. Restore the first-non-blank-record header rule, explicit handling of empty header cells, and physical line numbers only where applicable. File-level errors have no line number. Section 9 is jointly owned.
8. **`CSV-7` — minor.** The display-name fallback does not say when it is resolved. Resolving at upload time can permanently display a user ID for a student who signs in later. Resolve the fallback when displaying the name; sorting uses the resolved name.
9. **`RUN-2`, `RUN-5` — trivial.** The previously agreed `REP-2` sorting rule for the roster preview and run progress page is missing. Restore the reference to that order.
10. **Sections 9.2 and 9.3 — trivial.** The previously recorded additions to the error examples are absent: duplicate recognized headers, overlong team/name fields, invalid run names, closing times not in the future, and an evaluation changed after review. Restore the applicable examples together with the corresponding requirements. Jointly owned; coordinate the changes.
11. **Section 10 — minor.** The previously recorded organizer acceptance examples `TC-27`–`TC-31` are absent; the file ends its acceptance examples at `TC-26`. Restore the agreed cases for duplication, blocked evaluation deletion, automatic closure, roster locking, and run deletion. Jointly owned; coordinate the changes.
12. **`STU-1` versus `RUN-3` — minor (owner: Alibek).** `STU-1` still says "the evaluation description", which could mean the live template instead of the run snapshot. State explicitly that the form uses the run's snapshot description. Previously referred to the owner; do not edit here.
13. **`ACC-2`, `STU-3` — trivial (owner: Alibek).** The run is called a "title" in `ACC-2`, although the data model calls it a name; teammate sorting in `STU-3` lacks the `REP-2` user-ID tie-break. Restore the previously suggested wording and ordering. Previously referred to the owner; do not edit here.
14. **`DATA-4` versus `RUN-6` — minor (owner: Yuri).** `DATA-4` says roster names and user IDs are kept until run deletion, but `RUN-6` explicitly allows replacement before the first response. State the roster-replacement exception in `DATA-4`, preserving the retention rule for responses. Refer to the owner; do not edit here.

## Checks that passed

- The run snapshot includes the evaluation description, all question fields and their order; `Q-2` removes a justification prompt when the question changes to text.
- `RUN-4` and section 7 agree that the deadline is effective at the specified time and manual closing preserves the actual closing time; reopening clears the deadline.
- `RUN-6` requires atomic roster replacement and checking for existing responses; `RUN-7` agrees with `DATA-3` on deletion of run-related entities.
- `CSV-1`–`CSV-6` establish encoding, quoting, required headers, duplicate user-ID rejection and minimum team size. The sample roster contains five students in two teams, consistent with `TC-11`.
- Optional rating questions and justification behavior in `Q-1` agree with `VAL-3` and `VAL-6`.
- The raw `h3` headings contain CodeChat `data-gather` references. These are not classified as editor artifacts merely because they are HTML. The supplied text includes implementation links for sections 2–3, 6 and 7, but no corresponding headings for sections 4 and 5. The source fragments and application code were not supplied, so link targets and implementation correctness cannot be verified here.

## Totals

| Severity | Count |
| --- | ---: |
| Major | 0 |
| Minor | 10 |
| Trivial | 4 |
| **All** | **14** |

Disposition: 13 findings or grouped findings concern issues previously recorded; one (`DATA-4` versus `RUN-6`) is additional. Eleven findings concern Kamila's sections or jointly owned sections; three concern other owners. No fixes were applied in this review. The findings remain open against the supplied version until the intended changes are merged or a newer specification is verified. No implementation or runtime verification is claimed.
```

**Disposition after review:** Findings 1–11 were addressed in the updated
`spec.md` (sections 4–5, 9.2–9.3, and new section 10.6). Findings 12–14
remain for the owners of sections 1–3, 6 and 7; those sections were not
modified. The existing CodeChat gather headings were preserved. No separate
post-fix LLM review round or implementation verification is claimed.

#### Implementation review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1 | 1 (P1, blocking) | Identified missing organizer and roster CSV workflows in commit `1b8568b`. Required evaluation and question management, CSV validation and preview, atomic run creation, student-link generation, run management, and organizer ownership checks. No implementation fix has been verified; tests were not rerun. |

#### Last implementation review

Reviewed commit: `1b8568b`.

LLM: Not specified in the supplied review record.

Prompt (English reconstruction of the review scope):

```text
Review Kamila's implementation at commit 1b8568b against sections 4
"Organizer workflow" and 5 "Roster CSV format" of spec.md.

Check whether the organizer can create, edit, duplicate and delete
evaluations, manage and reorder questions, upload and validate a roster CSV,
preview and confirm it, and create a run atomically with the reviewed roster
and an immutable snapshot of the evaluation description and questions.
Verify student-link generation, run closing and reopening, roster replacement
restrictions, run deletion, and organizer ownership checks for every
operation. Check route registration and whether these workflows are usable
with a fresh database.

Read authentication, student submission and data model code only where
necessary to verify integration with these workflows. Report only confirmed
defects or missing requirements, with severity, source locations, impact,
and required changes. Distinguish static review from executed tests and
state the total number of findings. Do not claim fixes or successful test
execution without evidence.
```

Output (supplied implementation review):

**Implementation review — Kamila**

Reviewed commit: `1b8568b`. Scope: organizer workflow and roster CSV, specification sections 4–5.

1. **[P1] Organizer and CSV workflows are not implemented.**

   The application registers authentication, home and student routes, while the home page remains a placeholder. There are no organizer routes or CSV-upload handlers. See [main.py](https://github.com/kim01111/CodeChat_Editor/blob/1b8568b/team_evaluation_2/app/src/team_eval/main.py#L71) and [home.py](https://github.com/kim01111/CodeChat_Editor/blob/1b8568b/team_evaluation_2/app/src/team_eval/routes/home.py#L28).

   **Impact:** With a fresh database, the organizer cannot create an evaluation, manage questions, upload a roster or start a run. The existing student workflow therefore requires manually prepared database records.

   **Required changes:** Implement evaluation/question management, CSV validation and preview, atomic run creation with copied description/questions and roster, student-link generation, and run management. Apply organizer ownership checks to every operation.

No additional confirmed defects were identified in the existing authentication and student-submission code during this static review. Tests were not rerun.

**Total: 1 blocking finding (P1).**

**Disposition:** Open at the reviewed commit. No subsequent implementation fix or test run was supplied for verification.