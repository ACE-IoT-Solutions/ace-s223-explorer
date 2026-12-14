# Web follow-up evidence ledger

The user-authored B10–B16 scope is preserved in `docs/plans/02-web-app.md`.
Root owns `verification/followups/requirements.json`; this ledger records frontend
dependencies and witnesses. An audit or narrow regression check does not complete a gate.

## Execution order

1. M6: agree A12 schema, implement Rust operations/state/catalogs (B15), remove TS
   semantic/layout duplicates and consume accepted field choices and TriG exchange (B10).
2. M7: consume A15/A17 for Brick composition/collapsed navigation (B11) and the
   user-wired function canvas (B12). Evaluate sibling reuse before implementation.
3. M8: share A13 SVG/line contracts for P&ID gestures (B13), consume Rust A16
   operator/fault presentation (B14), implement C8-driven portal parity (B16).

## Agreed contracts and audit

- `contracts/editor-api.md`: command/state/catalog boundary and responsive preview plan.
- `contracts/followups-a12.md`: producer-owned roles, boundaries, property links and exchange.
- `verification/b-followup-reuse-audit.md`: concrete sibling component reuse decisions
  and complete learning-framework parity gaps. B12.5 investigation is recorded;
  root must review it before a verified checkbox is claimed.
- Root accepted the executable-semantic guard interpretation: allow cited teaching
  prose/data and generated contracts, while negative executable fixtures must detect
  ontology IRIs, semantic mutations/rules, and geometry duplication.

## Requirement and acceptance ledger

### B10 — Editor corrections

Dependencies: **Depends on:** A12. **Size:** S. **Milestone:** M6..

- **B10.1 — unverified.** Offer only media the compiler accepts; the port editor lists "electricity" and "control", which fail with `UnknownMedium`.
- **B10.2 — unverified.** Rename the editor's "role" (inlet/outlet/bidirectional) to "direction" and add an S223 role picker bound to `hasRole`.
- **B10.3 — unverified.** Quantity kind and unit pickers from pinned QUDT instead of free-text IRIs.
- **B10.4 — unverified.** Rename "+ Add zone" to match what it creates, or create an `s223:Zone` once A13 supports it.
- **B10.5 — unverified.** Add a load control for `system-only-air-handler.json`, which lessons and glossary refer to.
- **B10.6 — unverified.** Setpoint link, boundary-point and role editing for the A12 schema changes.

**Acceptance — unverified:** no control in the editor can produce a value the engine rejects by construction.

### B11 — Brick classes as containers and a Brick-level view

Dependencies: **Depends on:** A17. **Size:** L. **Milestone:** M7..

- **B11.1 — unverified.** Palette section of Brick container classes (AHU, VAV, Chilled_Water_System, Hot_Water_System, HVAC zone and others A17 supports); dropping one creates a frame that S223 components are composed inside.
- **B11.2 — unverified.** Show, for a selected container, the S223 Equipment or System it compiles to.
- **B11.3 — unverified.** A Brick-level diagram: containers collapsed to single nodes with Brick class labels, `feeds` edges between them, Points listed per entity; expand a node to reveal its S223 internals.
- **B11.4 — unverified.** Navigate within the Brick view; selecting an item must not switch back to S223.
- **B11.5 — unverified.** Export Brick Turtle.
- **B11.6 — unverified.** Remove the dead `brickContainers` paths that B11 supersedes and correct `contracts/semantic-mapping.md`.

**Acceptance — unverified:** a user builds the reference AHU from a blank canvas starting with a Brick AHU container, sees AHU feeds VAV feeds zone in the Brick view, and round-trips the exported Brick through an independent validator.

### B12 — Function block canvas

Dependencies: **Depends on:** A15. **Size:** XL. **Milestone:** M7..

- **B12.1 — unverified.** Block palette from the `cdl-blocks` registry with search and categories.
- **B12.2 — unverified.** Place blocks on a control layer; drag wires between block connectors with type checking; edit parameters.
- **B12.3 — unverified.** Bind block inputs and outputs to S223 properties by dragging to the owning equipment, drawn as signal lines on the P&ID.
- **B12.4 — unverified.** Show the generated CDL composite beside the wiring and highlight correspondence both ways.
- **B12.5 — unverified.** Evaluate reusing ace-cdl-explorer's block diagram components before writing new ones.

**Acceptance — unverified:** a user wires a two-loop sequence (for example heating and cooling valve sequencing) with no form-only steps, and the exported CXF matches what the canvas shows.

### B13 — P&ID symbols and line conventions

Dependencies: **Depends on:** A13. **Size:** L. **Milestone:** M8..

