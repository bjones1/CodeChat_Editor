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

(To be added.)

#### Build and run test

(To be added.)

#### Specification review rounds

(To be added.)

#### Last specification review

(To be added.)

### Zhassulan Kainazarov

GitHub userid: Zhassulan1

#### Contributions

Wrote the Overview (architecture, user flow, data model overview, and API
conventions) and the Sign-in and access control section of the specification,
and set up the section ownership and this file.

#### Build and run test

(To be added.)

#### Specification review rounds

(To be added.)

#### Last specification review

(To be added.)

### Aiym Takimbayeva

GitHub userid: Aiym-Takimbayeva

#### Contributions

(To be added.)

#### Build and run test

(To be added.)

#### Specification review rounds

(To be added.)

#### Last specification review

(To be added.)
