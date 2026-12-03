# Workstream A — Rust semantic and generation engine

This is the executable workplan derived from [source plan](source-plan.md). A package is complete only when its acceptance evidence is recorded in `verification/`; a crate existing is insufficient. The production A4 integration is verified in [A0 feasibility](../../verification/a0-feasibility.md) and [A4 handoff](../../verification/a4-production.md). A9 general-network native/WASM/browser acceptance is complete. Release-wide CI and hosted acceptance pass; the root-owned release manifest records the deployed source.

## A0 — Foundation and feasibility
**Depends on:** none. **Size:** L. **Milestone:** M0.
Goal: prove the semantic stack before downstream reliance.
- [x] Create Cargo workspace with MSRV 1.85.
- [x] Pin official ontology, namespace, license, revision and checksum.
- [x] Load official ontology/shapes in native and WASM RDF store.
- [x] Run official examples through SHACL rules/constraints and compare reference validator output.
- [x] Record measured size/time and explicit go/no-go decision in `verification/a0-feasibility.md`.
Acceptance: reproducible native/wasm checks, official reference equivalence, <10 MiB compressed WASM and <2 s reference validation. Risks: incomplete SHACL-AF/SPARQL support must block semantic conformance claims.

## A1 — RDF storage and interchange
**Depends on:** A0. **Size:** L. **Milestone:** M1.
Goal/API: `s223-rdf` owns RDF terms, graph, namespaces, Turtle/JSON-LD parsing and SPARQL.
- [x] Implement `crates/s223-rdf` and lossless graph round-trip tests.
Acceptance: literals, blank nodes, datatypes, named IRIs survive interchange; malformed input returns errors. Risks: browser memory.

## A2 — Typed concepts and templates
**Depends on:** A1. **Size:** M. **Milestone:** M1.
Goal: `s223-model` offers typed equipment, ports, connections, media, properties, sensors, function blocks and systems.
- [x] Add catalog with verified ontology IRIs and reference template coverage.
Acceptance: unsupported classes and incompatible ports rejected. Risks: catalog accidentally becoming ontology authority.

## A3 — Project compiler and persistence contract
**Depends on:** A2. **Size:** L. **Milestone:** M1.
Goal: `pid-model` owns `pid-project-v1`, migrations, diagnostic contract and graph compiler.
- [x] Publish `contracts/`, frozen `examples/` and JSON API.
- [x] Compile reference VAV AHU and chilled-water loop without identifier collisions.
Acceptance: round-trip, legacy migration, wrong-schema rejection and targeted negative diagnostics. Risks: persistence drift.

## A4 — SHACL validation and inference
**Depends on:** A0, A1, A3. **Size:** XL. **Milestone:** M2.
Goal: `s223-shacl` runs official Core/SPARQL constraints and SHACL-AF rules.
- [x] Implement validation reports and fixed-point rule inference with termination bounds.
- [x] Import Turtle into typed project only when lossless; preserve graph otherwise.
Acceptance: reference validator equivalence on official valid/invalid examples, idempotent inference. Risks: unimplemented components must be explicit errors.

## A5 — Brick presentation
**Depends on:** A3, A4. **Size:** M. **Milestone:** M2.
Goal: `brick-view` derives containers and presentation queries; S223 remains authoritative.
- [x] Pin Brick ontology/version and mappings with provenance.
Acceptance: mapped entities retain source IDs and unsupported mappings are reported. Risks: confusing ontologies.

## A6 — Graphics
**Depends on:** A3, A4. **Size:** L. **Milestone:** M3.
Goal: `s223-graphics` generates scene, routed connections, point bindings and SVG from graph.
- [x] Publish scene artifact contract and SVG escaping tests.
Acceptance: editing topology changes generated scene; every graphic binding resolves. Risks: route collisions.

## A7 — Fault detection
**Depends on:** A3, A4. **Size:** L. **Milestone:** M3.
Goal: `s223-fdd` binds topology-matched rules to point-series inputs.
- [x] Implement prerequisite diagnostics, evaluation windows, missing-data behavior and units.
Acceptance: healthy/fault/missing-data series give distinct explained results. Risks: educational rules misconstrued as commissioned controls.