- **B13.1 — unverified.** Shared SVG symbol library used by the editor and by `s223-graphics`: fan, coils, dampers, two- and three-way valves, filter, pump, heat exchanger, boiler, chiller, cooling tower, terminals.
- **B13.2 — unverified.** ISA-5.1 instrument bubbles with tag letters for sensors and controllers, attached by a leader to their observation location.
- **B13.3 — unverified.** Line types: distinct duct, pipe by service (chilled, hot, condenser) and signal lines; flow arrows; orthogonal routing with on-canvas waypoint dragging.
- **B13.4 — unverified.** Drag wires between ports and drag from the palette; multi-select, copy/paste, connection deletion by key.
- **B13.5 — unverified.** Scene contract carries medium and line class per line.

**Acceptance — unverified:** a reviewer familiar with HVAC schematics identifies every component and medium in the reference drawing without reading labels.

### B14 — Generated graphic as an operator display

Dependencies: **Depends on:** B13, A16. **Size:** M. **Milestone:** M8..

- **B14.1 — unverified.** Reflect FDD results and abnormal values with reserved colour; show stale or missing values distinctly.
- **B14.2 — unverified.** Human-readable units, never raw IRI tails such as "UNITLESS".
- **B14.3 — unverified.** Value injection moved into Rust scene generation.
- **B14.4 — unverified.** Theme the graphic with the portal tokens instead of a fixed light background.

**Acceptance — unverified:** fault injected in simulation is visible on the graphic at the affected equipment.

### B15 — Domain logic out of TypeScript

Dependencies: **Depends on:** A12. **Size:** M. **Milestone:** M6..

- **B15.1 — unverified.** Expose these as WASM edit operations that return the next document plus diagnostics.
- **B15.2 — unverified.** Delete the TypeScript duplicates; keep pointer handling and rendering only.
- **B15.3 — unverified.** A check that fails the build if S223 or Brick terms appear in `web/src` outside generated types.

**Acceptance — unverified:** the editor's semantic behaviour is unchanged with the TypeScript rules removed.

### B16 — Portal parity with the sibling portals

Dependencies: **Depends on:** C8. **Size:** M. **Milestone:** M8..

- **B16.1 — unverified.** Inline glossary links in lesson prose; show lesson titles, not raw ids such as "lesson-2".
- **B16.2 — unverified.** Lesson components for Turtle snippets, figures and embedded interactive demos.
- **B16.3 — unverified.** Quiz topic and difficulty fields.
- **B16.4 — unverified.** Public project schema, agent guide, `robots.txt`, sitemap, favicon and manifest; rewrite `llms.txt` around tasks.
- **B16.5 — unverified.** A learner-facing "supported subset" page generated from the A13 coverage table.

**Acceptance — unverified:** side-by-side review against ace-hmi-primer and bacnet-network-calculator finds no missing learning-framework feature.

## Current checks

No new runtime capability is claimed. Baseline B0–B9 evidence remains historical.
Native/WASM compilers are scheduled with A. Edits remain isolated; there are no
deployment, receiver scope, or endpoint changes.

## Added user steering: routing and visual identity

Distinct S223 node and block visuals are required. Sibling routing/interaction
behavior is reused through the Rust layout path, not copied CDL visual identity.
The eight concrete geometric/browser witnesses and hard-clear routing requirement
are recorded in `b-followup-reuse-audit.md`; these reopen routing acceptance until
they all pass in each view. The user subsequently required an independent RDF-derived
engineering layout for Generated; only the generic routing algorithm is shared.
Editor coordinates and authored route hints must not influence Generated layout.

## B16 implementation checkpoint

- Inline glossary links, human-readable related lesson titles, stable section anchors,
  escaped Turtle excerpts, responsive figures and worked-example panels are implemented.
  `b-rich-lesson-browser.log`: 4 focused Chromium flows pass across all 10 lessons,
  including 390px overflow, exact source text, loaded labelled figures, section reload,
  glossary focus and existing completion persistence. Images:
  `b-rich-lesson-source.png`, `b-rich-lesson-worked.png`.
- Quiz topic/difficulty chips use the authored bank metadata. Answer review links to
  the exact authored section, with lesson title and heading. Consent/progress/delivery
  behavior was not changed. `b-portal-parity-browser.log`: 2 focused flows pass,
  including this linkage and the public coverage/resources flow.
- `project-schema.json` is mechanically generated from Rust-generated TypeScript
  serialization aliases, with explicit failure for unsupported contract syntax.
  It describes structural serialization, not ontology conformance. The agent guide,
  task-based llms.txt, robots, sitemap, favicon and manifest are packaged locally.
