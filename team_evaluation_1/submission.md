Project 2 submission
====================

Team name: Team evaluation 1

The specification consists of the file [spec.md](spec.md). Its section "Section
ownership" lists the author of each section.

Draft submission
----------------

### Aknur Seidazym

GitHub userid: aknur-maga

#### Contributions

Wrote Creating evaluations and Starting an evaluation, including their flows,
data models, CSV validation, stable run snapshots, API contracts, errors, and
tests.

#### Build and run test

The agent ran `./bt build`; it stopped at `bt:27` with exit status 127 because
`cargo` was not installed. Node.js 22.14.0 and npm 10.9.2 were available, but
Rust, Cargo, and pnpm were absent, so the documented server run command could
not be attempted in this environment. The agent changed no files during this
check.

#### Specification review rounds

| Round | Findings | Main changes                                      |
| ----- | -------- | ------------------------------------------------- |
| 1     | 23       | API, concurrency, deletion, ordering, and errors. |
| 2     | 10       | Complete PUT, run-page, and error examples.       |
| 3     | 4        | No major findings; four minor findings retained.  |

#### Last specification review

Model: Codex based on GPT-5, default reasoning effort.

Prompts:

> Review the section titled "Creating evaluations" in
> team\_evaluation\_1/spec.md, writing findings to
> /tmp/aknur\_creating\_review\_final.md.

> Review the section titled "Starting an evaluation" in
> team\_evaluation\_1/spec.md, writing findings to
> /tmp/aknur\_starting\_review\_final.md.

The two fresh review sessions reported two minor findings each and no major
findings. They confirmed that all major findings from earlier rounds were
resolved. Their remaining conclusions were:

* `normalized_name` is described as stored but is not a public field in the
  table; this is an implementation index value rather than API data.
* <del>Repeat the list's case-insensitive ordering rule beside its JSON
  example.</del> The endpoint contract already states the ordering rule.
* <del>Add a literal fixture and exact field path for every grouped CSV
  failure.</del> The section already gives literal valid and duplicate-userid
  CSV examples, the complete 422 body, and exact outcomes for the remaining
  boundary cases.
* <del>Repeat shared `bad_origin` in the local error table.</del> The
  authoritative shared-code table and middleware order are in API conventions;
  this table summarizes errors specific to starting a run.

### Madina Amangeldi

GitHub userid: Themaddelina

#### Contributions

Wrote the Student responses section of the specification: the student flow and
home, the response form, the rating rules (range, precision, equal points, and
teams of one and two), changing, closing, and reopening a run, drafts kept
through an expired session, the `RESPONSE`, `ANSWER`, and `RATING` tables, the
API, and the test cases.

#### Build and run test

The project builds and runs. On macOS 15.3.1 (arm64) with Rust 1.100.1, Node
20.19.5, and pnpm 12.25.1, Claude Opus 5.5, given the prompt, ran `./bt
install`, which succeeded in about 2 minutes. The first `./bt build` was stopped
when the disk ran low; after freeing space, `./bt build` succeeded in about 5.5
minutes. The run command in `docs/design.md` is out of date, so the agent ran
`../../target/debug/codechat-editor-standalone serve` in
`extensions/standalone`, which started the server on 127.0.0.1:8080 and served
`README.md` through `/fw/fsb/<path>/README.md` (HTTP 200). No tracked files
changed.

#### Specification review rounds

Each round used a new Claude Code session (Claude Opus 5.5, default effort)
with the prompt `Review the section titled "Student responses" in
team_evaluation_1/spec.md, writing findings to review.md`; `review.md` was kept
outside the repository.

| Round | Findings | Main changes made                                                                                     |
| ----- | -------- | ----------------------------------------------------------------------------------------------------- |
| 1     | 12       | Equal points compared after scaling to 100; total-0 warning; `explanation` optional; draft rules      |
| 2     | 10       | Equality in integer hundredths; exact warning messages; drafts compared by `submitted_at`; raw JSON   |
| 3     | 9        | `BEGIN IMMEDIATE` for the close race; exponent and `NaN` handling; answer order in responses         |
| 4     | 10       | Order of checks with 413; warning example; flowchart link-not-found page; test fixes                  |
| 5     | 6        | Sign out deletes only the user's drafts; length and trimming rules moved to the form; more tests      |
| 6     | 9        | Draft kept when edited during a submission; surrogates rejected; empty explanation is `null`          |
| 7     | 6        | Ratings in any order; no equality check for invalid points; concrete test 5                           |
| 8     | 7        | Ids must be JSON integers; the 7-day draft limit also covers a closed run's draft                     |

