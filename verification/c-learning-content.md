# Workstream C — current learning delivery and verification

Reviewed 2026-12-02 against the actual portal and pinned production semantic engine.
This supersedes the initial empty-engine/content handoff. Local C0–C6 behavior is
delivered for the verified reference profile. Hosted publication, optional live
collection and general-network simulation are separate release gates.

## Authored material and source review

- Ten original lessons cover identity, interfaces, topology/mapsTo, report scope,
  sensors/properties, qualified Brick/REC projection, graphics, FDD, Functions/CDL
  and physical assumptions. Sixty-one glossary terms have stable IDs.
- Five repeatable labs use Load reference and actual Editor/Generated controls:
  layout/topology separation, authored/inferred/report downloads, graph-derived
  views, a physical input perturbation, and editable inferred-model Turtle recovery
  versus arbitrary RDF preservation/read-only validation.
- Bank release 2 has 93 varied four-choice questions. Correct positions are
  25/28/21/19, with at least six linked questions per lesson. Three existing
  questions changed meaning and incremented to revision 2; six applied checks were
  added. Existing revision-aware attempts and history semantics remain intact.
- The source policy, catalog and packaged model-basis.html distinguish primary
  ontology/specification sources, community explanation and application equations/
  policies. No licensed clause text or invented repository URL is used as a citation.
- Review corrected stale no-engine claims, observation versus property ownership,
  source grouping versus generated Brick AHU, exact qualified REC targets, and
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

## Current reproducible C gate

From web/, after building the actual Rust module:

    npm run build
    npm test
    npm run quiz:review:check
    npx playwright test tests/browser/learning.spec.ts tests/browser/labs.spec.ts tests/browser/accessibility.spec.ts
    npx playwright test --config playwright.production.config.ts tests/browser/learning.spec.ts tests/browser/labs.spec.ts tests/browser/accessibility.spec.ts

The final coherent run passes:

- Vue type checking and production Vite build.
- All 14 unit/client/receiver/content checks, including full-bank coverage and
  revision-aware progression, valid source references and readable receiver replies.
- Deterministic HTML/CSV review drift checking for all 93 questions.
- All 10 development Chromium flows: learning, local quiz, mocked acknowledgement/
  retry, five actual labs and automated WCAG A/AA scans with no rule exclusions.
- Nine built-production Chromium flows pass; the one mocked remote-mode flow is
  explicitly skipped because this preview has no collection endpoint. Its complete
  acknowledgement/retry path passes on the development fixture server.
- The lesson flow checks every lesson at 390px, direct links, term navigation,
  valid restored completion, persisted scoring/history and the source citations.
- Current emitted assets: about 274.95 kB JS / 87.96 kB gzip, 46.76 kB CSS /
  9.44 kB gzip, and 15,657.78 kB WASM / 3,327.02 kB gzip. Learning pages stay lazy
  with respect to the Rust engine.

The [lab record](c-labs-reproduction.md) captures measured default/perturbed trends.
The current learning capture is c-learning-portal.png. Runtime lab checks prove
zero reference findings, exactly 238 inferred statements, three RDF downloads,
unknown empty-series FDD, actual control bindings, 61 returned simulation samples,
changed output after an outdoor-air fraction change, editable model recovery and
preserved arbitrary statements after download/reload. These are model-specific
observations, not claims about an installed building.

All authored C data, plans, receiver and methodology files are under 500 lines.
The source index was refreshed after the worker edits; root may refresh again
after subsequent backend work.

## Separate remaining release gates

- The optional Apps Script receiver is implemented and mock-tested. No live Sheet
  endpoint exists or has received a result. Collection requires separate deployment/
  configuration and direct acknowledgement/storage evidence before production use.
- Hosting is root-owned and is not proven by these local C checks.
- A9 general branching/multiple-circuit simulation remains backend work. Current
  teaching explicitly describes the verified reference profile. Re-review those
  scope statements when A9 changes.
- Modelica syntax evidence does not assert resolved external Buildings-library
  compilation or numerical equivalence. Educational controls do not claim G36
  commissioning.

No external records, deployment, commit or push were created by this C batch.