- `supported-subset.json` is a deterministic projection of `a13-catalog.json`;
  the learner page explains template availability separately from simulation support.
  The page performs no model inference and does not initialize WASM.
- **Still open:** embedded interactive lesson demos; full sibling parity review;
  final full-suite/production checks after concurrent contracts/content freeze.
  The individual top-level checkboxes remain unverified until their complete scope
  and final integration gates pass. New public assets have not been deployed.

## Native editor source checkpoint (not yet an available API)

`pid-model/src/editor` now contains a generic hard-clear router (9 passing focused
native tests in `b-editor-router-tests.log`) and draft command, creation, field,
deletion, subtree-movement, node/frame/route/leader modules. These new semantic
modules remain unreferenced until the coordinated native compile checkpoint.
Tests and actual WASM/browser integration are still required. Existing TypeScript
rules have not yet been deleted; the architectural guard deliberately reports them.

The QUDT generator emits pinned quantity/unit relationships and affine conversion
metadata, shared through `s223-model::qudt` for editor and FDD use. Conversion source
tests distinguish absolute temperatures from deltas and reject unsupported units;
the latest additions await A's native checkpoint. No timing or coverage claim is
inferred from source presence.

## B17/B18 second-review scope and native mount checkpoint

The second-review B17 and B18 packages in `docs/plans/02-web-app.md` are included in scope. Their acceptance remains open.

- NativeInspector/NativeField now replace the old live form. The real browser verifies accepted media, separate direction/semantic role, QUDT choices, exact AHU outlet observation location, and Brick navigation that retains the active mode.
- NativePalette consumes actual Rust equipment, controls and Brick recipe catalogs. Equipment availability is supplied by A20; no TypeScript whitelist is used. Current unverified templates stay disabled. Control canvas wiring and complete parameter authoring remain open.
- `export_brick` is connected through the actual worker, with raw Turtle transport. No RDF is constructed in TypeScript.
- Deleted the old TypeScript editor/containment/System/frame helpers and unused physical/System/Brick form/rendering components. Their implementation-mirroring tests are replaced by tests against the actual WebAssembly operations and native regressions. The executable-semantics guard is green and required by `npm run build`.
- Native New project, per-axis frame movement, parent-side contained-component choices, and authored waypoint add/move/remove use the same Rust edit interpreter as pointer previews. Computed router vertices are kept separate from authored hints.
- Equipment frames now prefer48-unit interior margins, with neighbor limits preserving saved poses. Full name/type headers are sized/wrapped natively. Native31-test gate passes; browser checks at45/100/180% and a long unbroken name pass. Saved reference11routes/22attachments and branch21/42 still pass.
- Current actual module SHA `e20ee19d2887108ce68f1c1fa74b4884f4ec42529fea32d03afa130468361f82`, worker protocol revision3. All39 web unit checks and the guarded production build pass. This is a bounded checkpoint, not a full-suite or all-workplan completion claim.

B18 still requires broader editor/engineering symbols and instrument tagging, control/signal geometry, flow/waypoint/multiselect/copy/paste UX, and operator/APAR visualization. Generated engineering layout is independently RDF-derived per the latest user instruction; shared editor coordinates are not an acceptance condition.

## Additional verified browser flows before controls-module promotion

Against actual e20ee19d protocol3 (not the source-only protocol4):
- APAR primary library loads all28 native definitions and evaluates empty evidence into28 native applicability/state results. No fabricated healthy/fault result; threshold examples remain separate.
- Compiled editable TriG dataset reimports after New project with all canonical equipment, connections, properties, sensors, Functions and wires preserved.
- Lesson4 embedded RDF check starts the actual engine only on Run, returns a semantic report and retains browser-stored editor data.
- Named authored Hot-water plant route imports through the actual native migration path.
- Pinned published Open223 VAV RDF remains read-only/preserved and generates an independent P&ID retaining the original source IRIs. The source panel shows that imported graph rather than unrelated cached project Turtle.

Reproduction: browser tests `apar.spec.ts`, `editor-advanced.spec.ts` (TriG test), `lesson-evidence.spec.ts` (embedded demo), `examples.spec.ts`. New source protocol4/controls/sensor components are gated on actual module payload/entrypoints until the coordinated rebuild; these flows must be rerun after final promotion.

## Native control, contextual sensor and ACE component checkpoint (protocol4)