Rejected findings: checking the account before each submission (the request
already carries the new user's session), a response version counter for
drafts (second-precision timestamps are enough here), moving database settings
to Overview and adding ids to other sections' headings (other authors'
sections), and broadcasting sign-out to other tabs (it contradicts round 2,
which asked to rewrite the draft on a 401).

#### Last specification review

Prompting Claude Opus 5.5 (default effort, new Claude Code session) with
`Review the section titled "Student responses" in team_evaluation_1/spec.md,
writing findings to review.md` produced the following output; strikethrough
indicates output that I deemed incorrect or irrelevant.

> Review: "Student responses" (team_evaluation_1/spec.md)
>
> 1. ~~**Medium: Test 13's retry scenario cannot happen as written.** Every
>    transaction starts with `BEGIN IMMEDIATE`, which takes SQLite's write
>    lock before the existing response is read. Another connection therefore
>    cannot commit "just before the submission's insert". It either commits
>    first, so the read finds its row and nothing fails, or it waits. Say how
>    the test forces the unique-index failure, for example by patching the
>    lookup to return no response. Otherwise the retry path has no realistic
>    test.~~ Round 7 asked for this setup; the test forces the safeguard on
>    purpose.
>
> 2. ~~**Medium: The draft privacy guarantee does not hold.** Sign out deletes
>    drafts "so that the next person on a shared computer cannot read the
>    answers". But any other open tab keeps autosaving and writes the draft
>    again, and test 18 requires a 401 to recreate it. Drafts left by an
>    expired session, with no sign out, stay for 7 days. Either weaken the
>    claim, or stop autosave after a 401 or sign out and say what happens to
>    other tabs.~~ Keeping the draft after a 401 is the purpose of the
>    feature, and drafts are keyed by user; round 7 raised this and it was
>    rejected.
>
> 3. **Low: Unclear whether Submit is disabled for a missing explanation.**
>    "Submit is refused until it has text" can mean the button is disabled.
>    Test 15 says Submit "stays enabled", and test 16 says it shows an error
>    without sending. Say plainly that the button stays enabled and that
>    clicking it shows the error.
>
> 4. **Low: Error paths and messages are only partly defined.** Only the
>    explanation error has a message. No path is given for a missing teammate
>    rating (the item does not exist), a `ratings` value that is not an array,
>    or an `explanation` of the wrong type. "Same messages" covers only
>    warnings. Without these, the frontend's errors and the backend's 422 can
>    disagree, and tests cannot check exact fields.
>
> 5. **Low: The form's handling of other failures is not defined.** Only 401,
>    409, and 422 from `PUT` are handled. A network error, 500 `unexpected`,
>    404, 403 `not_on_roster` (for example, a roster entry bound to another
>    account), or 413 has no defined message or button state. A load that
>    fails is also not covered.
>
> 6. ~~**Low: The `BEGIN IMMEDIATE` rule says more and less than it should.**
>    It applies to every transaction, including read-only GETs, not only to
>    "all writes". No busy timeout is given, so the waiting behavior relies on
>    the driver's default. "The app's load makes this acceptable" gives no
>    load figure. This setting and `PRAGMA foreign_keys` apply to the whole
>    database. They belong in a shared section, not in Student responses.~~
>    Moving shared database settings would change other authors' sections.
>
> 7. ~~**Low: Timestamp precision affects how drafts are compared.** Drafts
>    are matched by checking `base_submitted_at` and `submitted_at` for
>    equality. The examples use whole seconds. Two submissions from different
>    browsers in the same second give the same timestamp, so a stale draft can
>    be restored. State the stored precision (for example, microseconds) or
>    compare by a revision counter.~~ Second-precision timestamps follow API
>    conventions; two submissions in one second from two browsers plus a stale
>    draft is not worth a counter.
>
> 8. **Low: The member id is not tied to `roster_entry_id`.** The form builds
>    its rating fields from `team.members[].id` of `GET
>    /api/student/runs/<public_id>`. `PUT` expects `roster_entry_id`. The spec
>    never says these are the same value. Say so explicitly.

