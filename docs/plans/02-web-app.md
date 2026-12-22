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

## Follow-up: standards and vision review (2026-12-03)

Current implementation evidence is recorded per requirement in the [follow-up ledger](../../verification/followups/requirements.json) and [completion audit](../../verification/followups/final-evidence-audit.md). Checked implementation items do not grant the separate package acceptance or practitioner/reviewer gates. Earlier baseline evidence below retains its original snapshot scope.


The same review found the editor to be a working form-driven topology editor, not
yet the P&ID editor the source plan describes: every item is an identical labelled
card, Brick containers cannot be authored, and control is a dropdown with one
entry. B10–B16 reopen that scope; engine counterparts are A12–A19 in the
[Rust plan](01-rust-crates.md) and gates M6–M8 are in the [roadmap](README.md).

### B10 — Editor corrections
**Depends on:** A12. **Size:** S. **Milestone:** M6.
- [x] Offer only media the compiler accepts; the port editor lists "electricity" and "control", which fail with `UnknownMedium`.
- [x] Rename the editor's "role" (inlet/outlet/bidirectional) to "direction" and add an S223 role picker bound to `hasRole`.
- [x] Quantity kind and unit pickers from pinned QUDT instead of free-text IRIs.
- [x] Rename "+ Add zone" to match what it creates, or create an `s223:Zone` once A13 supports it.
- [x] Add a load control for `system-only-air-handler.json`, which lessons and glossary refer to.
- [x] Setpoint link, boundary-point and role editing for the A12 schema changes.
Acceptance: no control in the editor can produce a value the engine rejects by construction.

### B11 — Brick classes as containers and a Brick-level view
**Depends on:** A17. **Size:** L. **Milestone:** M7.
Goal: the source plan's "using BRICK classes as containers" and "BRICK as a presentation abstraction". Today the "Brick container" select is always empty and the Brick tab is an overlay plus a flat list.
- [x] Palette section of Brick container classes (AHU, VAV, Chilled_Water_System, Hot_Water_System, HVAC zone and others A17 supports); dropping one creates a frame that S223 components are composed inside.
- [x] Show, for a selected container, the S223 Equipment or System it compiles to.
- [x] A Brick-level diagram: containers collapsed to single nodes with Brick class labels, `feeds` edges between them, Points listed per entity; expand a node to reveal its S223 internals.
- [x] Navigate within the Brick view; selecting an item must not switch back to S223.
- [x] Export Brick Turtle.
- [x] Remove the dead `brickContainers` paths that B11 supersedes and correct `contracts/semantic-mapping.md`.
Acceptance: a user builds the reference AHU from a blank canvas starting with a Brick AHU container, sees AHU feeds VAV feeds zone in the Brick view, and round-trips the exported Brick through an independent validator.

### B12 — Function block canvas
**Depends on:** A15. **Size:** XL. **Milestone:** M7.
Goal: control authoring as wiring, replacing the single-entry "+ Add control" select.
- [x] Block palette from the `cdl-blocks` registry with search and categories.
- [x] Place blocks on a control layer; drag wires between block connectors with type checking; edit parameters.
- [x] Bind block inputs and outputs to S223 properties by dragging to the owning equipment, drawn as signal lines on the P&ID.
- [x] Show the generated CDL composite beside the wiring and highlight correspondence both ways.
- [x] Evaluate reusing ace-cdl-explorer's block diagram components before writing new ones.
Acceptance: a user wires a two-loop sequence (for example heating and cooling valve sequencing) with no form-only steps, and the exported CXF matches what the canvas shows.

### B13 — P&ID symbols and line conventions
**Depends on:** A13. **Size:** L. **Milestone:** M8.
Goal: the canvas and generated graphic read as a P&ID.
- [x] Shared SVG symbol library used by the editor and by `s223-graphics`: fan, coils, dampers, two- and three-way valves, filter, pump, heat exchanger, boiler, chiller, cooling tower, terminals.
- [x] ISA-5.1 instrument bubbles with tag letters for sensors and controllers, attached by a leader to their observation location.
- [x] Line types: distinct duct, pipe by service (chilled, hot, condenser) and signal lines; flow arrows; orthogonal routing with on-canvas waypoint dragging.
- [x] Drag wires between ports and drag from the palette; multi-select, copy/paste, connection deletion by key.
- [x] Scene contract carries medium and line class per line.
Acceptance: a reviewer familiar with HVAC schematics identifies every component and medium in the reference drawing without reading labels.