The actual module SHA is `90dee595025b9807862938df5fe27945043b44020e899dc85814fd4c0fd88421`; its loaded capabilities report protocol4 and Project fingerprint `148f41bf097a6609`. Native editor57 tests passed (`b-native-authoring-host-native.log`), mechanical editor DTO export passed, and the actual module build completed42.12s (`b-native-authoring-host-wasm.log`). Four standard-PID primary documents were promoted only after checking every hash in `followups/standard-primary-promotion.json`; earlier7ba module/legacy-primary proofs remain historical checkpoints.

`b-native-ace-browser.log` records8/8 actual Chromium flows: topology creation through native recipes, port drag connection, export, rename/keyboard move/undo/restore; invalid imports and diagnostic focus; narrow portal routes; real ACE modal focus trap and trigger restoration; consecutive registry block creation, typed parameter3.5, shared-source fan-out through two native orthogonal wires and atomic undo/redo; contextual Sensor equipment/descriptor creation at exact `ahu:supply-air-out` and one undo; pinned inspector choices; Brick source navigation and actual Brick Turtle export. `b-native-ace-unit.log` records43/43 tests. Screenshot `b-native-control-fanout.png` demonstrates the native control layer, separate equipment and control visual identities, native joined signal fan-out, and ACE controls.

Editor/native controls now use the exact vendored ACE Button, Field, TextInput, NumberInput, MultiSelect, Badge and Modal components. Numeric block parameters and camera zoom use the shared44px stepper component. Property numeric values have a native `nullableNumberText` presentation descriptor; Rust still owns lexical numeric validation and unit changes. Native `authoringHost` is independent of canvas focus, so adding another block while a control/property/CP is selected does not fabricate a browser-side owner resolver. The original custom editor modal implementation and obsolete editor/form CSS were removed; keyboard focus behavior is retained around the shared modal.

The geometry suite is being migrated to the active NativeCanvas with actual45/100/180% transforms and screen-space endpoint checks. Full development/production coverage has not yet passed this expanded implementation. B14 operator rendering, typed standalone control simulation UI, broader symbols/ISA tagging, and remaining B17/B18 interaction requirements are still open. The source architecture guard passes with native editing helpers replacing the former semantic TypeScript modules; instructional source-cited prose remains intentionally allowed.

## Operator, typed control execution, and sensor audit checkpoint

The actual operator module `252a2a2c154be8d8102e3cdfe42e8fd612d2dc17a40810b72fc94d296430dfbd` is recorded in `b-native-operator-module.json`; its43.67s build is `b-native-operator-wasm.log`. `b-operator-browser.log` passes the real instrumented AHU flow: a physical mixed-temperature sensor bias of10°C produces native simulation samples, graph-discovered APAR bindings produce Rule27 fault, and native SVG marks exactly one AHU handler. A healthy0°C rerun reports healthy without a handler alarm. All17 native readings remain good independently of the alarm; advancing the sample clock produces17 stale readings, and reset produces17 missing readings. Native-size scrolling, fit and native-size restoration were checked at900px. The frontend no longer parses/modifies SVG or derives units/values/alarms. The native renderer owns those outputs. Screenshots `b-operator-physical-fault.png` and `b-operator-physical-fault-fit.png` are cropped actual viewports.

`b-control-runtime-browser.log` passes all four authored control sequence models through real RDF compilation, exported-CXF execution,240 typed samples per sequence, exact input identity/time alignment and JSON download. The standalone run is clearly separate from physical simulation. Five conformance corrections were hash-verified against `followups/conforming-fixture-promotion.json` before promotion; missing fan command and unused plant interface declarations were repaired in source rather than bypassed.

`b-native-ace-drag-browser.log` passes fan, three-port DomainSpace and four-port coil drags at100/45/180% with pan, preview/release attachment, all orthogonal routes and undo/redo. `b-native-palette-drag-browser.log` passes real HTML palette drag at180%+pan, preserving the actual transformed drop point and one undo/redo. Native editor service conventions and authoritative control palette categories passed61 editor tests; graphics passed29 tests. Their fresh mechanical declarations are exported, but the held252 module predates these latest operations/presentation additions and the new Brick-level diagram. They are not yet claimed as actual browser features.

The earlier contextual Sensor browser check was only a geometry/transaction proof, not a conformance proof. A subsequent official audit exposed inverse `observes` max1 and a motion-sensor property-class restriction; that earlier check must not be used to claim conforming sensor creation. Native source now rejects duplicate observers and incompatible quantitative/enumerated sensor-property assignments, filters candidates/actions/host choices through the pinned Rust helper, and preserves the original document on rejection.62 editor tests plus3 general cardinality tests pass (`b-native-sensor-kind.log`, `b-native-observation-cardinality.log`). The revised browser flow explicitly authors a distinct measurement Property at the real AHU outlet and requires a complete0-finding SHACL result. It awaits the next coherent module plus the19-context/18-class audit owned by A.