### Zhassulan Kainazarov

GitHub userid: Zhassulan1

#### Contributions

Wrote the Overview (architecture, user flow, data model overview, and API
conventions) and the Sign-in and access control section of the specification,
and set up the section ownership and this file.

#### Build and run test

The project builds and runs. In a fresh checkout of this branch (Arch Linux,
Rust 1.100, Node 26, pnpm 12), `./bt install` succeeded except for its last
step, `rustup component add llvm-tools-preview`, which failed because Rust came
from the distribution package rather than rustup; that step only matters for
coverage. Global npm installs went to a local folder, since the npm prefix was
`/usr`. `./bt build` then finished in about 11 minutes, and the 13
`export_bindings` tests passed. The run command in `docs/design.md`
(`cargo run -- start ../README.md` in `server/`) is out of date: `server/` is
now a library, and the server binary is in `extensions/standalone`.
`codechat-editor-standalone --port 18080 start` started the server, which
answered `/ping` and served the file browser, a rendered `README.md`, and the
client bundles; `codechat-editor-standalone --port 18080 stop` shut it down. No
tracked file changed.

#### Specification review rounds

| Round | Findings | Main changes made                                                                                                                                                                                                                                                                                                                                                            |
| ----- | -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1     | 20       | The example user is no longer a team member; MSAL behavior corrected (it does not validate the ID token, it raises exceptions, it adds `offline_access` and caches tokens), so the backend checks `aud` and `tid`; logout and the order of the Origin and session checks made consistent; `signin_flows` table; 400 versus 422 and `not_on_roster` in the shared error codes |
| 2     | 32       | Admin consent arrives as `access_denied` with AADSTS65004; `prompt=select_account` for shared computers; claims read from `id_token_claims`; `msal` version range and links to the OpenID Connect and MSAL sources; sign-in chart reordered to match the steps; tests 4 and 7 rewritten as tables                                                                            |
| 3     | 13       | Sign-out button and the accepted shared-computer risk; outcome of two sign-ins in two tabs corrected; a 401 from any request shows the sign-in prompt; FastAPI's default 404, 405 and 500 use the error format; `TE_BASE_URL` must be a bare origin; Vite dev server setup; clearer `consent` message; tests for a single-use flow and the MSAL client arguments             |

#### Last specification review

Prompting Claude Opus 5.5, extra high effort, with `Review the sections named
"Overview" and "Sign-in and access control" in team_evaluation_1/spec.md,
writing findings to review.md` produced the following output; strikethrough
indicates output that I deemed incorrect or irrelevant.

