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
  starts them, closes and reopens runs, and views reports, only for the
  evaluations and runs that they created.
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

Every screen except the sign-in prompt and the sign-in error page shows the
signed-in user's name, or their email when the name is empty, and a "Sign out"
button. The button calls `POST /api/auth/logout` and then reloads the page, so
that the frontend shows the sign-in prompt.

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

The diagram shows the entities and their relationships; each section defines
the fields of the entities it owns. A section that needs another entity or a
different relationship updates the diagram and the table below it. A run keeps
a copy of its questions in `runs.questions_snapshot` (see
<xref ref="cc-4WpN6vKjQx"></xref>), and answers still refer to `QUESTION`.

```mermaid
erDiagram
    USER ||--o{ SESSION : "signs in with"
    USER ||--o{ EVALUATION : "creates"
    EVALUATION ||--o{ QUESTION : "contains"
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
  and `POST /api/auth/logout` answers 204 even without a valid session.
* A failed request returns a body of the form `{"error": {"code": "...",
  "message": "..."}}`, where `code` is a fixed `snake_case` string that the
  frontend can test and `message` is an English sentence that it can display. A
  validation error (422) adds a `fields` list, such as `[{"field":
  "questions.2.text", "message": "Enter the question text."}]`. FastAPI's
  default error responses must be replaced with this format: the 422 body, the
  404 for an unknown path, the 405 for a known path called with another method
  (which keeps its `Allow` header), and the plain-text 500. A body that is not
  valid JSON gets 400 `bad_request` instead of 422. An unknown path under
  `/api/` gets 404 `not_found` with any method, never `index.html` or 405, so
  the route that serves the frontend must not match paths under `/api/`.
* Codes used by more than one section:

  | Status | Code            | Meaning                                                                                |
  | ------ | --------------- | -------------------------------------------------------------------------------------- |
  | 400    | `bad_request`   | The body is not valid JSON.                                                            |
  | 401    | `not_signed_in` | No valid session.                                                                      |
  | 403    | `not_organizer` | An organizer endpoint was called by a user who is not an organizer.                    |
  | 403    | `not_on_roster` | A student endpoint was called by a user who is not on the run's roster.                |
  | 403    | `bad_origin`    | See the next item.                                                                     |
  | 404    | `not_found`     | The path or the object does not exist, or the object belongs to another organizer.     |
  | 405    | `bad_method`    | The path exists, but not with this method.                                             |
  | 413    | `too_large`     | An upload exceeds its limit.                                                           |
  | 422    | `invalid`       | A field is missing, has the wrong type, or breaks a rule of the section; see `fields`. |
  | 500    | `unexpected`    | An unexpected error. The message is generic and gives no details of the exception.     |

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
  local development, `http://localhost:8000/api/auth/callback`. During frontend
  development, Vite's dev server must forward paths starting with `/api/` to the
  backend unchanged: `server.proxy` in `vite.config.ts` has the entry `"/api":
  "http://localhost:8000"` and no `rewrite`. `TE_BASE_URL` is then the dev
  server's origin, such as `http://localhost:5173`, so that requests pass the
  `Origin` check and sign-in returns to the dev server. No second redirect URI
  is needed, because Entra ignores the port of a `localhost` redirect URI.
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
code. The same holds when `TE_BASE_URL` is not an origin in the form that
browsers send in the `Origin` header: `http://` or `https://`, a lowercase host,
and an optional port, with nothing after them, not even `/`. The port must not
be the scheme's default, 80 for `http://` or 443 for `https://`. The client
secret must not appear in logs or in any response.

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
    errpage(["Sign-in error page"])
    f1 -- No --> errpage
    f1 -- Yes --> p8{"Code returned?"}
    p8 -- No --> e1[/"Error from Microsoft"/]
    e1 --> errpage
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
   /api/me`. On a 401 from this or any later API request, it shows the sign-in
   prompt, whose "Sign in with Microsoft" button opens
   `/api/auth/login?next=<path>`, where `<path>` is the path and query of the
   current page, percent-encoded. A student who opens a run link while signed
   out therefore returns to that link after signing in.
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
   flow is used at most once. It then handles the following cases in order,
   redirecting to `/signin-error?reason=<reason>` in each failing case, with
   `&next=<next>` (percent-encoded) added when the flow was found:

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

   A sign-in started in another tab sets `te_signin` to its own flow, replacing
   the unfinished one. If the newer sign-in returns first, it succeeds, and the
   older one then gets `expired`. If the older one returns first, it deletes the
   newer flow and gets `failed` from the state check, and the newer one then
   gets `expired`.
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

| `reason`    | Message                                                                                                                                                        |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `cancelled` | Sign-in was cancelled.                                                                                                                                         |
| `consent`   | Try again and accept the app's permission request. If Microsoft says an administrator must approve the app, try again after they do, or contact the organizer. |
| `tenant`    | Sign in with your university account.                                                                                                                          |
| `expired`   | Sign-in took too long or was started in another tab or browser. Try again.                                                                                     |
| `failed`    | Sign-in failed. Try again.                                                                                                                                     |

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
the backend deletes the expired session. A browser may never send the cookie
again, for example after it is closed, so `GET /api/auth/login` also deletes
all expired sessions.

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
password prompt. On a shared computer, the next person can therefore choose the
previous user's account in Microsoft's account picker and sign in as that user.
The app accepts this, because signing out of Microsoft would end the user's
Microsoft session in the whole browser, not only in this app. To reduce the
risk, the sign-in prompt says: "On a shared computer, sign in from a private
window and close all private windows when you are done."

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
   `"is_organizer": false`. Sending the same callback request again, with the
   original `te_signin` cookie, redirects to `/signin-error?reason=expired`.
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
    minute after sign-in. `GET /api/auth/login` deletes the row of a session
    last used 12 hours and 1 minute before and keeps the row of one last used 11
    hours before. The tests move the clock through a dependency instead of
    waiting.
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
    `TE_CLIENT_SECRET` and exits with a nonzero code. Starting it with
    `TE_BASE_URL` set to `https://te.test/`, `https://te.test:443`, or
    `https://TE.test` likewise prints a message naming `TE_BASE_URL` and exits
    with a nonzero code.
