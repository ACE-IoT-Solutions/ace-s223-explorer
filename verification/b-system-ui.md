# System hierarchy UI verification

This earlier batch verifies the separately retained System-only example, now
`examples/system-only-air-handler.json`; the current default physical AHU is
covered in `b-physical-containers.md`. The example AHU is the authored S223 System `ahu`. Its member equipment remains
visible inside a derived frame; the editor does not synthesize an AirHandlingUnit
or new physical connection points. Optional legacy assembly equipment is preserved
in the document and inspector while its duplicate card is hidden.

The editor uses one draft coordinate document for cards, frames, member ports,
boundary anchors, continuations, and connection endpoints. Card geometry is
154×94; all port centers, including four-port coils, lie inside that height.
Direction and stable ID ordering match the native scene policy. Internal edges
retain actual member endpoints; crossing edges use the outermost exposed System
boundary. Dashed continuations preserve the visible path to the physical member
port, including legacy mapsTo leaves and nested frames.

System header dragging translates each transitive member once, shifts wholly
internal route waypoints once, leaves external waypoints fixed, and commits one
undo entry. The preview uses presentation geometry without compiling each pointer
move. Native graph generation remains authoritative for published output.

The inspector supports creation, acyclic direct membership, explicit member
boundary selection, optional physical assembly association, System-owned
properties, System-hosted functions and real property bindings. Hosts/owners can
be Systems or equipment. Required actuator outputs use properties on actual
matching equipment, including a valve outside the System. Parent membership,
external function bindings, and sensor references block unsafe System deletion
with a diagnostic. Physical contains/mapsTo semantics are not inferred by group
membership edits.

Generated graphics display native System frames and retain System-owned point
bindings. Header readings appear only for matching actual simulation property IDs
and units. The exact current rendered SVG can be downloaded.

## Verification

- `npm test`: 24/24 passing, including System hierarchy/editing and geometry checks.
- `npm run quiz:review:check`: all 93 questions match reviewed bank 4 evidence.
- `npm run build`: TypeScript/Vue and production build pass; build output is in
  `system-web-build.log`. This local build did not configure a remote receiver.
- Focused actual Chromium System + canvas regressions: 8/8 passing. A separate
  System screenshot run passed 5/5.
- Full development Chromium: **34/34 passing**, `system-web-development.log`.
  The initial 30/34 run and diagnosed assumptions are retained separately in
  `system-web-development-initial.log`.
- Final selected/create inspector axe checks: no WCAG A/AA violations. The
  1920×1400 selected inspector has equal scroll/client width (278 px); long
  control quantity/unit IRIs wrap within the panel. See
  `system-inspector-accessibility.json`, `system-inspector.png`, and
  `system-create.png`. `system-generated-live-header.png` shows the actual
  native System and matching 13°C simulation sample.
- The full suite covers transformed drag preview/commit/undo, the four-port coil
  label-overlap click regression and exact endpoint attachment, continuous grid
  under pan/zoom/resize, editable Turtle roundtrip, read-only RDF preservation,
  System creation/membership/boundary editing, original physical endpoint
  serialization, and generated System live point bindings.
- Fixed a generated Brick view defect discovered by the lab: container sources
  were also being displayed as ungrouped entities. Container source IDs now
  participate in the displayed grouping set along with their members.
- `ccc index` refreshed after the new modules. All authored source files remain
  below 500 lines. No fixtures, Rust source, receiver, or deployment configuration
  were changed in this UI batch.

Root owns the final receiver-configured production build/browser checks, cold
browser measurement, and release audit. Development checks mock receiver POSTs;
this UI verification wrote no quiz rows to the user's workbook.

Root final production gate: 33 passed, one development-only retry fixture skipped
(`system-web-production.log`). The configured completed-round POST is mocked in
production tests. Actual production worker cold/warm compile RPC takes 870/287 ms
(`system-browser-runtime.json`). Member and owner labels use the Rust catalog's
actual classes, including Junction; the inspector does not label it Equipment.
