# Workstream B — Web portal and visual editor

Derived from [source plan](source-plan.md). Current implementation uses Vue 3,
Vite and TypeScript under `web/`. Domain compilation, semantic validation,
generators and physical simulation must run through Rust/WASM, never a parallel
TypeScript domain engine. Passing shell checks does not complete later gates.

## B0 — Portal foundation
**Depends on:** A0 (semantic verdict recorded), C0 (content contract). **Size:** M. **Milestone:** M0.
Goal: accessible ACE family shell and a real canvas spike.
- [x] Create `web/` Vue/Vite/TypeScript build and hash routes Learn/Editor/Generated/Glossary/Quiz.
- [x] Vendor ACE `system.css` with provenance; use readable typography and responsive navigation.
- [x] Run actual WASM compiler in `src/workers/engine.worker.ts` through a typed JSON boundary.
Acceptance: build passes and browser loads all routes with no console/page errors;
Rust availability and unsupported features are accurately represented.
Risks: a successful parser must not be described as full S223 conformance.

## B1 — P&ID canvas
**Depends on:** B0, A3. **Size:** L. **Milestone:** M1.
Goal: edit topology and layout instead of a static drawing.
- [x] Add `EditorPage.vue`: equipment palette, placement, selection, drag, pan/zoom and port connections.
- [x] Provide keyboard/inspector alternatives to pointer-only canvas controls.
- [x] Render medium-specific connection paths and project geometry.
Acceptance: place two supported equipment types, connect their ports, move them,
and see changed topology in Rust-produced Turtle. Risks: port selection on small screens.

## B2 — Persistence and exchange
**Depends on:** B1, A3. **Size:** M. **Milestone:** M1.
Goal: durable, undoable authoring with a versioned document.
- [x] Implement undo/redo history, local autosave and explicit save failures in `lib/project.ts`.
- [x] Import through the Rust migration boundary; export project JSON and compiled Turtle.
- [x] Load the shared frozen reference fixture and create an empty project.
Acceptance: reload restores edited document, undo/redo restores prior geometry and
topology, malformed/future import preserves the current project and reports diagnostics.
Risks: storage denied or migration failures must not silently discard work.

## B3 — Diagnostics and semantic inspector
**Depends on:** B2, A4. **Size:** L. **Milestone:** M2.
Goal: focusable semantic problems and inspectable equipment/property metadata.
- [x] Render diagnostic code/severity/message and focus `targets[]` on canvas.
- [x] Inspector edits names, ports, properties and existing bindings through the project document.
- [x] Present structural and SHACL results with their actual coverage.
Acceptance: a deliberately broken endpoint produces a Rust diagnostic whose target
focuses the corresponding object; official SHACL results require A0/A4 to pass.
Risks: structural diagnostics alone do not satisfy full semantic validation.

## B4 — Brick presentation
**Depends on:** B3, A5. **Size:** M. **Milestone:** M2.
Goal: containers and S223/Brick presentation switching over the same model.
- [x] Render project container associations and membership editing.
- [x] Consume actual Rust-derived Brick mapping and collapsed presentation queries.
Acceptance: view switching retains source ids and editing selection; inferred
mapping requires A5, not only a manually authored container. Risks: confusing Brick with source semantics.

## B5 — Generated graphics
**Depends on:** B4, A6. **Size:** L. **Milestone:** M3.
Goal: symbol library and generated graphic scene over compiled S223.
- [x] Consume scene JSON/SVG artifacts with routed lines and point bindings.
- [x] Verify model edits change generated output and unsupported bindings are diagnostic.
Acceptance: generated graphics run from actual graph-derived Rust output in browser.
Risks: reusing the editor drawing is not proof of a graph-derived generator.

## B6 — FDD view
**Depends on:** B5, A7. **Size:** M. **Milestone:** M3.
Goal: inspect topology-bound rules and evaluate real supplied series.
- [x] Render rule prerequisites, point bindings, units and explained evaluation states.
- [x] Distinguish healthy, fault and insufficient-data states.
Acceptance: browser exercises actual Rust FDD outputs for all three states.
Risks: fixed canned labels cannot stand in for rule evaluation.

## B7 — CDL and closed-loop simulation
**Depends on:** B6, A8, A9, A10. **Size:** XL. **Milestone:** M4.
Goal: function-block wiring, CXF/Modelica exports and worker-run physical trends.
- [x] Edit function block property bindings; export Rust-generated CDL/CXF/`.mo`.
- [x] Run/stop/reset supported topology simulation in a worker and render unit-labelled trends.
- [x] Surface unsupported equipment/topology diagnostics and restrict invalid timestep inputs.
Acceptance: controller/plant behavior changes after a meaningful topology/binding
edit and exported artifacts agree with native CLI. Risks: animation is not physical simulation.

## B8 — Learning integration
**Depends on:** B0, C1, C2, C3, C4, C5. **Size:** L. **Milestone:** M4.
Goal: ten source-labelled lessons, glossary, labs and revisioned 15-question quiz.
- [x] Consume typed `src/data/content.ts` authored by workstream C.
- [x] Persist learning progress and quiz state with revision invalidation.
- [x] Require valid email and explicit consent; use configured receiver only with confirmed acknowledgement.
Acceptance: all lessons/glossary/labs are reachable; a 15-question round scores,
records revisions, survives reload, and receiver failures remain unconfirmed.
Risks: content and remote receiver deployment remain independent completion gates.

## B9 — Launch and verification
**Depends on:** B1–B8, A11, C6. **Size:** L. **Milestone:** M5.
Goal: verified accessible static portal and GitHub Pages deployment from `deploy`.
- [x] Add Playwright end-to-end flows, keyboard/mobile checks and production asset checks.
- [x] Add `llms.txt`, `capabilities.json`, performance/size evidence and build instructions.
- [x] Configure deployment workflow and verify publishing identity, actual deployment, live browser flows, and receiver delivery. [Hosted evidence](../../verification/release-live.json).
Acceptance: clean native/WASM/web checks, complete authoring/learning browser flows,
and reachable deployed portal all pass. Risks: a workflow file alone is not deployment evidence.

## Current evidence

The first batch is recorded in `verification/b-web-foundation.md`; the full
generated/editor browser batch supersedes its remaining-feature inventory in
`verification/b2-portal-handoff.md`. Production SHACL integration and semantic
report/export browser checks are recorded in `verification/a4-production.md`;
the earlier B3 gate is satisfied. B9 passes the actual production deployment,
live browser flows, matching packaged WASM, and cross-workstream release audit.

The separately retained System-only AHU frame, membership/boundary inspector, atomic group movement,
and System-owned generated point bindings are recorded in
`verification/b-system-ui.md`. That historical development browser suite passed all
34 flows, including the earlier drag/grid regressions.

The current physical AirHandlingUnit/VAV containment frames, containedIn/mapsTo
authoring, subtree keyboard/coordinate movement, stable camera, and persistent
Brick overlays are verified in `verification/b-physical-containers.md`. The final
development browser suite passes all 40 flows with the rebuilt physical module.
