# B first-batch implementation and verification

Verified 2026-12-02 in the supplied local workspace. This is a foundation handoff,
not completion of Workstream B or the full learning portal.

## Delegation

The B coordinator used two parallel `gpt-6-luna` implementation workers:
`portal_shell` for shell/content views and `editor` for canvas/inspector helpers.
The coordinator implemented the actual WASM worker/client/project store, integrated
Rust-generated types, wrote browser tests and reviewed/fixed observed failures.

## Current source

- `web/src/App.vue`: ACE shell and hash routes; learning/glossary/lab/quiz content
  views consume `src/data/content.ts` with empty arrays pending Workstream C.
- `web/src/workers/engine.worker.ts`: actual generated Rust/WASM execution in a worker.
- `web/src/lib/wasm.ts`: request identity, failures and response timeout handling.
- `web/src/lib/project.ts`: shared project, import/migration, generation-safe compile
  results, local autosave with error messaging and undo/redo.
- `web/src/types/project.ts`: re-exports Rust-generated `contracts/generated.ts`;
  only WASM response envelopes/capability shapes remain locally declared.
- `web/src/components/EditorPage.vue`: palette/search, SVG place/select/drag,
  port connections, pan/zoom, keyboard positioning, JSON exchange, inspector,
  existing property/control binding edits, manual Brick grouping and diagnostic focus.
- `web/public/{llms.txt,capabilities.json}` accurately declare current limitations.
- `.github/workflows/deploy.yml`: build/test/Pages workflow from `deploy`, not executed remotely.

The reference fixture geometry was deliberately revised as source data (not a
runtime migration) to separate 154-unit cards: AHU at (80,30), air-path equipment
at x=80/290/500/710/920, y=200; water equipment/sensor at y=430. Existing browser
projects keep their saved layout. No equipment/connection/property semantics changed.

## Checks and observed behavior

- `npm run build` in `web/`: Vue type checking and production Vite build pass.
  Output: about 122.5 kB JavaScript (44.0 kB gzip), 36.6 kB CSS (7.7 kB gzip),
  608.7 kB actual WASM asset (220.2 kB gzip).
- `npm test`: 3 editor helper tests pass, covering catalog ports, local-id collision
  handling, and immutable layout updates that preserve other project data.
- `npx playwright test`: 3 Chromium end-to-end tests pass:
  1. Empty project → place fan and damper → connect ports → actual Rust compile →
     download Turtle and inspect real entity/connection predicates; rename,
     undo/redo, keyboard layout-X edit, reload and confirm saved document.
  2. Reject future-version import while preserving current project; import a
     structurally broken endpoint; actual Rust `MissingEndpoint` diagnostic focuses
     the connection inspector and disables Turtle export.
  3. All five routes load at 390px width without horizontal page overflow or
     JavaScript page errors.
- `verification/b-reference-editor.png` captures the current reference editor;
  the coordinator visually inspected it after correcting overlapping fixture cards.

An earlier browser run failed during an editor markup edit; the closing tag was
fixed and the full suite rerun successfully. Review also found and corrected a
Vue Proxy cloning error, inert search, excessive per-pointermove undo entries,
and missing keyboard movement before the passing checks above.

## Remaining acceptance, explicitly not delivered

- A0/A4 still gate official SHACL validation/inference. Current checks are project
  structural checks; the browser does not assert semantic conformance.
- Inferred Brick mapping/collapsed queries, graph-derived graphics/symbols and
  point bindings, FDD evaluations, CDL/CXF/Modelica exports, and physical simulation
  are unavailable until their actual Rust APIs are implemented and browser-tested.
- Connection routes and medium colors are displayed but no waypoint editor exists.
  Zones lack canvas shapes. Inspector edits
  existing properties/control bindings but does not create them.
- JSON dialog autofocus/Escape/return focus work by implementation; a complete Tab
  focus trap and broader accessibility audit remain. Pan/drag/zoom branches need
  direct browser assertions beyond current layout-X editing.
- Quiz shell has local scoring/revision-keyed round state and consent gate, but no
  authored bank, broad bank selection/mastery/history, or live receiver adapter has
  passed full browser verification. Workstream C owns authored content/receiver.
- No published portal or production deployment has been verified. The workflow
  configuration alone is not evidence of deployment.
