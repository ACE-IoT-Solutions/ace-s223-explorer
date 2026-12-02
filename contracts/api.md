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

Equipment records have `id`, `template`, `name`, `layout: {x,y}`, `brickContainer` (nullable), and `ports`. A port has `id`, `medium` and `role`.
Connections have `id`, `from: {equipment, port}`, `to: {equipment, port}`, and an ordered `route` of `{x,y}` waypoints. Zones have `id` and `name`. Properties have `id`, `owner`, `name`, `quantityKind`, `unit`, and optional literal `value`. Sensors have `id`, `equipment`, `observes` property id, and output `property` id. Function blocks have `id`, `equipment`, `classIri`, and `bindings` mapping block ports to property ids. Brick containers have `id`, `brickClassIri`, `name`, and member equipment ids. Template/medium/role identifiers are stable strings from the catalog. The project model is
the source of truth; S223 is compiled output.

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
