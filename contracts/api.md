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
Connections have `id`, `from: {equipment, port}`, `to: {equipment, port}`, and an ordered `route` of `{x,y}` waypoints. Zones have `id` and `name`. Properties have `id`, `owner`, `name`, `quantityKind`, `unit`, and optional literal `value`. Sensors have `id`, `equipment`, `observes` property id, and output `property` id. Function blocks have `id`, `equipment`, `classIri`, and `bindings` mapping block ports to property ids. Brick containers have `id`, `brickClassIri`, `name`, and member equipment ids. Template/medium/role identifiers are stable strings from the catalog. The project model is
the source of truth; S223 is compiled output.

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
provide shared `x`/`y` frame coordinates for editor and SVG connection geometry.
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
member equipment and observation location, rather than a fabricated aggregate
equipment resource or a System treated as a thermal cell.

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
inlet. The example is intentionally small and does not claim to encode a complete control sequence.

Generated graphics, Brick, FDD, control and simulation functions are defined in [runtime-api.md](runtime-api.md). Official Function versus editor FunctionBlock mapping is documented in [semantic-mapping.md](semantic-mapping.md).

Semantic diagnostics retain the complete report's focus, result path, value, and component. For
project graphs, targets are additionally mapped to editor-local entity or equipment IDs. Semantic
usability requires a completed run, applicable S223 shapes, and no violation; `conforms` remains the
SHACL engine's exact conformance result and is exposed separately.