15. Signed in as any user, `GET /api/nope` and `POST /api/nope` return 404
    `not_found` in the error format, not `index.html` or 405, and `POST /api/me`
    returns 405 `bad_method` with an `Allow` header.
16. Unlike the other tests, this test calls the dependency that creates the MSAL
    client directly. It replaces `ConfidentialClientApplication` with a fake
    class that records its arguments, because the real class contacts Microsoft
    when it is created. The fake receives the values of `TE_CLIENT_ID` and
    `TE_CLIENT_SECRET`, the authority `https://login.microsoftonline.com/T`, and
    `exclude_scopes=["offline_access"]`.
17. With `TE_BASE_URL=http://te.test` and requests sent to `http://te.test`,
    `GET /api/auth/login` sets `te_signin` without `Secure`, and signing in sets
    `te_session` without `Secure`.
18. Manual test: with a real app registration and `TE_BASE_URL` set to
    `http://localhost:8000`, sign in with a KBTU Teams account and check that
    `GET /api/me` returns that account's name and email.

Creating evaluations
--------------------

The organizer home at `/organizer` lists the organizer's evaluations in name
order. Each row has **Edit**, **Start**, and **Delete** controls and links to
the evaluation's runs, newest first. **New evaluation** opens the editor at
`/organizer/evaluations/new`; an existing evaluation opens at
`/organizer/evaluations/<evaluation_id>`. Evaluation names need only be unique
for the same organizer, compared without case and surrounding spaces.

### Organizer flow

```mermaid
flowchart TD
    a0(["Organizer opens /organizer"]) --> a1[/"List of evaluations and runs"/]
    a1 --> choice{"Action?"}
    choice -- "New" --> create["Enter an evaluation name"]
    create --> editor[["Edit its questions"]]
    choice -- "Rename" --> rename["Enter a new name"]
    rename --> validname{"Name valid and unused?"}
    validname -- No --> rename
    validname -- Yes --> a1
    choice -- "Delete" --> confirm{"Confirm deletion?"}
    confirm -- No --> a1
    confirm -- Yes --> remove["Remove it from the list"] --> a1
    choice -- "Edit questions" --> editor
    editor --> qaction{"Question action?"}
    qaction -- Add --> add["Choose type and enter Markdown"] --> editor
    qaction -- Edit --> edit["Change the Markdown or type"] --> editor
    qaction -- Delete --> del["Delete the question"] --> editor
    qaction -- Reorder --> move["Move the question up or down"] --> editor
    qaction -- Done --> a1
    choice -- Start --> start[["Start the evaluation"]]
```

Creating an evaluation requires a name and from 1 through 100 questions. The
editor keeps changes locally until **Save** is selected, then sends the complete
ordered question list in one request. This makes reordering atomic: another
request must not observe duplicate or missing positions. Leaving with unsaved
changes displays a confirmation.

### Questions and Markdown

A question has one of two types:

* `text` displays the question followed by a multiline free-text field.
* `rating` displays the question followed by one numeric field for every other
  member of the student's team. The response rules are defined under Student
  responses.

The question's `text` is CommonMark Markdown. The frontend renders it with a
Markdown library configured to disallow raw HTML, then sanitizes the generated
HTML with DOMPurify before inserting it into the DOM. Sanitization allows `p`,
`br`, `em`, `strong`, `del`, `blockquote`, `ul`, `ol`, `li`, `h1` through `h6`,
`hr`, `pre`, `code`, `table`, `thead`, `tbody`, `tr`, `th`, `td`, and `a`. Only
`href`, `title`, and the generated `rel` are allowed attributes. A fixed
DOMPurify URI policy rejects dangerous schemes after browser-compatible URL
normalization, including encoded and mixed-case forms. It allows `http`,
`https`, and `mailto` schemes and relative links. External links receive
`rel="noopener noreferrer"`. Both steps are required: the server stores and
returns the original Markdown, while every screen that displays it uses this
same rendering component and must not insert the Markdown itself as HTML.

### Evaluation and question data

Table `evaluations`:

| Field          | Type                | Value                              |
| -------------- | ------------------- | ---------------------------------- |
| `id`           | integer             | Primary key.                       |
| `organizer_id` | integer             | Creator; references `users`.       |
| `name`         | text, not null      | Trimmed name, length 1--120.       |
| `created_at`   | timestamp           | Creation time.                     |
| `updated_at`   | timestamp           | Latest change time.                |
| `version`      | integer             | Starts at 1; increments on change. |
| `deleted_at`   | timestamp, nullable | Soft-deletion time.                |

For rows whose `deleted_at` is `null`, (`organizer_id`, case-folded trimmed
`name`) is unique.

Table `questions`:

| Field           | Type                | Value                         |
| --------------- | ------------------- | ----------------------------- |
| `id`            | integer             | Primary key.                  |
| `evaluation_id` | integer             | References `evaluations`.     |
| `position`      | integer             | Zero-based active order.      |
| `type`          | text                | `text` or `rating`.           |
| `text`          | text                | Trimmed Markdown, max 10,000. |
| `deleted_at`    | timestamp, nullable | Soft-deletion time.           |

