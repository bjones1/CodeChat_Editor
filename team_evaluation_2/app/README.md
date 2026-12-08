Team evaluation app
===================

A peer-evaluation web app: an organizer starts a run of an evaluation from a
roster CSV, students rate their teammates, and the organizer reads a report.
The requirements are in [the specification](../spec.md); the plan and the
technical decisions are in [the implementation plan](../implementation-plan.md).

Status: project skeleton and data model (spec section 7). Sign-in is a
temporary development login.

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

Open <http://127.0.0.1:8000/>. With the settings from `.env.example`, it
redirects to `/dev-login`, where you can sign in as any user ID. The database
file (`team_eval.db`) and its tables are created on first start.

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
  `current_user.py` (`get_current_user`, sign-out), `dev_login.py`
  (temporary sign-in), `routes/` (pages, one module per spec area),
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