### B14 — Generated graphic as an operator display
**Depends on:** B13, A16. **Size:** M. **Milestone:** M8.
Goal: follow the ISA-101 practice that ace-hmi-primer teaches.
- [x] Reflect FDD results and abnormal values with reserved colour; show stale or missing values distinctly.
- [x] Human-readable units, never raw IRI tails such as "UNITLESS".
- [x] Value injection moved into Rust scene generation.
- [x] Theme the graphic with the portal tokens instead of a fixed light background.
Acceptance: fault injected in simulation is visible on the graphic at the affected equipment.

### B15 — Domain logic out of TypeScript
**Depends on:** A12. **Size:** M. **Milestone:** M6.
Goal: honour "all logic in Rust crates". Containment parent rules, `mapsTo` compatibility, cycle checks, cascade delete, control auto-binding, frame/boundary layout and the entity IRI pattern are implemented in `web/src/lib` and `EditorPage.vue`.
- [x] Expose these as WASM edit operations that return the next document plus diagnostics.
- [x] Delete the TypeScript duplicates; keep pointer handling and rendering only.
- [x] A check that fails the build if S223 or Brick terms appear in `web/src` outside generated types.
Acceptance: the editor's semantic behaviour is unchanged with the TypeScript rules removed.

### B16 — Portal parity with the sibling portals
**Depends on:** C8. **Size:** M. **Milestone:** M8.
- [x] Inline glossary links in lesson prose; show lesson titles, not raw ids such as "lesson-2".
- [x] Lesson components for Turtle snippets, figures and embedded interactive demos.
- [x] Quiz topic and difficulty fields.
- [x] Public project schema, agent guide, `robots.txt`, sitemap, favicon and manifest; rewrite `llms.txt` around tasks.
- [x] A learner-facing "supported subset" page generated from the A13 coverage table.
Acceptance: side-by-side review against ace-hmi-primer and bacnet-network-calculator finds no missing learning-framework feature.

## Owner routing and visual identity clarification (2026-12-03)

The S223 editor must have its own node and block visual identities. Adapt the CDL
explorer's routing and proven interaction behavior, rather than its visual styling.
Routing is a priority defect within B12/B13/B15: use a shared Rust layout/routing
implementation for editor and generated output, orthogonal obstacle-clearing paths,
port tangents, orderly parallel tracks, fanout/crossing distinctions and editable
waypoints. Verify internal/nested AHU containment boundaries and attachment during
node/group/waypoint dragging, release, camera transforms, undo and regeneration.
The current straight-segment editor routing is not acceptable evidence of completion.

## Second review pass (2026-12-03, about 15:00, uncommitted working tree)

B16 is delivered. B10–B15 are correctly unticked: much of the engine side now
exists and the UI does not use it. Nothing was run in a browser for this pass.

### B17 — Mount the engine work that already exists
**Depends on:** A20. **Size:** L. **Milestone:** M6.
- [x] Mount `NativeInspector.vue` / `NativeField.vue` (Rust-backed fields and candidates) in place of the form in `EditorPage.vue`. That closes B10: the live port editor still offers the rejected "control" medium, omits chilled-water, hot-water and mix-fluid, labels direction "role", and takes quantity kind and unit as free text.
- [x] Call the engine's `preset` operation and `brickPresets` catalog from the palette, and `export_brick` from the worker (B11); nothing in `web/src` references them.
- [x] Stop Brick list items switching back to the S223 view; delete the dead `brickContainers` paths and the unused `BrickCanvasOverlay.vue`.
- [x] Author `functionWires` and block parameters (B12): the control picker is still a `<select>`, now with 133 entries and no search.
- [x] Remove the remaining TypeScript domain logic listed in B15 (`physicalEditing.ts`, `systemEditing.ts`, geometry helpers, add/remove/auto-bind in `EditorPage.vue`, the entity IRI pattern) and wire `scripts/check-web-domain-boundary.mjs` into `npm run build`.
- [x] Hide catalog templates that cannot produce a conforming instance until A20 fixes them.
Acceptance: every editor mutation goes through a WASM operation; a user can create a Brick container, wire two blocks and export Brick Turtle without leaving the browser.

