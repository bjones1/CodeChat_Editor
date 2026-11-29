Project 2 submission
====================

Team name: Project group creation tool

The specification consists of the file [spec.md](spec.md).

Draft submission
----------------

### Baltabayev Timur

GitHub userid: timikxd

#### Contributions

Set up the fork and branch, wrote the specification draft (sign-in, surveys,
scoring and the grouping algorithm), applied the round 4 and 5 fixes from the pull
request review, added the Storage section after the instructor's feedback,
and assembled this submission.

#### Build and run test

This draft contains only the specification of a new app (`group-creation-tool/`); there is no code to build or run yet. The build test applies once the implementation exists.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 10       | Defined satisfaction for a group of one; settings stay editable after closing; project step maximizes only `w · P`; CSV name collisions rejected and extra groups numbered deterministically; organizer sees who has submitted (2 findings rejected) |
| 2     | 3        | Project assignment replaced only when it improves the result, so the search cannot cycle (2 findings rejected) |
| 3     | 2        | No changes: both findings trivial and rejected |
| 4     | 4        | CodeRabbit findings on the PR, verified with Claude: comparisons round to 9 decimals so "better" is a strict order and the search terminates; bound accounts matched before userids; scoring described as a shared −1…1 scale; step 2's tie-break limitation stated |
| 5     | 1        | Trivial wording fix: rounding is described as removing almost all floating-point noise, not all of it; strict order and termination unchanged |
| 6     | 4        | Added a Storage section after the instructor's feedback (SQLite tables, keys, transactions); `assignment` stores satisfaction and not-preferred counts so a formed result stays consistent; `name` refreshed at each sign-in (2 findings rejected) |
| 7     | 2        | Added a storage test (resubmission replaces data, formed result unchanged); 1 finding rejected |

#### Last specification review

Prompting Claude Opus 5.5, high effort, with `Review the new Storage section of group-creation-tool/spec.md against the rest of the spec. Report data the spec uses but does not store, stored data nothing uses, and contradictions. Keep it short.` produced the following output (round 7, full text in [spec-review-round-7.md](spec-review-round-7.md)); strikethrough indicates LLM output that we deemed incorrect or irrelevant.

1. **LOW**: No test covers storage behavior. Fixed: test 7 checks that a second submission fully replaces the first and that a later submission leaves a formed result unchanged.
2. ~~**LOW**: Add a `formed_at` column so the organizer knows how old a result is.~~ A new feature, not needed by anything in the spec.

Only trivial findings remain, so the review stopped here.

### Kurmanbek Beksultan

GitHub userid: Bexultan-KBTU

#### Contributions

Ran the first specification review round and recorded its findings, including
the group-of-one and settings-after-closing fixes.

#### Build and run test

This draft contains only the specification of a new app (`group-creation-tool/`); there is no code to build or run yet. The build test applies once the implementation exists.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 10       | Defined satisfaction for a group of one; settings stay editable after closing; project step maximizes only `w · P`; CSV name collisions rejected and extra groups numbered deterministically; organizer sees who has submitted (2 findings rejected) |
| 2     | 3        | Project assignment replaced only when it improves the result, so the search cannot cycle (2 findings rejected) |
| 3     | 2        | No changes: both findings trivial and rejected |
| 4     | 4        | CodeRabbit findings on the PR, verified with Claude: comparisons round to 9 decimals so "better" is a strict order and the search terminates; bound accounts matched before userids; scoring described as a shared −1…1 scale; step 2's tie-break limitation stated |
| 5     | 1        | Trivial wording fix: rounding is described as removing almost all floating-point noise, not all of it; strict order and termination unchanged |
| 6     | 4        | Added a Storage section after the instructor's feedback (SQLite tables, keys, transactions); `assignment` stores satisfaction and not-preferred counts so a formed result stays consistent; `name` refreshed at each sign-in (2 findings rejected) |
| 7     | 2        | Added a storage test (resubmission replaces data, formed result unchanged); 1 finding rejected |

#### Last specification review

Prompting Claude Opus 5.5, high effort, with `Review the new Storage section of group-creation-tool/spec.md against the rest of the spec. Report data the spec uses but does not store, stored data nothing uses, and contradictions. Keep it short.` produced the following output (round 7, full text in [spec-review-round-7.md](spec-review-round-7.md)); strikethrough indicates LLM output that we deemed incorrect or irrelevant.

1. **LOW**: No test covers storage behavior. Fixed: test 7 checks that a second submission fully replaces the first and that a later submission leaves a formed result unchanged.
2. ~~**LOW**: Add a `formed_at` column so the organizer knows how old a result is.~~ A new feature, not needed by anything in the spec.

Only trivial findings remain, so the review stopped here.

### Sagynbayev Alisher

GitHub userid: a-sagynbayev

#### Contributions

Ran the second and third specification review rounds and recorded their
findings, including the fix that keeps the search from cycling.

#### Build and run test

This draft contains only the specification of a new app (`group-creation-tool/`); there is no code to build or run yet. The build test applies once the implementation exists.

#### Specification review rounds

| Round | Findings | Main changes made |
| ----- | -------- | ----------------- |
| 1     | 10       | Defined satisfaction for a group of one; settings stay editable after closing; project step maximizes only `w · P`; CSV name collisions rejected and extra groups numbered deterministically; organizer sees who has submitted (2 findings rejected) |
| 2     | 3        | Project assignment replaced only when it improves the result, so the search cannot cycle (2 findings rejected) |
| 3     | 2        | No changes: both findings trivial and rejected |
| 4     | 4        | CodeRabbit findings on the PR, verified with Claude: comparisons round to 9 decimals so "better" is a strict order and the search terminates; bound accounts matched before userids; scoring described as a shared −1…1 scale; step 2's tie-break limitation stated |
| 5     | 1        | Trivial wording fix: rounding is described as removing almost all floating-point noise, not all of it; strict order and termination unchanged |
| 6     | 4        | Added a Storage section after the instructor's feedback (SQLite tables, keys, transactions); `assignment` stores satisfaction and not-preferred counts so a formed result stays consistent; `name` refreshed at each sign-in (2 findings rejected) |
| 7     | 2        | Added a storage test (resubmission replaces data, formed result unchanged); 1 finding rejected |

#### Last specification review

Prompting Claude Opus 5.5, high effort, with `Review the new Storage section of group-creation-tool/spec.md against the rest of the spec. Report data the spec uses but does not store, stored data nothing uses, and contradictions. Keep it short.` produced the following output (round 7, full text in [spec-review-round-7.md](spec-review-round-7.md)); strikethrough indicates LLM output that we deemed incorrect or irrelevant.

1. **LOW**: No test covers storage behavior. Fixed: test 7 checks that a second submission fully replaces the first and that a later submission leaves a formed result unchanged.
2. ~~**LOW**: Add a `formed_at` column so the organizer knows how old a result is.~~ A new feature, not needed by anything in the spec.

Only trivial findings remain, so the review stopped here.

