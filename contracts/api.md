# Browser and compiler contract (v1)

This contract is the stable JSON boundary between the Vue editor and Rust/WASM. JSON uses UTF-8,
2-space pretty formatting for checked-in fixtures, and deterministic array ordering by `id` unless
an array is explicitly ordered (for example a route's waypoints).

## Project document

Root object: `{"schema":"pid-project-v1","project":{...},"equipment":[],"connections":[],"zones":[],"properties":[],"sensors":[],"functionBlocks":[],"brickContainers":[]}`.
IDs are URI-safe local identifiers matching `[A-Za-z][A-Za-z0-9._~-]*`; compilation expands these
under a project-specific URN. They are never accepted as arbitrary absolute IRIs. `schema` is required;
unknown fields and versions fail deserialization. A migration function upgrades explicitly supported
older versions and reports unsupported/future versions as errors.

Compiled entity IRIs use `urn:pid:{projectId}:entity:{id}`; generated connection
points use `urn:pid:{projectId}:port:{equipmentId}:{portId}`. Colons are excluded
from local IDs, keeping those resource domains disjoint even when IDs contain dots.
Editor diagnostic targets remain local IDs rather than compiled IRIs.

Equipment records have `id`, `template`, `name`, `layout: {x,y}`, `brickContainer` (nullable), `ports`, and optional `containedIn`. A port has `id`, `medium`, `role`, and optional `mapsTo: {equipment,port}`. Containment compiles to `s223:contains`; child-to-parent port aliases compile to `s223:mapsTo`.
Connections have `id`, `from: {equipment, port}`, `to: {equipment, port}`, and an ordered `route` of `{x,y}` waypoints. Zones have `id` and `name`. Properties have `id`, `owner`, `name`, `quantityKind`, `unit`, and optional literal `value`. Sensors have `id`, `equipment`, `observes` property id, and output `property` id. Function blocks have `id`, `equipment`, `classIri`, typed optional `parameters`, optional block-canvas `layout`, and `bindings` mapping exact scalar/whole-array/indexed ports to property ids. Optional `functionWires` connect `{functionId,port}` endpoints and may name a shared Property. Brick containers have `id`, `brickClassIri`, `name`, and member equipment ids. Template/medium/role identifiers are stable strings from the catalog. The project model is
the authoring source for new models. Imported RDF can instead remain the semantic source, with an editable representation and lossless retained dataset overlay.

Optional `systems` records have `id`, `name`, `members` (equipment or nested System
IDs), optional `boundaryConnectionPoints` (equipment/port endpoints), and optional
`assemblyEquipmentId`. Boundaries must be owned by equipment reachable through one or more membership links;
membership must be acyclic. An assembly equipment reference must be a direct
member and can belong to only one rendered assembly frame. Omission preserves
legacy graph behavior. A System is a logical group, not a Connectable or a
replacement equipment type. Default AHU examples use physical AirHandlingUnit
containment without an additional display System. The retained System-only
example demonstrates logical grouping separately.

The compiler emits official `s223:System`, `s223:hasMember`, and
`s223:hasBoundaryConnectionPoint` facts. The application predicate
`urn:ace:s223-portal:assemblyEquipment` links the logical System to the physical
assembly as backward-compatible application metadata; it is not an S223 vocabulary
term. Physical frames derive directly from `contains`, without requiring that
association or a logical System. Scene `groups` exposes frames with `id`, `kind`
(`physicalAssembly` or `logicalSystem`), actual `classIri`, `label`, direct
`members`, nullable `assemblySymbolId`, `boundaryAnchors`, and geometry.
A physical frame has the Equipment's ID and hides its duplicate standalone glyph;
its ports, properties and controls retain that Equipment identity. Logical frames
derive from `hasMember` and retain their System identity. The implicit project-root
System is excluded by its source-project marker.
Boundary anchors preserve original `connectionPointId` and `ownerId` IRIs and
provide `x`/`y` coordinates within their own scene. Generated SVG independently
lays out RDF topology; these are not the editor's stored coordinates.
`memberPaths` contains presentation-only continuation paths from the original
physical member ports to their exposed boundary anchors; these are not extra RDF
connections. `memberConnectionPointIds` retains the complete `mapsTo` alias chain,
including intermediate assemblies, while continuations end on visible leaf ports.
Only connections crossing the component closure snap to frame anchors;
internal member connections retain their physical endpoints. Nested outer frames
include child-frame footprints, and an edge crossing multiple nested boundaries
uses the outermost crossed frame.

The legacy field name `FunctionBlock.equipment` accepts an Equipment or logical
System host, recorded through application `hostedBy`. Property owners can also
be Systems (`s223:System` is a `s223:Concept` supporting `hasProperty`). Physical
actuation remains owned by the actual valve. Supply measurements use the actual
actual ConnectionPoint observation location (reference AHU supply-air-out;
branch examples distinct fan outlets), rather than a System treated as a thermal
cell. Physical host Equipment executes Functions; logical host association stays
application metadata.

## Diagnostics

`Diagnostic { code: string, severity: "error"|"warning"|"info", message: string, targets: string[] }`.
Targets are editor-local IDs, including equipment, ports, connections, or zones, and may be empty.
Codes are stable machine identifiers; messages are display text and may change. Invalid documents
may return diagnostics but must not return a partial graph.

## WASM JSON functions

- `validate_project(json: string) -> string`: JSON array of structural and semantic diagnostics;
  malformed JSON returns a structured `InvalidJson` diagnostic.
- `compile_project(json: string) -> string`: JSON object `{ "diagnostics": [...], "turtle": string|null,
  "semanticConformance": string, "semantic": SemanticReport|null }`. `turtle` is the compact
  validated asserted-plus-inferred model and is null when the graph cannot be used. The semantic
  report preserves asserted, inferred, model, and full SHACL report graphs separately.
- `validate_turtle(turtle: string) -> string`: read-only validation envelope with diagnostics,
  semantic conformance profile, full report, and the original normalized Turtle retained even when
  semantic violations prevent use for generation.
- `migrate_project(json: string) -> string`: JSON envelope `{ "document": object|null, "diagnostics": [...] }`.

The Rust model types and these signatures define the contract. Frontend may persist and round-trip
unknown extensions only after the schema explicitly adds an extension field.

## Reference fixture

`examples/single-duct-vav.json` models one mixing box, filter, chilled-water coil and valve, supply
fan, sensors, chilled-water loop, VAV box and served zone, with layout positions, routed paths,
Brick container association, sensed properties and a function-block binding. Catalog equipment
types and all port media are explicit. Connections are directed from upstream outlet to downstream
inlet. The example is intentionally small. Four additional sequence examples model
explicit heating/cooling, economizer, fan-pressure and multi-zone reset graphs;
their source samples and physical assumptions are documented beside each fixture.

Generated graphics, Brick, FDD, control and simulation functions are defined in [runtime-api.md](runtime-api.md). Official Function versus editor FunctionBlock mapping is documented in [semantic-mapping.md](semantic-mapping.md).

Semantic diagnostics retain the complete report's focus, result path, value, and component. For
project graphs, targets are additionally mapped to editor-local entity or equipment IDs. Semantic
usability requires a completed run, applicable S223 shapes, and no violation; `conforms` remains the
SHACL engine's exact conformance result and is exposed separately.


## Third-pass entry points and input contract

`contracts/pid-project-v1.schema.json` and the public `project-schema.json` are
generated together by `scripts/generate-public-schema.mjs` from the Rust type
contract, including nullable omissions and Rust input defaults.
`scripts/check-project-schema.py` validates every shipped project input and
malformed field/control-wire/parameter negatives with JSON Schema2020-12.
The v0 fixture is migrated through the native CLI before v1 validation.

Additional browser operations include `import_turtle`, `generate_from_graph`,
`simulate_from_graph`, `simulate_controls_project`, `simulate_controls_from_graph`,
`apar_catalog`, `evaluate_apar`, `simulation_inputs`, `format_rdf`, `render_operator`,
`export_brick` and `brick_diagram`. The editor entrypoints are `editor_catalog`,
`editor_state`, `editor_operation`, `editor_copy` and `editor_sensor_recipes`.
See [runtime-api.md](runtime-api.md) for payloads and scope; exact types are the
generated contracts rather than examples of partial JSON.

`rdfSource`, when present after a graph import, retains original dataset, native
compiler baseline and original-resource mappings. Edits apply represented-triple
differences while preserving unfamiliar triples and named graphs. Editable
recovery does not authorize silently replacing the source graph with a canned
project. Presentation-only Brick groups remain distinct from S223 physical
containment, logical membership and observation relationships.

The native editor `observe` operation takes an explicit `ObservationRecipe` from
`editor-generated.ts`: exact location, optional existing Property identity, actual Sensor template,
quantity kind/unit or enumeration kind, and a readable name. It creates the physical Sensor and
observation descriptor atomically, together with a typed Property when needed. A retained Property
keeps its identity and setpoint relations. Ambiguous existing measurements, incompatible value types
or missing locations reject the whole edit. No lost setpoint association is inferred from a label.