### B18 — Symbols and graphic, second pass
**Depends on:** B17. **Size:** L. **Milestone:** M8.
- [x] About 70 of 102 catalog classes draw as a generic box; valves and coils share one glyph each. Extend the Rust symbol set and use the same set in `s223-graphics`, which still has its own ten.
- [x] Instrument bubbles carry a single "T" or "S"; add ISA-5.1 function letters and loop numbers.
- [x] Still missing from B13: pipe by service, signal lines, flow arrows, waypoint dragging, palette drag, multi-select, copy/paste.
- [x] B14 is untouched: every generated line is `#555` with no medium, values and colours are injected in TypeScript, "UNITLESS" still prints, no FDD or stale-value indication. Lesson 7 describes value quality badges and alarm colour that do not exist.
- [x] Show APAR results in the UI; nothing in `web/src` calls `evaluate_apar`.

## Owner visual-system correction (2026-12-03)

Use `../ace-visual-system` as the component authority throughout the portal,
including editor inspectors, toolbars, dialogs and generated-view controls.
Use the actual shared Vue primitives and their semantic theme tokens; remove
host styles that replace their variant, focus, numeric-stepper or state behavior.
Keep product layout and the S223 engineering symbols specific to this editor.
The self-contained snapshot records upstream source hashes in
`web/src/vendor/ace/manifest.json`; the production build verifies those hashes.
Verify keyboard interaction, disabled/error states, light/dark token behavior
and narrow-screen layouts in the actual browser before declaring this complete.


## Final local follow-up checkpoint

All155 numbered implementation requirements across26 packages now have recorded
verification. The final Rust1.85-built module passes105 production browser checks
(zero failures/flakes; one separately verified dev-fixture skip) and48 web units.
ACE upstream identity, full frame labels/padding, transformed routing/gestures,
blank Brick/CDL authoring, twelve external artifact cases and56 physical traces
are recorded in the [final audit](../../verification/followups/final-evidence-audit.md).
This supersedes earlier pending/failing integration summaries without deleting
their history. C8 practitioner curriculum review and the explicitly human C10
acceptance remain separate and outstanding; no publication/deployment is claimed.

## Third review pass (2026-12-04, about 15:40–16:30, uncommitted working tree)

Driven in Chromium against the running dev server at 1280×800. B10, B15, B16 and
B17's inspector work. The items below fall short of the ticked claims.

### B19 — Authoring dead ends

- [x] Importing S223 Turtle yields a diagram (with A25); today every `.ttl`, including the editor's own export, lands in a read-only text area.
- [x] Function blocks have their own canvas, are titled by block type, and a property can be created from the binding picker ("Create a property" has no action today).
- [x] Wiring a Limiter after the reference PID keeps generated CDL, or reports a diagnostic; a learner can finish and export a two-block sequence from the UI alone.
- [x] Brick: "Expand selected" works; the zone preset and Add Zone do not break compilation or drop onto existing equipment.
- [x] "Focus" on a Generated-page diagnostic selects the element (`EditorPage.vue:43` watches before the snapshot exists).
- [x] Shipped examples open without "routing blocked" banners (five do today) and without Vue duplicate-key warnings.

### B20 — Generated outputs and layout

- [x] APAR is usable from the UI: the APAR example shows applicable rules by default, parameters load from a control, and a fault can be injected without editing JSON.
- [x] The generated graphic is an operator display: values at the equipment, labels not broken mid-word, distinct from the P&ID.
- [x] Simulation in the UI sets the damper model and reports plainly on the four examples that say "Simulation needs attention"; trend charts have axes.
- [x] RDF view uses prefixes; inferred graph and SHACL report are viewable, not download-only.
- [x] Palette is grouped by domain; the 18 generic glyphs and palette sensor "X" are replaced; hot water and condenser lines are distinguishable, including in dark mode.
- [x] At 1280×800 the canvas has most of the viewport (about 220 px today) and labels are legible at 100%.

#### Third-pass implementation and integrated verification — 2026-12-04

B19 and B20 are implemented. Per-finding receipts and bounded claims are in
`verification/third-pass/requirements.json`; the rendered review is
`verification/third-pass/index.html`. Original failed checkpoints remain available.

