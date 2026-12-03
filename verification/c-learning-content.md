# Workstream C — current learning delivery and verification

Reviewed 2026-12-02 against the final System-only reference and branched source
fixtures, pinned ontology and graph-derived generators. This supersedes earlier
empty-engine and aggregate-AHU descriptions. Final rebuilt System browser evidence
is owned by B/root; source gates below do not substitute for that runtime gate.

## Authored material and source review

- Ten original lessons cover identity, interfaces, topology/mapsTo, report scope,
  sensors/properties, qualified Brick/REC projection, graphics, FDD, Functions/CDL
  and physical assumptions. Sixty-three glossary terms have stable IDs.
- Five repeatable labs use Load reference and actual Editor/Generated controls:
  layout/topology separation, authored/inferred/report downloads, graph-derived
  views, a physical input perturbation, and editable inferred-model Turtle recovery
  versus arbitrary RDF preservation/read-only validation. The simulation lab now
  uses Load branched example and changes air-to-coil-a weight from 1 to 2.
- Bank release 4 has 93 varied four-choice questions. Correct positions are
  25/28/21/19, with at least six linked questions per lesson. Three existing
  questions changed meaning in release 2; release 3 changes the branch-diagnostic
  question to revision 3 and the initial-temperature/node-volume questions to
  revision 2. Release 4 changes only `editor-construct-boundary` to revision 2,
  teaching logical System/hasMember rather than treating the visible frame as
  physical containment. Existing revision-aware attempts and history remain intact.
- The source policy, catalog and packaged model-basis.html distinguish primary
  ontology/specification sources, community explanation and application equations/
  policies. No licensed clause text or invented repository URL is used as a citation.
- Review corrected stale no-engine claims, observation versus property ownership,
  logical System membership versus physical containment and graph-derived Brick System, exact qualified REC targets, and
  UA/Cmin versus effectiveness. The reference uses prescribed return-air and ideal
  water-reservoir boundaries with signed shared coil heat, not a dynamic room model.
- SHACL completion, applicability and all-severity conformance remain distinct from
  generator usability. Missing data is not presented as a healthy FDD result.

The coordinator ran two parallel gpt-6-luna workers: lessons/glossary/labs with
browser reproduction, and quiz/source review with revisioned artifacts. Coordinator
review corrected observed gaps and exercised the final supported workflows.

## Learning interaction

Lesson and glossary deep links work in both directions and focus the requested term.
Source links resolve to reviewed external pages or packaged local methodology.
Inline code/control labels render as text/code/strong nodes without evaluating raw
HTML. Restored completion removes duplicate/unknown IDs. All ten lessons are checked
at 390px width. Observed lab-grid overflow was fixed with zero-minimum grid tracks,
wrapping card content and wrapping inline code.

Quiz rounds draw from the complete bank and persist revision-aware attempts/history.
Seven completed rounds reach all 93 questions without repeating a question inside
one round. Remote-mode results remain unconfirmed until a readable acknowledgement
matches the original session; retry is idempotent. Remote test traffic is intercepted.

## Current source gate and browser baseline

From web/, after building the actual Rust module:

    npm run build
    npm test
    npm run quiz:review:check
    npx playwright test tests/browser/learning.spec.ts tests/browser/labs.spec.ts tests/browser/accessibility.spec.ts
    npx playwright test --config playwright.production.config.ts tests/browser/learning.spec.ts tests/browser/labs.spec.ts tests/browser/accessibility.spec.ts

The bank-4 source gate passes all 24 unit/client/receiver/content/System checks
and the review drift check for all 93 items. It includes public count/version
consistency, revision-aware full-bank progression, exact current-sheet-only receiver
guards and System authoring/layout contracts. No new browser commands were run by
C during this final alignment; B/root owns the rebuilt System runtime gate.

The last coherent pre-A9 browser baseline passed:

- Vue type checking and production Vite build.
- The then-current 14 unit/client/receiver/content checks, including full-bank coverage and
  revision-aware progression, valid source references and readable receiver replies.
- Deterministic HTML/CSV review drift checking for all 93 questions.
- All 10 development Chromium flows: learning, local quiz, mocked acknowledgement/
  retry, five actual labs and automated WCAG A/AA scans with no rule exclusions.
- Nine built-production Chromium flows pass; the one mocked remote-mode flow is
  explicitly skipped because this preview has no collection endpoint. Its complete
  acknowledgement/retry path passes on the development fixture server.
- The lesson flow checks every lesson at 390px, direct links, term navigation,
  valid restored completion, persisted scoring/history and the source citations.
