# Browser release acceptance

`web/browser-acceptance.ts` identifies the current workspace and learning release
suite, shared by development, production and hosted configurations. It exercises
actual native workers and includes model authoring/undo, CDL fan-out and CXF
inspection, hierarchical source navigation, idle generation, observations and
repair, generated control detachment, HMI/Brick/analytics/RDF identity, physical
simulation, fault context, project replacement, lessons, sourced quiz review,
collection/consent, accessibility, themes, mobile layout and public evidence.

For the existing single local preview, run `npx playwright test --config
playwright.local.config.ts` from `web/`. It attaches to port 4191 without starting
additional app servers. CI's development/production configurations start their
own isolated servers; hosted acceptance uses `playwright.live.config.ts`.

`communications-review.spec.ts` checks the native designer-input counts against
the lesson inventory, the Analytics guide and labels, two committed edits inside
the summary debounce window, and actual SHACL findings on preserved RDF with a
source label and Focus action. The readonly report must describe the preserved
graph rather than an unrelated editable model. Human sessions remain separate;
their protocol is recorded in the pedagogy evidence directory.

Older specifications remain in `web/tests/browser` as historical screen-level
fixtures. They describe the retired standalone Editor/Generated screens, earlier
default models, uncollapsed toolbars and source canvases. They are not silently
reported as successful current tests. The exploratory all-file run found those
obsolete expectations and is retained in the release preparation log. They can
be selected explicitly against their corresponding historical UI checkpoints.

The current suite replaces their screen assumptions with the workspace contract.
For example, `sixth-workspace` covers model editing, observations, physical runs,
property lineage, layers and atomic undo; `workspace-authoring` creates and wires
real typed Functions, validates the downloaded CXF with the published inspector
and checks undo; `shared-cdl` checks both source and exported-CXF viewers; the
`workspace-readiness` holds actual native physical-run, operator-render and
control-inspection replies to check that pending work cannot be reported as
complete, and checks reset and exact-dataset inspection reuse; the
learning/quiz suites cover completion, revisions, sourcing, consent, persistence,
export and review. The native workspace and independent conformance gates remain
separate required gates and have not been reduced.

The mocked quiz retry case uses its isolated development receiver fixture and is
skipped on production/hosted URLs; other quiz tests adapt to the configured
collection mode and intercept delivery. Hosted verification must never add real
quiz result rows as a side effect of running browser acceptance.

The release simulation gate uses the current 16-scenario fourth-pass fixture,
with a fresh native receipt and full actual WASM trace/APAR replay, in place of
the obsolete third-pass nine-case receipt. Exact complete fault lists, operating
modes, disabled fan/valve behavior, conservation and documented detection limits
remain mandatory. Runtime maps use the full graph-derived RDF identities.
Economizer checks derive sample counts and exchanged mass from the authored
duration, and use the reviewed ledger-conditioning comparator for energy
subtraction roundoff; state and observation tolerances remain unchanged.

The final Validation page is covered by `validation-status`: last navigation position, scoped claims and blocked native building cases, exact selected-receipt hashes, working evidence links, missing-evidence behavior and ACE theme/accessibility at narrow widths. Its generated summary is checked separately by `scripts/package-validation-status.py --check`; the historical evidence archive remains unchanged.


Thermal data sourcing and additive inputs (`thermal-inputs.spec.ts`) checks the
visible source/units/format explanation, truthful IFC/gbXML conversion limits,
worked JSON/model downloads, light/dark mobile accessibility, preview-before-apply,
malformed-file rejection, sidecar export, unchanged authored S223 and the worked
example's actual coupled run with visible parameter provenance.

The pedagogy review suite (`pedagogy-review.spec.ts`) opens the shared two-zone
Property from a lesson, returns to that lesson, keeps worked answers hidden until
requested, checks persistent change badges on unopened uses after a rename,
compares both the observation and actual PI-response experiments, protects saved
work when an example replacement is cancelled, and keeps both workspace panes at
1024 pixels. It runs the native WASM worker rather than substituting layer results.
The same selected checks run under `/ace-s223-explorer/` for production path
acceptance. These are functional checks, not evidence of human learning outcomes
or a completed practitioner walkthrough of every lab.

Set `S223_ACCEPTANCE_REPORT=../target/<capture>.json` with the local configuration
to retain a machine-readable report alongside terminal progress. Only the current
preview on 4191 is used; restart that preview in place when switching between
development and the production build.