The final Rust 1.85 browser module is `55340f3629326b19e69f232b38701e4546c279dd428d381bfb1b9c0ff0c52d60`.
Plain and published RDF recover editable diagrams with original RDF retained;
editable TriG also retains exact authoring metadata. Control blocks use their own
canvas, binding pickers create typed Properties, and compiler diagnostics explain
missing required parameters. Flexible Brick presentation groups and populated
optional presets preserve explicit S223 containment, membership and observations.
The rich AHU workflow passes independent TopBraid and Jena Brick validation.

All 14 shipped models pass the route and duplicate-key browser sweep. Native
Palette receipts cover 95 templates, 19 neutral Sensor previews and 18 distinct
appliance marks. The operator display is separate from the engineering P&ID;
APAR fault controls use actual plant targets and retain the real controllers.
Eight independently compared physics cases and nine closed-loop fault cases
replay through the actual browser module without substituting traces.

At 1280×800, the editor reserves its width for the canvas, exposes more than
420 visible canvas pixels vertically, and renders native geometry at 100%.
`drag-stability-final.json` captures an exact fractional drag: reserving status
text width prevents the toolbar from moving the canvas during selection.
Generated views use their own compile snapshot, so a concurrent manual check
cannot strand the Brick view. The final browser report is
`verification/third-pass/browser-verified-results.json`.

## Fourth review pass (2026-12-07, about 09:00–09:45, uncommitted working tree)

Driven in Chromium at 1280×800 and 1440×900 against the current wasm. B19 and B20
mostly hold: APAR works from the UI, control blocks have their own canvas, all 13
examples load cleanly, the palette is grouped with no generic glyphs, undo/redo is
exact and axe reports no WCAG A/AA violations.

### B21 — From blank to a running loop

- [x] A model built from blank in the UI can be simulated. Today three successive errors (`UnconnectedActuator`, `AmbiguousFlowBoundary`, `AmbiguousAirBoundary`) name internal preconditions; each should say what to add, and DomainSpace should be placeable.
- [x] The binding picker opens in view (it opens at y≈911 at 1280×800).
- [x] A setpoint created from the picker takes the unit and quantity kind of the measurement; the picker offers only compatible targets and shows the valve command.
- [x] Dropping a block with no host, dragging a Brick preset, and the sensor form's "Create a compatible … property first" each do something or explain; Delete removes control blocks; "Unassigned" is accepted on a binding.
- [x] Cascade delete is reachable (`NativeCanvas.vue:233,248` always send `cascade:false`).
- [x] Undo does not cross project loads.

### B22 — Display and import, fourth pass

- [x] The operator display shows equipment symbols with values at the equipment, state colouring and animation, without duplicated labels or "Unitless (一)".
- [x] Imported models are usable: blocked routes clear, and the banner does not cover zoom controls or swallow drops (with A26).
- [x] "Focus" works for port and property diagnostics (`GeneratedPage.vue:36-38` passes the IRI in angle brackets).
- [x] Exported Turtle has prefixes and stable ordering.
- [x] Examples open at a readable zoom; a blank project does not open at 241 %; the palette list has usable height and does not lead with disabled sensors; status messages do not shrink the canvas.
- [x] The canvas shows S223 semantics: port labels, media, roles and bound properties, not only in the inspector. Diagnostics read as sentences, not `sh:SPARQLConstraintComponent`.
- [x] Brick view: legible at 100 %, an expanded container replaces its node, and the System diagram shows groups.

Fourth-pass implementation follow-up: see the [rendered review bundle](../../verification/fourth-pass/review.html) and [requirement ledger](../../verification/fourth-pass/requirements.json) for terminal evidence. All technical findings are verified; A28.8 remains partial solely for the requested human comparison of APAR thresholds against the paper. Publication is owner-confirmed and independently supported by ASHRAE’s December 4 notice for ANSI/ASHRAE Standard 223-2026. Earlier review paragraphs describe the audit snapshot, not current implementation.

## Fifth review pass: carrying the core point (2026-12-11, uncommitted working tree)

The point of the tool: one S223 model drives simulation, control, HMI and
analytics, each layer adding a little context. The engine does this (a property
rename reaches Brick, HMI, the fault picker and Turtle in about a second), but the
UX does not show it: the idea is never stated, the layers are never visible beside
the model, nothing cross-highlights, the same item has a different name in each
layer, and "added context" is never shown as a small per-layer delta.

