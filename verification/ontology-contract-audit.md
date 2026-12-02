# Ontology contract audit

This records the initial foundation audit. Later implementation and current
generator checks are in [a-generator-handoff.md](a-generator-handoff.md).
Initial module sizes and outstanding implementation statements below are
historical, not the current production capability report.

Inspected 2026-12-02 against the pinned `ontology/223p.ttl` (hash and source in
`ontology/PROVENANCE.md`). These findings correct assumptions in the source plan;
they do not reduce the implementation scope.

## Functions and CDL

The snapshot defines `s223:Function`, `s223:hasInput`, and `s223:hasOutput`.
It does **not** define `s223:FunctionBlock`, `s223:hasFunctionBlock`, or
`s223:hasImplementation`. The source plan's FunctionBlock name must remain an
application/editor concept. The compiler must map it to the verified official
`Function` vocabulary and put implementation/binding metadata in a documented
application extension namespace. The extension is now implemented and verified
in the semantic mapping contract; do not emit invented predicates in the S223 namespace.

The initial compiler omitted function block emission. The current implementation
emits official Function/property bindings and an actual exported CDL composite;
the stable JSON `functionBlocks` field alone was not sufficient evidence.

## Resource identity

Generated port IRIs formerly concatenated equipment and port IDs using `.port.`.
Dots are valid in user entity IDs, allowing a new equipment ID to alias a port
resource and silently merge their RDF types. Compiled entities now occupy
`urn:pid:{project}:entity:{id}` and ports occupy
`urn:pid:{project}:port:{equipment}:{port}`; colons cannot occur in local IDs.

`cargo test -p pid-model --locked` passes five tests, including
`entity_ids_cannot_alias_generated_ports`. This test adds a legal equipment ID
matching the former generated-port spelling, then uses SPARQL to assert no
resource is both a Fan and a ConnectionPoint. The actual browser WASM module must
be rebuilt before this corrected compiler reaches browser callers.

Rebuilt with `scripts/build-wasm.sh` and verified through
`node scripts/check-wasm.mjs`: actual Node WebAssembly execution and native RDF
parity pass. The current compiler module is 608,700 bytes raw / 220,188 gzip;
this does not include a functioning full-ontology SHACL validator.

## Independent reference limits

The full-closure pySHACL run on the initial compiled project emitted a
`ShapeRecursionWarning` in QUDT's Array/IntegerList shapes. Its result cannot be
treated as complete conformance evidence while a validator backs out of recursive
checks. The oracle harness now records warnings and marks `referenceComplete`
false when any warning occurs. The first run predates that capture, so its warning
must be considered alongside any eventual result.

## Physical media

The compiler now emits verified `Fluid-Air`/`Fluid-Water` media on connection
points and connections, concrete `Duct`/`Pipe` connection types, bidirectional
connection-point typing, and primitive `cnx` adjacency. Unknown physical media
produce a targeted `UnknownMedium` error before a graph is returned. These are
asserted graph facts, not a claim that official SHACL inference has run.

The six PID tests include SPARQL checks that both air and water media and their
connection types survive compilation, plus rejection of unmapped media. Quantity,
unit, complete sensor/function/system semantics still require implementation.
