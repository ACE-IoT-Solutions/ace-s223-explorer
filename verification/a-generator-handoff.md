# Rust generator and physical-model handoff

Current gates pass: **54 native tests**, native Rust 1.85 check, full workspace WASM-target check,
format/dependency checks, Rust-derived TypeScript drift checks, actual release WASM execution,
native/WASM artifact and simulation parity, and independent pymoca 0.9.3 Modelica syntax parsing.
Machine-readable evidence: [rust-generator-gates.json](rust-generator-gates.json) and
[wasm-runtime.json](wasm-runtime.json). Modelica library resolution/execution was not tested with
OpenModelica; the published Rust CDL executor does compile and run the exported typed document.

The current physical reference is frozen at
[portal-reference-mapped-water-actuation-42ade8164d9d.ttl](corpus/portal-reference-mapped-water-actuation-42ade8164d9d.ttl),
SHA-256 `42ade8164d9d7ee8a37840bae2531229b6533a1a86d0d77b5e3ded1032d4f446`.
Its adjacent manifest records source-project and ontology hashes. Root's separate oracle evidence
is under `portal-42ad-topbraid/` and the corresponding comparison JSON files. Old oracle inputs
were not overwritten.

## Browser integration contract

`contracts/runtime-api.md` and the Rust-generated `*-generated.ts` files define the JSON boundary.
New WASM exports: `generate_artifacts`, `evaluate_fdd`, `simulate_project`, `import_turtle`,
`equipment_catalog`, and `control_catalog`; compile/validate/migrate APIs remain available.
`SimulationEnvelope.series` directly joins graph property bindings and generated FDD rules.
Artifact entity/container class fields are now namespace-neutral `classIri`; project
`brickContainers[].brickClassIri` is unchanged. No frontend copy of the equipment/control registry
is needed.

The simulation request is frozen in `examples/simulation-request.json`: it includes outdoor/return
mixing, air and water volume/flow/initial conditions, and `coilConductanceRatio` (UA/Cmin).
Legacy JSON `coilEffectiveness` is accepted as an alias, not interpreted as epsilon-NTU efficiency.
All reported cooling energy is signed; warm water can heat the air. The solver uses the same signed
coil heat on both fluids and stability bounds including advection plus UA. It reports separate air,
water, combined, mixer, and DomainSpace boundary balances. Root-port names use the shared injective
identifier lowering; consumers must use exported bindings rather than reconstruct names.

## Implemented behavior

- RDF/JSON-LD/TriG preserves named graphs, blank nodes, language tags and datatypes; malformed loads
  do not partially mutate a dataset. Typed graph read/build views distinguish Equipment from other
  Connectables.
- The reference has real AHU outdoor/return inlets, a Junction mixer, contained equipment with
  official `contains` and `mapsTo`, mapped chilled-water boundary ports, a contained VAV damper,
  an enclosed HVAC DomainSpace, and explicit return/exhaust boundaries.
- Physical sensor equipment carries official observation/location facts. The editor's observation
  descriptor is application metadata, not a second physical sensor. Actuation is catalog-declared
  and points from the actual valve to its command property.
- Brick/REC projection has graph provenance, qualified mappings, container/flow relationships and
  mutation tests. Unsupported Junction projection remains diagnostic; no full ontology alignment
  or complete Brick coverage is claimed.
- Scenes/SVG, point bindings, topology/prerequisite-selected FDD rules and missing-data/unit/window
  outcomes derive from the RDF graph. Actual graph mutations change results.
- The Function implementation URI is an actual exported CDL Composite wrapping the published PID
  kernel. Typed CXF round-trip, bindings, executable response and nested Modelica syntax pass.
- Physics traverses actual aliased topology, mixes streams conservatively, simulates finite-volume
  air/water nodes and closes the published CDL feedback loop. Water command modulates flow through
  the bound physical valve. Volume/path changes, renamed IDs, warm-water reversal, stiff cases,
  numeric bounds, unsupported branches and off-path actuation have meaningful tests. The pump is an
  ideal zero-storage driver; the CHW reservoir and zone return temperature are explicit boundaries.

## Still open

Production `s223-shacl` remains a zero-coverage placeholder and the browser still reports semantic
conformance as unproven. Independent oracle/candidate success does not make production A0/A4 done.
Root owns the isolated compatible engine work. Full B2 UI integration, final C lesson review,
release-wide CI/deployment and completion audit remain separate gates. This handoff does not mark
all workstreams or the full user goal complete.