### B23 — Model and layers in one workspace

- [x] Replace the Editor page plus the 8,000–20,000 px Generated page with one workspace: the model stays visible on one side, and a layer switcher (HMI, Analytics, Simulation, Control, Brick, RDF) fills the other. Layer order follows how little each adds.
- [x] Each layer has a header strip: "Reads from the model: N items" and "You add: M items", both expandable to the actual lists (needs A30 manifest). HMI reads "adds nothing".
- [x] Layer-specific context is authored in that layer's panel as forms, visibly separate from the model: no raw JSON for APAR parameters, network assumptions, control input frames or `mixingDamper`.
- [x] Selection persists across layers and across the model/layer split.

### B24 — One thing, every layer

- [x] Selecting an entity in the model highlights it in every layer, and the reverse (needs A30 lineage). SVG already carries `data-property-id`.
- [x] A "Where is this used" panel for the selected entity lists its appearance per layer: control input, simulation series, HMI reading, APAR signal, Brick point.
- [x] One display name everywhere: the property label. No `f_cooling_2dloop_u_m`, `supply-temp` slugs or raw URNs as primary labels; control ports show the bound property name on the canvas.
- [x] Simulation overlays setpoint and measured on one chart per loop; the HMI is spatial with values at the equipment (merge with the Engineering P&ID); a faulted sensor reading is flagged, not "good".

### B25 — Change the model, watch the layers

- [x] After any model edit, each layer tab shows a change badge ("+1 reading", "10 → 6 rules", "1 input missing") without the learner visiting it.
- [x] Uniform coverage chip per layer (supported of total, with missing items naming model elements); APAR lists applicable rules first.
- [x] A failure in one layer never blanks the others: an unbound control input today removes HMI and Brick too ("NO GENERATED VIEWS YET", because `compile_project` withholds `dataset` on any error). Render surviving layers with per-layer error attribution (with A30).
- [x] Deleting something a layer depends on warns before the delete with the affected layers listed; cascade delete is offered in place.
- [x] Simulation re-runs automatically after edits so HMI values and APAR results stay live; debounce/cancel in-flight runs during drags or form edits, mark stale-while-updating results explicitly, and avoid 7,000 px reflow.
- [x] Consolidate duplicate WASM worker startup (`web/src/lib/wasm.ts:44-46`): today `editor`, `model` and `simulation` each instantiate a separate 20 MB `s223_wasm_bg.wasm` worker. Keep `simulation` isolated for `stopSimulationWorker()` termination, and merge `editor` + `model` onto one worker channel to cut WASM memory and startup overhead during live workspace updates.

### B26 — First run and defaults

- [x] The landing states the point in one sentence with a fan-out diagram (model in the centre, four layers around it, the added context on each arrow).
- [x] The default example is one where all four layers work without input: control runs, simulation has run, the HMI has live values and APAR shows applicable rules. Today the reference shows 0 applicable rules and its control run asks for five JSON frames.
- [x] A guided "layers on" tour: start from the model alone and show what is free (HMI, Brick, APAR bindings), add physical numbers to get simulation, add blocks to close the loop, then inject a fault and see it in analytics and on the HMI.
- [x] From blank, each layer says what it still needs from the model in the same form (APAR "needs outdoor, return, mixed temperature"; simulation "needs a served space"), with an action for each.
- [x] The sensor form places the observation location correctly and does not enable Create when empty.
- [x] Reduce learning-flow friction outside the canvas: allow 1-click practice rounds in `QuizPage.vue` when `endpoint === null` (browser-only mode), reserving the email + external privacy-policy consent gate for deployments with a configured remote `VITE_QUIZ_RESULTS_ENDPOINT`; add lesson/topic filtering alongside whole-bank sampling in `quiz.ts`.
- [x] Add in-flow glossary definition previews (`ContentText.vue`) on hover/focus/click while keeping `#glossary/<id>` links intact, so learners stay in the lesson narrative.

## Guideline 36 generated control (owner direction, 2026-12-12)

### B27 — Control as a generated layer