The pair (`evaluation_id`, `position`) is unique among active questions and
active positions are contiguous from zero. A saved edit updates questions that
retain their `id`, creates questions without an `id`, and soft-deletes omitted
questions.

`PUT` checks all submitted question ids and writes the complete edit in one
transaction. `questions.evaluation_id` uses `ON DELETE CASCADE`, although the
API soft-deletes evaluations. SQLite partial unique indexes enforce active
evaluation names and active question positions. A stored `normalized_name`
contains the trimmed, Unicode-case-folded name used by the first index.

### Changes after a run has started

Starting a run copies the active questions, in order, into the run's
`questions_snapshot` (<xref ref="cc-4WpN6vKjQx"></xref>). Thus editing,
reordering, or deleting questions affects only runs started later. Existing
response forms and reports keep exactly the text, type, and order with which
they started. Answers still reference the original question ids, so questions
used by a run are soft-deleted rather than physically removed.

Deleting an evaluation requires confirmation. It sets `deleted_at`, hides the
evaluation from the list, and prevents new runs, but does not delete or close
existing runs: their organizer pages, student links, responses, and reports
continue to work. The server always soft-deletes the evaluation and its active
questions, even when it has no runs. A new active evaluation may reuse its name.
No API restores a deleted evaluation in this version.

### API

All endpoints in this subsection are organizer endpoints and apply the access
rules in <xref ref="cc-JKtongfP8Q"></xref>.

* `GET /api/evaluations`: 200 with active evaluations owned by the caller. Each
  item contains `id`, `name`, `created_at`, `updated_at`, `version`,
  `question_count`, and `run_count`; results are ordered by name.
* `POST /api/evaluations`: accepts `{"name": "Evaluation 1", "questions":
  [{"type": "text", "text": "What was your **role**?"}]}` and returns 201 with
  the complete evaluation.
* `GET /api/evaluations/<evaluation_id>`: 200 with `id`, `name`, timestamps, and
  the active `questions`, ordered by `position`.
* `PUT /api/evaluations/<evaluation_id>`: accepts the complete name, ordered
  question list, and `version` returned by `GET`. Existing questions include
  their `id`; new questions omit it. Returns 200 with the saved evaluation and
  incremented version. A foreign, deleted, or repeated question id is invalid.
* `DELETE /api/evaluations/<evaluation_id>`: 204 after applying the deletion
  rules above. Repeating it returns 404 `not_found`.

For example, creation sends:

```json
{
  "name": "Evaluation 1",
  "questions": [
    {"type": "text", "text": "What was your **role**?"},
    {"type": "rating", "text": "Distribute 100 points."}
  ]
}
```

The 201 response, and the 200 response from `GET /api/evaluations/17`, is:

```json
{
  "id": 17,
  "name": "Evaluation 1",
  "created_at": "2026-12-01T09:30:00Z",
  "updated_at": "2026-12-01T09:30:00Z",
  "version": 1,
  "questions": [
    {
      "id": 41,
      "position": 0,
      "type": "text",
      "text": "What was your **role**?"
    },
    {
      "id": 42,
      "position": 1,
      "type": "rating",
      "text": "Distribute 100 points."
    }
  ]
}
```

A `PUT` sends the same shape without the evaluation id and timestamps, and with
the loaded `version`. It includes `id` in an existing question and omits it from
a new one:

```json
{
  "name": "Evaluation 1 revised",
  "version": 1,
  "questions": [
    {"id": 42, "type": "rating", "text": "Share 100 points."},
    {"type": "text", "text": "What should change?"}
  ]
}
```

Its 200 response uses the full object above with version 2, question 42 at
position 0, and the new question at position 1. The list response uses this
compact shape:

```json
[
  {
    "id": 17,
    "name": "Evaluation 1",
    "created_at": "2026-12-01T09:30:00Z",
    "updated_at": "2026-12-01T09:30:00Z",
    "version": 1,
    "question_count": 2,
    "run_count": 1
  }
]
```

Section-specific errors:

| Status | Code               | Meaning                                      |
| ------ | ------------------ | -------------------------------------------- |
| 409    | `name_in_use`      | This organizer already uses the active name. |
| 409    | `stale_evaluation` | The loaded version is no longer current.     |

All malformed names, question types, text, ids, question counts, and orders
return 422 `invalid`. A missing, deleted, or foreign evaluation returns 404
`not_found`.

<h3 id="cc-pA7rL2mQ9x">Test cases for creating evaluations</h3>

1. An organizer creates an evaluation with one text and one rating question; the
   response is 201, positions are 0 and 1, and the list reports two questions. A
   non-organizer receives 403 `not_organizer`.
2. Empty and 121-character names, an empty question list, empty and
   10,001-character question text, 101 questions, and a type other than `text`
   or `rating` each return 422 `invalid` with the corresponding field.
3. The same organizer cannot create `" Review "` after `"review"`; the second
   request returns 409 `name_in_use`. Another organizer may use that name and
   cannot see or modify the first organizer's evaluation.
4. A `PUT` changes the name, edits one question, deletes another, adds a third,
   and reorders them. A following `GET` returns precisely the submitted active
   questions with contiguous positions. Duplicate, foreign, or deleted ids
   return 422 and leave the evaluation unchanged.
5. Two editors load version 1. The first `PUT` returns version 2; the second
   returns 409 `stale_evaluation` and does not overwrite the first edit.
6. Render `<script>x()</script> **safe** [bad](jav%61script:alert(1))`. The
   script and link are absent, while the output contains
   `<strong>safe</strong>`.
