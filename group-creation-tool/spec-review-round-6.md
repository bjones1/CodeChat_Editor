Specification review – round 6
==============================

After the instructor's in-class feedback that the spec lacked technical detail
on what is stored in the database and how, a Storage section was added (tables,
keys, and the transactions that write them). Prompting Claude Opus 5.5, high
effort, with `Review the new Storage section of group-creation-tool/spec.md
against the rest of the spec. Report data the spec uses but does not store,
stored data nothing uses, and contradictions. Keep it short.` produced the
following findings. Strikethrough marks findings we judged incorrect or
irrelevant.

1. **MEDIUM**: The result view shows each student's satisfaction and number of
   not-preferred items received, but `assignment` stored neither; recomputing
   them from current preferences would disagree with the CSV once a student
   resubmits. *Fixed: `assignment` stores both, computed when groups are
   formed, and later submissions leave a formed result unchanged.*
2. **LOW**: `student.name` was "null until the first sign-in" without saying
   whether it changes afterwards, although the display name can change.
   *Fixed: refreshed from the ID token at every sign-in.*
3. ~~**LOW**: Specify the token length (for example
   `secrets.token_urlsafe(32)`).~~ Rejected: "random, unguessable" states the
   requirement; the length is an implementation detail.
4. ~~**LOW**: SQLite serializes writes, so use PostgreSQL for concurrent
   submissions.~~ Rejected: a class submits a few hundred small transactions;
   SQLite handles this easily.

2 findings applied, 2 rejected.
