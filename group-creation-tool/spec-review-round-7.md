Specification review – round 7
==============================

Same prompt and model as round 6. Strikethrough marks findings we judged
incorrect or irrelevant.

1. **LOW**: No test covers storage behavior. *Fixed: test 7 checks that a
   second submission fully replaces the first and that a later submission
   leaves a formed result unchanged.*
2. ~~**LOW**: Add a `formed_at` column so the organizer knows how old a result
   is.~~ Rejected: a new feature, not needed by anything in the spec.

1 finding applied, 1 rejected. Only trivial findings remain, so the review
stopped here.
