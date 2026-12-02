# B2 full editor and generated-view handoff

Verified 2026-12-02. This supersedes the first batch's missing editor/generator UI
inventory. It does not assert production SHACL integration or a hosted deployment.

## Delegation and ownership

The B coordinator ran parallel `gpt-6-luna` workers `artifacts_ui` and `editor_b2`.
The first implemented actual generated views; the second implemented catalog-led
authoring, exchange and accessibility. The coordinator owned the WASM channels,
shared state, Rust-generated type aliases, integration tests, failure review,
lazy startup, saved-project ordering and final verification.

Root's completed B8 quiz work remains intact; see [b8-quiz.md](b8-quiz.md).

## Implemented behavior

- Authoritative Rust equipment and control catalogs replace the static TypeScript
  equipment catalog. Port direction, quantity kind, physical unit, required status
  and actuation-target metadata are visible in control wiring.
- Property/sensor/control creation, editing and removal; distinct required control
  bindings and an actual valve-owned output property; zone creation with a linked
  DomainSpace; waypoint edits; source-linked derived Brick view and focus.
- Pointer drag commits one undoable move; pan, zoom and fit; keyboard movement;
  stable draft inputs prevent unrelated compile updates from erasing text.
- Turtle imports use Rust's lossless editable recovery when possible. Arbitrary
  RDF remains read-only, with all graph data downloadable and separately persisted
  across reloads. Failed/future project imports preserve the current document.
- Actual Rust-generated Brick projection, P&ID scene/SVG, FDD rules/evaluation,
  CDL/CXF/Modelica exports, and supported topology simulation render in the portal.
- Generated symbol values match actual simulation series by property ID and unit;
  the sample slider updates the graphic and binding table. No synthetic trace or
  TypeScript physics is substituted for the returned model output.
- Simulation exposes all 13 assumptions, including prescribed return-air temperature.
  Its dedicated worker is terminated by Stop and can restart. Project changes
  invalidate stale artifacts, simulation and FDD results.
- Learn/Glossary/Quiz do not load WASM. Editor/Generated initialization is idempotent;
  generation awaits saved-project restoration instead of generating the default
  reference and presenting it as the saved model.
- Readable model-facing controls, keyboard focus trapping/restoration for dialogs,
  accessible SVG card/port controls, focusable scrollable output, and repaired
  source-label contrast. Automated accessibility checks contain no rule exclusions.

## Reproducible gates

Run from `web/`, after building the actual Rust module with `sh scripts/build-wasm.sh`:

```sh
npm run build
npm test
npx playwright test
npx playwright test --config playwright.production.config.ts
```

Final coherent run passed:

- Vue type checking and Vite production build.
- **14 unit/client/receiver/content checks**.
- **17 development Chromium flows**: 4 learning/quiz, 4 editor baseline including
  keyboard dialogs, 3 advanced editor/exchange, 5 generated/runtime, 1 automated
  WCAG A/AA scan across all five routes.
- **13 production-preview Chromium flows** against the built `dist/`, including
  actual emitted worker/WASM asset paths. Remote quiz acknowledgements remain in
  the development fixture server with mocked transport, not a live receiver.

The generated/runtime flows prove graph-derived exports and source edits, lazy
loading, saved-model startup ordering, actual simulation trends and point binding
scrubbing, healthy/fault/unknown FDD results and unit mismatch, unsupported water
topology diagnostics, and actual pending worker cancellation followed by restart.
Advanced editor flows prove real property/control/sensor creation, distinct wiring,
zone/DomainSpace linkage, waypoints, pointer drag/undo, pan/zoom/fit, read-only graph
download contents and reload, editable Turtle roundtrip and derived Brick source focus.

Build output: main JS approximately **260.08 kB / 83.92 kB gzip**, CSS **46.27 kB /
9.33 kB gzip**, actual WASM **5,036.82 kB / 1,508.89 kB gzip**. WASM is lazy-loaded.
The Pages workflow now runs both development and built-production browser checks.

## Visual evidence

Coordinator inspected these actual production-preview captures:

- [Editor](b-reference-editor.png)
- [Generated graphic with bound simulation values](b-generated-graphic.png)
- [Simulation assumptions, returned trends and balances](b-generated-simulation.png)

All test-owned listeners on ports **4173, 4174 and 4183** were absent after the final
run. No persistent preview server or external deployment was created by this batch.

## Remaining cross-workstream work

- Production full SHACL validation/inference remains false/unproven until A4's
  actual backend integration and report UI pass. Structural success is not semantic
  conformance. B3 therefore remains open.
- Root identified a Rust SVG bounding-width issue clipping the far-right office
  label; root is correcting the backend after this handoff. Trend readouts retain
  raw precision and may be formatted to 2–3 decimals in the final polish.
- No live quiz endpoint or production Pages URL was configured or verified here.
  Live collection and hosted deployment remain separate required launch evidence.
- Automated accessibility scans and tested keyboard paths do not replace the final
  independent manual visual/accessibility and requirement-by-requirement audit.

The full goal remains active. This handoff makes no claim that all workstreams or
the production learning portal are complete.
