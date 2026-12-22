# Pedagogy review implementation evidence

Captured locally on 2026-12-20 for the implementation appended to
[`07-pedagogy-review.md`](../../docs/plans/07-pedagogy-review.md).
`acceptance.json` is the selected public summary; its status follows executed
browser checks, not the existence of this implementation. No participant data
or live quiz submissions are used.

The running model is `examples/guideline36-two-zone.json`; the shared Property is
`urn:pid:guideline36-two-zone:entity:supply-temp`. Ten core labs use this model.
Five optional comparison labs identify their alternative examples explicitly.

The selected matrices pass 56 development cases (one receiver-fixture skip) and
20 production-base-path cases. Two final lesson-copy checks also pass. After
packaging the successful receipt, all three Validation checks pass again on
each URL form. Native checks pass 600 tests with nine manual checks ignored;
frontend checks pass 73; packaging scope guards pass 13. The production build
and quiz assembly/review/cue checks pass. Earlier interrupted or failed iteration
reports are not counted as successful acceptance.

## Evidence and reproduction

- `running-model/source.json` identifies the actual native CLI, source project,
  request and generator hashes. Its captured graph has 11,279 asserted triples;
  each lesson excerpt is a subset of that graph. The HMI, Brick, Analytics,
  Simulation and Control artifacts use the same measured Property IRI.
- `running-model/single-observation-triple.json` proves the observation edit
  removes and adds exactly one dataset statement, preserving the others.
- `context-experiment/source.json` identifies the PI fixture, datasets, actual
  native results, request and CLI. Exactly one S231 gain statement changes;
  every other dataset line remains the same. Final supply temperature changes
  from 19.458693169543466 to 18.41000948116281 °C with identical run inputs.
- `question-changes.json` lists the ten new cross-layer items, ten unscored
  reference items and sixteen revised choice sets. Bank 11 retains 101 scored
  items. Automated cue checks do not establish human question quality.
- Browser reports retain case names and executed outcomes. Native/frontend
  logs retain the executed checks. Source and module hashes identify the local
  capture; they do not certify a later served or published module.

Commands from the repository root:

```sh
.venv/bin/python scripts/layer-learning-evidence.py --check
python3 scripts/pedagogy-context-evidence.py --check
npx --prefix web tsx scripts/generate-layer-learning.ts --check
npm test --prefix web
npm run quiz:assemble:check --prefix web
npm run quiz:review:check --prefix web
npm run quiz:quality:check --prefix web
RUSTUP_TOOLCHAIN=1.85.0 sh scripts/check-rust.sh
python3 scripts/package-validation-status.py --check
python3 -m unittest discover -s scripts/tests -p test_validation_status_packaging.py
```

Omit `--check` from the two evidence scripts to execute fresh native captures.
The native CLI must already be built. Preserve this dated capture when recording
a later release; choose a new destination rather than replacing historical runs.

Browser acceptance attaches to the single preview on port 4191. From `web/`:

```sh
S223_ACCEPTANCE_REPORT=../target/pedagogy-development-verified.json \
  npx playwright test --config playwright.local.config.ts
```

The production capture serves the built app in place on the same port with base
`/ace-s223-explorer/`; selected learning, idle-generation, readiness, accessibility
and Validation checks run with `PORTAL_URL` pointing to that path. Validation
checks verify final navigation position, all selected receipt hashes and evidence
links. Receipt status changes are followed by another Validation-page check.

## Limits

These are automated software checks. They do not demonstrate human learning
outcomes, an independent practitioner walkthrough of every lab, independent
physical accuracy, hosted-release verification or the interactive speed target.
The background summary returns compact data but still computes native consumer
projections after editing is idle. Optional comparison labs deliberately differ
from the core model. Existing physical benchmark receipts retain their original
dates and scope.
