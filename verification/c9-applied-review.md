# C9 applied-question initial unverified draft review

**Superseded stage:** coordinator factual QA found incorrect keys after choice
reordering. The metrics and revision summary below are the initial worker report,
not accepted evidence for the repaired bank. See `c9-coordinator-review.md` and
`c9-revisions.json` for the canonical source freeze.

Draft scope: `web/src/data/questions-applications.json`, 45 items with nine each
for lessons 6–10. Each item has four distinct choices, a topic, difficulty, one
actual lesson section ID and source IDs from the current catalog. Correct keys
rotate 0, 1, 2, 3 and contain 12/11/11/11 answers respectively.

## Bounded checks

- `answerLengthMetrics`: 45 total; strictly longest key 14/45 (31.1%); strictly
  shortest key 9/45 (20.0%); longest including ties 15/45. Both strict fractions
  are under the requested 35% draft target and the 40% joint gate.
- A local schema/link/source check found exactly nine items per lesson, valid
  authored section IDs and catalog source IDs, four distinct choices per item,
  positive revisions, and no collisions with the 48 foundation IDs.
- `git diff --check` passes for the draft data.

## IDs and review limits

Eleven prior IDs are reused at revision 2: `brick-s223-distinction`,
`brick-haspoint`, `brick-haspart`, `graphic-point-binding`,
`graphic-derived-route`, `graphic-stale-value`, `fdd-topology`, `fdd-units`,
`fdd-missing-data`, `function-not-block`, and `cdl-signal-units`. The remaining
34 IDs are new at revision 1. Old process/internal-tooling and unsupported
behavior items were not carried forward.

The corrected FDD unit item requires valid offset conversion or an explicit
incompatibility outcome. The route item distinguishes a presentation edit from
graph topology. Brick items teach standards concepts while stating projection
omissions honestly. Questions describe standards and lesson concepts; they do
not assert that the pending complete Brick Point/container view, APAR rule
library, arbitrary multi-block runtime, or achievable closed-loop target is
available in the current application. Coordinator factual review and runtime
fact checks against the merged implementation remain pending. This is a draft
review, not joint-bank or C9 completion evidence.
