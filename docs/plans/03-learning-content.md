# Workstream C — learning material and practice

This implementation plan follows [the source plan](source-plan.md) and the
[shared roadmap](README.md). Content is original explanation, not standard text.
C0–C6 authored material is aligned with the supported A9 network scope and final
System-only reference model. The updated source gate is recorded separately from
the root/B-owned final rebuilt System browser gate. Both browser and hosted gates now pass; the release manifest records their evidence.
Passing a content schema check is not proof that its technical claims are right.

## C0 — Curriculum, sources and reference model
**Depends on:** none. **Size:** M. **Milestone:** M0.
Goal: define a trustworthy ten-lesson progression and stable source/term IDs.
- [x] Publish `docs/content-source-policy.md` and `web/src/data/sources.ts` with
  reviewed primary URLs and explicit ontology/application/educational basis.
- [x] Align lessons and guided labs with `examples/single-duct-vav.json`.
- [x] Record the verified `s223:Function` mapping correction; never present the
  editor's FunctionBlock name as a defined S223 class.
Acceptance: every authored technical claim has a reviewed basis; no unverified
clause citations or copied standard prose. Risks: current and draft vocabulary
changes, inaccessible licensed standard.

## C1 — Foundations, topology and first glossary
**Depends on:** C0, A3, B1. **Size:** M. **Milestone:** M1.
Goal: explain RDF identifiers, equipment, connection points, media and topology.
- [x] Author lessons 1–3 in `web/src/data/lessons.ts`.
- [x] Establish stable glossary IDs in `web/src/data/glossary.ts`.
Acceptance: learner can identify an equipment/port/connection in the shared
example and export an actual Turtle model. Risks: confusing drawing coordinates
with semantic connectivity.

## C2 — Validation, properties and Brick
**Depends on:** C1; live validation labs also require A4/B3. **Size:** M. **Milestone:** M2.
Goal: explain structural checks versus SHACL validation/inference, observations,
quantity kinds and units, and derived Brick presentation.
- [x] Author lessons 4–6 and complete the core glossary.
- [x] Cross-link lesson term IDs and glossary lesson IDs.
Acceptance: readers distinguish assertion/inference, failed checks/incomplete
checks, property/sensor, and S223 source versus Brick view. Risks: mistaking an empty or inapplicable report for a validated building model.

## C3 — Generated graphics, FDD and initial practice
**Depends on:** C2; live generation requires A6/A7/B5/B6. **Size:** M. **Milestone:** M3.
Goal: teach point bindings, topology-bound rules, prerequisites and missing data.
- [x] Author lessons 7–8 and at least 30 reviewed revisioned questions.
- [x] Trace implemented generated views to graph evidence and distinguish
  supported mappings, unknown analytics and field-operation claims.
Acceptance: explanations trace a graphic/rule back to graph resources and
recognize missing-data outcomes instead of labeling them healthy. Risks: turning
an educational rule into an unsupported commissioning claim.

## C4 — CDL, physical simulation and guided labs
**Depends on:** C3; complete live labs require A8/A9/B7. **Size:** L. **Milestone:** M4.
Goal: connect S223 Functions/property bindings to CDL artifacts and a physical loop.
- [x] Author lessons 9–10 and five guided labs in `web/src/data/labs.ts`.
- [x] Name actual reference equipment/property IDs and expected observations.
- [x] Reproduce topology, RDF exchange, SHACL artifacts, graph-derived outputs
  and perturbed closed-loop reference simulation in actual Chromium workers.
- [x] Complete the joint A9/C rebuilt-module browser gate for the revised branched
  lab: explicit air split perturbation, property traces, local ledgers and boundaries.
  Final System browser reproduction also passes in development, production,
  and the hosted portal; see `verification/release-live.json`.
Acceptance: labs are repeatable in the portal, distinguish model/controller/plant,
and identify unsupported topologies. Risks: suggesting current functionality that
has not passed its actual runtime gate.

## C5 — Quiz bank, review artifacts and results receiver
**Depends on:** C0, C1, C2, C3, C4, B8. **Size:** L. **Milestone:** M5.
Goal: provide 60+ varied reviewed questions and durable consent-gated results.
- [x] Publish `web/src/data/questions.json` with stable IDs, positive revisions,
  four choices, explanation, source IDs and lesson IDs.
- [x] Generate HTML/CSV review files with `scripts/quiz-review.mjs --check`.
- [x] Implement dedicated `integrations/google-apps-script/` receiver with payload
  validation, consent checks, deduplication and readable acknowledgement.
- [x] Mock-test receiver success/failure/deduplication without remote writes.
Acceptance: 15-question rounds exercise all 93 questions; revised meaning has
individual revision updates and bank release 4. Mocked remote delivery requires a
matching readable reply. Local-only use remains available. The user-deployed current-sheet-only receiver
has real browser acknowledgement/duplicate evidence; hosted portal delivery is
covered by the root-owned release gate.
Risks: duplicate submissions, misleading storage confirmations, stale revisions.

## C6 — Content QA and launch evidence
**Depends on:** C1, C2, C3, C4, C5, B9. **Size:** M. **Milestone:** M5.
Goal: verify the learning portal as a reader sees it.
- [x] Add cross-reference/bank validation in `web/tests/content.test.ts`.
- [x] Build the app and exercise lesson/glossary/lab/quiz routes in Chromium.
- [x] Review questions and explanations independently of schema validation.
- [x] Record verification and exact remaining external/runtime gates in
  `verification/c-learning-content.md`.
Acceptance: all lesson/term/source links resolve, quiz reviews match the bank,
no empty content routes, runtime workflows match the teaching, and C evidence is current. Hosted launch and current-sheet-only receiver delivery also pass; their evidence is recorded independently of content checks in `verification/release-live.json`. Risks: a green schema test hiding factual mistakes.

## Final System-model alignment

- Ten lessons, 63 glossary terms, five labs and 93 questions remain cross-linked.
- Logical `System`/`hasMember` is distinct from physical AirHandlingUnit Equipment
  and `contains`/`mapsTo`; the default has no aggregate AHU Equipment node.
- Reference and branched source oracle results are respectively 223 and 415 inferred
  triples with zero findings. The fan owns the measured temperature; the logical
  System owns its setpoint and hosts the Function.
- Brick System/REC includes is graph-derived, without manual Brick containers.
- Bank 4 revises only `editor-construct-boundary` to revision 2. Existing physical
  AirHandlingUnit examples remain valid optional patterns.
- Final System browser reproduction passes: 34 development and 33 production/live
  checks, with hosted receipt and duplicate retry confirmed independently.
