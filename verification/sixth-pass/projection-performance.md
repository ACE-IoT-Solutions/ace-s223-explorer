# Cold native RDF projection follow-up

A frozen copy of the full source-generated model is in
`projection-perf-input.json` (948 Functions, 125 projected Properties, 34,906
compiled RDF quads). `profile-projection` compiles that unchanged input before
starting the projection timer; each measurement starts in a fresh native
process. It then measures the exact-dataset cache separately.

The isolated cold native projection fell from **2.311 s to 0.461 s** in the
recorded before/after runs, approximately **80% lower**. Cached projection was
26.6 ms in the final run. These are individual native measurements, not a
statistical benchmark or a production-WASM/browser acceptance claim.

The implementation builds an immutable per-snapshot index of exact RDF terms
and inverse resource links. Property metadata, control parameters and RDF lists
read that index. Function catalogue membership is prepared once per projection.
The standard connector/wire join is evaluated from the same exact terms rather
than reparsing and executing a large generic SPARQL join. It preserves DISTINCT,
fan-out, optional wire provenance and source identities. Mixed-type/legacy
connector labels retain the original SPARQL evaluator and its RDF ordering.
Complex semantic queries and the existing ontology class closure remain intact.
There are no equipment-name or configuration-specific shortcuts.

`projection-performance.json` records input and snapshot hashes and the exact
measurements. Compressed before/after snapshots retain the complete projected
document, normalized RDF quads, resource map and diagnostics. They compare equal
after sorting the pre-existing unordered Sensor, generated-source and design-key
collections. Function, parameter, binding and wire records, original IRIs, typed
literal lexical forms, named graph data and diagnostics are unchanged.

Correctness passes in `projection-tests.log`: 181 pid-model library tests (2
manual probes ignored), plus its integration test. This includes
including a differential indexed-wire-join check against the original SPARQL
query, exact typed-term lookup checks and independent-snapshot invalidation.
The root integration run supplies the final full-workspace and actual WASM
results. No temporary phase tracing remains in production source.
