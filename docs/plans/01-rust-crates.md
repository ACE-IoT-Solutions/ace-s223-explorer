# Workstream A — Rust semantic and generation engine

This is the executable workplan derived from [source plan](source-plan.md). A package is complete only when its acceptance evidence is recorded in `verification/`; a crate existing is insufficient.

## A0 — Foundation and feasibility
**Depends on:** none. **Size:** L. **Milestone:** M0.
Goal: prove the semantic stack before downstream reliance.
- [x] Create Cargo workspace with MSRV 1.85.
- [ ] Pin official ontology, namespace, license, revision and checksum.
- [ ] Load official ontology/shapes in native and WASM RDF store.
- [ ] Run official examples through SHACL rules/constraints and compare reference validator output.
- [ ] Record measured size/time and explicit go/no-go decision in `verification/a0-feasibility.md`.
Acceptance: reproducible native/wasm checks, official reference equivalence, <10 MiB compressed WASM and <2 s reference validation. Risks: incomplete SHACL-AF/SPARQL support must block semantic conformance claims.

## A1 — RDF storage and interchange
**Depends on:** A0. **Size:** L. **Milestone:** M1.
Goal/API: `s223-rdf` owns RDF terms, graph, namespaces, Turtle/JSON-LD parsing and SPARQL.
- [ ] Implement `crates/s223-rdf` and lossless graph round-trip tests.
Acceptance: literals, blank nodes, datatypes, named IRIs survive interchange; malformed input returns errors. Risks: browser memory.

## A2 — Typed concepts and templates
**Depends on:** A1. **Size:** M. **Milestone:** M1.
Goal: `s223-model` offers typed equipment, ports, connections, media, properties, sensors, function blocks and systems.
- [ ] Add catalog with verified ontology IRIs and reference template coverage.
Acceptance: unsupported classes and incompatible ports rejected. Risks: catalog accidentally becoming ontology authority.

## A3 — Project compiler and persistence contract
**Depends on:** A2. **Size:** L. **Milestone:** M1.
Goal: `pid-model` owns `pid-project-v1`, migrations, diagnostic contract and graph compiler.
- [ ] Publish `contracts/`, frozen `examples/` and JSON API.
- [ ] Compile reference VAV AHU and chilled-water loop without identifier collisions.
Acceptance: round-trip, legacy migration, wrong-schema rejection and targeted negative diagnostics. Risks: persistence drift.

## A4 — SHACL validation and inference
**Depends on:** A0, A1, A3. **Size:** XL. **Milestone:** M2.
Goal: `s223-shacl` runs official Core/SPARQL constraints and SHACL-AF rules.
- [ ] Implement validation reports and fixed-point rule inference with termination bounds.
- [ ] Import Turtle into typed project only when lossless; preserve graph otherwise.
Acceptance: reference validator equivalence on official valid/invalid examples, idempotent inference. Risks: unimplemented components must be explicit errors.

## A5 — Brick presentation
**Depends on:** A3, A4. **Size:** M. **Milestone:** M2.
Goal: `brick-view` derives containers and presentation queries; S223 remains authoritative.
- [ ] Pin Brick ontology/version and mappings with provenance.
Acceptance: mapped entities retain source IDs and unsupported mappings are reported. Risks: confusing ontologies.

## A6 — Graphics
**Depends on:** A3, A4. **Size:** L. **Milestone:** M3.
Goal: `s223-graphics` generates scene, routed connections, point bindings and SVG from graph.
- [ ] Publish scene artifact contract and SVG escaping tests.
Acceptance: editing topology changes generated scene; every graphic binding resolves. Risks: route collisions.

## A7 — Fault detection
**Depends on:** A3, A4. **Size:** L. **Milestone:** M3.
Goal: `s223-fdd` binds topology-matched rules to point-series inputs.
- [ ] Implement prerequisite diagnostics, evaluation windows, missing-data behavior and units.
Acceptance: healthy/fault/missing-data series give distinct explained results. Risks: educational rules misconstrued as commissioned controls.

## A8 — CDL and Modelica
**Depends on:** A3, A4. **Size:** XL. **Milestone:** M4.
Goal: `s223-cdl` binds FunctionBlocks through published CDL crates; `cdl-modelica` writes `.mo`.
- [ ] Build typed `cdl_model::Document`, CXF and Modelica with explicit property bindings.
Acceptance: generated CXF round-trips, `cdl-exec` compiles, Modelica syntax/binding checks pass. Risks: claiming G36 conformance without sequence oracle.

## A9 — Plant simulation
**Depends on:** A3, A8. **Size:** XL. **Milestone:** M4.
Goal: `s223-plant-sim` derives supported lumped mass/energy models and closes the CDL loop.
- [ ] Define supported equipment/topologies, units, timestep bounds and conservation checks.
Acceptance: topology changes alter equations; mass/energy tests and controller response pass; unsupported topology produces diagnostics. Risks: stiffness and overclaiming physical fidelity.

## A10 — Browser boundary
**Depends on:** A3, A4, A5, A6, A7, A8, A9. **Size:** L. **Milestone:** M4.
Goal: `s223-wasm` JSON-string API and generated TypeScript types.
- [ ] Export compile/validate/generate/simulate/import APIs and machine-readable capabilities.
Acceptance: browser worker exercises actual Rust API, invalid inputs return structured errors, TS drift check passes. Risks: WASM size/startup.

## A11 — Launch verification and CLI
**Depends on:** A10. **Size:** L. **Milestone:** M5.
Goal: `s223-cli` validate/convert/generate and reproducible CI.
- [ ] Add dependency boundary checks, native/wasm gates, performance evidence and docs.
Acceptance: clean checkout builds, CLI/browser outputs agree on reference fixture; every A requirement linked to current evidence. Risks: treating scaffold or narrow tests as completion.