7. Start a run, then edit, reorder, and delete its evaluation's questions. The
   old run returns its original snapshot; a new run receives the edited list.
8. Delete an evaluation with a run. It disappears from `GET /api/evaluations`,
   starting it returns 404, and the existing run page, student form, and report
   still work. Deleting it again returns 404.

Starting an evaluation
----------------------

The evaluation editor's **Start** control and each evaluation on the organizer
home open `/organizer/evaluations/<evaluation_id>/start`. Starting creates an
independent run; uploading the same roster twice therefore creates two runs.

### Start flow

```mermaid
flowchart TD
    s0(["Organizer selects Start"]) --> pick["Choose an evaluation"]
    pick --> upload[/"Choose a roster CSV file"/]
    upload --> check["Upload and validate the file"]
    check --> valid{"Errors?"}
    valid -- Yes --> errors[/"Show row and file errors"/] --> upload
    valid -- No --> warn{"Warnings?"}
    warn -- Yes --> preview["Show teams, students, and warnings"]
    warn -- No --> preview
    preview --> proceed{"Start this run?"}
    proceed -- No --> upload
    proceed -- Yes --> create["Create run from roster and questions"]
    create --> link@{ shape: doc, label: "Run link /r/&lt;public_id&gt;" }
    link --> page["Organizer run page shows response status"]
    page --> done(["End"])
```

Validation and creation are separate requests. Validation creates no database
rows and returns a normalized preview plus warnings. **Start this run** sends
the file again; the server repeats validation instead of trusting the preview,
then creates the whole run in one transaction. A warning must not block the
button.

### Roster CSV

The upload is an RFC 4180 CSV file encoded as UTF-8, optionally beginning with a
UTF-8 BOM. Its first record must be exactly these three columns, in this order,
after trimming spaces and comparing without case:

```text
User id,user name,team name
```

This canonical header, after that normalization, is both the header of the old
team-evaluation system and the CSV export contract of the project 7
group-creation tool. Quoting permits commas and newlines in a user or team name.
Blank physical lines are ignored. Every other record has exactly three fields:

| Column      | Rule                                        |
| ----------- | ------------------------------------------- |
| `User id`   | Required; max 320; case-insensitive.        |
| `user name` | Required; max 200; name shown in reports.   |
| `team name` | Required; max 200; exact text groups rows.  |

The original spelling of each value, after trimming surrounding whitespace, is
stored. Team names are compared case-sensitively, so `Team A` and `team a` are
distinct and the preview makes that visible. Userids are unique across the
entire run, not merely within a team.

The maximum `roster` part is 1 MiB and 10,000 data records. The file is rejected
and no run is created for any of these errors:

* bytes that are not valid UTF-8;
* a missing, extra, reordered, or unrecognized header or a record with other
  than three fields;
* no data records, a blank userid, user name, or team name, or a value over its
  length limit;
* the same normalized userid on two rows;
* a file over either limit or malformed CSV, including an unclosed quote.

Errors name a file-level field or a one-based CSV record, for example `{"field":
"roster.rows.4.user_id", "message": "This user id also appears on row 2."}`. The
validator reports all errors it can find safely in one response, up to 100;
after that it adds a message that more errors exist.

A valid file can also produce warnings. Warnings use the same field/message
shape, appear in the validation response, and do not reject creation:

* a team has one student, so a rating question has nobody to rate;
* a userid is not syntactically an email address and therefore cannot match a
  Microsoft account under <xref ref="cc-z2KeOOCT73"></xref>;
* two team names differ only by case or surrounding internal whitespace, which
  often indicates a typo.

### Run, team, and roster data

<h3 id="cc-4WpN6vKjQx">Runs and question snapshots</h3>

Table `runs`:

| Field                | Type                | Value                         |
| -------------------- | ------------------- | ----------------------------- |
| `id`                 | integer             | Primary key.                  |
| `public_id`          | text, unique        | Unpadded base64url, 128 bits. |
| `evaluation_id`      | integer             | References `evaluations`.     |
| `organizer_id`       | integer             | References `users`.           |
| `evaluation_name`    | text                | Name copied at start.         |
| `questions_snapshot` | JSON text           | Ordered question copies.      |
| `is_open`            | boolean             | `true` at start.              |
| `created_at`         | timestamp           | Start time.                   |
| `closed_at`          | timestamp, nullable | Latest close time.            |

Copying the evaluation name and questions makes a run a stable record even if
the source evaluation is renamed, edited, or deleted. A run always belongs to
the organizer who started it, which is also the evaluation's owner.

Table `teams`:

| Field      | Type    | Value                           |
| ---------- | ------- | ------------------------------- |
| `id`       | integer | Primary key.                    |
| `run_id`   | integer | Run; references `runs`.         |
| `name`     | text    | Trimmed team name from the CSV. |
| `position` | integer | Order of first appearance.      |

(`run_id`, `name`) and (`run_id`, `position`) are unique. Positions are
contiguous in order of each team's first CSV appearance.

Table `roster_entries`:

| Field      | Type              | Value                          |
| ---------- | ----------------- | ------------------------------ |
| `id`       | integer           | Primary key.                   |
| `team_id`  | integer           | References `teams`.            |
| `user_id`  | integer, nullable | Matched user id or `null`.      |
| `userid`   | text              | Trimmed CSV `User id`.         |
| `name`     | text              | Trimmed CSV `user name`.       |
| `position` | integer           | Zero-based team order.         |

The normalized userid is unique within the run. (`team_id`, `position`) is
unique and preserves roster order. `user_id` is assigned by the matching rules
in <xref ref="cc-z2KeOOCT73"></xref>.

