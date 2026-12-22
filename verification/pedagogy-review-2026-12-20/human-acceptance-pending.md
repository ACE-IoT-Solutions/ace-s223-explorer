# Human acceptance still required

No novice comprehension session or independent practitioner lab walkthrough is
recorded. Automated browser runs are software evidence and must not be relabeled
as either session. Preserve the dated automated captures in this directory.

Use the current preview at `http://127.0.0.1:4191/`. Record the date, exact module
identity from the current receipt, lesson/lab IDs, observed behavior and findings.
Keep participant identities and raw participant data out of public evidence;
publish only a reviewed, anonymized finding summary.

## Novice session: lessons 1–5

Before showing worked answers, ask the reader to explain in their own words:

1. What stays the same when Supply air temperature is renamed?
2. What each of HMI, Brick, Analytics, Simulation and Control reads from the model.
3. Which additional values the designer supplies, which settings are already
   supplied, and why neither count is a measure of model conformance.
4. What changes when an observation moves, versus when a PI gain changes.
5. How a finding identifies a model relationship to inspect or repair.

Record misconceptions, navigation problems and revised explanations. A completed
page or a quiz score alone is not comprehension acceptance.

## Practitioner session: all ten core labs

For each lab record its ID, starting model, written prediction, actual result,
diagnostics, undo/restoration result and any mismatch. Include the generated
control detachment step, the missing Analytics operating threshold, the named
Brick aggregate-flow limits, and the supplied multi-room Simulation assumptions.
Optional comparison labs have different named models and are a separate scope.

Fix any prediction that does not match the application, then rerun that lab.
Only record acceptance after the practitioner findings have been reviewed.

The communications/Rust follow-up has separate local evidence under
`verification/communications-rust-review-2026-12-21/`; it does not close these
human checks or independently recertify physical accuracy.