> Scope: `team_evaluation_1/spec.md`, lines 24-606 (sections "Overview" and
> "Sign-in and access control"). Line numbers refer to commit `679e5b9`. Other
> sections were read only to check cross-references.
>
> Facts checked against sources: the MSAL 1.38.0 source (`exclude_scopes`,
> `initiate_auth_code_flow(..., prompt, response_mode)`, the state check raising
> `ValueError`, the nonce check, and ID-token claims returned without validation
> per issue 911) and Microsoft's ID token claims reference and AADSTS error code
> reference. The MSAL and OpenID Connect statements in the section are accurate.
>
> Summary: 13 findings; 2 medium, 10 low, 1 trivial.
>
> **1. Medium: the data model presumes how edited questions affect runs**
>
> Lines 165, 172, 180, 618-619. The overview says that the diagram "fixes the
> entities and their relationships", with `ANSWER` referring to `QUESTION` and
> `QUESTION` belonging to `EVALUATION`. "Creating evaluations" still has to
> decide "what happens to the runs of an evaluation when its questions change".
> If a run keeps its own copy of the questions (so that editing the evaluation
> does not change what past answers refer to), the diagram cannot show it:
> answers would refer to a per-run question, not to `QUESTION`. Either decide
> here (for example, an evaluation's questions cannot be changed once it has a
> run, and the organizer copies the evaluation to change them), or say that the
> diagram may gain a per-run question entity if "Creating evaluations" chooses
> copies.
>
> **2. Medium: sign-out has no screen and keeps the Microsoft session**
>
> Lines 107-117, 311-312, 452-454, 507-508. `POST /api/auth/logout` exists, but
> no screen in the table has a sign-out control, so no section owns the button,
> where it appears, or what the frontend shows afterwards (presumably the
> sign-in prompt). The spec uses `prompt=select_account` because of shared
> computers, yet after signing out, the previous student's account stays signed
> in at Microsoft. The next person at the same computer sees that account in the
> account picker and can choose it without a password, then read or change that
> student's answers. Either, after the 204, have the frontend go to Microsoft's
> end-session endpoint
> (`https://login.microsoftonline.com/<TE_TENANT_ID>/oauth2/v2.0/logout` with a
> `post_logout_redirect_uri` registered in the app registration), accepting that
> this also signs the user out of Outlook and Teams in that browser, or state
> that the risk is accepted ~~and tell users on shared computers to close the
> browser~~.
>
> **3. Low: a sign-in in a second tab makes both sign-ins fail**
>
> Lines 327-329. The callback "finds the flow by the `te_signin` cookie and
> deletes it", and only then does `acquire_token_by_auth_code_flow` check the
> state. If tab A starts a sign-in, tab B starts another (the cookie now names
> flow B), and tab A's callback arrives first, it finds and deletes flow B, then
> fails the state check with `failed`. Tab B's callback then finds no flow and
> fails with `expired`. The text says that only the replaced sign-in fails.
> Either compare the response's `state` with the stored flow before deleting it
> and keep the flow on a mismatch, or change the sentence to say that both
> sign-ins fail and the user tries again.
>
> **4. Low: test 3 does not test that a flow is used at most once**
>
> Lines 547-548. "Sending the same callback request again redirects to
> `/signin-error?reason=expired`." The first callback clears `te_signin`, so the
> test client no longer sends it, and the repeated request exercises the "no
> cookie" case that test 7 already covers. The deletion of the used flow stays
> untested. The repeated request should carry the original `te_signin` value
> explicitly, with the same `code` and `state`.
>
> **5. Low: only a 401 from `GET /api/me` leads to the sign-in prompt**
>
> Lines 301-305. A session can end while a page is open: after 12 hours without
> requests, at the 7-day limit, or after signing out in another tab. A later API
> request then gets 401 `not_signed_in`, and the spec does not say what the
> frontend does. State that any 401 from the API shows the sign-in prompt with
> `next` set to the current path. Whether the answers being typed survive is a
> question for "Student responses".
>
> **6. Low: frontend development with Vite's dev server fails the `Origin`
> check**
>
> Lines 84-90, 232-237, 253-254. The usual way to develop the frontend is Vite's
> dev server (`http://localhost:5173`) proxying `/api` to the backend. Its
> requests carry `Origin: http://localhost:5173`, so with
> `TE_BASE_URL=http://localhost:8000` every `POST`, `PUT`, `PATCH`, and `DELETE`
> gets 403 `bad_origin`. Sign-in also returns to port 8000, which serves the
> last build instead of the dev server. One sentence would fix it: in
> development, `TE_BASE_URL` is the dev server's origin ~~and
> `http://localhost:5173/api/auth/callback` is registered as a redirect URI.~~
>
> **7. Low: the error format misses unknown paths, 405, and 500**
>
> Lines 86-89, 211-217. "A failed request returns a body of the form `{"error":
> ...}`", but FastAPI's defaults return `{"detail": "Not Found"}` for an unknown
> route, `{"detail": "Method Not Allowed"}` for 405, and plain-text `Internal
> Server Error` for an unhandled exception. Say that an unknown path under
> `/api/` returns 404 `not_found` in the error format (never `index.html`), and
> add codes for 405 and 500 (for example `method_not_allowed` and
> `internal_error`, with a generic message and no exception details).
>
> **8. Low: the diagram requires every evaluation to have at least one
> question**
>
> Line 172. `EVALUATION ||--|{ QUESTION` means one or more questions, so a newly
> created evaluation cannot be empty and the last question cannot be deleted.
> Since the diagram "fixes" the relationships, this binds "Creating
> evaluations". Use `||--o{` and leave "at least one question" to "Starting an
> evaluation" as a rule for starting a run.
>
> **9. Low: expired sessions whose cookie is never sent again are never
> deleted**
>
> Lines 435-438, 449-450. A session row is deleted only when a request presents
> the expired session or the user signs out. Sessions of browsers that were
> cleared, or whose cookie was replaced by a new sign-in in the same browser,
> stay in `sessions` forever. Delete expired sessions at sign-in, as `GET
> /api/auth/login` does for old flows, ~~and delete the session named by an
> existing `te_session` cookie when the callback replaces it.~~
>
> **10. Low: the `consent` message misleads a user who declined consent**
>
> Lines 337, 374. Microsoft's error reference describes `AADSTS65004` as "User
> declined to consent to access the app. Have the user retry the sign-in and
> consent to the app"; the admin consent workflow sends the same code after the
> user requests approval. For the first case, "This app is not approved for your
> account ... otherwise contact the organizer" sends the student to the
> organizer when trying again and accepting would work. Cover both cases, for
> example: "You did not accept the app's permission request, or an administrator
> has not approved the app yet. Try again and accept the request, or try again
> after an administrator approves it."
>
> **11. Low: tests skip the real MSAL client and the API conventions**
>
> Lines 524-534, 91-96, 211-217. (a) The stub replaces the dependency that
> builds `ConfidentialClientApplication`, so no automated test checks its
> security-relevant arguments: the authority with `TE_TENANT_ID`, the client
> secret, and `exclude_scopes=["offline_access"]`. A test can patch
> `msal.ConfidentialClientApplication` and check the arguments that the
> dependency passes. (b) No test in either section covers the overview's
> conventions: ~~a body that is not valid JSON gets 400 `bad_request`, a
> validation error gets 422 with `fields`,~~ an unknown `/api/` path gets a JSON
> 404, ~~a frontend path such as `/r/abc` gets `index.html`,~~ and `te_session`
> has no `Secure` when `TE_BASE_URL` starts with `http://`.
>
> **12. Low: `TE_BASE_URL` is checked only for presence**
>
> Lines 261, 268-270. The redirect URI is `<TE_BASE_URL>/api/auth/callback`, so
> a value with a trailing slash or a path (`https://te.example.edu/`) produces
> `https://te.example.edu//api/auth/callback`, and every sign-in fails at
> Microsoft with `AADSTS50011` (redirect URI mismatch). Require an origin
> (scheme, host, and optional port, nothing else) and refuse to start otherwise,
> as for a missing variable.
>
> **13. Trivial: two small inconsistencies**
>
> * Lines 44-47 and 462: the organizer role lists "closes runs", while the
>   access rules also give organizers reopening runs.
> * Lines 150 and 285: the not-on-roster page is drawn as an end (stadium),
>   and the sign-in error page as a document. Both are pages that end a flow;
>   draw them with the same shape.

### Aiym Takimbayeva

GitHub userid: Aiym-Takimbayeva

#### Contributions

Wrote the Results report section of the specification: the report flow and
layout, the normalization, average, and delta formulas (following `team.py`
rather than the example's formula, with the reasons), the special cases, a
worked example, the API, and the test cases.

#### Build and run test

The project builds and runs. Claude Opus 5.5, in a Linux cloud workspace (Rust
1.97, Node 22, pnpm), cloned this branch and ran `./bt install`, which first
failed because `rsync` was missing; after installing `rsync`, it failed only
on `cargo-outdated`, a maintenance tool that the build does not need, while
`cargo-nextest` installed. `./bt build` then succeeded in about 7 minutes. The
run command in `docs/design.md` (`cargo run` in `server/`) is out of date,
since `server/` has no binary; `cargo run -- serve` in `extensions/standalone`
started the server on 127.0.0.1:8080, which served `README.md` (HTTP 200).

#### Specification review rounds

Each round used a new Claude chat (Claude Opus 5.5, medium effort) with the
whole `spec.md` attached and the prompt `Review the section titled "Results
report" in the attached spec.md.`

| Round | Findings | Main changes made                                                                                                                                                       |
| ----- | -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1     | 17       | JSON example rebuilt from the worked example; explanations shown as plain text; team-of-one and team-of-two rules made exact; `has_responded`; ratings must be 0 or more |
| 2     | 12       | Rounding with exact fractions and half away from zero, never `-0.0`; blank, all-zero, and rated answers defined; formula comparison with the example corrected; tests 10-13 |
| 3     | 8        | Separate `no_ratings` reason; ratings stored as exact decimals; rules required from Student responses listed; frontend tests; open-run note; blanks differ from `team.py` |
| 4     | 11       | "Four states" wording; rounding done on the `Fraction` itself; exact values in the worked example; worked example moved before the API; test 10 fully specified        |
| 5     | 11       | Integer hundredths read as `Fraction(value, 100)`; 404 rule linked to Access rules                                                                                      |

Rejected findings: a `rater_count` column (beyond a minimum viable report;
`team.py` has none), a `userid` column in the report (duplicate roster names
belong to the roster rules in Starting an evaluation), and an id for the test
heading (nothing refers to it).

#### Last specification review

Prompting Claude Opus 5.5 (medium effort, new chat, whole `spec.md` attached)
with `Review the section titled "Results report" in the attached spec.md.`
produced the following output; strikethrough indicates output that I deemed
incorrect or irrelevant.

> The section is in good shape. I recomputed every number in it with exact
> fractions, and they all match: the worked example (45.5/+36.4, 40.0/+20.0,
> 33.6/+0.9, 23.6/−29.1) and test cases 2, 4, 6, 10 and 11. The rounding rule
> also works as written: 0.25 → 0.3, −0.25 → −0.3, and −0.04 → 0.0, never
> −0.0. Nothing below is a math error. These are gaps and unclear spots, most
> important first.
>
> **Worth fixing**
>
> 1. **A reopened run shows two states at once.** Starting an evaluation says
>    reopening keeps `closed_at`. So a reopened run returns `"is_open": true`
>    together with a non-null `closed_at`. Say what the page shows in that
>    case, for example: show "Closed at …" only when `is_open` is false. Add a
>    frontend test for it.
> 2. ~~**The summary hides how many people rated each student.** An average
>    built from one teammate's ratings looks the same as one built from three.
>    That matters because the summary is meant for spotting students "below
>    −30%". You could add a `rater_count` to each row (the number of non-empty
>    cells), show it in the summary, or at least say this is a known
>    limitation.~~ Beyond a minimum viable report; `team.py` has no such
>    column.
> 3. ~~**Two students with the same name can't be told apart.** Report members
>    have only `roster_entry_id` and `name`, and two students on a roster can
>    share a name. Add `userid` to the report's members, as the run page does,
>    and show it in the summary.~~ Duplicate roster names belong to the roster
>    rules in Starting an evaluation.
> 4. **Team of one: the summary has nothing to read.** The summary is built
>    from `rows`, but a team of one returns `rows: []`. Say directly that a
>    member with no row shows "No data". Also say what `explanations` is in
>    that case; `[]` would do.
> 5. **Rating storage isn't decided.** "As text or as integer hundredths"
>    leaves the choice open, and the report code depends on it. Agree on one
>    with Madina before she writes Student responses, and name it in both
>    sections.
>
> **Smaller points**
>
> 6. **Two wordings of the open-run note.** The flowchart says "the run is
>    open and the report may change", but the layout text is "This run is
>    open. The report shows the responses submitted so far." Make the
>    flowchart match, or say it only paraphrases.
> 7. **"Roster order" is unclear for the summary.** `roster_entries.position`
>    counts within a team. For the summary, write "by `teams.position`, then
>    `roster_entries.position`", which gives CSV order.
> 8. **Explanations from excluded answers.** An answer marked no ratings or
>    total zero can still carry an explanation. Say whether it appears in the
>    explanations table. Probably yes, since it explains the zeros.
> 9. **Rounded cells don't add up to the average.** C's row shows 40.0 and
>    27.3, which averages to 33.65, yet the average shown is 33.6. Your text
>    already explains 370/11, but one sentence saying "averages are computed
>    from unrounded cells, so they may differ from the rounded cells by 0.1"
>    would stop a reader reporting it as a bug.
> 10. **Possible extra tests:**
>     - a run with only text questions (`grids: {}`, and a summary with only
>       team columns);
>     - a reopened run (see point 1);
>     - ~~two members with the same name (see point 3)~~.
>
> The parts that work well: the four answer states, the reason codes, choosing
> the `team.py` grid orientation with the reasons given, and the exact-fraction
> rounding rule.