### Links and organizer run page

The shareable link is `<TE_BASE_URL>/r/<public_id>`. The public id is an opaque,
unguessable identifier rather than the integer database id. Generation retries
after the extremely unlikely unique-index collision. Opening it shows the
student response form after sign-in; possession of the link does not bypass the
roster check.

The organizer page is `/organizer/runs/<run_id>`. It shows the copied evaluation
name, open or closed state, creation time, shareable link with a copy button,
and teams in CSV order. For each roster entry it shows the roster name, userid,
and **Responded** with the response's latest submission time or **Not
responded**. It shows totals (`responded / roster size`) and updates when the
organizer refreshes. It must not show answer contents; those belong on the
report page. A **View report** link opens `/organizer/runs/<run_id>/report`.
Report team and student names come from `teams.name` and `roster_entries.name`,
not from `users.name`. Close and reopen controls are specified under Student
responses. Reopening retains `closed_at` as the latest close time.

### API

All endpoints except the student run lookup are organizer endpoints.

* `POST /api/evaluations/<evaluation_id>/roster-validation`: a
  `multipart/form-data` request with one part named `roster`. A valid roster
  returns 200 with `teams` (each containing its normalized roster entries),
  `student_count`, and `warnings`. Invalid content returns 422 `invalid`, or 413
  `too_large`, and creates nothing.
* `POST /api/evaluations/<evaluation_id>/runs`: the same upload format. It
  repeats validation and returns 201 with `id`, `public_id`, `url`,
  `evaluation_name`, `is_open`, `created_at`, teams, and warnings.
* `GET /api/runs/<run_id>`: returns 200 with the organizer run-page data,
  including each roster entry's `responded_at`, or 404 `not_found`.
* `GET /api/runs/<run_id>/roster`: returns the same teams and response status;
  it exists separately so the page can refresh only the roster table.
* `GET /api/student/runs/<public_id>`: after applying roster matching, returns
  the run's copied name, questions, open state, the caller's team, and whether
  the caller has responded. It returns 403 `not_on_roster` for a signed-in user
  absent from the roster and 404 `not_found` for an unknown public id.

For example, validation of this upload:

```csv
User id,user name,team name
a@kbtu.kz,A Student,Blue
b@kbtu.kz,B Student,Blue
solo@kbtu.kz,Solo Student,Green
```

returns 200:

```json
{
  "student_count": 3,
  "teams": [
    {
      "name": "Blue",
      "members": [
        {"userid": "a@kbtu.kz", "name": "A Student"},
        {"userid": "b@kbtu.kz", "name": "B Student"}
      ]
    },
    {
      "name": "Green",
      "members": [
        {"userid": "solo@kbtu.kz", "name": "Solo Student"}
      ]
    }
  ],
  "warnings": [
    {
      "field": "roster.teams.Green",
      "message": "This team has only one student."
    }
  ]
}
```

Sending the same file to `POST /api/evaluations/17/runs` returns 201. The
response includes the same `teams` and `warnings` and these run fields:

```json
{
  "id": 23,
  "public_id": "6R0fKQx8b2YvN1pLm3TaZw",
  "url": "https://te.example.edu/r/6R0fKQx8b2YvN1pLm3TaZw",
  "evaluation_name": "Evaluation 1",
  "is_open": true,
  "created_at": "2026-12-01T10:00:00Z"
}
```

`GET /api/runs/23` returns the run fields, `responded_count`, `student_count`,
and teams whose members include response status:

```json
{
  "id": 23,
  "public_id": "6R0fKQx8b2YvN1pLm3TaZw",
  "url": "https://te.example.edu/r/6R0fKQx8b2YvN1pLm3TaZw",
  "evaluation_name": "Evaluation 1",
  "is_open": true,
  "created_at": "2026-12-01T10:00:00Z",
  "closed_at": null,
  "responded_count": 1,
  "student_count": 3,
  "teams": [
    {
      "id": 31,
      "name": "Blue",
      "members": [
        {
          "id": 51,
          "userid": "a@kbtu.kz",
          "name": "A Student",
          "responded_at": "2026-12-01T10:15:00Z"
        },
        {
          "id": 52,
          "userid": "b@kbtu.kz",
          "name": "B Student",
          "responded_at": null
        }
      ]
    },
    {
      "id": 32,
      "name": "Green",
      "members": [
        {
          "id": 53,
          "userid": "solo@kbtu.kz",
          "name": "Solo Student",
          "responded_at": null
        }
      ]
    }
  ]
}
```

The roster refresh returns `teams`, `responded_count`, and `student_count` from
that body. For rostered `a@kbtu.kz`, `GET
/api/student/runs/6R0fKQx8b2YvN1pLm3TaZw` returns:

```json
{
  "public_id": "6R0fKQx8b2YvN1pLm3TaZw",
  "evaluation_name": "Evaluation 1",
  "is_open": true,
  "has_responded": true,
  "team": {
    "name": "Blue",
    "members": [
      {"id": 51, "name": "A Student", "is_self": true},
      {"id": 52, "name": "B Student", "is_self": false}
    ]
  },
  "questions": [
    {"id": 41, "position": 0, "type": "text", "text": "Your role?"}
  ]
}
```

CSV content errors use 422 `invalid`; an upload over 1 MiB uses 413 `too_large`.
A missing, deleted, or foreign evaluation and a missing or foreign integer run
id use 404 `not_found`.