B11 native projection24 tests now cover transparent bookkeeping project roots, actual collapsed/expanded container flows, exact evidence, native long-label dimensions and typed Point rows. The frontend is authored and gated on the actual `brick_diagram` export; its browser acceptance is still pending. B13 clipboard/multiselect and shared glyph/ISA work remain open; source drafts are not runtime completion evidence.

## Protocol 5 integration checkpoint

Actual module `657040aed91af34b5f49f5c7f3d038cbcc0eef372169b3fd597343e24e2cf7dc`
was built in 48.05 seconds and recorded by the binary-identity manifest. The
module is held unchanged while current browser and independent oracle checks run.

- `b-protocol5-sensor-browser.log`: distinct observed Property at exact AHU outlet,
  existing-observer exclusion, contextual creation, official SHACL zero findings,
  and one undo pass. Endpoint hit targets now reserve port circles from both
  physical connection and observation-leader hit strokes; visible paths are unchanged.
- `b-protocol5-control-1280-browser.log`: actual pointer hits, two native wires,
  typed parameter, shared Property identity and undo/redo pass at 1280×900.
  The drag helper scrolls normally before measuring ports; no forced events or
  injected edit operation substitutes for the gesture.
- `b-protocol5-c10-control-browser.log`: frozen-source full control lab also passes
  actual Turtle/CXF/composite exports. Earlier hot-reload-overlapping runs are not
  accepted evidence.
- `b-protocol5-clipboard-browser.log`: Shift-select two equipment roots, opaque
  native copy/paste, exact native created targets, unique IDs, unchanged originals,
  and one undo/redo pass. Control/mixed multi-drag and cross-project browser coverage
  remain pending.
- `b-protocol5-brick-browser.log`: Brick draft drag/regeneration/undo/redo, current
  inspector choices and source navigation/export pass. Basic collapse/expansion
  and exact VAV→DomainSpace endpoint pass in `b-protocol5-brick-native-browser.log`.
  The added 40-wide-character actual-font test fails with −73.22 world-pixel right
  padding; duplicate collapsed Point rows and false expanded-frame enclosure of
  unrelated nodes are assigned to the native producer. B11.3 remains open.
- `b-protocol5-web-unit.log`: 46/46 pass. `b-protocol5-web-build.log`: build passes.

The per-number B10–B18 requirement ledger now distinguishes checked implementation
items from open acceptance. Shared glyph/ISA completion, remaining gestures, full
browser migration and independent human acceptance are not claimed complete.

## Shared glyph / Brick / PhysicalSpace actual-module checkpoint

`b-coherent-glyph-brick-wasm.log` records the 47.98-second build of actual
`24c2a22b358c3e899b762a4ec1f10b5b7f09b42ec3efa3901e9d005a91fbe2c5`.
The worker protocol remains 5 and every RPC still checks exact binary identity.
Native Control tags and native trace unit labels are rendered directly; frontend
trace IRI-tail formatting was removed. Zoom input layout now reserves enough width
for the shared 44 px steppers, three digits and the unit suffix.

- `b-coherent-native-integration-browser.log`: 12/14 pass, including native
  PhysicalSpace creation, property and control binding, port wiring, waypoint/key
  deletion, undo, readonly graph preservation, exact editable TriG roundtrip,
  distinct Sensor SHACL-zero workflow, native control fanout, typed clipboard,
  long-name Brick bounds and actual System-hosted readings. The two failed System
  movement cases led to a native fix; they were retained, not skipped.
- Root confirmed that the positive group movement intersected an external physical
  VAV body. The equivalent left/up movement now exercises the same transformed
  gesture and undo without requiring a collision-unsafe route. Sensor contraction
  remains unchanged and requires exact current attachment.
- `b-coherent-gestures-generated-browser.log`: 14/15 pass, including all generated
  exports, lazy WASM and saved-model restoration, actual traces/operator readings,
  source/inference/report downloads, readonly preservation, native Brick grouping
  and repeated-W bounds, waypoint drag at 45/100/180 percent with pan and one undo,
  and authoritative registry family/search controls.
- The remaining split test was corrected to respect all explicitly prescribed
  throughflows: first assert the contradictory request is rejected, then explicitly
  set the two fan rates consistently with the new split. The resulting actual
  browser test passes (`b-coherent-branched-split-browser.log`).

New contextual FCU and Actuator APIs and multi-Control Translate are a subsequent
coordinated native batch. The held module is not claimed to implement them.