- Pre-A9 emitted assets: about 274.95 kB JS / 87.96 kB gzip, 46.76 kB CSS /
  9.44 kB gzip, and 15,657.78 kB WASM / 3,327.02 kB gzip. Learning pages stay lazy
  with respect to the Rust engine.

The [lab record](c-labs-reproduction.md) retains historical measured reference trends
and records the completed A9 branch reproduction. The new labs.spec.ts
case checks both controller property traces, a 1:1 to 2:1 air-flow split, local
mass/energy ledgers and named boundary exchange after the actual module rebuild.
The current learning capture is c-learning-portal.png. Runtime lab checks prove
zero reference findings and the then-current 238 inferred statements, three RDF downloads,
unknown empty-series FDD, actual control bindings, 61 returned simulation samples,
changed output after an outdoor-air fraction change, editable model recovery and
preserved arbitrary statements after download/reload. These are model-specific
observations, not claims about an installed building.

All authored C data, plans, receiver and methodology files are under 500 lines.
The source index was refreshed after the worker edits; root may refresh again
after subsequent backend work.

## Separate release gates and historical A9 stage

- Receiver 1.2 uses only the bound workbook with `@OnlyCurrentDoc` and the
  `spreadsheets.currentonly` scope. A missing binding fails closed; broader file
  access is never attempted.
  See [the regression evidence](receiver-web-context.md). The user-deployed receiver now passes real browser receipt and duplicate retry;
  see [live delivery](receiver-live-delivery.json). Current-sheet-only scope remains
  enforced; final hosted-portal integration is part of the release gate.
- Hosting is root-owned and is not proven by these local C checks.
- The A9 implementation supports selected split/merge/parallel/multi-circuit graphs
  with explicit air drivers and relative linear constant-head water assumptions.
  The zone return remains prescribed; reservoir exchange is an explicit boundary.
  Unsupported components or inconsistent/underspecified inputs diagnose. The rebuilt
  runtime gate is now complete: 104 native tests, actual reference/branch WASM parity,
  25 development browser checks and 24 production checks pass. All six lab regression
  cases pass in both browser modes; see the `release-browser-*.log` evidence and
  [actual branch parity](a9-wasm-parity.json).
- Modelica syntax evidence does not assert resolved external Buildings-library
  compilation or numerical equivalence. Educational controls do not claim G36
  commissioning.

No external records, deployment, commit or push were created by this C batch.

## Final System source freeze

- The reference `ahu` is an S223 System with seven Equipment/Junction members;
  the branched System has sixteen. Neither default adds a physical aggregate
  AirHandlingUnit or a DomainSpace member. The official AirHandlingUnit class
  remains Equipment and is not described as a subclass of System.
- `hasMember` and `hasBoundaryConnectionPoint` represent logical organization and
  references to actual member interfaces. The physical VAV/damper still demonstrates
  `contains` and `mapsTo`. Water flows directly through coil/valve/pump endpoints.
- The fan owns the observed supply-temperature property (fan-2 for the second
  branch); System ahu owns setpoints and hosts Functions. Physical sensor
  `observes`/`hasObservationLocation` remains distinct from application bindings.
- Brick System and REC includes derive from System graph facts. Default projects
  have no manually authored Brick containers. FDD follows System membership and
  its supply boundary; the optional physical AHU/contained-coil pattern remains valid.
- Independent pinned-profile source oracle results supplied by root: reference
  **223 inferred / zero findings**, branched **415 inferred / zero findings**.
  Earlier 238/428 results belong to superseded aggregate-AHU fixtures.
- Ten lessons, 63 glossary terms, five labs and bank 4's 93 questions are the
  current source counts. Root owns synchronized public metadata and release proof.
- Final System runtime/browser reproduction follows the rebuilt module and is
  recorded by B/root. Historical browser numbers above remain labeled by stage.

Final domain runtime evidence supplied by root: actual rebuilt System WASM matches
reference 223 and branched 415 inferred triples, exact graph/field comparisons and
native parity. System browser and hosted integration also pass; their separate proof is linked below.

Final rebuilt System browser reproduction also passed: 34 development and
33 receiver-configured production checks, with the one development-only retry
fixture skipped in production. All six lab regressions and the System authoring/
simulation binding flows pass. Hosted acceptance is recorded separately by root.

Hosted release acceptance passes for source commit `50f6044`: 33 live browser
checks, matching release-CI WASM, and a readable hosted-origin receiver duplicate
acknowledgement with zero additional Sheet rows. See [release-live.json](release-live.json).