## A8 — CDL and Modelica
**Depends on:** A3, A4. **Size:** XL. **Milestone:** M4.
Goal: `s223-cdl` binds FunctionBlocks through published CDL crates; `cdl-modelica` writes `.mo`.
- [x] Build typed `cdl_model::Document`, CXF and Modelica with explicit property bindings.
Acceptance: generated CXF round-trips, `cdl-exec` compiles, Modelica syntax/binding checks pass. Risks: claiming G36 conformance without sequence oracle.

## A9 — Plant simulation
**Depends on:** A3, A8. **Size:** XL. **Milestone:** M4.
Goal: `s223-plant-sim` derives supported lumped mass/energy models and closes the CDL loop.
- [x] Define supported equipment/topologies, units, timestep bounds and conservation checks.
- [x] Generalize supported components into branched/multiple-system air/water networks with explicit flow/thermal assumptions; native cases prove actual parallel coils, separate controls, multiple AHUs/zones/pumps, signed upwind flow and local/global conservation.
- [x] Record actual branched WASM/native parity, complete browser/390px/a11y proof and independent two-controller Modelica syntax gates.
Evidence: [general-network handoff](../../verification/a9-network-handoff.md), [strict parameter regressions](../../verification/parameter-targets.md), [actual native/WASM branch parity](../../verification/a9-wasm-parity.json), [production browser checks](../../verification/release-browser-production.log), and [Modelica syntax](../../verification/release-modelica.log).
Acceptance: topology changes alter equations; mass/energy tests and controller response pass; unsupported topology produces diagnostics. Risks: stiffness and overclaiming physical fidelity.

## A10 — Browser boundary
**Depends on:** A3, A4, A5, A6, A7, A8, A9. **Size:** L. **Milestone:** M4.
Goal: `s223-wasm` JSON-string API and generated TypeScript types.
- [x] Export compile/validate/generate/simulate/import APIs and machine-readable capabilities.
Acceptance: browser worker exercises actual Rust API, invalid inputs return structured errors, TS drift check passes. Risks: WASM size/startup.

## A11 — Launch verification and CLI
**Depends on:** A10. **Size:** L. **Milestone:** M5.
Goal: `s223-cli` validate/convert/generate and reproducible CI.
- [x] Add dependency boundary checks, native/wasm gates, performance evidence and docs.
- [x] Execute release-wide CI from the final committed checkout and verify the published portal. [Hosted release evidence](../../verification/release-live.json) identifies the source commit and passing CI/live checks.
Acceptance: clean checkout builds, CLI/browser outputs agree on reference fixture; every A requirement linked to current evidence. Risks: treating scaffold or narrow tests as completion.

## Current acceptance evidence

- A0/A4: [production verdict](../../verification/a0-feasibility.md), [semantic profile](../../contracts/semantic-validation.md), actual packaged WASM and independent graph/report comparisons.
- A1: [exact RDF audit](../../verification/rdf-lexical-audit.md), seven native interchange/query regressions and actual WASM lexical/cardinality regression. The dataset facade preserves RDF terms, named graphs and blank-node scopes.
- A2/A3: [semantic mappings](../../contracts/semantic-mapping.md), immutable physical-AHU and separate logical-System corpora, compiler/migration/System membership tests and inferred export/import regression. Editor FunctionBlock maps to official Function with declared application metadata.
- A5–A9: [generator/physical-model evidence](../../verification/a-generator-handoff.md), [graphics final audit](../../verification/graphics-final-review.json), full inferred-model pipeline, meaningful class/topology/numerical mutation tests, and published CDL execution. Modelica has independent syntax validation; external Buildings-library resolution/execution is not claimed.
- A10/A11: generated TypeScript drift, twelve-package dependency boundary, 126 workspace tests under explicit Rust 1.85, actual reference/branched native/WASM parity, 40 development and 39 production browser flows (hosted verification recorded separately). [Hosted release evidence](../../verification/release-live.json) records the deployed source and checks; the [A4 handoff](../../verification/a4-production.md) preserves the earlier semantic integration stage.