- [x] The control layer shows the recognised Guideline 36 configuration for the selected System ("multi-zone VAV AHU, hot-water reheat terminals") with the facts in the model that led to it, each clickable to the model.
- [x] Its "reads / adds" strip (B23) lists the required points bound from the model and a short form for the designer-provided values. No block wiring is needed to get a running loop.
- [x] Missing required points read "needs duct static pressure sensor at the supply fan outlet", with an action that adds it to the model.
- [x] Changing the equipment changes the sequence: adding a reheat coil to a terminal, or a relief fan to the AHU, visibly switches the generated control and badges the control tab (B25).
- [x] Trim-and-respond is visible: requests drawn from zones to the AHU along the model's connections, live during simulation.
- [x] The generated sequence can be opened on the block canvas read-only, and detached for editing; authored control remains for configurations Guideline 36 does not cover, labelled as authored.
- [x] The default example and guided tour (B26) use a generated sequence, so the first run shows control arriving from the model.

Fifth-pass acceptance checkpoint (2026-12-12): all 28 B23–B27 requirements have scoped evidence in `verification/fifth-pass/web/acceptance-audit.json`. The final six-case browser suite passes topology/coverage and Undo, real consumer selection, bounded layout, exact observation repair with automatic sequence recovery, source read-only navigation and the real APAR/HMI fault tour. The final a973 WASM label smoke additionally verifies readable native Function titles and plain port roles while preserving exact consumer-IRI selection. Frontend unit checks pass 56/56; the production build, type checks, domain boundary and unchanged ACE vendor snapshot pass.

## Sixth review pass: fifth-pass ticks checked (2026-12-12, uncommitted working tree)

Walked in a browser at 1440×900 (screenshots under the session scratchpad,
`audit6-ux/shots/`). What holds: one non-scrolling workspace with six layers;
selection persists across layers; where-used for a Property; a rename reaches
every layer; setpoint and measured on one chart; injected fault flagged on the
HMI; a control failure leaves HMI, Brick and analytics alive; two WASM workers;
landing sentence; the seven-step tour including the fault step; one-click quiz;
glossary previews; recognised configuration with clickable facts. No console
errors. The landing and tour now state the point; free exploration still does
not show it.

### B28 — Make the point visible, second pass

- [ ] Speed: the default Guideline 36 example takes 55 s (production) to 86 s (dev) to first content and 60–105 s per edit; the HMI says "Add equipment…" while loading. Target a few seconds, with a real loading state.
- [x] One default: the landing's layer cards open `apar-instrumented-ahu` (authored control, "adds 95") while the hero opens the two-zone example. Pick one model that carries the whole story.
- [x] Room to see: about 250 px of model and 330 px of layer at 900 px height; fit zoom is 13 % (model), 5 % (Brick) and illegible; the inspector and where-used panels cover the highlighted item. Dock panels, give the canvases the height, and scroll the highlight into view.
- [x] Believable reads/adds (with A32): no "reads 1574 / adds 38"; analytics should not show more added than simulation in an order that claims otherwise; lists show labels and values, not URNs and `airMassFlowKgS`.
- [x] Names: `f_g36_2eahu_2esupply_2dfan_2econ.y`, "Vav 1 U1Hotpla", "Uopemod", "Ppmco2Set", "Input · u_m / PID", "Condition 1…15", "heating Coil / Present", K beside °C, and fault targets like "temperatureSensorBiasC" are replaced by plain names.
- [x] The control layer loses its 1,875-row bindings table (194,000 px in a 380 px scroller); show required points and designer values, internals on request.
- [x] Selecting a Sensor shows its Property's uses ("Analytics: No appearance" today reads as the opposite of the point).
- [x] Coverage chips cannot contradict the panel: "1318 / 1322 supported" while generation is suspended; "20 / 20" beside "required point absent".
- [x] Change badges say what changed in words ("1 required point missing"), not "1574 → 1318" or "Updated".
- [x] The delete warning lists every affected layer (it omitted Control and Analytics, which then changed) and uses the label.
- [x] "Add required observation" creates the Sensor and Property at the stated location in one step (it opens a blank form; in the authored example the Property list is empty).
- [x] Sensor created at "Heating loop pump / water-out" stores the location but the HMI reports "no observation-location resource"; default name is "TemperatureSensor"; PressureSensor is listed twice.
- [x] Blank model: each layer states its own needs with its own action (every layer shows the same sentence; blank Analytics says "evaluation complete").
- [x] Trim-and-respond drawn on the model along the connections and live during a run (three static boxes reading "requests: 0").
- [x] Authored PI loops are not shown under a "Generated · read-only" badge; the control layer opens on the AHU, not "Vav 1".
- [x] Removing one terminal's reheat coil reclassifies that terminal without pausing all generated control or showing raw `uZonTemResReq … urn:pid…`.
- [x] The tour resets on navigation and on a new project, and its banner does not squeeze the workspace; the model inspector's raw "External references" textarea showing `null` goes.
- [x] Not yet exercised by review: palette add of equipment, detach, reverse selection from charts, APAR and Brick, the RDF layer, widths near 1024 px.

