# Rust editor API (B15)

Status: current native boundary; browser DTOs are generated from Rust.
Hand-maintained TypeScript semantic mirrors are prohibited. Exact current engine
identity and source/runtime receipts remain separate from this API description.

## Boundary

- `editor_catalog()` returns accepted field choices and defaults from the actual
  Rust equipment/control catalogs and pinned S223/QUDT vocabulary.
- `editor_state(document_json)` returns a presentation/candidate snapshot without
  SHACL inference or graph generation. It contains stable local/source IDs,
  node/port geometry, physical/logical frames, boundary aliases/continuations,
  connection paths, view bounds, target ownership, and candidate tables.
- `editor_operation(request_json)` accepts `{ document, operation }` and returns
  `{ document, diagnostics, state, applied }`. Invalid command/value references
  are rejected without replacing the input. Incomplete models may still be
  authored and carry compiler diagnostics; full semantic validation remains a
  separate existing pipeline.

Operations cover project names; equipment/template creation; names and deletion;
containment/direct children; ports/directions/media/semantic roles/boundaries and
mapsTo; connections and routes; move-to/translate; properties and setpoint/deadband
links; sensor observation bindings; control creation/host/bindings/removal;
physical spaces; logical Systems/membership/boundaries/assembly association; and
legacy Brick associations until B11 replaces them. Rust owns stable ID allocation,
reference cleanup/deletion policy, compatible candidates, control auto-binding,
subtree membership, route movement, layouts, port anchors, and source IRI creation.

The UI passes typed commands and renders returned records. It does not construct
ontology IRIs, infer candidate compatibility, mutate semantic documents, calculate
frame/port/boundary layout, or duplicate cascade rules. Pointer coordinates,
affine screen/camera transforms, rendering, focus, optimistic request tokens,
undo/redo snapshots, local persistence and learning state remain browser concerns.

## Preview and responsiveness

Draft pointer moves use the same Rust operation as commit, without appending an
undo entry and without invoking SHACL. Preview requests are coalesced; only the
latest response may become visible, and release commits the final requested
operation. The editor worker is separate from expensive compile/simulation jobs
so those jobs cannot stall pointer geometry. WASM initialization stays lazy on
non-editor learning routes. Browser regression gates retain the existing exact
port/line attachment, subtree/route-once, camera, grid, and undo tests.

## A12 fields

The persisted `Port.role` still stores direction for compatibility; UI copy uses
“Direction.” `semanticRole` and `isBoundary` are distinct accepted fields.
`Property.setpoint` and `deadband` are property-ID relations, not embedded numbers.
Catalogs/candidates constrain choices; no unsupported media or free-text QUDT IRI
controls remain. TriG preserves the application named graph; clean Turtle is the
standards-only exchange and cannot promise lossless editor reconstruction.

## Architectural guard

The B15 term-check requirement is enforced over **executable semantic code**.
Literal ontology resource IRIs, IRI-construction patterns, ontology class/role
switches and semantic mutation/layout implementations are prohibited in browser
executable sources. Generated Rust types are allowed. Source-cited lesson data,
quiz explanations, vocabulary labels, escaped RDF examples, figures, public
schemas and learner-facing prose are explicitly allowed, as required by C8/B16.
The allowlist is path/usage based and tested with negative executable fixtures;
removing words from instructional prose is not a substitute for moving rules.

## Selection-scoped inspector payloads

The cheap presentation snapshot accepts a separate optional selected `EditorTarget`.
Only that target receives native field descriptors/candidate lists; all other entities
retain identity/label/focus metadata. Pointer previews request geometry without
inspector tables. This avoids retransmitting the pinned QUDT catalog for every
mouse movement. `editor_state(document_json, selection_json)` uses `null` to request
no inspector. Operation responses can request the selected target after a commit;
source IDs, compatible choices, mutation policy and geometry remain Rust-owned.

## Routing margins and logical groups

Native routing first attempts twelve-unit obstacle clearance. If that cannot
route a compact pose, it retries with an eight-unit hard margin and shortened
terminal exits. Routes retain exact endpoints, normal tangents and authored
waypoints; neither pass crosses the protected body margin or moves authored
nodes. Truly blocked terminals still return a diagnostic and no unsafe path.
Logical System/Zone frames are transparent grouping annotations, not physical
walls. Physical assembly frames remain protected obstacles and keep their
explicit boundary anchors. The unchanged System-only fixture and the existing
blocked-terminal, saved-pose and physical-frame regressions cover this distinction.


## Explicit route recovery

`repairRoute { id }` first clears only that connection's authored hints. If the
route is still blocked by equipment spacing, it tries the shortest axis separation
of nearby visible equipment bodies with24 world-unit spacing. A candidate must
restore the requested connection and retain every previously valid physical
connection; otherwise the command is rejected atomically. Only one visible body
moves. Connection endpoints, measurements, containment and System membership are
preserved. The operation is one undoable edit, rather than an automatic drag
constraint. It cannot solve every arbitrary layout.

The canvas offers **Make room and reroute** for a blocked connection, and shows
**Clear waypoints** only when authored hints actually exist. Inspector actions
disable these operations when inapplicable. Exact obsolete economizer hints
inherited from the reference fixture are cleaned on import; customized points
and node positions are preserved. Original fixtures remain as regression inputs.


## RDF-backed editing and flexible Brick groups

`createBoundProperty { endpoint, name? }` allocates and binds a Property using the
actual native connector specification. Existing explicit binding context supplies
compatible units/quantity/owner; unsupported vector/non-numeric types or ambiguous
physical actuation targets return a diagnostic. No browser-side type construction
is needed. New measurement locations and sensor observations remain explicit.

`wrapBrick { class, members: EditorTarget[], name? }` resolves selected sources in
Rust and stores a `brickGroups` view record, not S223 physical/logical membership.
`brickContainerClasses` exposes pinned class choices beyond optional presets;
`equipmentCategories` exposes domain palette sections derived from class ancestry
and actual media. Group class/member editing validates exact pinned classes,
source identities and cycles. Deleting a view group leaves its sources intact.

An imported editable project may carry `rdfSource` to retain its original dataset,
identifier mapping and compiler baseline. Unknown assertions and named graphs are
not flattened into the typed model or discarded on export. A newly dropped ordinary
equipment node does not declare every port a boundary. The author controls those
flags; optional interface presets state their explicit fragment boundaries.
