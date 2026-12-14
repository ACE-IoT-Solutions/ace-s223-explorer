# Browser release acceptance

`web/browser-acceptance.ts` identifies the current workspace and learning release
suite, shared by development, production and hosted configurations. It exercises
actual native workers and includes model authoring/undo, CDL fan-out and CXF
inspection, hierarchical source navigation, idle generation, observations and
repair, generated control detachment, HMI/Brick/analytics/RDF identity, physical
simulation, fault context, project replacement, lessons, sourced quiz review,
collection/consent, accessibility, themes, mobile layout and public evidence.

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