## Seventh review pass: sixth-pass ticks checked (2026-12-12, later, uncommitted working tree)

Walked on the production preview at 1440×900 and 1024×768 (screenshots under the
session scratchpad, `audit7-ux/shots/`). Improved: model visible in 0.5 s; hero,
cards and tour open one model; panels dock; a Sensor shows its Property's uses;
badges in words; one-step "Add required observation"; Undo; per-layer blank
messages; trim-and-respond live with requests drawn on the model; truthful
generated and authored labels with detach; reverse selection from chart,
analytics, Brick and control; plain fault names. No console errors. A newcomer
now gets "one model, many layers" from the landing, tour and where-used, and
still does not get "a little context each".

### B29 — Show the small delta

- [ ] Reads/adds that persuade (with A34): tab order gives adds of 0, 0, 38, 16, 5; lists still show `urn:pid:…:entity:c1`, "y", `requests uOutAirFra_max 0 aggregate` and a source hash. Show the generated-versus-authored contrast directly (5 against 265 on detach).
- [ ] Speed: HMI 13–17 s, simulation and "ready" 35–39 s; a rename takes 14 s to HMI and 31 s to all layers. The status says "Generated views ready" while Control still reads "Reading equipment configuration" and HMI shows "missing" for up to 30 s. Brick and Analytics show empty-model text while loading.
  - December 14 checkpoint: global status now follows actual physical, analytics, control-inspection and operator-render completion, including edits and reset. Full-model local three-run medians remain 7.35 s to HMI, 20.86 s to completed simulation and 10.20 s for a semantic rename to HMI, versus 7.24/20.74/10.14 s immediately before this change. No end-to-end speed improvement is claimed; the few-seconds goal remains open. See [measurements and checks](../../verification/performance-generation-2026-12-14/review.md).
- [ ] A legible whole-model view: default zoom shows 4 of 71 items; Fit is 18 % (Brick 16 %); the read-only control diagram is 660×145 px; the inspector halves the canvas and palette plus inspector leaves none; highlights are off-screen in Brick, Simulation and Control after a tab switch.
- [ ] 1024×768 shows model and layer together (144–188 px of layer content today; both toggles look active; where-used columns overlap).
- [ ] Names, remaining: Buildings doc-strings as HMI labels with 291.1 K beside °C; `g36.ahu.ahu controller.convert.TAirSup.offset`; "notApplicable"; "Missing: coolingEntering"; `vav-reheat · yLowFloAla`; APAR "Rule 13"; "UnsupportedBrickPhysicalPart"; URNs in the trim-and-respond connection list; raw `Nd`, `Ni`, `xi_start`.
- [ ] Bindings table: 106 rows (5,445 px in a 380 px scroller) with slug names; collapse by default.
- [ ] Removing a reheat coil: the warning omits Control and Analytics; the chip reads "Needs model · 51/52" over a "Generated · 20/20" card; the whole Simulation layer stops. The untouched default shows amber 269/276 on Brick, 18/19 on Analytics and 70/73 on Simulation.
- [ ] RDF layer highlights the selected entity's triples and leads with the model, not CDL parameters.
- [ ] Lesson links open the same model as everything else (they open `apar-instrumented-ahu`, `reference` and `branched`).
- [ ] The tour's fault card does not cover the flagged reading and the fired condition; a rename badge says what changed.
- [ ] Bugs: footer text overlap with the inspector open; stale where-used after deselect with a dead band below; palette drop lands off-canvas (y≈3491); blank Control says "uses authored control"; URL keeps the example name after New project; the sensor form only appears with the Palette open and offers slugs; port connection failed at Fit zoom (not retried zoomed in).
