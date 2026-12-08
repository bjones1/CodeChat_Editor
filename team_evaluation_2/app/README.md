Team evaluation app
===================

A peer-evaluation web app: an organizer starts a run of an evaluation from a
roster CSV, students rate their teammates, and the organizer reads a report.
The requirements are in [the specification](../spec.md); each member's work
and validation are recorded in [the submission](../submission.md).

Implemented: the data model, Microsoft sign-in and access checks, and the
student form with atomic response replacement (spec sections 2–3, 6 and 7).
Organizer editing/CSV workflows and report pages are separate team work.

Setup
-----

Requires [uv](https://docs.astral.sh/uv/), which installs Python 3.12 if
needed. From this directory:

```sh
uv sync                 # create .venv with the app and the dev tools
cp .env.example .env    # then set TEAM_EVAL_SESSION_SECRET
```

Run
---

```sh
uv run uvicorn team_eval.main:create_app --factory --reload
```

For local development, explicitly set `TEAM_EVAL_DEV_LOGIN=true` and
`TEAM_EVAL_SIGN_IN_PATH=/dev-login` in `.env`, using a separate test database.
Then open <http://127.0.0.1:8000/>. Development login creates only development
identities and refuses to impersonate an existing Microsoft identity. The
database file (`team_eval.db`) and its tables are created on first start.

Student links use `/evaluate/{run.token}`. A run needs its copied questions
and roster before students can answer; the tests create these fixtures.
Students see only their own team and saved answers. An invalid submission
preserves the previous response; non-100 totals require a second explicit
confirmation, and closed runs are read-only.

### Microsoft sign-in

The default configuration uses Microsoft sign-in with Secure cookies over
HTTPS. Register a single-tenant Microsoft Entra **Web** app and set all four
`TEAM_EVAL_MS_*` values in `.env`. Register the exact
`https://your-host/auth/callback` URL in Entra and use it as
`TEAM_EVAL_MS_REDIRECT_URI`. Keep development login disabled in a deployment.
TLS may terminate at the hosting reverse proxy.

`/auth/login` performs authorization-code sign-in with PKCE. Authlib verifies
the signed ID token, issuer, audience, state, nonce and expiry; the app also
checks the tenant and immutable identity binding. Missing configuration
shows an actionable error and never enables a fallback identity. No OAuth
tokens are retained in the signed-in session.

Tests exercise signed local OIDC responses, including rejected signatures
and claims. A live university-account sign-in still requires a valid Entra
registration and has not been verified in this development environment.

Settings are listed in [`.env.example`](.env.example). They can also be given
as environment variables; these take precedence over `.env`.

Development
-----------

```sh
uv run pytest           # all tests
uv run ruff format .    # format
uv run ruff check .     # lint
```

Code layout and conventions:

* `src/team_eval/`: `main.py` (app factory), `config.py` (settings), `db.py`
  (engine, sessions, `atomic`), `models.py` (all entities),
  `auth.py` (Microsoft OIDC), `current_user.py` (sessions, permissions, CSRF),
  `dev_login.py` (explicit test sign-in), `student_validation.py` (whole-form
  validation), `markdown.py` (sanitized prompt rendering),
  `routes/` (pages, one module per spec area),
  `templates/` (Jinja2, all extending `base.html`).
* Pages that need a signed-in user depend on
  `current_user.get_current_user`; when nobody is signed in it redirects to
  the `TEAM_EVAL_SIGN_IN_PATH` setting. A sign-in method calls
  `current_user.remember_person` once it has identified the Person.
* Every write goes through `with atomic(session):`; read the data the
  operation depends on inside the block.
* Times are timezone-aware UTC; rating points are `Decimal`.
* Comments follow the literate style of the repository's `AGENTS.md`,
  written with `#`. Code that implements a spec requirement is labelled with
  `# <fragment id="cc-XXXXXXXXXX"></fragment>` at the end of the comment
  before it, and the fragments are gathered in `spec.md` under
  `<h3 id="…" data-gather="…">Implementation of (section)</h3>` at the end
  of that section. Generate ids as `cc-` plus 10 random letters or digits,
  and grep the repository to make sure each is unique.
