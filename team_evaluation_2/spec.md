Team evaluation app — specification
===================================

Team: **Team evaluation 2** — Kamila, Alibek, Yuri.

Status: final submission in progress; see [submission.md](submission.md) for
each member's implementation and verification results.

This document specifies a web application in which team members rate the
performance of their teammates. It covers project 8 of the class project list
and the example evaluation and report in
[team\_evaluation.md](https://github.com/bjones1/literate-programming-book/blob/main/project_notes/team_evaluation.md). It is deliberately
technology-neutral: it does not prescribe a programming language, framework,
database, or hosting platform. Where it says "the system stores", any
persistent storage that provides the stated guarantees is acceptable.

### Section ownership

Each section has one owner, who runs the LLM review rounds for that section
(the assignment asks each member to review only their own section).

| Section                                              | Owner  |
| ---------------------------------------------------- | ------ |
| 1–3. Overview, roles, authentication and access      | Alibek |
| 4. Organizer workflow (evaluations, questions, runs) | Kamila |
| 5. Roster CSV format                                 | Kamila |
| 6. Student workflow and answer validation            | Alibek |
| 7. Data model                                        | Yuri   |
| 8. Scoring and reports                               | Yuri   |
| 9. Error handling                                    | All    |
| 10. Acceptance examples                              | All    |
| 11. Non-functional requirements                      | All    |

### Conventions

* Requirements are numbered (`AUTH-1`, `ORG-3`, …) so that reviews, tests and
  the later implementation can refer to them.
* "Must" marks a requirement; "should" marks a recommendation; "may" marks an
  option left to the implementer.
* Acceptance examples (section 10) are written as *Given / When / Then* and
  reference the requirements they check.

1. Overview
-----------

### 1.1 Problem

In team projects, the instructor cannot directly observe who did the work.
Teammates can. The app collects a short, structured peer evaluation from every
student and summarizes it so the instructor can spot teams with problems, such
as a member who does not respond or contributes much less than the others.

### 1.2 Main workflow

1. The **organizer** (instructor) signs in with Microsoft and creates an
   **evaluation**: an ordered list of questions written in Markdown.
2. The organizer **starts a run** of that evaluation by uploading a CSV
   **roster** that lists each student's user ID and team. The system returns
   a **link** for students.
3. The organizer posts the link (for example in a Teams channel).
4. Each **student** opens the link, signs in with Microsoft, and answers the
   questions about their own team: text answers and a distribution of 100
   points among their teammates. They may come back and change their answers
   while the run is open.
5. The organizer views the **report**: per team, every member's text answers
   and a rating grid with normalized ratings, averages and deltas.

### 1.3 Glossary

| Term           | Meaning                                                                                                   |
| -------------- | --------------------------------------------------------------------------------------------------------- |
| Organizer      | A person allowed to create evaluations and see results (usually the instructor).                          |
| Student        | A person listed in a run's roster.                                                                        |
| Evaluation     | A reusable, ordered list of questions. It holds no students and no answers.                               |
| Question       | Markdown text plus a type: **text** or **rating**.                                                        |
| Run            | One use of an evaluation with one roster. It has its own link, status, and responses.                     |
| Roster         | The list of (user ID, team) pairs for a run, loaded from CSV.                                             |
| Team           | A group of students in a roster that share the same team name.                                            |
| Teammate       | For a given student, every other member of the same team.                                                 |
| Response       | All answers of one student in one run.                                                                    |
| Rating         | A number of points a student allocates to one teammate in a rating question.                              |
| Evaluator      | The student who gives a rating.                                                                           |
| Evaluatee      | The student who receives a rating.                                                                        |

### 1.4 Scope

In scope: the two roles above, the two question types, roster upload, student
answering and re-answering, and the report.

Out of scope for this specification: any other question types; grading or
grade export to an LMS; email or Teams notifications; showing results to
students; anonymous (not signed-in) answers; editing a roster by hand inside
the app; multiple languages in the user interface.

2. Roles and permissions
------------------------

* `ROLE-1` There are two roles: **organizer** and **student**. A person's role
  is determined per action, not per account: the same Microsoft account may be
  an organizer and also appear in a roster.
* `ROLE-2` A person is an organizer if their user ID is on the **organizer
  list**, which is part of the deployment configuration (not editable in the
  app in this version).
* `ROLE-3` An organizer can see and change only the evaluations and runs they
  created. (Sharing between organizers is out of scope.)
* `ROLE-4` A person is a student *of a run* if their user ID appears in that
  run's roster. Being a student gives no access to any other run.

Permissions combine when both roles apply. Student membership alone never
grants access to another student's answers; an account that also owns the run
can view those answers through its organizer permissions.

| Action                                   | Organizer (owner) | Student of the run    | Anyone else |
| ---------------------------------------- | ----------------- | --------------------- | ----------- |
| Create / edit / delete evaluations       | yes               | no                    | no          |
| Start / close / reopen / delete a run    | yes               | no                    | no          |
| View the run's link and status           | yes               | no                    | no          |
| Open the run's form                      | no (preview only) | yes, own team only    | no          |
| Submit / change own response             | no                | yes, while run open   | no          |
| View other students' answers             | yes, own runs only | **never**            | no          |
| View the report                          | yes               | **never**             | no          |

3. Authentication and access control
------------------------------------

* `AUTH-1` Every page except the sign-in page requires a signed-in user.
  Sign-in uses the Microsoft identity platform (the same accounts used for
  Teams), through a standard protocol such as OpenID Connect. The app never
  sees or stores the user's password.
* `AUTH-2` The deployment is configured with the allowed Microsoft tenant
  (organization). Accounts from other tenants are refused with the message
  "This app accepts only accounts from (organization)."
* `AUTH-3` The **user ID** of a signed-in person is their Microsoft sign-in
  name (user principal name, usually `name@university.edu`). User IDs are
  compared **case-insensitively** after trimming spaces. On first sign-in the
  system also records the account's immutable Microsoft object ID and display
  name. On later sign-ins, the normalized user ID and object ID must match
  the same stored Person in the allowed tenant. If an existing user ID has a
  different object ID, or a known object ID has a different user ID, the app
  refuses access before exposing data or creating another Person. It shows
  "Your Microsoft account could not be matched. Contact your instructor."
  Missing identity claims also prevent sign-in. Account-name changes require
  operator reconciliation of the stored identity, organizer list and rosters;
  automatic identity migration is outside this version's scope.
* `AUTH-4` If a student opens a run link while not signed in, the app sends
  them to Microsoft sign-in and then back to the same link.
* `AUTH-5` The run link contains a random, unguessable token (at least 128
  bits of randomness). The token only identifies the run; **it does not grant
  access**. Access always also requires `ROLE-4`.
* `AUTH-6` Every request that reads or writes data is authorized on the server
  side against the signed-in user, independently of what the user interface
  shows. In particular, a student's submission is accepted only if every
  teammate it rates is on the student's own team in that run (`ACC-2`).
* `ACC-1` A signed-in person who is not in the run's roster sees "You are not
  on the list of participants for this evaluation. If you think this is wrong,
  contact your instructor." No information about the run's teams or members is
  shown.
* `ACC-2` A student sees only: the run's title and description, their own
  name and team name, the names of their teammates, the questions, and their
  own previous answers.
* `ACC-3` Organizer pages (evaluations, runs, reports) return "not found" to
  anyone who is not the owning organizer, so the existence of another
  organizer's data is not revealed.
* `AUTH-7` Users can sign out from every page.

<h3
  id="cc-aB16f12MBT"
  data-gather="cc-9NC8wLleeX cc-X6ZwaYvm8o cc-2nuPUpldrJ cc-OaV5oyZfsF cc-iCn9XWXAP8 cc-C50r4hm5PM cc-dxOHQynf3b cc-3qUYVxAANx cc-pyzYmmkEwi cc-Mfg6YMJeEx cc-YU0M3lIU9h cc-3Q2cOnUkjZ cc-yamrKLSq3e cc-LDVjUcDAjk cc-RKt0MRfRRk cc-nduDScq96n cc-qv4GezxEzg cc-mmu8cF6nM3 cc-56xIelW8Nc"
>Implementation of 2–3. Roles, authentication and access</h3>

4. Organizer workflow
---------------------

### 4.1 Screens

| Screen               | Purpose                                                                  |
| -------------------- | ------------------------------------------------------------------------ |
| O1 Sign-in           | "Sign in with Microsoft" button.                                         |
| O2 Dashboard         | Lists the organizer's evaluations and runs; "New evaluation" button.     |
| O3 Evaluation editor | Edit title, description and the ordered question list; preview.         |
| O4 Question editor   | Edit one question (inline in O3 or as a dialog).                         |
| O5 Start run         | Name the run, upload the roster CSV, review it, confirm, get the link.   |
| O6 Run page          | Link, status, open/close, per-team submission progress.                  |
| O7 Report            | Results of one run (section 8).                                          |

### 4.2 Evaluations

* `ORG-1` **Create** an evaluation with a title (required, 1–200 characters)
  and an optional Markdown description shown at the top of the student form.
  The organizer can edit both fields. Remove leading and trailing whitespace
  from the title before checking its 1–200 character length. The description
  may contain up to 10 000 characters. A new evaluation has no questions.
* `ORG-2` **Duplicate** an evaluation (copies title with suffix " (copy)",
  description, and all question fields in their original order, but no runs or
  responses). If the suffix would exceed the title limit, shorten the original
  title so that the complete " (copy)" suffix fits. The copy belongs to the
  organizer who duplicates it. This supports reusing last semester's form.
* `ORG-3` **Delete** an evaluation. Allowed only if it has no runs; otherwise
  the organizer is told to delete its runs first. Deletion requires a
  confirmation.
* `ORG-4` The dashboard lists evaluations sorted by last modification, newest
  first, with the number of questions and runs of each. Adding, editing,
  deleting or reordering questions updates the evaluation's modification
  time.

### 4.3 Questions

* `Q-1` A question has:
  * **prompt** — Markdown text (required, at least one non-whitespace
    character, up to 10 000 characters);
  * **type** — `text` or `rating` (required);
  * **required** — yes/no (default yes);
  * for `rating` questions only: an optional **justification prompt**
    (Markdown, up to 10 000 characters; whitespace-only text is treated as
    absent). When it is set,
    the student form shows a text box below the ratings. For an answered
    rating question, the justification is required if the ratings are unequal
    (`VAL-6`). An optional rating question left unanswered does not require a
    justification (`VAL-3`).
* `Q-2` The organizer can **add** a question (at the end, or after a chosen
  question), **edit** any field, **delete** a question (with confirmation),
  and **reorder** questions (move up / move down; drag-and-drop may also be
  offered). The order is saved immediately. Changing a question to `text`
  removes its justification prompt.
* `Q-3` The editor shows a live **preview** of the rendered Markdown, and a
  "Preview form" action that shows the form as a student of an example
  4-person team would see it.
* `Q-4` Markdown is rendered with GitHub-Flavored Markdown features (headings,
  lists, emphasis, links, tables, code). This applies to descriptions,
  question prompts and justification prompts in all views. Raw HTML is
  removed or shown as text; unsafe link and image URLs (such as `javascript:`)
  are blocked. Scripts must not execute. Links open in a new tab without
  access to the originating window. Evaluation titles, run names, team names
  and display names are shown as plain text, never as HTML or Markdown, in
  every view.
* `Q-5` An evaluation with zero questions cannot be started (`RUN-1`).
* `Q-6` Several rating questions may appear in one evaluation (for example one
  for the design document and one for the whole project). Each is reported
  separately.

### 4.4 Runs

* `RUN-1` **Start a run**: the organizer selects an evaluation, enters a run
  name (required, 1–200 characters after trimming), optionally a closing date
  and time, and uploads a roster CSV (section 5). The default name is the
  evaluation title plus the date in the organizer's time zone; shorten the
  title as needed to preserve the date within the name limit. The evaluation
  must contain at least one question (`Q-5`), and every question must satisfy
  `Q-1`. A closing time, if supplied, must be in the future when the run is
  created.
  The server checks these requirements and the evaluation and question input
  rules in sections 4.2–4.3.
* `RUN-2` The system validates the CSV. If there are errors, it shows all
  detectable errors, with line numbers where applicable, and creates nothing.
  If it is valid, it shows a summary — number of students, number of teams,
  and each team with its members in `REP-2` order — and any warnings, and
  asks the organizer to confirm.
* `RUN-3` On confirmation the system creates the run atomically with the
  validated roster, **copies the evaluation's description and all question
  fields and their order into the run** (a snapshot), and shows the student
  link with a "Copy link" button (`AUTH-5`). The server rechecks the start
  conditions before creating the run and uses the exact validated roster
  reviewed by the organizer. If the evaluation's description or questions
  have changed since review, the organizer must review and confirm again.
  A different CSV must be validated and reviewed before confirmation. Later
  edits to the evaluation do not change existing runs.
* `RUN-4` A run's status is **open** or **closed**. A new run is open.
  Students can submit or change responses only while it is open. The organizer
  can close an open run or reopen a closed run at any time. If a closing date
  is set, the run counts as closed from that moment, even if a scheduled
  status update has not yet run (`VAL-8`, section 7). A manual close keeps
  its own closing time. The deadline is checked when saving a response.
  The closing time is stored as an absolute time and displayed in the viewer's
  time zone (`NFR-4`). The closing date can be set only when starting the run;
  to end it earlier, the organizer closes it manually. Reopening clears the
  closing date, and a reopened run remains open until manually closed.
* `RUN-5` The run page shows, per team, which members have submitted
  (with the time of the last change) and which have not, plus totals. Teams
  and members are listed in `REP-2` order. A "Preview form" action uses the
  run's snapshot description and questions, with the example team described
  in `Q-3`; preview does not submit or change responses.
* `RUN-6` The roster of a run can be **replaced** with a new CSV only while
  the run has no responses. The replacement follows the same validation,
  preview and confirmation rules as the initial upload (`RUN-2`); a failed
  replacement leaves the old roster unchanged. The server checks that no
  response exists as part of the atomic replacement, so a concurrent first
  submission cannot bypass the roster lock. A successful replacement updates
  the roster upload metadata but keeps the run's link, questions and status.
  After the first response, the roster is locked; to change teams, the
  organizer deletes the run and starts a new one.
* `RUN-7` **Delete a run**: removes the run, its question snapshot, roster,
  responses and answers atomically (`DATA-3`), after a confirmation that
  states how many responses will be lost. Its student link becomes invalid.

5. Roster CSV format
--------------------

* `CSV-1` Encoding: UTF-8, with or without a byte-order mark. Delimiter:
  comma. Quoting: standard CSV double-quote rules (a field containing a comma,
  quote or line break is enclosed in double quotes; a quote inside is
  doubled). Line endings: LF or CRLF. Maximum file size: 1 MB.
* `CSV-2` The first non-blank CSV record is the header. Blank lines before
  the header are ignored. Column names are matched
  case-insensitively after trimming spaces. Required columns: `userid` and
  `team`. Optional column: `name` (display name). Each recognized column may
  occur only once after normalization; duplicates are errors. Other columns,
  including columns with an empty header name, are ignored with a warning, so a file exported by the team-forming project
  can be used unchanged if it satisfies these CSV rules.
* `CSV-3` Each following CSV record describes one student. Leading and
  trailing spaces in values are removed. Blank lines are ignored; all other
  records must have the same number of fields as the header, including ignored
  columns. Records of the correct width with all fields empty after trimming
  are ignored. A file must contain at least one student. For a record spanning
  several physical lines, errors refer to its starting line; file-level errors
  need no line number.
* `CSV-4` `userid` must be non-empty and look like a sign-in name
  (`something@domain`): exactly one `@`, non-empty parts on both sides and no
  whitespace. This is a syntax check, not a check that the Microsoft account
  exists. `team` must be non-empty, up to 100 characters after trimming.
  `name` may be empty and must not exceed 200 characters after trimming.
  Team names are compared exactly after trimming (so `Team 1` and `team 1`
  are different teams — the system shows a warning if two team names differ
  only in letter case).
* `CSV-5` A `userid` may appear only once in the file (case-insensitively).
  A student belongs to exactly one team per run.
* `CSV-6` Every team must have at least **2** members (a single member has
  nobody to rate). Teams larger than 10 produce a warning, not an error.
* `CSV-7` A non-empty `name` takes precedence as the display name for this
  run. If `name` is missing or empty, use the Microsoft display name recorded
  at the student's first sign-in, or the user ID if no such name is available.
  Resolve this fallback each time the name is displayed; sorting uses the
  resolved display name.

Example:

```csv
userid,team,name
kamila@kbtu.kz,Team evaluation 2,Kamila
alibek@kbtu.kz,Team evaluation 2,Alibek
yuri@kbtu.kz,Team evaluation 2,Yuri
a.student@kbtu.kz,YAML support,A. Student
b.student@kbtu.kz,YAML support,B. Student
```

Section 9.2 lists common validation errors and warnings. Invalid file formats,
headers, records and team sizes are errors unless explicitly described as
warnings above. Additional messages must identify the problem (`ERR-1`).

6. Student workflow and answer validation
-----------------------------------------

### 6.1 Screens

| Screen          | Purpose                                                             |
| --------------- | ------------------------------------------------------------------- |
| S1 Sign-in      | Reached from the run link when not signed in (`AUTH-4`).            |
| S2 Form         | The questions for the student's own team.                           |
| S3 Confirmation | "Your answers were saved at (time). You can change them until (close time / the instructor closes the evaluation)." |
| S4 Message page | Not on roster, run closed, link invalid (section 9).                |

### 6.2 Form

* `STU-1` The top of the form shows the run name, the evaluation
  description, "Team: (team name)", and the student's own name.
* `STU-2` Questions appear in the run's order. A `text` question shows its
  rendered prompt and a multi-line text box (up to 5 000 characters).
* `STU-3` A `rating` question shows its rendered prompt and one numeric box
  for **each teammate except the student**, labelled with the teammate's
  display name, sorted by display name. Below the boxes the form shows the
  **running sum** of the entered values. It shows the warning "The total
  should be 100 (currently (sum))." only when the sum is outside the
  `VAL-5` tolerance. An entirely unanswered optional rating question shows no
  sum warning.
* `STU-4` If the rating question has a justification prompt, the form shows
  it and a text box after the ratings, with the note "Required if your points
  are not distributed equally."
* `STU-5` If the student has submitted before, the form opens with their
  latest saved answers filled in and shows "Last saved at (time)." Otherwise
  it is empty.
* `STU-6` A single **Submit** button saves the whole response. The response is
  saved **all or nothing**: if any validation error exists, nothing is saved,
  the errors are shown next to the affected questions, and everything the
  student typed is kept in the form.
* `STU-7` Resubmitting replaces the student's previous response completely.
  The system keeps the time of the first submission and of the last change.
  Only the latest version of the answers is stored.
* `STU-8` If the run is closed, the form is shown read-only with the
  student's saved answers (if any) and the message "This evaluation is
  closed."
* `STU-9` A student's response is visible only to that student and to the
  run's organizer. Student permissions never reveal what others answered;
  an account that also owns the run can view its report as organizer
  (`ROLE-1`).

### 6.3 Validation rules

Validation happens on the server for every submission. The form should also
check the same rules while typing, but that check is only a convenience.

* `VAL-1` A required `text` question must contain at least one non-space
  character. Text longer than 5 000 characters is rejected.
* `VAL-2` Each rating value must be a number from 0 to 100 inclusive, with at
  most 2 decimal places. Both `.` and `,` are accepted as the decimal
  separator. Negative numbers, text, and values above 100 are rejected.
* `VAL-3` For a required rating question, every teammate box must be filled.
  For an optional rating question, either all boxes are filled or all are
  empty; a partly filled question is rejected.
* `VAL-4` The sum of a filled rating question must be greater than 0
  (otherwise the ratings cannot be normalized; see section 8).
* `VAL-5` **Sum check.** A sum within 100 ± 0.5 counts as 100 (this allows
  `33.3 + 33.3 + 33.3`). Any other sum is a **warning, not an error**: when
  the student clicks Submit, the form asks "Your points add up to (sum), not
  100. They will be scaled to 100. Submit anyway?" with *Submit anyway* and
  *Go back* choices. The original values are stored; scaling happens in the
  report (`REP-3`).
* `VAL-6` **Unequal ratings.** For an answered rating question, compare the
  full-precision normalized percentages defined by `REP-3`. Ratings are
  *equal* if the largest and smallest differ by at most 1 percentage point.
  If the question has a justification prompt and the ratings are unequal,
  the justification must contain at least one non-whitespace character.
  For example, raw values `0, 0, 1` normalize to `0 %, 0 %, 100 %` and need
  an explanation; `33, 33, 34` do not. An unanswered optional rating question
  requires no justification (`VAL-3`). If ratings are left blank but an
  explanation is entered, reject the response with "Enter ratings or clear
  the explanation." and preserve the form values. Justifications have the
  same 5000-character limit as text answers.
* `VAL-7` Apply the following rule separately to each answered rating
  question: its answer must contain exactly one rating for each current
  teammate of the student, identified by teammate, and no other ratings.
  Duplicate ratings for one teammate, self-ratings, and ratings for unknown
  or out-of-team people cause the whole submission to be rejected. An
  optional rating question may be unanswered as allowed by `VAL-3`. Text
  answers and other questions' answers are checked independently against
  their own rules (this protects against altered requests; `AUTH-6`).
* `VAL-8` A submission to a closed run, or to a run the student is not in, is
  rejected and nothing is saved.
* `VAL-9` If the student's session has expired when they click Submit, the
  app asks them to sign in again and should keep the typed answers so that
  they are not lost.

<h3
  id="cc-5sUg4U4Pbp"
  data-gather="cc-9RSd0jEV9C cc-EPT2eu40kr cc-qREVyZsn8s cc-o6KDhAhxvC cc-AQSeOvRSGD cc-0AR7xqD7tb cc-BPT1NWFsQV"
>Implementation of 6. Student workflow and validation</h3>

7. Data model
-------------

The model is described as entities and fields; it does not imply a particular
kind of database. Every entity has a unique identifier (`id`) and creation /
modification timestamps, which are omitted below.

```
Person 1 ──< Evaluation 1 ──< Question
                   │
                   └──< Run 1 ──< RunQuestion
                          │
                          └──< RosterEntry 1 ──0..1 Response 1 ──< Answer
```

| Entity          | Fields                                                                                                                                         | Notes |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- | ----- |
| **Person**      | `user_id` (unique, stored lower-case), `microsoft_object_id` (unique), `display_name`                                                        | Created on first sign-in. Organizer status comes from configuration (`ROLE-2`), not from this table. |
| **Evaluation**  | `owner` → Person, `title`, `description` (Markdown)                                                                                           | Reusable template. |
| **Question**    | `evaluation` → Evaluation, `position` (integer, unique within evaluation), `type` (`text` \| `rating`), `prompt` (Markdown), `required` (bool), `justification_prompt` (Markdown, only for `rating`, optional) | Reordering rewrites `position` values. |
| **Run**         | `evaluation` → Evaluation, `owner` → Person, `name`, `token` (unique, random), `description` (copied from the evaluation, `RUN-3`), `status` (`open` \| `closed`), `closes_at` (optional), `closed_at` (time of the last closing), `roster_file_name`, `roster_uploaded_at` | One use of an evaluation. `owner` always equals the owner of `evaluation`. A run is open if `status` is `open` and `closes_at` is unset or still in the future; otherwise it is closed. An open run counts as closed from exactly its `closes_at`, even if `status` is written later, and its `closed_at` is then `closes_at`. Closing a run that is already closed changes nothing, so a manual close keeps its own `closed_at`. Reopening clears `closes_at`. |
| **RunQuestion** | `run` → Run, `position` (unique within run), `type`, `prompt`, `required`, `justification_prompt`                                                                 | Snapshot copied from Question when the run starts (`RUN-3`). Answers refer to these, never to Question. |
| **RosterEntry** | `run` → Run, `user_id` (stored lower-case), `team` (text), `name` (optional)                                                                  | Unique on (`run`, `user_id`). A team is the set of entries with the same `run` and `team`. |
| **Response**    | `run` → Run, `evaluator` → RosterEntry, `first_submitted_at`, `last_submitted_at`                                                             | At most one per roster entry. |
| **Answer**      | `response` → Response, `question` → RunQuestion, and one of: `text` (for `text`); a list of (`evaluatee` → RosterEntry, `points` decimal) plus `justification` text (for `rating`) | The raw values typed by the student are stored, not normalized ones. An optional question left unanswered has no Answer; text with no non-whitespace character counts as unanswered. |

Integrity rules:

* `DATA-1` A rating's evaluatee must be on the same team as the evaluator in
  the same run, and must not be the evaluator. A Response, its evaluator and
  its Answers' questions belong to the same run; a Response has at most one
  Answer per question, matching the question's type; a rating Answer has
  exactly one rating for each teammate of the evaluator (`VAL-7`).
* `DATA-2` Saving a response (all its answers) is a single atomic operation:
  either all answers are replaced or none are. If two submissions from the
  same student arrive at the same time, one complete response wins (the later
  one); answers are never mixed.
* `DATA-3` Deleting a run deletes its run questions, roster entries,
  responses and answers. Deleting an evaluation (allowed only without runs,
  `ORG-3`) deletes its Questions. Deleting a Question never affects runs.
* `DATA-4` Run data (roster names, user IDs, answers) is kept until the
  organizer deletes the run. Person records are not tied to runs and are not
  deleted by the app in this version.

<h3
  data-gather="cc-F6jRCyfGdE cc-PL51klviiG cc-c8ljTXD8EM cc-Sphi9BY2ub cc-a59LSoccDJ cc-TACnsVjG2u cc-bssG2bxcfY cc-mMutFQp7zk cc-SCs15CaX8P cc-IPtD5Iga9K cc-6GEQ6d8wtq cc-Rghj84smCx cc-dkeE8w49mK cc-MGTtLl5iXg cc-lTGa7Q8WKb cc-p2e6m370TI cc-jjx7ZMWNjz"
  id="cc-n7VgpbH4in"
>Implementation of 7. Data model</h3>

8. Scoring and reports
----------------------

### 8.1 Report layout

* `REP-1` The report belongs to one run and is available to its organizer at
  any time, including while the run is open (it then shows partial data and
  the note "This evaluation is still open").
* `REP-2` The report starts with a summary: number of students, number who
  submitted, and a **table of contents** with a link to each team's section.
  Teams are sorted by name; members within a team are sorted by display name,
  then by user ID.
* For each team, the report has:
  * the team name and the list of members, marking who has not submitted;
  * every question in run order, whatever its type, with its prompt and:
    * for a `text` question, a table with one row per member — *member name |
      answer*;
    * for a `rating` question, the **rating grid** (8.2) and, if the question
      has a justification prompt, a table with one row per member —
      *evaluator | justification*.
* Answers and justifications are shown as plain text with line breaks kept
  (never as Markdown or HTML); missing, empty or whitespace-only ones show
  "No data".
* At the end, a **summary table across all teams** lists, for every student:
  name, user ID, team, and for each rating question the average and the delta.
  It can be sorted by any column, so the organizer can find the lowest deltas
  quickly; "No data" sorts after all numbers.
* The summary table may be downloadable as CSV.

### 8.2 Rating grid and formulas

The grid matches the original implementation (BookServer `team.py`):

* **rows are evaluatees** (who is rated), **columns are evaluators** (who
  gave the rating); the top-left header reads "Evaluator → / ↓ Evaluatee";
* rows and columns list the team's members in the `REP-2` order;
* after the evaluator columns there are two more columns: **Average** and
  **Delta**;
* a cell is the evaluator's **normalized** rating of the evaluatee; the
  diagonal (a student rating themselves) is blank; a cell is "No data" if the
  evaluator did not answer that question;
* all numbers are shown with one decimal place and a `%` sign.

Let a team have *N* members (from the roster), and let *r(e, t)* be the raw
points evaluator *e* gave to teammate *t*.

* `REP-3` **Normalization.** Each evaluator's ratings are scaled so that they
  sum to 100:

  normalized(e, t) = r(e, t) / Σₖ r(e, k) × 100,

  where the sum runs over all teammates *k* that *e* rated. (Because of
  `VAL-4`, the sum is never 0.)
* `REP-4` **Average.** For each evaluatee *t*, the average is the mean of the
  normalized ratings *t* received, taken only over evaluators who answered:

  average(t) = (1 / |E(t)|) × Σ_{e ∈ E(t)} normalized(e, t),

  where *E(t)* is the set of teammates of *t* who answered the question. If
  *E(t)* is empty, the average is "No data".
* `REP-5` **Delta.** The delta is how far the average is from an equal share,
  as a percentage of that share. The equal share is expected = 100 / (N − 1):

  delta(t) = (average(t) − expected) / expected × 100.

  A delta of 0 % means an exactly equal share; −50 % means the student
  received half of an equal share. If the average is "No data", the delta is
  "No data".
* `REP-6` Calculations use full precision; rounding to one decimal (half away
  from zero) happens only for display, and −0.0 is shown as 0.0 %.

Note on the example document: the formula for `normalized_rating` printed in
[team\_evaluation.md](https://github.com/bjones1/literate-programming-book/blob/main/project_notes/team_evaluation.md) is written as an average
(1/n Σ rating). This specification follows the original implementation and the
text "normalize their ratings to ensure they sum to 1" (here expressed as
100 %). It uses the example's delta formula with *n* read as the team size
(expected = 1/(n − 1), i.e. 100/(N − 1) in percent), and puts evaluatees in
rows as `team.py` does, although the example text calls rows evaluators.

### 8.3 Worked example

Team of 4 (A, B, C, D), so expected = 100 / 3 ≈ 33.3 %.

Raw ratings:

| Evaluator | → A | → B | → C | → D | Sum            |
| --------- | --- | --- | --- | --- | -------------- |
| A         |     | 40  | 40  | 20  | 100            |
| B         | 50  |     | 30  | 30  | 110 (warning)  |
| C         | 30  | 30  |     | 40  | 100            |
| D         | —   | —   | —   |     | did not submit |

A, B and C also wrote justifications, which `VAL-6` requires because their
ratings are unequal.

B's ratings are normalized: 50/110 × 100 = 45.5, 30/110 × 100 = 27.3.

Report grid:

| Evaluator → / ↓ Evaluatee | A     | B     | C     | D       | Average | Delta   |
| ------------------------- | ----- | ----- | ----- | ------- | ------- | ------- |
| A                         |       | 45.5% | 30.0% | No data | 37.7%   | 13.2%   |
| B                         | 40.0% |       | 30.0% | No data | 35.0%   | 5.0%    |
| C                         | 40.0% | 27.3% |       | No data | 33.6%   | 0.9%    |
| D                         | 20.0% | 27.3% | 40.0% |         | 29.1%   | −12.7%  |

For A: average = (45.45… + 30) / 2 ≈ 37.73; delta = (37.73… − 33.33…) /
33.33… × 100 ≈ 13.18, shown as 13.2 %.

9. Error handling
-----------------

General rules:

* `ERR-1` Every error message says what went wrong and what the user can do,
  in plain language, without technical details (no stack traces or internal
  identifiers).
* `ERR-2` A failed operation changes nothing (no partial saves, no half-created
  runs).
* `ERR-3` Unexpected server errors show "Something went wrong. Your answers
  were not saved. Please try again." and are logged with enough detail for
  the operator to investigate.

### 9.1 Student-facing errors

| Condition                                   | Message / behavior                                                                                   |
| ------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| Link token unknown or run deleted           | "This evaluation link is not valid. Check the link or contact your instructor."                       |
| Signed in, but not in the roster            | `ACC-1` message. No run details shown.                                                                |
| Account from another tenant                 | `AUTH-2` message.                                                                                     |
| Run closed                                  | Read-only form, "This evaluation is closed." (`STU-8`). Submissions rejected (`VAL-8`).              |
| Run closes while the student is typing      | On Submit: "This evaluation closed at (time). Your changes were not saved." The typed text stays on screen so the student can copy it. |
| Validation errors                           | Inline messages next to each question (`STU-6`), e.g. "Enter a number from 0 to 100.", "Give points to every teammate.", "The total must be more than 0.", "Explain why your points are not equal.", "This answer is required." |
| Sum ≠ 100                                   | Confirmation dialog (`VAL-5`); not an error.                                                          |
| Session expired                             | Sign in again; typed answers kept if possible (`VAL-9`).                                              |
| Submission rates a non-teammate / self      | Whole submission rejected: "Your answers could not be saved because the team list has changed. Reload the page." (`VAL-7`). |

### 9.2 Roster CSV errors and warnings

All detectable problems are collected and shown together, with physical line
numbers where applicable (`CSV-3`). The header is the first non-blank CSV
record; file-level problems need no line number. Any **error** prevents run
creation or roster replacement; **warnings** are shown but the organizer may
still confirm.

| Kind    | Condition                                          | Message                                                               |
| ------- | -------------------------------------------------- | --------------------------------------------------------------------- |
| Error   | File empty or only a header                        | "The file contains no students."                                      |
| Error   | Not valid UTF-8 / not readable as CSV              | "The file could not be read as a UTF-8 CSV file. Save it as 'CSV UTF-8' and try again." |
| Error   | File larger than 1 MB                              | "The file is too large (maximum 1 MB)."                               |
| Error   | Missing `userid` or `team` column                  | "Missing required column: team. Found columns: userid, name."         |
| Error   | Duplicate recognized column                        | "Duplicate column: userid."                                           |
| Error   | Team or display name too long                      | "Line 4: team must not exceed 100 characters." / "Line 4: name must not exceed 200 characters." |
| Error   | Wrong number of fields in a row / broken quotes    | "Line 7: expected 3 values, found 2."                                 |
| Error   | Empty `userid` or `team`                           | "Line 4: team is empty."                                              |
| Error   | `userid` not in `name@domain` form                 | "Line 5: 'alibek' is not a valid user ID (expected name@domain)."     |
| Error   | Duplicate `userid`                                 | "Line 9: alibek@kbtu.kz already appears on line 3."                   |
| Error   | Team with only one member                          | "Team 'Solo' has only 1 member; every team needs at least 2."         |
| Warning | Team names differing only in letter case           | "'Team 1' and 'team 1' are treated as different teams."               |
| Warning | Team with more than 10 members                     | "Team 'Big' has 12 members."                                          |
| Warning | Extra columns                                      | "Ignored columns: email, section."                                    |

### 9.3 Organizer-facing errors

| Condition                                         | Message / behavior                                                               |
| ------------------------------------------------- | -------------------------------------------------------------------------------- |
| Not on the organizer list                         | "You do not have permission to create evaluations."                              |
| Evaluation/run of another organizer               | "Not found" (`ACC-3`).                                                            |
| Start a run of an evaluation with no questions    | "Add at least one question before starting this evaluation."                     |
| Delete an evaluation that has runs                | "This evaluation has (k) runs. Delete them first."                               |
| Replace the roster after responses exist          | "The roster cannot be changed because students have already answered." (`RUN-6`) |
| Empty title / empty question prompt               | Inline "This field is required."                                                  |
| Invalid run name                                  | "Enter a run name of 1–200 characters."                                           |
| Closing time not in the future                    | "Choose a closing time in the future."                                            |
| Evaluation changed after review                   | "The evaluation has changed. Review and confirm again."                           |

10. Acceptance examples
-----------------------

Unless stated otherwise: run *R* is open; team *T* = {A, B, C, D}; the
evaluation has a required text question Q1 and a required rating question Q2
with a justification prompt.

### 10.1 Sum of points

* **TC-1 Exact 100** (`VAL-5`). *Given* A enters B = 33.3, C = 33.3,
  D = 33.4, *when* A submits, *then* no warning is shown and the response is
  saved.
* **TC-2 Sum within tolerance** (`VAL-5`). *Given* A enters 33.3 for each of
  B, C, D (sum 99.9), *then* no warning is shown.
* **TC-3 Sum not 100** (`VAL-5`, `REP-3`). *Given* B enters A = 50, C = 30,
  D = 30 (sum 110) and a justification, *when* B clicks Submit, *then* the confirmation dialog
  appears; *when* B chooses *Submit anyway*, *then* the raw values are saved
  and the report shows 45.5 %, 27.3 %, 27.3 %.
* **TC-4 Zero sum** (`VAL-4`). *Given* A enters 0 for every teammate, *then*
  the submission is rejected with "The total must be more than 0."
* **TC-5 Out-of-range values** (`VAL-2`). Values `-5`, `150`, `abc` and
  `10.555` are each rejected; `12,5` is accepted as 12.5.
* **TC-6 Missing value** (`VAL-3`). *Given* A leaves D's box empty, *then* the
  submission is rejected with "Give points to every teammate."
* **TC-7 Unequal without explanation** (`VAL-6`). *Given* A enters B = 50,
  C = 30, D = 20 and leaves the justification empty, *then* the submission is
  rejected with "Explain why your points are not equal." With B = 33,
  C = 33, D = 34 (difference 1), the justification is not required.

### 10.2 Resubmission

* **TC-8 Change answers** (`STU-5`, `STU-7`). *Given* A submitted at 10:00,
  *when* A opens the link at 11:00, *then* the form shows A's saved answers and
  "Last saved at 10:00"; *when* A changes D from 20 to 30 and submits, *then*
  the report shows only the new values and the run page shows the last change
  at 11:00 with the first submission still 10:00.
* **TC-9 Failed resubmission keeps old answers** (`STU-6`, `ERR-2`). *Given*
  A has a saved response, *when* A submits a new version with an invalid value,
  *then* the error is shown and the previously saved response is unchanged.
* **TC-10 Closed run** (`RUN-4`, `STU-8`, `VAL-8`). *Given* the organizer
  closed *R*, *when* A opens the link, *then* A sees the read-only form; a
  direct submission request is rejected and nothing changes. *When* the
  organizer reopens *R*, A can submit again.

### 10.3 Roster CSV

* **TC-11 Valid file** (`CSV-1`–`CSV-6`, `RUN-2`). The example file in
  section 5 is accepted; the summary shows 5 students in 2 teams.
* **TC-12 Missing column** (`CSV-2`). A file with header `userid,group`
  is rejected with "Missing required column: team. Found columns: userid,
  group." No run is created.
* **TC-13 Duplicate user** (`CSV-5`). A file listing `Alibek@kbtu.kz` on line
  3 and `alibek@kbtu.kz` on line 9 is rejected with the line-9 message.
* **TC-14 Several errors at once** (`RUN-2`). A file with an empty team on
  line 4 and a one-member team is rejected and both errors are listed.
* **TC-15 Header and spacing** (`CSV-2`, `CSV-3`). A file with header
  ` UserID , Team ,Email` and values with surrounding spaces is accepted; the
  `Email` column produces the "Ignored columns" warning.

### 10.4 Access to own team only

* **TC-16 Own team only** (`ACC-2`, `STU-3`). *When* A opens the form, *then*
  Q2 shows boxes for exactly B, C and D — not A, and nobody from other teams.
* **TC-17 Not on roster** (`ACC-1`). *Given* E is signed in but not in *R*'s
  roster, *when* E opens the link, *then* E sees the "not on the list" message
  and no team or member names.
* **TC-18 Altered request** (`AUTH-6`, `VAL-7`). *Given* A sends a submission
  that includes a rating for a student of another team (or for A), *then* the
  whole submission is rejected and nothing is saved.
* **TC-19 No access to others' data** (`STU-9`, `ACC-3`). *Given* student A
  is not the owning organizer, *when* A tries to open the report page or the
  run page of *R* directly, *then* the
  result is "Not found". A can never retrieve B's answers.
* **TC-20 Organizer isolation** (`ROLE-3`, `ACC-3`). Organizer P cannot see,
  edit, or view reports of organizer Q's evaluations or runs.
* **TC-21 Link without sign-in** (`AUTH-4`, `AUTH-5`). Opening the link in a
  private browser window leads to Microsoft sign-in and then back to the form;
  the token alone never shows any data.

### 10.5 Questions and reports

* **TC-22 Reorder** (`Q-2`). *Given* questions Q1, Q2, Q3, *when* the
  organizer moves Q3 up twice, *then* the order is Q3, Q1, Q2 after reloading
  the page, and in the preview.
* **TC-23 Snapshot** (`RUN-3`). *Given* run *R* was started, *when* the
  organizer edits Q1's prompt in the evaluation, *then* students of *R* still
  see the old prompt, and a new run shows the new prompt.
* **TC-24 Unsafe Markdown** (`Q-4`). A prompt containing
  `<script>alert(1)</script>` is shown as text or removed; no script runs in
  the organizer's or a student's browser.
* **TC-25 Report numbers** (`REP-3`–`REP-6`). With the data of section 8.3,
  the report grid shows exactly the values in the grid there, D's column
  shows "No data", and D is marked as not submitted.
* **TC-26 Nobody rated a student** (`REP-4`, `REP-5`). If none of t's
  teammates answered Q2, t's average and delta are "No data".

### 10.6 Organizer workflow

* **TC-27 Duplicate evaluation** (`ORG-2`). *Given* an evaluation with
  questions and runs, *when* its owner duplicates it, *then* the copy has the
  description and all question fields in the original order, a title ending
  in " (copy)" within 200 characters, and no runs or responses.
* **TC-28 Blocked evaluation deletion** (`ORG-3`). *Given* an evaluation with
  a run, *when* its owner attempts to delete the evaluation, *then* deletion
  is refused and the evaluation and run remain unchanged.
* **TC-29 Automatic close** (`RUN-4`, `VAL-8`). *Given* an open run with a
  closing time, *when* that time is reached, *then* submissions are rejected
  even if a scheduled status update has not run. Reopening clears the deadline
  and permits submissions again until manually closed.
* **TC-30 Roster lock** (`RUN-6`). *Given* a run without responses, *when* its
  owner confirms a valid replacement roster, *then* the roster changes and
  the link and question snapshot remain unchanged. After the first successful
  response, another replacement is rejected and the roster remains unchanged.
* **TC-31 Run deletion** (`RUN-7`, `DATA-3`). *Given* a run with responses,
  *when* its owner confirms deletion after seeing the number of responses to
  be lost, *then* its roster, question snapshot, responses and answers are
  removed and its student link is invalid.

11. Non-functional requirements
-------------------------------

* `NFR-1` **Privacy.** All traffic is encrypted (HTTPS). Answers are visible
  only as described in section 2. Logs do not contain answer text.
* `NFR-2` **Usability.** The student form works on phones and desktop
  browsers, and can be completed with the keyboard alone. Form fields have
  labels that screen readers can read.
* `NFR-3` **Scale.** One run supports at least 500 students and 150 teams; the
  report for such a run is produced in a few seconds.
* `NFR-4` **Time.** Times are stored as absolute times and shown in the
  viewer's local time zone with the zone name.
* `NFR-5` **Portability.** No requirement depends on a specific language,
  framework or database; the only external dependency is the Microsoft
  identity platform for sign-in.