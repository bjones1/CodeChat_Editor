Team evaluation app specification
=================================

This specification describes a web app in which the members of a project team
rate each other's participation, and an organizer, such as the course
instructor, reads the results. It covers project 8 of the Project 2 list and
follows the
[team evaluation example](https://github.com/bjones1/literate-programming-book/blob/main/project_notes/team_evaluation.md)
and the guide to
[signing in with Microsoft Teams accounts](https://github.com/bjones1/literate-programming-book/blob/main/project_notes/teams_sign_in.md).

Section ownership
-----------------

| Section                    | Author               |
| -------------------------- | -------------------- |
| Overview                   | Zhassulan Kainazarov |
| Sign-in and access control | Zhassulan Kainazarov |
| Creating evaluations       | Aknur Seidazym       |
| Starting an evaluation     | Aknur Seidazym       |
| Student responses          | Madina Amangeldi     |
| Results report             | Aiym Takimbayeva     |

Overview
--------

### Purpose

An organizer creates an evaluation: an ordered list of questions, each with
Markdown text and a type, text response or rating response. The organizer
starts the evaluation by uploading a roster, a CSV file that lists each
student's userid and team, and the app produces a link that the organizer posts
in Teams. Each student opens the link, signs in with their Teams account, and
answers the questions about their own team; until the organizer closes the run,
the student may change their answers. The organizer then views a report for
each team with the text answers and the ratings.

A rating question asks the student to distribute 100 points among their
teammates, not including themselves. The points show how the student sees each
teammate's share of the work; they do not count toward grades.

### Roles

* **Organizer**: a signed-in user whose email is on the server's organizer list
  (see <xref ref="cc-gZxlVpwMby"></xref>). An organizer creates evaluations,
  starts them, closes runs, and views reports, only for the evaluations and
  runs that they created.
* **Student**: a signed-in user who matches an entry of a run's roster (see
  <xref ref="cc-z2KeOOCT73"></xref>). A student sees the runs whose rosters list
  them and only their own answers.

A user may hold both roles; an organizer listed on a roster answers that run as
a student.

### Glossary

* **Evaluation**: a named, ordered list of questions, created by an organizer.
  It can be started any number of times.
* **Question**: Markdown text and a type: *text* (a free-text answer) or
  *rating* (100 points distributed among teammates).
* **Run**: one start of an evaluation with one roster. A run has its own link,
  its own responses, and its own report, and is either open or closed.
* **Roster**: the list of the students of a run, each with a userid and a team
  name, uploaded as a CSV file.
* **Team**: the students of a run who share a team name.
* **Response**: one student's answers to the questions of a run. A student has
  at most one response for each run; submitting again replaces it.
* **Report**: the organizer's view of the responses of a run, grouped by team.

### Out of scope

* Forming teams. The roster comes from another tool, such as the project group
  creation tool (project 7 of the same list), or is written by hand.
* Showing any results to students.
* Grading. The report shows averages and deltas, not grades.
* Notifications by email or Teams message; the organizer posts the link.
* A Teams app or tab. The app is an ordinary website that uses "Sign in with
  Microsoft", which accepts Teams accounts.

### Architecture

* Backend: Python 3.12 or later with FastAPI, SQLAlchemy, and an SQLite database
  file. Sign-in uses MSAL for Python (`msal` 1.38 or later, below 2.0).
* Frontend: a single-page app written in React and TypeScript and built with
  Vite into static files.
* The backend serves both the API and the built frontend from one origin: paths
  starting with `/api/` belong to the API; every other path returns the built
  file at that path when one exists, and otherwise the frontend's `index.html`,
  whose router chooses the screen. Because the frontend and the API share an
  origin, the session cookie works without CORS.
* Backend tests use pytest, FastAPI's `TestClient`, and a temporary database.
  Sign-in is replaced by a stub in these tests (see
  <xref ref="cc-GPXLWMjJDl"></xref>), so a test can act as any user. Frontend
  behavior that the backend cannot check, such as a running total of points
  shown while the student types, is tested with Vitest and React Testing
  Library.

```mermaid
flowchart LR
    browser["Browser: React app"] -- "JSON over HTTPS, session cookie" --> api["FastAPI backend"]
    api -- SQLAlchemy --> db[("SQLite")]
    browser -- "sign-in redirect" --> entra["Microsoft Entra ID"]
    entra -- "redirect with authorization code" --> browser
    api -- "code exchange" --> entra
```

### Screens

| Screen                                                                | Section                    |
| --------------------------------------------------------------------- | -------------------------- |
| Sign-in prompt and sign-in error page                                 | Sign-in and access control |
| Organizer home: evaluations and their runs                            | Creating evaluations       |
| Evaluation editor                                                     | Creating evaluations       |
| Starting a run and the organizer's run page                           | Starting an evaluation     |
| Student home: runs whose rosters list them                            | Student responses          |
| Response form, opened from the run's link, and the not-on-roster page | Student responses          |
| Report                                                                | Results report             |

`/` shows the organizer home to an organizer and the student home to anyone
else; an organizer reaches the student home from a link on the organizer home.
Each section defines the paths of its screens.

### User flow

The flow charts in this specification, this one and those of each section, use
the following shapes: a stadium for the start or the end of a flow, a rectangle
for a step, a rectangle with double side lines for a step described by another
chart, a diamond for a decision, a parallelogram for data that enters or leaves
the app, a wavy-bottomed shape for a document given to a person, such as a link
or a report, and a circle for a connector that continues the flow elsewhere in
the chart.

```mermaid
flowchart TD
    o0(["Organizer opens the app"]) --> o1[["Sign in"]]
    o1 --> o2{"Has a suitable evaluation?"}
    o2 -- No --> o3[["Create an evaluation: add, edit, and order questions"]]
    o3 --> o4[["Start the evaluation"]]
    o2 -- Yes --> o4
    roster[/"Roster CSV file"/] --> o4
    o4 --> o5{"Roster valid?"}
    o5 -- No --> o6["Fix the CSV file"] --> o4
    runlink@{ shape: doc, label: "Run link" }
    o5 -- Yes --> runlink
    runlink --> o7["Post the link in Teams"] --> a1(("A"))

    a2(("A")) --> s1["Student opens the link"]
    s1 --> s2[["Sign in"]]
    s2 --> s3{"On the roster?"}
    s3 -- No --> s4(["Page: not on the roster"])
    s3 -- Yes --> s5[["Fill in or change the answers"]]
    s5 --> s6{"Answers valid?"}
    s6 -- No --> s5
    s6 -- Yes --> resp[/"Response"/]
    resp --> b1(("B"))

    b2(("B")) --> r1[["Organizer closes the run and opens its report"]]
    rep@{ shape: doc, label: "Report: answers and ratings for each team" }
    r1 --> rep
    rep --> r2(["End"])
```

<h3 id="cc-gRiUQAkoBS">Data model overview</h3>

The diagram fixes the entities and their relationships; each section defines
the fields of the entities it owns.

```mermaid
erDiagram
    USER ||--o{ SESSION : "signs in with"
    USER ||--o{ EVALUATION : "creates"
    EVALUATION ||--|{ QUESTION : "contains"
    EVALUATION ||--o{ RUN : "is started as"
    USER ||--o{ RUN : "starts"
    RUN ||--|{ TEAM : "has"
    TEAM ||--|{ ROSTER_ENTRY : "lists"
    USER |o--o{ ROSTER_ENTRY : "is matched to"
    ROSTER_ENTRY ||--o| RESPONSE : "submits"
    RESPONSE ||--o{ ANSWER : "contains"
    QUESTION ||--o{ ANSWER : "is answered by"
    ANSWER ||--o{ RATING : "gives, for a rating question"
    ROSTER_ENTRY ||--o{ RATING : "receives"
```

| Entities                       | Section                    |
| ------------------------------ | -------------------------- |
| `USER`, `SESSION`              | Sign-in and access control |
| `EVALUATION`, `QUESTION`       | Creating evaluations       |
| `RUN`, `TEAM`, `ROSTER_ENTRY`  | Starting an evaluation     |
| `RESPONSE`, `ANSWER`, `RATING` | Student responses          |

The report is computed from these entities and has no table of its own. The
table `signin_flows` (<xref ref="cc-5Go0ZwLp12"></xref>) holds sign-ins in
progress, has no relationships, and is not shown.

Every table has an integer primary key `id`. Timestamps are stored in UTC.

<h3 id="cc-3W2d2yGsOg">API conventions</h3>

* All endpoints are under `/api`. Request and response bodies are JSON in
  UTF-8, except for file uploads (`multipart/form-data`) and the two sign-in
  redirects.
* Every endpoint except `GET /api/auth/login`, `GET /api/auth/callback`, and
  `POST /api/auth/logout` requires a session (see
  <xref ref="cc-5Go0ZwLp12"></xref>).
* Field names are in `snake_case`. Ids are JSON integers. Timestamps are ISO
  8601 strings in UTC with a `Z` suffix, such as `"2026-12-01T09:30:00Z"`.
* A successful request returns 200 with a body, 201 with the created object, or
  204 with no body after a deletion; the two sign-in endpoints answer with 302,
  and `POST /api/auth/logout` always answers 204.
* A failed request returns a body of the form `{"error": {"code": "...",
  "message": "..."}}`, where `code` is a fixed `snake_case` string that the
  frontend can test and `message` is an English sentence that it can display. A
  validation error (422) adds a `fields` list, such as `[{"field":
  "questions.2.text", "message": "Enter the question text."}]`. FastAPI's
  default 422 body must be replaced with this format, and a body that is not
  valid JSON gets 400 `bad_request` instead.
* Codes used by more than one section:

  | Status | Code            | Meaning                                                                                |
  | ------ | --------------- | -------------------------------------------------------------------------------------- |
  | 400    | `bad_request`   | The body is not valid JSON.                                                            |
  | 401    | `not_signed_in` | No valid session.                                                                      |
  | 403    | `not_organizer` | An organizer endpoint was called by a user who is not an organizer.                    |
  | 403    | `not_on_roster` | A student endpoint was called by a user who is not on the run's roster.                |
  | 403    | `bad_origin`    | See the next item.                                                                     |
  | 404    | `not_found`     | The object does not exist or belongs to another organizer.                             |
  | 413    | `too_large`     | An upload exceeds its limit.                                                           |
  | 422    | `invalid`       | A field is missing, has the wrong type, or breaks a rule of the section; see `fields`. |

  Each section lists its own codes.
* The backend must reject a `POST`, `PUT`, `PATCH`, or `DELETE` request with 403
  `bad_origin` when its `Origin` header is present and differs from the origin
  of `TE_BASE_URL`. Together with the `SameSite=Lax` session cookie, this stops
  other sites from sending requests with the user's session. This check runs
  before all others, including the session check; both run as middleware, before
  the request body is read.

Sign-in and access control
--------------------------

Teams accounts are Microsoft Entra ID accounts, so the app signs users in with
OpenID Connect ("Sign in with Microsoft"), as in the "Moving to a web app" part
of the sign-in guide. The app needs no Teams app or manifest. It requests only
the sign-in scopes (`openid`, `profile`, and `email`) and does not call
Microsoft Graph.

### App registration and configuration

The app is registered in Entra (App registrations, New registration) with:

* Supported account types: accounts in this organizational directory only.
* Platform: Web, with the redirect URI `<TE_BASE_URL>/api/auth/callback`; for
  local development, `http://localhost:8000/api/auth/callback`.
* A client secret.

The backend reads its configuration from environment variables:

| Variable           | Value                                                                              |
| ------------------ | ---------------------------------------------------------------------------------- |
| `TE_BASE_URL`      | The app's public origin, such as `https://te.example.edu`.                         |
| `TE_TENANT_ID`     | The directory (tenant) ID of the organization.                                     |
| `TE_CLIENT_ID`     | The application (client) ID.                                                       |
| `TE_CLIENT_SECRET` | The client secret.                                                                 |
| `TE_ORGANIZERS`    | Comma-separated emails of the organizers.                                          |
| `TE_DATABASE`      | Path of the SQLite file; `team_evaluation.db` in the working directory by default. |

When one of the first four variables is missing or empty, the backend must not
start; it prints a message that names the variable and exits with a nonzero
code. The client secret must not appear in logs or in any response.

### Sign-in flow

```mermaid
flowchart TD
    p0(["User opens a page of the app"]) --> p1["Frontend requests GET /api/me"]
    p1 --> p2{"Valid session?"}
    p2 -- Yes --> p3(["Page is shown"])
    p2 -- No --> p4["Frontend shows the sign-in prompt"]
    p4 --> p5["User clicks Sign in with Microsoft"]
    p5 --> p6["Backend starts the flow at GET /api/auth/login"]
    p6 --> p7["Microsoft sign-in page: the user signs in with the Teams account"]
    p7 --> cb["Microsoft redirects to GET /api/auth/callback"]
    cb --> f1{"Flow found?"}
    errpage@{ shape: doc, label: "Sign-in error page" }
    f1 -- No --> errpage
    f1 -- Yes --> p8{"Code returned?"}
    p8 -- No --> e1[/"Error from Microsoft"/]
    e1 --> errpage
    errpage --> p9(["End"])
    p8 -- Yes --> p10["Backend redeems the code"]
    p10 --> p11{"Token and tenant valid?"}
    p11 -- No --> errpage
    p11 -- Yes --> claims[/"Claims: tid, oid, name, email"/]
    claims --> p12["Create or update the user by tid and oid"]
    p12 --> p13["Create a session and set its cookie"]
    p13 --> p14["Redirect to the page the user opened"]
    p14 --> p1
```

1. On every page load except the sign-in error page, the frontend requests `GET
   /api/me`. On 401, it shows the sign-in prompt, whose "Sign in with Microsoft"
   button opens `/api/auth/login?next=<path>`, where `<path>` is the path and
   query of the page the user opened, percent-encoded. A student who opens a run
   link while signed out therefore returns to that link after signing in.
2. `GET /api/auth/login` starts the authorization code flow with PKCE through
   MSAL's `ConfidentialClientApplication`, created with the authority
   `https://login.microsoftonline.com/<TE_TENANT_ID>` and
   `exclude_scopes=["offline_access"]`, so that Microsoft issues no refresh
   token. The flow uses the scope `email` (MSAL adds `openid` and `profile`),
   the redirect URI above, `prompt=select_account`, so that on a shared computer
   Microsoft asks which account to use, and `response_mode=query`. MSAL's
   documentation recommends `form_post` instead, but Microsoft's cross-site
   `POST` would not carry the `SameSite=Lax` cookie `te_signin`; with `query`,
   Microsoft returns to the callback with a top-level `GET`, which carries it.
   The backend stores MSAL's flow, which holds the state, the nonce, and the
   PKCE verifier, together with `next` for 10 minutes in the table
   `signin_flows` (<xref ref="cc-5Go0ZwLp12"></xref>) under a random key. It
   sets that key in the cookie `te_signin` (`HttpOnly`, `SameSite=Lax`,
   `Path=/api/auth`, and `Secure` as for `te_session`) and redirects with 302 to
   the flow's authorization URL. The backend keeps `next` only when it starts
   with `/`, its second character is neither `/` nor `\`, and it contains no
   control characters; otherwise it keeps `/`. This stops the sign-in from
   redirecting to another site.
3. After the user signs in, Microsoft redirects to `GET /api/auth/callback`
   with `code` and `state`, or with `error` and `error_description`.
4. The callback finds the flow by the `te_signin` cookie and deletes it, so a
   flow is used at most once; a sign-in started in another tab replaces an
   unfinished one, which then fails the state check. The callback then handles
   the following cases in order, redirecting to `/signin-error?reason=<reason>`
   in each failing case, with `&next=<next>` (percent-encoded) added when the
   flow was found:

   | Case                                                                                                                  | `reason`    |
   | --------------------------------------------------------------------------------------------------------------------- | ----------- |
   | No cookie, or no stored flow for it, such as after 10 minutes                                                         | `expired`   |
   | `error_description` contains `AADSTS65004` (consent declined or awaiting an administrator)                            | `consent`   |
   | `error` is `access_denied`                                                                                            | `cancelled` |
   | Any other `error`                                                                                                     | `failed`    |
   | `acquire_token_by_auth_code_flow` raises an exception, such as `ValueError` for a state mismatch, or returns an error | `failed`    |
   | The ID token's `aud` claim differs from `TE_CLIENT_ID`                                                                | `failed`    |
   | The ID token's `tid` claim differs from `TE_TENANT_ID`                                                                | `tenant`    |

   `acquire_token_by_auth_code_flow` checks the state and the nonce and redeems
   the code with the client secret and the PKCE verifier at Microsoft's token
   endpoint. MSAL does not validate the ID token ([MSAL issue
   911](https://github.com/AzureAD/microsoft-authentication-library-for-python/issues/911));
   [OpenID
   Connect](https://openid.net/specs/openid-connect-core-1_0.html#IDTokenValidation)
   allows TLS server validation in place of the signature check for a token
   received directly from the token endpoint. MSAL checks the nonce, and the
   backend checks `aud` and, in place of `iss`, `tid`, as in the table. Failures
   are logged with Microsoft's error code or the exception's message, and
   without the code or any token.
5. From the ID token claims, which MSAL's result holds under `id_token_claims`,
   the backend takes `tid`, `oid`, `name`, and the email: the `email` claim, or
   `preferred_username` when `email` is missing. It creates the user with this
   `tid` and `oid`, or updates the name and email of the existing one, as
   described in <xref ref="cc-gZxlVpwMby"></xref>.
6. The backend creates a session (<xref ref="cc-5Go0ZwLp12"></xref>), sets its
   cookie, clears `te_signin`, and redirects with 302 to the stored `next`.

The backend creates a new MSAL client for each sign-in request, so the tokens
that MSAL caches in memory are discarded with it. The app stores no tokens and
makes no other requests to Microsoft after sign-in.

The sign-in error page shows a message for its `reason` and a "Try again"
button that opens `/api/auth/login`, with `?next=<next>` when the page's
address has `next`, so a student who retries returns to the run link:

| `reason`    | Message                                                                                                                                           |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| `cancelled` | Sign-in was cancelled.                                                                                                                            |
| `consent`   | This app is not approved for your account. If you asked an administrator to approve it, try again after they do; otherwise contact the organizer. |
| `tenant`    | Sign in with your university account.                                                                                                             |
| `expired`   | Sign-in took too long or was started in another browser. Try again.                                                                               |
| `failed`    | Sign-in failed. Try again.                                                                                                                        |

Any other or missing `reason` shows the `failed` message.

Because the authority names the tenant, Microsoft itself rejects accounts of
other organizations, except guests invited to the tenant, whose `tid` is the
tenant's. The `tid` check guards against a misconfigured authority.

<h3 id="cc-gZxlVpwMby">Users</h3>

Table `users`:

| Field             | Type           | Value                                                          |
| ----------------- | -------------- | -------------------------------------------------------------- |
| `id`              | integer        | Primary key.                                                   |
| `tenant_id`       | text, not null | The `tid` claim.                                               |
| `object_id`       | text, not null | The `oid` claim.                                               |
| `name`            | text, not null | The `name` claim; empty when the claim is missing.             |
| `email`           | text, nullable | The `email` claim, or `preferred_username` when it is missing. |
| `created_at`      | timestamp      | First sign-in.                                                 |
| `last_sign_in_at` | timestamp      | Latest sign-in.                                                |

The pair (`tenant_id`, `object_id`) is unique and identifies the user. A name
or an email can change, for example after a name change or a domain migration,
so they are updated at each sign-in and must not be used as keys.

A user is an organizer when their email equals one of the emails in
`TE_ORGANIZERS`, compared without case and without surrounding spaces. The
backend checks this on each request instead of storing it, so a change to
`TE_ORGANIZERS` takes effect when the backend restarts, without changes to the
database.

Organizer status and roster matching (<xref ref="cc-z2KeOOCT73"></xref>) rely on
the email. Microsoft
[advises](https://learn.microsoft.com/en-us/entra/identity-platform/claims-validation)
against authorizing by `email` or `preferred_username`, since they can change
and are not always verified. The app accepts this because it admits one tenant,
whose administrators assign the addresses, and binds a roster entry to the
user's `oid` on its first match.

<h3 id="cc-5Go0ZwLp12">Sessions</h3>

Table `sessions`:

| Field          | Type         | Value                                         |
| -------------- | ------------ | --------------------------------------------- |
| `id`           | integer      | Primary key.                                  |
| `token_hash`   | text, unique | SHA-256 of the session token, in hexadecimal. |
| `user_id`      | integer      | The user; references `users`.                 |
| `created_at`   | timestamp    | Sign-in time.                                 |
| `last_used_at` | timestamp    | Time of the latest request with this session. |

The session token is 32 random bytes from `secrets.token_urlsafe(32)`. The
cookie `te_session` holds the token with the attributes `HttpOnly`,
`SameSite=Lax`, and `Path=/`, plus `Secure` when `TE_BASE_URL` starts with
`https://`. The database stores only the token's hash, so a copy of the
database does not give access to sessions.

A session is valid for 12 hours after its last request and for at most 7 days
after sign-in. Each request with a valid session updates `last_used_at`. A
request with an expired session is handled as a request without a session, and
the backend deletes the expired session.

Table `signin_flows`:

| Field        | Type         | Value                                                         |
| ------------ | ------------ | ------------------------------------------------------------- |
| `id`         | integer      | Primary key.                                                  |
| `key_hash`   | text, unique | SHA-256 of the key in the `te_signin` cookie, in hexadecimal. |
| `flow`       | text         | MSAL's flow and `next`, as JSON.                              |
| `created_at` | timestamp    | Start of the sign-in.                                         |

A flow older than 10 minutes counts as missing. The callback deletes the flow
that it finds; `GET /api/auth/login` deletes flows older than 10 minutes.

`POST /api/auth/logout` deletes the session and clears the cookie. It does not
sign the user out of Microsoft, so the next sign-in may complete without a
password prompt.

<h3 id="cc-JKtongfP8Q">Access rules</h3>

| Caller             | Allowed                                                                                                                                                                       |
| ------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Not signed in      | `GET /api/auth/login`, `GET /api/auth/callback`, `POST /api/auth/logout`, and the frontend's files                                                                            |
| Any signed-in user | `GET /api/me`, `POST /api/auth/logout`, and the student endpoints of runs whose rosters list them (Student responses)                                                         |
| Organizer          | The above, plus the organizer endpoints (Creating evaluations, Starting an evaluation, closing and reopening runs in Student responses, Results report) for their own objects |

1. Without a valid session, every endpoint except the two sign-in endpoints
   and `POST /api/auth/logout` returns 401 `not_signed_in`. This check comes
   after the `Origin` check (<xref ref="cc-3W2d2yGsOg"></xref>) and before all
   others.
2. An organizer endpoint called by a user who is not an organizer returns 403
   `not_organizer`.
3. An organizer endpoint given an evaluation or a run created by another
   organizer returns 404 `not_found`, the same as for an object that does not
   exist, so ids do not reveal other organizers' data.
4. A student endpoint for a run requires the caller to match an entry of the
   run's roster (<xref ref="cc-z2KeOOCT73"></xref>); otherwise it returns 403
   `not_on_roster`. Since the student was given the link, this response may
   reveal that the run exists.
5. A student endpoint reads and changes only the caller's own response. No
   student endpoint returns another student's answers, including the ratings
   that teammates gave the caller.
6. The backend enforces every rule above. The frontend hides controls that the
   user cannot use, but hiding them does not protect anything.

<h3 id="cc-z2KeOOCT73">Matching roster entries to users</h3>

A roster lists students by userid; at KBTU, this is the university email, such
as `a_student@kbtu.kz` (Starting an evaluation defines the CSV file); a userid
that is not an email address matches no user. When a signed-in user calls a
student endpoint, the backend looks for the user's entry in the run's roster:

1. An entry already bound to this user is the user's entry.
2. Otherwise, an entry that is not bound to any user and whose userid equals
   the user's email, compared without case and without surrounding spaces, is
   the user's entry; the backend binds it to the user.
3. Otherwise, the user is not on the roster.

A bound entry stays with its user, even when the user's email later changes,
and cannot be claimed by another account with the same email. The student home
lists the runs that have an entry for the user by the same rules.

### API

* `GET /api/auth/login?next=<path>`: 302 to Microsoft's authorization URL; sets
  `te_signin`. `next` is optional.
* `GET /api/auth/callback`: 302 to the stored `next`, setting `te_session` and
  clearing `te_signin`, or 302 to `/signin-error?reason=<reason>`, with
  `&next=<next>` (percent-encoded) when the flow was found.
* `POST /api/auth/logout`: 204; clears `te_session`. It also returns 204
  without a valid session, so logging out twice is not an error.
* `GET /api/me`: 200 with the signed-in user, or 401 `not_signed_in`:

  ```json
  {
    "id": 7,
    "name": "A Student",
    "email": "a_student@kbtu.kz",
    "is_organizer": false
  }
  ```

  `email` is `null` when the user has none.

<h3 id="cc-GPXLWMjJDl">Test cases for sign-in and access control</h3>

The backend creates its MSAL client through a FastAPI dependency. The tests
replace it with a stub whose `initiate_auth_code_flow` records its arguments and
returns a fixed flow with the authorization URL `https://login.test/authorize`,
and whose `acquire_token_by_auth_code_flow` returns `{"id_token_claims":
<claims>}` or `{"error": ..., "error_description": ...}`, or raises an
exception, as the test sets. "Signing in as X" below means calling `GET
/api/auth/login` and then `GET /api/auth/callback` with the stub returning the
claims of X, with `aud` equal to `TE_CLIENT_ID`. Each test sets
`TE_BASE_URL=https://te.test`, `TE_TENANT_ID=T`, and placeholder values of
`TE_CLIENT_ID` and `TE_CLIENT_SECRET`, and sends its requests to
`https://te.test`, so that the test client sends `Secure` cookies back.

1. Without a session, `GET /api/me` returns 401 `not_signed_in`, and an
   organizer endpoint, such as the one that lists evaluations, returns 401, not
   403.
2. `GET /api/auth/login?next=/r/abc` returns 302 to
   `https://login.test/authorize` and sets an `HttpOnly` `te_signin` cookie; the
   stub received the redirect URI `https://te.test/api/auth/callback`, the scope
   `email`, `prompt=select_account`, and `response_mode=query`.
3. Signing in as `{tid: T, oid: O1, name: "A Student", email:
   "A_Student@kbtu.kz"}` with `next=/r/abc` redirects to `/r/abc`, sets
   `te_session` with `HttpOnly`, `SameSite=Lax`, and `Secure`, and clears
   `te_signin`. `GET /api/me` then returns that name and email and
   `"is_organizer": false`. Sending the same callback request again redirects
   to `/signin-error?reason=expired`.
4. `GET /api/auth/login` with each `next` value below (decoded), followed by a
   successful callback, redirects to the given path:

   | `next`                   | Redirect         |
   | ------------------------ | ---------------- |
   | `/r/abc?x=1&y=2`         | `/r/abc?x=1&y=2` |
   | `//evil.test/x`          | `/`              |
   | `https://evil.test/`     | `/`              |
   | `/\evil.test`            | `/`              |
   | `/`, a tab, `/evil.test` | `/`              |
   | Not given                | `/`              |

5. Signing in again as `tid` T and `oid` O1 with the email `a.student@kbtu.kz`
   keeps the same user `id` and updates the email. Signing in with only
   `preferred_username` stores it as the email.
6. After `GET /api/auth/login?next=/r/abc`, a callback whose claims have a `tid`
   other than T redirects to `/signin-error` with the query parameters
   `reason=tenant` and `next=/r/abc`, and creates no user and no session.
7. Callbacks redirect to `/signin-error` with these reasons:

   | Callback                                                                  | `reason`    |
   | ------------------------------------------------------------------------- | ----------- |
   | `error=access_denied`                                                     | `cancelled` |
   | `error=access_denied` and an `error_description` containing `AADSTS65004` | `consent`   |
   | `error=server_error`                                                      | `failed`    |
   | The stub returns `{"error": "invalid_grant"}`                             | `failed`    |
   | The stub raises `ValueError`                                              | `failed`    |
   | The stub returns claims whose `aud` differs from `TE_CLIENT_ID`           | `failed`    |
   | No `te_signin` cookie                                                     | `expired`   |
   | 11 minutes after `GET /api/auth/login`                                    | `expired`   |

8. With `TE_ORGANIZERS=" Teacher@kbtu.kz,x@kbtu.kz"`, a user with the email
   `teacher@kbtu.kz` gets `"is_organizer": true`. A user who is not an
   organizer gets 403 `not_organizer` from an organizer endpoint.
9. Organizer A requesting an evaluation created by organizer B gets 404
   `not_found`.
10. A session used 11 hours after its last request stays valid; one used 12
    hours and 1 minute after its last request gets 401, and its row is deleted.
    A session used every 11 hours gets 401 on its first request 7 days and 1
    minute after sign-in. The tests move the clock through a dependency instead
    of waiting.
11. `POST /api/auth/logout` returns 204 and clears the cookie; `GET /api/me`
    with the old token then returns 401. A second logout returns 204.
12. `POST /api/auth/logout` with `Origin: https://evil.test` returns 403
    `bad_origin`; with `Origin: https://te.test` or without `Origin`, it
    returns 204. An organizer `POST` endpoint called without a session and
    with `Origin: https://evil.test` returns 403 `bad_origin`, not 401.
13. A run's roster has an entry with the userid `" A_Student@kbtu.kz "`. A user
    with the email `a_student@kbtu.kz` gets that entry, which becomes bound to
    the user; after the user's email changes to `a.student@kbtu.kz`, the entry
    is still theirs. A second account (a different `oid`) with the email
    `a_student@kbtu.kz` gets 403 `not_on_roster`, as does a user with an email
    that is not on the roster.
14. Starting the backend without `TE_CLIENT_SECRET` prints a message naming
    `TE_CLIENT_SECRET` and exits with a nonzero code.
15. Manual test: with a real app registration and `TE_BASE_URL` set to
    `http://localhost:8000`, sign in with a KBTU Teams account and check that
    `GET /api/me` returns that account's name and email.

Creating evaluations
--------------------

*To be written by Aknur Seidazym.* This section covers:

* the organizer's flow chart for listing, creating, renaming, and deleting
  evaluations and for adding, editing, deleting, and reordering questions;
* the two question types; how question Markdown is rendered and sanitized
  before it is shown;
* the fields of `EVALUATION` and `QUESTION`;
* what happens to the runs of an evaluation when its questions change or the
  evaluation is deleted;
* the API contracts, the errors, and the test cases.

Starting an evaluation
----------------------

*To be written by Aknur Seidazym.* This section covers:

* the organizer's flow chart from choosing an evaluation and uploading a roster
  to the run's link;
* the roster CSV format, which should accept the output of the project group
  creation tool, and its validation: errors that reject the file, such as a
  duplicate userid, and warnings that do not, such as a team with one student;
* the fields of `RUN`, `TEAM`, and `ROSTER_ENTRY`;
* the run link's format and the organizer's run page, which shows who has
  responded;
* the API contracts, the errors, and the test cases.

Student responses
-----------------

*To be written by Madina Amangeldi.* This section covers:

* the student's flow chart from the run link to a submitted response, and the
  student home;
* the response form: text answers; for a rating question, a number for each
  teammate, the running total, the warning when the total is not 100, and the
  explanation required when the points are not equal;
* the allowed values (range and precision) and a team with one or two
  students;
* changing a submitted response, and closing and reopening a run;
* the fields of `RESPONSE`, `ANSWER`, and `RATING`;
* the API contracts, the errors, and the test cases.

Results report
--------------

*To be written by Aiym Takimbayeva.* This section covers:

* the organizer's flow chart for viewing a report;
* the report layout from the team evaluation example: a table of contents with
  a link to each team, tables of text answers, and for each rating question a
  grid of evaluators and evaluated teammates with averages and deltas;
* the formulas. The example normalizes ratings with an average, while its
  reference implementation, `team.py`, divides each rating by the total that
  the same evaluator gave and multiplies by 100; it computes the delta as
  (average / expected - 1) · 100 with expected = 100 / (n - 1);
* missing responses, an evaluator whose total is 0, and teams of one or two
  students; a summary table of averages and deltas across teams;
* a worked example, the API contracts, the errors, and the test cases.