| Status | Code             | Meaning                              |
| ------ | ---------------- | ------------------------------------ |
| 401    | `not_signed_in`  | No valid session.                    |
| 403    | `not_organizer`  | Organizer endpoint used by student. |
| 403    | `not_on_roster`  | Caller is absent from this roster.   |
| 404    | `not_found`      | Evaluation or run is unavailable.   |
| 413    | `too_large`      | Roster part exceeds 1 MiB.           |
| 422    | `invalid`        | CSV content is invalid.              |

For duplicate normalized userids on CSV records 2 and 4, the response is:

```json
{
  "error": {
    "code": "invalid",
    "message": "The roster contains invalid rows.",
    "fields": [
      {
        "field": "roster.rows.4.user_id",
        "message": "This user id also appears on row 2."
      }
    ]
  }
}
```

<h3 id="cc-V8tN3bR6sK">Test cases for starting an evaluation</h3>

1. Upload a UTF-8 CSV with the exact old-system header, quoted commas, and two
   teams. Validation returns the normalized preview without creating a run;
   creation returns 201, an open run, the same teams in order, and a
   22-character base64url public id.
2. A project 7 export is accepted without editing. A UTF-8 BOM and blank
   physical lines are accepted.
3. Invalid UTF-8, the wrong or reordered header, an extra column, malformed
   quoting, no records, a blank value, 10,001 records, and a file over 1 MiB are
   rejected. Content failures use 422 `invalid`; size uses 413 `too_large`.
   None creates any run, team, or roster-entry row.
4. Userids `Student@kbtu.kz` and `student@kbtu.kz` in one file produce a
   duplicate-userid field error naming both rows. The same normalized userid
   cannot appear in two different teams.
5. A one-person team, a non-email userid, and team names `Team A` and `team a`
   produce warnings but still allow creation. The two spellings create two
   teams.
6. Delete the evaluation after a successful validation but before creation;
   creation returns 404 `not_found` and creates no partial rows.
7. Edit an evaluation after validation but before creation. The created run
   snapshots the questions present at creation, not at validation. Later edits
   do not change its `GET /api/student/runs/<public_id>` response.
8. The organizer page reports `0 / n`, then shows the submitting student's
   latest submission time after a response. It contains no answers and links
   to `/organizer/runs/<run_id>/report`. A different organizer receives 404
   `not_found`.
9. A signed-out visitor to the public link receives 401 and returns to that link
   after sign-in. A rostered student receives the copied questions; a signed-in
   user absent from the roster receives 403 `not_on_roster`; a random public id
   receives 404.
10. Two creations from the same evaluation and CSV produce distinct public ids
    and independent runs.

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

The report shows an organizer the responses of one run, grouped by team: the
text answers and, for each rating question, the points that teammates gave
each other, normalized, averaged, and compared with an equal share. The report
is computed from the stored responses each time it is requested and has no
table of its own.

### Report flow

```mermaid
flowchart TD
    v0(["Organizer clicks View report on the run page"]) --> v1
    v1["Frontend requests GET /api/runs/&lt;run_id&gt;/report"]
    v1 --> v2{"Signed in?"}
    v2 -- No --> v3[["Sign in"]] --> v1
    v2 -- Yes --> v4{"Organizer who created this run?"}
    v4 -- No --> v5(["Page: not found or not allowed"])
    v4 -- Yes --> v6["Compute the report from the responses"]
    v6 --> v7{"Run open?"}
    v7 -- Yes --> v8["Add the note: the run is open and the report may change"]
    rep@{ shape: doc, label: "Report: contents, one part per team, summary" }
    v8 --> rep
    v7 -- No --> rep
    rep --> v9(["End"])
```

The report's path is `/organizer/runs/<run_id>/report`, the target of the
run page's View report link (Starting an evaluation). An organizer may open the
report of an open run; it then shows only the responses submitted so far.

### Report layout

The report has three parts, in this order:

1. **Contents**: a list of the run's teams in roster order (`teams.position`),
   each a link to its part of the report, followed by a link to the summary.
   Since a team name may contain any character, the anchors are `#team-<i>`,
   where `<i>` is the team's zero-based index in the API's `teams` array, and
   `#summary`. When the run is open, the contents is preceded by the note
   "This run is open. The report shows the responses submitted so far."
2. **One part per team**, headed by the team name. Members are listed in roster
   order (`roster_entries.position`) by their roster names. For each question
   of the run's `questions_snapshot`, in order, the question's text is shown,
   rendered as in Creating evaluations, followed by:
   * a *text* question gives a table of two columns, member and answer. A
     member who has not responded shows "No response"; a member who responded
     with an empty answer shows an empty cell.
   * a *rating* question gives a grid. Each row is a member being rated; each
     column is a member who rated. A cell shows the normalized points that the
     column's member gave the row's member. The grid ends with two more
     columns, Average and Delta. The diagonal (a member rating themselves) is
     empty. Below the grid, a table lists each member's explanation of their
     points, if their answer has one (Student responses).
3. **Summary**: one row for each student of the run, in roster order, with
   their team and, for each rating question, their average and delta. The
   organizer reads it to find students far from an equal share, for example a
   delta below -30%.

Text answers and explanations are shown as plain text, not as Markdown, so a
student cannot change the report's layout.

The example in `team_evaluation.md` describes the grid twice and differently:
once with rows as evaluators, once with each row showing the ratings *for* a
teammate. This report follows the reference implementation,
[`team.py`](https://github.com/bjones1/BookServer/blob/lp/bookserver/internal/team.py):
rows are the rated members and columns are the raters. The Average and Delta
columns then belong to the row's member, who is the person the organizer is
asking about.

<h3 id="cc-1hxLD0wqZT">Formulas</h3>

For one rating question and one team, let *n* be the number of students on the
team's roster, whether or not they responded. Rating values are numbers of 0 or
more (Student responses defines their range).

A member's answer to a rating question is in one of four states:

* **no response**: the member has not submitted a response. The member's
  column is empty, marked "No response".
* **no ratings**: the member submitted a response but left every teammate's
  value blank. The column is empty, marked "No ratings".
* **total zero**: at least one value was entered and all entered values are 0.
  The column is empty, marked "Total 0".
* **rated**: at least one entered value is above 0. A blank value counts as 0.

Unlike `team.py`, which leaves a blank out of the total and shows it as "No
data", this report counts a blank as 0 in a rated answer, so that every
non-empty column sums to 100.

The report relies on these rules of Student responses: blank values are stored
as blank, not as 0; values may have up to two decimal places; a total of 0 is
accepted; and a rating answer may carry an explanation. Ratings are stored as
exact decimals (for example, as text or as integer hundredths), not as
floating point. The report reads a value stored as text with
`Fraction(value)` and one stored as integer hundredths with
`Fraction(value, 100)`.

1. **Normalization.** For each member *e* whose answer is rated, let *T* be
   the sum of the points that *e* gave. Each value *p* becomes
   *p* / *T* · 100, so *e*'s normalized points sum to 100, even when *e* gave
   110 or 90.
2. **Average.** For each member *s*, the average is the mean of the normalized
   points that *s* received, over the columns that are not empty. If every
   column of *s*'s row is empty, the average is shown as "No data".
3. **Delta.** The expected share is *E* = 100 / (*n* - 1), the points that *s*
   would receive if the team worked equally. The delta is
   (average / *E* - 1) · 100, in percent. A delta of +20% means that *s*
   received 20% more than an equal share; -30% means 30% less. If the average
   is "No data", so is the delta. The delta is computed from the unrounded
   average.

The example in `team_evaluation.md` writes normalization as
(1/*n*) · Σ rating. That is one number per evaluator, the mean of all their
points, not a share for each teammate, so it cannot fill the grid and does not
make each evaluator's points sum to 100. This specification uses the formula
of `team.py` above, which scales each value by the evaluator's own total.

The backend computes with exact fractions, such as Python's
`fractions.Fraction`, not with floating point, and rounds only what it returns,
to one decimal place, with halves rounded away from zero: 0.25 becomes 0.3 and
-0.25 becomes -0.3. Python's built-in `round()` must not be used, since it
rounds 0.25 to 0.2. The backend rounds the `Fraction` *x* itself, with no
intermediate `Decimal` or float: q = floor(|*x*| · 10 + 1/2), and the result is
sign(*x*) · q / 10. A value that rounds to zero is therefore returned as `0.0`,
never `-0.0`. A delta is shown with its sign, such as "+0.9%" or "-29.1%"; zero
is shown as "0.0%".

### Special cases

* **A member whose answer is no response, no ratings, or total zero** does not
  count in the averages, but their own row is still filled from the other
  members.
* **A team of one** has no one to rate. Its rating questions show "Team of
  one: no ratings" instead of a grid, and the summary shows "No data", so the
  report never divides by *n* - 1 = 0.
* **A team of two**: each member rates only the other, so every non-empty cell
  is 100 and every delta that has data is 0%; the grid carries no information.
  The report still shows the grid, with the note "Team of two: ratings are
  always 100".

### Worked example

A team of four, A, B, C, and D, answers one rating question. *E* = 100 / 3 =
33.3.

* A gives B 40, C 40, D 20 (total 100).
* B gives A 50, C 30, D 30 (total 110), normalized to 45.5, 27.3, 27.3.
* C does not respond.
* D gives everyone 0 (total 0), so D's column is empty.

| Rated ↓ / Rater → | A    | B    | C           | D       | Average | Delta  |
| ----------------- | ---- | ---- | ----------- | ------- | ------- | ------ |
| A                 |      | 45.5 | No response | Total 0 | 45.5    | +36.4% |
| B                 | 40.0 |      | No response | Total 0 | 40.0    | +20.0% |
| C                 | 40.0 | 27.3 |             | Total 0 | 33.6    | +0.9%  |
| D                 | 20.0 | 27.3 | No response |         | 23.6    | -29.1% |

B's 30 points for C normalize to exactly 300/11 ≈ 27.27. C's average is
(40 + 300/11) / 2 = 370/11 ≈ 33.64, and C's delta is
((370/11) / (100/3) - 1) · 100 = 10/11 ≈ +0.9%. D gave everyone 0, but D's own
row is still filled by A and B.

### API

* `GET /api/runs/<run_id>/report`: 200 with the report, for the organizer who
  created the run. Errors: 401 `not_signed_in`, 403 `not_organizer`, and 404
  `not_found` for a run that does not exist or that another organizer created
  (see <xref ref="cc-JKtongfP8Q"></xref>). The endpoint has no codes of its
  own.

  Numbers are rounded as above. `null` marks an empty cell, and `reason` says
  why: `"self"`, `"no_response"`, `"no_ratings"`, or `"total_zero"`. On the
  diagonal, `"self"` takes precedence. `rater_id` is the `roster_entry_id` of
  the column's member. `has_responded` is `true` for a member who submitted a
  response. A text answer is `null` for a member who has not responded and
  `""` for an empty answer.

  For the worked example above, the endpoint returns the following, with the
  rows of B and D left out here. `questions` and `members` are in order. The
  keys of `text_answers` and `grids` are question ids, written as strings
  because JSON keys are strings. A and B gave unequal points, so each wrote an
  explanation:

  ```json
  {
    "run_id": 12,
    "evaluation_name": "Project 2 peer review",
    "is_open": false,
    "closed_at": "2026-12-01T09:30:00Z",
    "questions": [
      {"id": 3, "type": "text", "text": "Describe your role."},
      {"id": 4, "type": "rating", "text": "Distribute 100 points."}
    ],
    "teams": [
      {
        "name": "Team evaluation 1",
        "members": [
          {"roster_entry_id": 41, "name": "A", "has_responded": true},
          {"roster_entry_id": 42, "name": "B", "has_responded": true},
          {"roster_entry_id": 43, "name": "C", "has_responded": false},
          {"roster_entry_id": 44, "name": "D", "has_responded": true}
        ],
        "text_answers": {
          "3": [
            {"roster_entry_id": 41, "text": "Wrote the API section."},
            {"roster_entry_id": 42, "text": ""},
            {"roster_entry_id": 43, "text": null},
            {"roster_entry_id": 44, "text": "Drew the charts."}
          ]
        },
        "grids": {
          "4": {
            "note": null,
            "rows": [
              {
                "roster_entry_id": 41,
                "cells": [
                  {"rater_id": 41, "value": null, "reason": "self"},
                  {"rater_id": 42, "value": 45.5, "reason": null},
                  {"rater_id": 43, "value": null, "reason": "no_response"},
                  {"rater_id": 44, "value": null, "reason": "total_zero"}
                ],
                "average": 45.5,
                "delta": 36.4
              },
              {
                "roster_entry_id": 43,
                "cells": [
                  {"rater_id": 41, "value": 40.0, "reason": null},
                  {"rater_id": 42, "value": 27.3, "reason": null},
                  {"rater_id": 43, "value": null, "reason": "self"},
                  {"rater_id": 44, "value": null, "reason": "total_zero"}
                ],
                "average": 33.6,
                "delta": 0.9
              }
            ],
            "explanations": [
              {"roster_entry_id": 41, "text": "D joined late."},
              {"roster_entry_id": 42, "text": "A wrote the most."}
            ]
          }
        }
      }
    ]
  }
  ```

  `note` is `null`, `"team_of_one"`, or `"team_of_two"`. For a team of one,
  `rows` is `[]`. The summary is built by the frontend from `teams`, so it has
  no field of its own.

### Test cases for the results report

Each test signs in as the organizer who created the run unless it says
otherwise.

1. The worked example above returns the averages 45.5, 40.0, 33.6, and 23.6
   and the deltas 36.4, 20.0, 0.9, and -29.1. In every row, C's cell has the
   reason `no_response` and D's has `total_zero`, except on the diagonal,
   where the reason is `self`; C has `"has_responded": false`.
2. A team of four, W, X, Y, and Z, in which every member gives 33.3 to the
   first two teammates in roster order and 33.4 to the third: W receives 33.3,
   33.3, and 33.3 (average 33.3, delta -0.1); Z receives 33.4, 33.4, and 33.4
   (average 33.4, delta +0.2).
3. A team of one returns its grid with `"note": "team_of_one"` and `"rows":
   []`, and no error.
4. A team of two in which A gives B 70 and B gives A 30 returns 100.0 in both
   non-empty cells, deltas of 0.0, and `"note": "team_of_two"`. If B has not
   responded, A's average and delta are `null` and B's delta is 0.0.
5. A team in which nobody has responded returns `null` averages and deltas,
   every text answer is `null`, and the page shows "No response" for every
   member.
6. An evaluator who gives B 50 and leaves C and D blank gives B 100.0 and C
   and D 0.0 after normalization.
7. A text answer and an explanation each containing `<b>x</b>` are returned
   unchanged.
8. A report requested while the run is open returns `"is_open": true`; after
   one more response is submitted, a second request includes it.
9. A roster whose first row is in team "Beta" and second in team "Alpha"
   returns the teams in the order Beta, Alpha.
10. In a team of four, W gives X 33, Y 33, Z 34; X gives W 33, Y 33.5, Z 33.5; Y
    and Z do not respond. Y's average is exactly 33.25 and is returned as 33.3;
    Y's delta is exactly -0.25 and is returned as -0.3.
11. In a team of four in which only W responds, giving X 33.34, Y 33.32, and
    Z 33.34, Y's delta is -0.04 and is returned as `0.0` and shown as "0.0%".
12. A member who responded with every rating value blank has
    `"has_responded": true`, the reason `no_ratings` in their column, and
    their text answers in the text tables. A member who entered 0 for every
    teammate has the reason `total_zero`.
13. A run with two rating questions returns a grid for each, and the summary
    shows an average and a delta for each question.
14. Without a session, the endpoint returns 401 `not_signed_in`; as a student,
    403 `not_organizer`; as another organizer, or for run id 9999, 404
    `not_found`.

Frontend tests (Vitest and React Testing Library) render the report page from
a fixed API response:

15. The worked example's response shows "+36.4%", "+20.0%", "+0.9%", and
    "-29.1%", the labels "No response" and "Total 0" in the right cells, and a
    summary with one row for each of A, B, C, and D.
16. A text answer `<b>x</b>` is shown as the characters `<b>x</b>`, and the
    page contains no `b` element.
17. A delta of `0.0` is shown as "0.0%"; a `null` average is shown as "No
    data"; a grid with `"note": "team_of_one"` shows "Team of one: no
    ratings".
18. A response with `"is_open": true` shows the open-run note; one with
    `false` does not.
19. Manual test: open the report of a run with three teams in a browser; check
    that each contents link jumps to its team and that the summary lists every
    student of the roster.
