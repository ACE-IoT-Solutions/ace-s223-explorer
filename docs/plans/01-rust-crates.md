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

## Follow-up: standards and vision review (2026-12-03)

Current implementation evidence is recorded per requirement in the [follow-up ledger](../../verification/followups/requirements.json) and [completion audit](../../verification/followups/final-evidence-audit.md). Checked implementation items do not grant the separate package acceptance or practitioner/reviewer gates. Earlier baseline evidence below retains its original snapshot scope.


An independent read of the source and emitted RDF against the pinned ontology
files, rather than against this repo's tests, found the RDF/SHACL foundation sound
and the generators much narrower than the packages above imply. A12–A19 reopen that
scope. Shared gates M6–M8 are defined in the [roadmap](README.md). Evidence for
these packages must come from the pinned standards files and independent tools,
never only from tests written alongside the code.

### A12 — S223 semantic corrections
**Depends on:** none. **Size:** M. **Milestone:** M6.
Goal: stop teaching misapplied or app-private terms where S223 has vocabulary.
- [x] Assert `s223:hasBoundaryConnectionPoint` only for unconnected connection points at a System boundary; today `crates/pid-model/src/hierarchy.rs` asserts it for every port with an air-stream label, including connected AHU supply/return ports and interior child ports.
- [x] Replace the app literal `airBoundaryRole` with `s223:hasRole` and the pinned `Role-OutdoorAirIntake`, `Role-Supply`, `Role-Return`, `Role-Exhaust`, `Role-Relief` values; migrate `pid-project-v1` fixtures.
- [x] Add a setpoint link to `Property` and emit `s223:hasSetpoint` (plus `hasDeadband` where authored) so the setpoint is tied to its measured property by graph, not label.
- [x] Stop asserting `s223:cnx`; leave it to the ontology's inference rules like the other derived relations.
- [x] Use `s223:executes` for Function hosting where the pinned Equipment/Controller shape permits, keeping `hostedBy` only for hosts S223 cannot express.
- [x] Move application triples, including the embedded `sourceProject` JSON, out of the default graph into a named application graph.
- [x] Emit `Water-ChilledWater` / `Water-HotWater` and `CoolingCoil` / `HeatingCoil` where the project says so.
Acceptance: each change is checked by a SPARQL query over the emitted graph quoted next to the relevant ontology definition; reference and branched graphs still produce zero findings in the independent oracle; migrations load every existing fixture. Risks: boundary-point changes surface new dangling-point findings that the current over-assertion hides.

### A13 — Catalog and vocabulary breadth
**Depends on:** A12. **Size:** L. **Milestone:** M8.
Goal: let a practitioner model a recognisable plant. Current coverage is 9 of 112 Equipment classes, 2 of 27 connection types, 2 media, 1 of 17 sensor classes, 1 of 10 domains.
- [x] Equipment: heating and cooling coils, ThreeWayValve, Boiler, Chiller, CoolingTower, heat exchangers, Humidifier, FanCoilUnit, FanPowered and DualDuct terminals, VariableFrequencyDrive, Actuator, Controller, Thermostat.
- [x] Sensors: flow, pressure, differential pressure, humidity, occupancy, with `hasReferenceLocation` for differential sensors.
- [x] Properties: enumerated observable/actuatable properties (status, mode, occupancy) and `Actuator`/`actuates`.
- [x] Properties and observation locations on ConnectionPoints and Connections, with `ofMedium`, so a measurement can say where it is taken.
- [x] `ExternalReference` with `BACnetExternalReference` on properties.
- [x] `s223:Zone` with `hasDomainSpace`, more than the HVAC domain, and nested PhysicalSpaces.
- [x] Electrical and signal media/connections, or remove them from the editor until supported.
- [x] Drive the catalog from the pinned ontology (class, allowed connection points, shapes) instead of a hand-written list, so breadth does not require code per class.
Acceptance: a published coverage table generated from the pinned ontology; at least three new example projects (hot-water plant, chilled-water plant, dual-path AHU with economizer) compile with zero oracle findings. Risks: catalog growth outpacing symbols (B13) and simulation support, which must report unsupported equipment instead of guessing.

### A14 — Graph-first generators
**Depends on:** A12. **Size:** L. **Milestone:** M6.
Goal: make "generated from the compiled S223" true. Today CDL, FDD and simulation iterate the editor JSON and use the graph only for confirmation; imported S223 cannot produce any artifact.
- [x] Give graphics, FDD, CDL and simulation entry points that take only the inferred graph; project layout becomes an optional presentation hint.
- [x] Remove the embedded-project round trip as the means of regenerating artifacts from Turtle.
- [x] Generate artifacts for imported third-party S223, with automatic layout when no hints exist.
- [x] Correct `contracts/generated-artifacts.md`, which already claims graph derivation.
Acceptance: the published S223 example models in `verification/corpus/` produce a graphic and whatever FDD/CDL their content supports, with unsupported parts reported as diagnostics; deleting the project document from the call changes only layout. Risks: published models lack the application metadata the current generators depend on.

### A15 — CDL block library and conformant output
**Depends on:** A14. **Size:** XL. **Milestone:** M7.
Goal: deliver "CDL defines how components are controlled or interoperate via function block references". Today there is one hardcoded supply-air cooling PI with fixed gains.
- [x] Replace the single-entry `control_catalog()` with the `cdl-blocks` elementary block registry; `pid-project-v1` gains block instances, parameters and block-to-block connections.
- [ ] Emit standard S231 elementary block identifiers in CXF; no private `editor.LimPID` extension block and no string substitution to `Reals.PID`. The pinned `cdl-*` crates are now 0.2.0, which execute every bundled core class including `Reals.PID`, so no upstream work is outstanding.
- [x] Make CXF, Modelica and the executed controller the same block graph, with a test that fails when they diverge.
- [x] Modelica writer: `Buildings.Controls.OBC.CDL.Interfaces` connectors, units and quantities, a package with a `uses(Buildings(...))` annotation.
- [x] RDF: each block is an `s223:Function` with `hasInput`/`hasOutput`; a Function output can be another Function's input; the implementation reference is the S231/CXF class IRI.
- [x] Sequences that show interoperation across components: heating and cooling valve sequencing, economizer damper control, supply fan static pressure, supply-air temperature reset from zone demand.
- [x] Guideline 36 is deferred (owner decision, 2026-12-03): keep the explicit statement that nothing is G36-derived.
- [x] The Standard 231 authority is the version used by ace-cdl-explorer: the CXF core vocabulary bundled with the pinned `cdl-cxf` crate. Record that pin in `contracts/control-artifacts.md`.
Acceptance: generated Modelica loads and translates against the Buildings library in OpenModelica or `modelica-json`; CXF validates against the `cdl-cxf` bundled S231 core vocabulary; a user-wired multi-block sequence executes identically from CXF and in the simulator. Risks: `cdl-exec` block coverage; Buildings-library tooling in CI.

### A16 — FDD rule library
**Depends on:** A14, A13 (sensor breadth). **Size:** L. **Milestone:** M7.
Goal: replace the single fixed 8 °C low-supply-air-temperature alarm with rules a practitioner recognises.
- [x] Each rule declares the graph pattern it needs and binds by SPARQL over topology; every match yields a rule instance (remove the first-match `break`).
- [x] Fix sensor binding so "supply air" requires a sensor located downstream of the coil/fan, not any temperature property on the AHU.
- [x] Operating-mode gating (fan status, mode) and true persistence windows, which the quiz already teaches.
- [x] Unit conversion through QUDT instead of returning Unknown.
- [x] Implement a recognised AHU rule set from an openly published source (APAR) with thresholds as cited and adjustable parameters. Guideline 36 AFDD fault conditions are deferred.
Acceptance: each rule has a fault-injection case in simulation that fires it and a healthy case that does not; a model missing a required sensor reports the rule as not applicable with the reason. Risks: rule sets needing sensors the catalog lacks until A13.

### A17 — Brick projection correctness
**Depends on:** A12. **Size:** L. **Milestone:** M7.
Goal: a Brick view a Brick user would accept, and the engine side of Brick-class containers (B11).
- [x] Project S223 properties to Brick Points with `brick:hasPoint`, choosing Sensor/Setpoint/Command subclasses from property type, quantity kind, medium and role; carry units.
- [x] Stop emitting `hasPart` to the temperature sensor; the pinned Brick shape requires Equipment-to-Equipment parts.
- [x] Derive equipment-level `brick:feeds` (AHU feeds VAV feeds zone) by lifting through `mapsTo` and traversing Junctions per medium, alongside the leaf-level edges.
- [x] Pin Brick's own S223 alignment extension from the 1.5.0 release; follow it where it agrees with the pinned 223 (for example `Coil` to `brick:Coil`) and document each deliberate divergence.
- [x] Resolve `encloses` to `rec:includes` and the `rec:HVACZone` class against a pinned REC, or change the mapping.
- [x] Read `brickContainers`: validate `brickClassIri` against the pinned Brick file and define, per supported Brick class, the S223 Equipment or System it compiles to.
- [x] Brick Turtle export in the WASM API and CLI.
Acceptance: emitted Brick validates against the pinned Brick shapes with an independent validator; the canonical query for zones fed by an AHU returns the expected rows on both examples. Risks: the upstream extension is stale against the pinned 223 in places.

### A18 — Simulation follow-ups
**Depends on:** A15. **Size:** M. **Milestone:** M7.
Goal: a reference demo that behaves as the lessons describe.
- [x] Confirm by running the engine whether the reference project can reach its 13 °C setpoint; a hand calculation from the coil equations gives about 20 °C with the valve fully open. Resize the coil/flows or change the setpoint so the loop regulates.
- [x] Disclose the two-mixed-tank coil model and its effectiveness ceiling in `model-basis.html`.
- [x] Correct the valve-flow formula in `contracts/control-artifacts.md` to match the conductance model in code.
- [x] Heating coil and reverse/direct action support needed by A15 sequences.
Acceptance: the reference closed loop settles within its stated tolerance and at least one FDD fault case is reachable from the default project.

### A19 — Independent conformance evidence
**Depends on:** A12–A17. **Size:** M. **Milestone:** M8.
Goal: correctness claims that do not rest on this repo's own checks.
- [x] A second SHACL engine run of the emitted graphs against the pinned shapes, recorded with engine version.
- [x] open223.info is the accepted S223 source (owner decision, 2026-12-03). Update `ontology/PROVENANCE.md` to say so and drop the caveat about not byte-comparing with the ASHRAE endpoint; keep the commit and checksum pin.
- [x] Brick shapes validation, Buildings-library translation and CXF validation wired into CI.
Acceptance: every claim in `web/public/model-basis.html` and `llms.txt` links to evidence produced by a tool this repo did not write.

## Second review pass (2026-12-03, about 15:00, uncommitted working tree)

Checked by building the CLI in an isolated target directory and querying freshly
emitted RDF, Brick and CXF against the pinned files. A12 holds in full on all seven
examples. The engine for A13–A17 is largely real; the items below are what that
pass found still wrong or newly introduced. The tree was being edited during the
pass, so re-confirm each before fixing.

### A20 — Defects introduced by the follow-up work
**Depends on:** none. **Size:** M. **Milestone:** M6.
- [x] Catalog generator emits seven `g36:` classes as `s223:` terms that do not exist in the pinned ontology (`ChilledWaterCoil`, `ChilledWaterValve`, `HotWaterCoil`, `HotWaterValve`, `ElectricHeatingCoil`, `FanWithVFD`, `TwoPositionDamper`); keep their namespace or drop them, and add an unknown-class validation error.
- [x] `generate-project` / `generate-graph` panicked in `s223_graphics::generate_scene` on `hot-water-plant.json` and `chilled-water-plant.json` (unbound optional unit on an enumerated property). Confirm fixed and add both examples to the artifact gate; no generator may panic on a project that validates.
- [x] 23 of 84 non-sensor templates fail their own pinned shapes when placed alone. Emit `s223:pairedConnectionPoint` for heat exchangers, support equipment-level `hasRole` (FanCoilUnit, Radiator, ElectricResistanceElement), add or withdraw signal-medium equipment, and give ports to templates with none. Make the generator read plain `sh:minCount`, `sh:or`/`sh:xone`, role and `contains` constraints.
- [x] Editor validation rejects valid S223: `hasAspect` must accept any `s223:EnumerationKind` per the pinned Property shape, and plain `s223:Sensor` must be a sensor template; published G36 corpus models currently get false errors.
- [x] Deadband should require commensurate units, not an identical quantity kind; connected ports should accept subclass media (a `Fluid-Water` valve on a chilled-water loop).
- [x] Stop auto-asserting `hasOptionalConnectionPoint` on unconnected zone ports; it suppresses the pinned dangling-point finding without the author asking.
- [x] Regenerate the recorded oracle inputs that are stale against current emission (reference: setpoint value; branched: two `hasRole` triples) and correct the counts in `verification/a13-catalog.md`.
Acceptance: a one-equipment project per catalog template validates against the pinned shapes or the template is not offered; every example generates all artifacts without panicking.

### A21 — Remaining engine gaps against A13–A18
**Depends on:** A20. **Size:** L. **Milestone:** M7.
- [x] Simulation runs a user-wired block graph. Today `network_runtime` assumes `u_s`/`u_m`/`y` on every block, so a PID wired to a Limiter generates CXF but fails with `MissingFunctionBinding`; only valves can be actuated.
- [x] The three new examples simulate, or report unsupported equipment by name; hot-water fails with `AmbiguousFlowBoundary` and economizer with `InconsistentFlowConstraints`.
- [x] At least one authored multi-block sequence in `examples/` with `functionWires` (none exists), and heating/reverse action end to end.
- [x] `pid-project-v1.schema.json` and generated TypeScript carry block parameters and function wires that the Rust parser already accepts.
- [x] Pure S223 without the application named graph yields CDL where Functions are present: carry the implementation reference as an S231 class IRI and parameters as structured triples, not an app URN and a JSON string.
- [x] APAR is reachable: an example that binds heating, damper, fan status and occupancy; binding that does not depend on the canned `SupplyAirTemperatureControl` class; a fault reachable from a shipped project without injected bindings. Retire or gate the legacy 8 °C rule, which also matches heating coils.
- [x] Modelica: move the package annotation to the end of the class, use `unit="K", displayUnit="degC"`, add units to root connectors on the canned path, confirm the Buildings version named in `uses`, and translate with a real tool.
- [x] Bring `contracts/control-artifacts.md`, `control-graph-a15.md`, `generated-artifacts.md`, `semantic-mapping.md` and `api.md` in line with 0.2.0 `Reals.PID`, `hasRole` and the graph entry points; graphics either uses layout hints or the contract stops saying it does.

### A22 — Brick projection, second pass
**Depends on:** A20. **Size:** M. **Milestone:** M7.
- [x] `brick:System hasPoint` in the system-only example violates the pinned `isPointOf` shape once Brick's inverse inference runs; attach Points to Equipment.
- [x] Recover leaf `feeds` across junctions whose far side is a container boundary (branched: fans and chilled-water pump; economizer: relief damper, zone to return damper).
- [x] Lift ownership of a Point on a Junction port to the containing equipment (`mixed-temperature` has no `hasPoint`).
- [x] Read `actuates`/`actuatedByProperty` so a valve command lands on the valve, not a bare-Equipment actuator.
- [x] Distinguish medium on `feeds` (`brick:hasSubstance` per the pinned extension) and stop mixing container-level and leaf-level edges in one result; document how return air is represented.
- [x] Spaces: `rec:hasPart`/`isPartOf` instead of `rec:includes`; project Space-in-Space containment; do not type both a Zone and its DomainSpace as `rec:HVACZone`.
- [x] Map generic `Valve` and `TerminalUnit`, plus `Radiator`, `Battery`, `Motor`, `ChilledBeam`, `ElectricityMeter` and heat exchangers; use the more specific Point classes the pin has (leaving chilled water temperature, mixed air temperature, enable and valve position commands).
- [x] Container classes: validate against the pinned Brick file, widen beyond six presets, and distinguish "real Brick class, not supported" from "not a Brick class" in the error; assign `brick:VAV` without the app-private template marker.


## Final local follow-up checkpoint

All155 numbered implementation requirements across26 packages now have recorded
verification. The final Rust1.85-built module passes105 production browser checks
(zero failures/flakes; one separately verified dev-fixture skip) and48 web units.
ACE upstream identity, full frame labels/padding, transformed routing/gestures,
blank Brick/CDL authoring, twelve external artifact cases and56 physical traces
are recorded in the [final audit](../../verification/followups/final-evidence-audit.md).
This supersedes earlier pending/failing integration summaries without deleting
their history. C8 practitioner curriculum review and the explicitly human C10
acceptance remain separate and outstanding; no publication/deployment is claimed.

## Third review pass (2026-12-04, about 15:40–16:30, uncommitted working tree)

Five independent audits built the CLI in isolation, emitted fresh RDF, Brick, CXF
and Modelica, and drove the running app in a browser. A12 and A20 hold. A13, A14,
A15, A17 and A22 are largely real. The items below are what remained or was newly
found; earlier ticks are left as they are, except that the A21 schema item is
contradicted by evidence (see A23).

### A23 — Simulation and control, third pass

- [x] `contracts/pid-project-v1.schema.json` carries `functionWires`, block `parameters` and `semanticRole`; every shipped example validates against it (today every example fails with 6–48 errors).
- [x] Damper commands drive the plant without a request opt-in (`network.mixingDamper`), or the run reports a diagnostic; no silently ignored actuator command. An unbound valve does not default fully open without saying so.
- [x] Fans can be actuated (`control/actuation.rs` accepts only `control-valve`); `sequence-fan-pressure` runs closed-loop instead of replaying canned inputs.
- [x] `sequence-economizer` runs closed-loop with the damper model on (today `InconsistentFlowConstraints`).
- [x] Coils are sized so the shipped setpoints are reachable: `economizer-dual-path`, `physical-air-handler-legacy` and `system-only-air-handler` ship 13 °C with coil effectiveness about 0.33, so the valve pins open at 20 °C. Return the reference loop to a realistic supply-air setpoint.
- [x] `branched-air-water` and `sequence-supply-reset` settle instead of hunting; shipped run length is long enough to show it.
- [x] Boiler and Chiller have plant models, or the plant examples are labelled as not simulated in the UI.
- [x] `mixedAirC` summary weights by recirculated flow (`network_runtime/result.rs:213`).
- [x] `physical-air-handler-legacy` no longer emits the private `urn:ace:s223-cdl:SupplyAirTemperatureControl` composite (`s223-cdl/src/lib.rs:103`) or `unit="degC"`; this closes the open A15 item.
- [x] Project path and graph path agree on every example: `system-only-air-handler` loses its CDL from RDF (`MissingFunctionBlockEquipment`) and `generate-graph` still exits 0.
- [x] CLI can run the `sequence-*-request.json` files (`unknown field steps`).
- [x] `contracts/api.md` and `runtime-api.md` name the APAR, graph and controls entry points.

### A24 — FDD, third pass

- [x] More than one example is APAR-applicable; today only `apar-instrumented-ahu` (10 rules in mode 4, 8 in mode 1), every other example 0 of 28.
- [x] Fault injection is a first-class request field with a fault matrix run closed-loop under the real controllers and untuned inputs (the repo matrix replaces controllers with constants and is marked `candidate-tuning-required`).
- [x] Cooling valve stuck open is detected (today no rule fires; run lands in mode 5).
- [x] Fan and occupancy proofs come from the simulation, not authored constants.
- [ ] Rule thresholds checked against the published APAR paper by a person (audit compared from memory).

#### A23/A24 implementation evidence — 2026-12-04

Scoped native closure and reproducible receipts are indexed in
`verification/followups/third-pass-simulation/README.md`; individual dispositions
are recorded in `verification/third-pass/requirements.json`. A23.9/10 are tracked
separately by the semantics workstream. This appendix does not mark the entire
phase complete.

A23.1–6, .8, .11 and .12 have direct evidence: all 14 shipped v1 examples validate
against the generated contract; actuator commands either drive an explicit plant
model or report diagnostics; fan-pressure and economizer sequences run with real
feedback; all 12 supported physical examples complete and settle using their
declared requests; recirculated-flow mixing and standalone controls CLI are
covered. Plant regression has 71 passing tests, including 9 focused third-pass
tests. A23.7 has native supported=false/named diagnostics for Boiler/Chiller;
final UI evidence is a separate integration check.

The realistic simple reference targets 13 °C with rated water flow 0.8 kg/s,
UA/Cmin 6 and actual PID gain 0.1/integral time 600 s. It settles to 13.001612 °C after
14,400 s without saturation. The independent published-component Modelica model
settles to 13.001618 °C; both current 8-case and original-design 8-case matrices pass
balance/steady/convergence and negative controls. Transient differences remain
reported, and this one-coil check does not validate arbitrary networks, the
complete APAR two-coil trajectory, the fan model, or installed-building tuning.

A24.1–4 have scoped evidence: a second fully instrumented System/AHU/VAV example
has 10 applicable rules; 9 physical fault/operating cases use unchanged real
controllers and shared physical/threshold parameters, with first-class request
faults. Cooling stuck-open yields Rule 1 with actual valve 1 and command 0. Fan
proof follows solved flow and occupancy is an explicit operating boundary.
Outdoor stuck-closed is deliberately recorded as undetected because the lost 20%
minimum ventilation lies within the published 0.3 fraction tolerance. This matrix
does not establish physical fault witnesses for all 28 APAR rules.

A24.5 remains open: the automated reviewer directly checked the actual pinned
NIST tables (`apar-source-check.md`), but the requested independent review by a
person has not occurred. Final WASM artifact replay and browser integration are
owned by the root integration workstream and are not claimed by these native
receipts.

### A25 — S223 and Brick, third pass

- [x] Turtle import produces an editable project for graphs without embedded `sourceProject`, starting with the app's own Turtle export (`pid-model/src/import.rs:68`), then the published open223 models.
- [x] New equipment does not set `isBoundary` on every port (`editor/create_equipment.rs:71`); boundary points are an authoring decision.
- [x] Connection medium is resolved from both endpoints (a generic valve on a hot-water loop yields `Water-HotWater` on one side and `Fluid-Water` on the other).
- [x] Setpoint properties carry `Aspect-Setpoint`; concentration and particulate properties carry `ofSubstance`; control-signal properties have an owner; CDL port nodes are not typed `rdf:Statement`.
- [x] Brick: setpoints marked by aspect, fan status and occupancy status are classed (`Fan_Status`, `Occupancy_Status`), not `brick:Parameter` (`brick-view/src/points.rs:116`); internal `f_y` control signals are not exported as Points; a Point is `hasPoint` of one owner.
- [x] Brick: cascade delete works when a System container exists (`editor/deletion.rs:160`, `:249` insert null for a missing `boundaryConnectionPoints`).
- [x] Brick: the HVAC zone preset compiles (`InvalidSemanticZone` today) and the water-system presets do not block export.
- [x] Brick: published open223 VAV exports; `hasLocation` emitted where `hasPhysicalLocation` exists.
- [x] Brick containers wrap arbitrary S223 content and accept classes beyond nine fixed recipes (for example `brick:RTU`); AHU, boiler, chiller and cooling tower presets create contents, not empty shells. Depends on the open owner decision in the README.
- [x] Stale `verification/a12-*-topbraid` and `a13-*-topbraid` inputs are regenerated or labelled superseded; `air-handling-system` gains oracle evidence; catalog availability counts agree (66/29 written, 69/26 offered).

### Third-pass S223/Brick completion evidence — A25 and A23.9–10

The A25 technical findings and A23.9–10 are implemented and native/API verified. `verification/third-pass/requirements.json` records each finding's exact evidence and bounded claims. Native regression logs report 152 pid-model tests and 31 brick-view tests passing; the integrated exported-API import follow-up reports five optimized s223-wasm tests passing in `verification/followups/third-pass-semantics/wasm-import-wrapper-release-final.log`. The latter catches the wrapper regression where native RDF recovery succeeded but the browser API retried embedded-source-only recovery. Actual rebuilt WASM/browser presentation remains the root integration workstream (B19.1).

- A25.1–4: plain Turtle and published open223 A1/A2/A11 recover supported editable records with retained original IRIs/unfamiliar assertions; only represented triples change on edits. Ambiguous supported scalar assertions remain read-only with a binding diagnostic. The WASM import API verifies entire asserted datasets modulo blank labels (excluding only refreshed sourceProject provenance), verifies inferred closures, and retains datasets even on semantic-evaluator error. Ordinary ports do not acquire boundary flags; both endpoints determine connection service; explicit substances/setpoint aspects and owned control signals are emitted; connectors and binding reification nodes remain distinct.
- A25.5–8: Brick status/setpoint classes, unique Point ownership, internal-signal omission, safe System cascade deletion, and physical locations have regression coverage. Published A1/A2/A11 Brick exports pass both constraint validators. The new HVAC zone conforms. The empty water System preserves its one S223 Warning, while its Brick export has no Violation and passes both validators; no System member is invented to hide the warning.
- A25.9: the owner selected flexible presentation wrappers with optional populated presets. RTU wrappers preserve exact selected source memberships without asserting physical containment, System membership or equivalence. Container.members retains source-only targets; geometry bounds use drawable targets. AHU, boiler, chiller and tower presets contain authored components/circuits; they are not a claim of complete thermal simulation support.
- A25.10: old A12/A13 TopBraid directories carry SUPERSEDED labels, preserving original inputs/reports. Catalog counts explicitly distinguish 66/29 template availability from 69/26 offered actions after three atomic composites. Authored availability does not silently set boundary annotations or imply an isolated equipment fragment conforms.
- A23.9–10: legacy control exports no longer use the private SupplyAirTemperatureControl composite or degC as a base unit (K with displayUnit degC is correct). All14 current project and asserted-RDF paths produce identical CXF, Modelica and binding payloads, including System-only; published CXF acceptance and actual Buildings translation pass for all12 control artifacts.

The terminal fresh14-project/12-control corpus is `verification/followups/third-pass-final-generated-conformance/result.json`. All14 current input/artifact hashes match, full native inference and findings match the TopBraid global-AF oracle, and both S223/Brick constraint validators pass. Jena independently checks constraints over the TopBraid closure; it is not a second independent AF implementation. Thirteen external input sets exactly match the completed checkpoint and reuse explicitly attributed receipts; all14 project/artifact captures are fresh, all native comparisons rerun, and changed legacy RDF was externally revalidated. Earlier debug/failed-test logs remain diagnostic checkpoints rather than passing evidence. Foreign named graphs remain retained and editable, but semantic evaluation explicitly reports its existing named-graph limitation. Human review gates elsewhere in this plan are unaffected.

#### Final third-pass integration checkpoint

The technical third-pass checklist entries are now checked against their scoped
receipts, including final WASM replay. The final native workspace has 401 passing
tests. All 14 current model artifacts match independently validated captures;
all 12 control artifacts retain published CXF-reader acceptance and Buildings
translation evidence. Eight current independent physics cases and nine real
controller fault cases replay through final WASM `55340f36…`.
The outdoor-damper-stuck-closed detection limit remains explicit. A24's required
human comparison of APAR thresholds against the paper is still unchecked.

## Fourth review pass (2026-12-07, about 09:00–09:45, uncommitted working tree)

Five independent audits again built the CLI in isolation and drove the app in a
browser. A23 holds apart from the hunting item, A25's boundary, aspect, owner and
CDL-port items hold, the open A15 item is done in fact, and regression is clean
(13,145 `s223:` uses all in the pin; 14 examples and 94 recipe graphs at zero
TopBraid violations; CXF, Modelica and bindings byte-identical from project and
RDF on all 14 examples). The items below remained or are new.

### A26 — Editing imported RDF

- [x] Editing an imported third-party graph leaves it valid: deleting a connection removes its `cnx` triples and label (G36 A-1 `connection-3` leaves two dangling), new equipment attaches to a typed System, and a cascade delete that reports `applied=true` still compiles.
- [x] Nothing is dropped silently on import: a pinned class absent from the catalog (`s223:Compressor`) is shown or reported; a Connection with three ConnectionPoints keeps all branches (`projection/nodes.rs:207-213`); `connectsThrough` with blank-node ConnectionPoints is read (`nodes.rs:199`).
- [x] One unsupported Function or unowned Property does not make the whole model read-only; the shipped `web/public/models/ahu-reference-a13.ttl` is editable. Diagnostics cite IRIs, not internal ids, and SHACL diagnostics on imports carry targets.
- [x] Imported layout follows topology instead of a fixed four-wide grid (`projection/nodes.rs:24`), and routes are not blocked.
- [x] Round-trip tests run with the embedded `rdfSource` stripped, so isomorphism is not true by construction (`retained_rdf.rs:88`).

### A27 — S223 modelling, fourth pass

- [x] `ofSubstance` (with `ofMedium`) is emitted for concentration and particulate properties; setting it in the editor does not produce an undiagnosed SHACL violation. The A25 tick for this is not supported: zero `ofSubstance` triples in 109 graphs.
- [x] Water service propagates around a loop: a generic valve on a hot-water loop does not leave two connections `Fluid-Water` and two `Water-HotWater`.
- [x] Each example has its own IRI base (five share `urn:pid:reference-vav:`).
- [x] The project-root System does not list both a member and that member's contained parts (145 redundant `hasMember`); two Systems do not claim one boundary ConnectionPoint.
- [x] DomainSpaces belong to an `s223:Zone` (13 of 14 examples have none); temperature-difference deadbands carry `qudt:isDeltaQuantity`; control-signal properties have a label, kind and unit; reification nodes move out of the default graph.
- [x] Decide whether `executes` comes from a Controller. The pin's Equipment shape allows any Equipment, so the current AHU-executes form is legal, but the committee models use a Controller.
- [x] `ontology/catalog.json` availability (66/29) matches the binary (69/26).

### A28 — Simulation, CDL and FDD, fourth pass

- [x] The valve model has a realistic characteristic (`topology/network/flow.rs:292` scales conductance linearly with command). The four `sequence-*` and the branched plant requests use the realistic coil (conductance ratio 6) and normal setpoints; today they keep the weak coil with setpoints moved to 21–24 °C, and on the realistic coil three limit-cycle by 2–3 K.
- [x] `sequence-heating-cooling` default request: the hot-water pump does not take the 6 °C chilled-water temperature.
- [x] Generated CDL for the showcase AHU is a recognisable sequence: enable and fan/occupancy interlock, no redundant Limiter after a limited PID, integrator held while disabled, a modulating economizer.
- [x] CXF and Modelica share boundary units, and Modelica root connectors use `connect` (2–7 offset equations per file today).
- [x] APAR is applicable on more than one distinct AHU, reaches modes 1–3 (needs a modulating damper), does not fire Rule 15 on a healthy run below about 18 °C outdoor, and detects a cooling valve stuck at 50 % and a −3 K supply sensor bias, or documents them as limits.
- [x] Graph path and project path give the same APAR instances on `system-only-air-handler` (2 against 1).
- [x] The Rust fault-matrix test runs under the real controllers with exact expectations (`apar_physical_matrix_tests.rs:28-75` swaps in constants; the script version checks with `issubset`). Remove the leftover private-IRI clause in `apar/binding.rs`.
- [ ] A fan fault exists so the fan proof can be false. APAR thresholds checked against the paper by a person (still open from A24).

### A29 — Brick, fourth pass

- [x] A wrapped Brick container exports real Brick relations (`hasPart`, `hasPoint`, `feeds`) instead of the private `hasPresentationMember` predicate (`brick-view/src/presentation.rs:56`), survives plain-Turtle export, and cannot be left empty.
- [x] Wrapping checks class compatibility against the alignment (`brick_groups.rs:140-272` accepts `brick:Chiller` around a damper, `brick:Elevator` around a VAV).
- [x] Wrapping members of an existing container nests them instead of `AmbiguousBrickContainerOwner`.
- [x] Presets create points; water-system presets create members; more classes than nine (RTU).
- [x] Static pressure maps to `Supply_Air_Static_Pressure_Sensor` and `Static_Pressure_Setpoint` (`points.rs:205`, `:229`); published-model points get specific classes from Role aspects (9 of 34 are bare `brick:Sensor`).
- [x] Leaf-level `feeds` are exported so pumps are not orphaned (`AmbiguousAggregateBrickFlow` in 10 of 14 examples); the published VAV exports its feeds.
- [x] `hasPhysicalLocation` can be authored so `hasLocation` is emitted (0 in 19 exports).
- [x] A Zone and its DomainSpace are not both `rec:HVACZone`; the project-root `brick:System` is not exported.

Fourth-pass implementation follow-up: see the [rendered review bundle](../../verification/fourth-pass/review.html) and [requirement ledger](../../verification/fourth-pass/requirements.json) for terminal evidence. All technical findings are verified; A28.8 remains partial solely for the requested human comparison of APAR thresholds against the paper. Publication is owner-confirmed and independently supported by ASHRAE’s December 4 notice for ANSI/ASHRAE Standard 223-2026. Earlier review paragraphs describe the audit snapshot, not current implementation.

## Fifth review pass: carrying the core point (2026-12-11, uncommitted working tree)

Measured on `apar-instrumented-ahu` with everything non-S223 stripped: the HMI
scene and Brick are complete, APAR finds the same 10 signal bindings, simulation
runs open-loop, and only control produces nothing. Added context per layer: HMI
none; Brick optional labels; APAR 5 parameters plus 14 defaults; simulation about
14 request scalars plus network assumptions; control 21 blocks, 24 wires, 28
parameters, 23 bindings. Fourth-pass re-check: simulations settle without hunting,
showcase CDL has enable and economizer, APAR works on two AHUs, IRI bases are
distinct.

### A30 — Engine support for showing one model, many layers

- [x] Per-layer manifest in the generated artifacts: the S223 IRIs each layer consumed and the added-context items with their source (`s223-wasm/src/graph_api.rs`).
- [x] `lineage(iri)` export joining `cdl.bindings`, `scene.bindings`, `aparInstances[].bindings`, `brick.points[].sourceIds` and simulation series.
- [x] The property IRI appears in CXF and Modelica (zero `urn:pid` strings today); `cdl.bindings` uses full IRIs and covers internal wires; simulation samples, `propertyMetadata` and project-path diagnostics key on IRIs.
- [x] Uniform `coverage {supported, total, missing: [{iri, reason}]}` for every layer; control reports unobserved inputs and dangling outputs; simulation names the missing input.
- [x] Values shared between layers live once in the model as property values: minimum outdoor air (0.2), changeover (20 °C) and hot-water supply temperature are entered separately in CDL, APAR and the request today. Derive pump temperature from the loop medium (`support.rs:408` still gives the heating pump 6 °C on the default request).
- [x] Staged generation: results from pure S223 first, then the delta each context adds.
- [x] Layer isolation in `project_graph` and `s223-wasm`: a control-fact problem nulls only CDL and closed-loop simulation. Store S231 facts once (they are in both the default and application graphs, and a mismatch nulls every layer). Today `compile_project` (`s223-wasm/src/lib.rs:78-80`) suppresses `dataset` whenever any `Error` diagnostic is present, and `generateArtifacts` (`web/src/lib/project.ts:204-206`) aborts all layers when `dataset` is null; emit the compiled/inferred dataset whenever RDF compilation succeeds and tag diagnostics per layer in `GeneratedArtifacts` (`graph_api.rs:71-88`) so surviving layers still render—including on read-only imported RDF (`generate_from_graph`).
- [x] Context-only re-evaluation boundary: keep pure-S223 validation/inference (`Engine::official().validate_infer`) and static layer projections (Brick, P&ID) decoupled from layer-context edits (APAR parameters, simulation assumptions, control inputs) so live UI re-runs do not re-execute the 141,904-triple SHACL closure when only context changes.
- [x] Diagnostics: deleting the heating valve reports "no model implemented for AHU"; a second return sensor is reported as "missing"; fix both wordings.
- [x] Still partial from the fourth pass: a wrapped Brick System exports `rec:includes` only and loses its name in plain Turtle; cascade-deleting a damper on an imported model is refused (`InvalidActuatorTarget`).

## Guideline 36 generated control (owner direction, 2026-12-12)

This reopens Guideline 36, which was deferred on 2026-12-03. Goal: for equipment
configurations Guideline 36 specifies, the control layer is generated from the
S223 model, so control behaves like the other layers: the model selects it and the
user adds a short list of design values. Authored control stays for everything
Guideline 36 does not cover.

Starting position, checked 2026-12-12: the pinned `cdl-*` crates support composite
classes (model, CXF read and write, execution expands composites, array
sequences). No Guideline 36 sequence library and no Modelica or modelica-json
importer was found in `ace-cdl-explorer`. The pinned ontology carries a small
`g36:` vocabulary (`FanWithVFD`, `HotWaterValve`, `ChilledWaterValve`,
`TwoPositionDamper`, `Zone`, `ZoneGroup` and others), and the committee's G36
example models are in the repo. Section references below are from memory of
Guideline 36-2021 and need checking against the text.

### A31 — Sequences generated from equipment

- [x] Source decided (owner, 2026-12-12): the Buildings library's open CDL implementations of Guideline 36 (`Buildings.Controls.OBC.ASHRAE.G36`).
- [x] Pin one Buildings release (15.0.0 is already used here for the OpenModelica checks) with hash, licence text and third-party notice, and record which Guideline 36 edition that release implements.
- [x] Import path from the Buildings Modelica source to the pinned `cdl-model` composites (none exists in `ace-cdl-explorer` today): either a converter built here or upstream, or modelica-json output from LBNL's tooling, checked in as pinned CXF. The sequences are not rewritten by hand.
- [x] Each imported sequence reproduces the Buildings validation model's reference results within a stated tolerance when run in `cdl-exec`.
- [x] Sequence library as CDL composites that the pinned crates execute and CXF round-trips: first VAV reheat terminal, then the multi-zone VAV AHU supply-air temperature reset and duct static pressure reset with trim and respond. If composites of this size expose gaps in `cdl-exec` or `cdl-cxf`, fix them upstream in `ace-cdl-explorer`.
- [x] Configuration recogniser over the S223 graph (new module beside `s223-cdl`): given a System or Equipment, return the Guideline 36 configuration it matches and the structural options read from topology (heating coil present, relief or return fan, separate minimum outdoor air damper, fan-powered or not), or the reasons it matches none. Graph queries only; no template strings or names.
- [x] Required-points binding per sequence, by role, aspect and observation location, the same way APAR signals bind. Coverage is reported in the uniform form from A30: required, bound, missing with the model element that would satisfy each.
- [x] Trim-and-respond requests follow the model: zones send requests to the AHU that serves them, found from connection topology, not from a list.
- [x] Designer-provided values are the only added context: setpoints, design airflows, zone areas, ventilation parameters. Stored once as S223 property values where the standard has a place for them, otherwise as sequence parameters; never duplicated per layer (see A30).
- [x] Generated control is emitted as S223 Functions with `hasInput`/`hasOutput` and S231 classes exactly like authored control, so CXF, Modelica, simulation and lineage need no second path. A generated sequence is marked as generated and regenerates when the model changes; a user may detach it to edit.
- [x] Plant simulation can host the first slice: several zones on one AHU, VAV dampers that change duct static pressure, zone airflow measurement, reheat. Today the fan model is pressure as a function of speed only.
- [x] Analytics: Guideline 36 AHU fault conditions alongside APAR, bound from the same points, with the relationship between the two stated.
- [x] Evidence: source sequences compared with Buildings reference results and replayed by separate agents; closed-loop runs settle; removing a required point degrades the affected sequence with a named diagnostic. This is agent review. Human comparison of AHU AFDD conditions against Addendum p remains open.

A31 source/control checkpoint (2026-12-12): `crates/s223-g36` imports typed OpenModelica source ASTs through `scripts/build-g36-import.py`; exact release/class/edition/license/artifact hashes are in `data/g36/source-pin.json`. All four source families execute and CXF/Modelica round-trip. Actual unmodified Buildings validation receipts, including all four trim/respond specializations, are in `verification/fifth-pass/g36/*-reference/native-comparison.json`. A real coincident sampler/PID-reset discrepancy was fixed against exact published CDL0.2.0 sources with portable vendor provenance and replayed by the coordinating agent, independently of the implementing agent. This is agent review, not human approval. Source composites mechanically expand into the existing S223/S231 Function path, with model-unit boundary adapters and true pressure-setpoint observability. Native tests cover topology without label heuristics, separate served-room bindings, readonly/detach, named-graph provenance recovery, persisted designer data and required-sensor removal. Authoring uses source declaration defaults plus canonical model designer overrides; validation-model tuning remains solely a reference specialization. The supported two-zone example and source-composite browser share the same executable model. The physical first slice passes healthy, heating and stuck-damper runs; native AHU AFDD predicates and timing have a separate agent source review; the requested human guideline-text check remains open. The production WASM four-hour healthy run matches all eleven compared native values within the stated 1e-5 tolerance (maximum observed difference 3.56e-15). Requirement-level engine evidence is recorded in `verification/fifth-pass/requirements.json`, the A30 acceptance audit and the G36 acceptance audit. Web and learning acceptance, including paired trend presentation, remains tracked in their own plans.

## Sixth review pass: fifth-pass ticks checked (2026-12-12, uncommitted working tree)

Every A30 and A31 box was ticked within a day. Re-run independently on
`apar-instrumented-ahu`, a renamed-IRI import of it, `open223-g36-A-2.ttl` and
`guideline36-two-zone`. What holds: lineage on project and imported models; IRI-keyed
bindings and series; SHACL closure skipped on context-only edits (1.15 s cold,
0.27 s after a gain edit); per-layer survival of a control fault; Brick wrapper
export and cascade delete; the Buildings pin and hashes; the importer (re-run
byte-identical); the four OpenModelica reference comparisons (re-simulated,
max error 3e-4); the recogniser with every IRI and label replaced; request
routing by topology; emitted control passing S223 SHACL; the two-zone plant run
(zones 24.0 °C, supply 13 °C, static 25 Pa). The ticks above are left as found;
the items below are what they overstate.

### A32 — Manifest, coverage and stages must be true

- [x] Coverage is computed from what a layer needs, not `consumed.len()` plus `missing.len()` (`layer_manifest.rs:474-475`). Today control reads 53/53 and simulation 44/44 with the supply-air sensor deleted while the run fails with `MissingControlInput`; A-2 reads 19/19 while its run fails; analytics reads 12/12 with the design values removed.
- [x] `missing[].iri` is always a model element: no `u1`, `u_m`, `function-2`, template names or empty strings. The unobserved-input check must not depend on `behavior == "observable"` (`layer_manifest.rs:326`).
- [x] Simulation manifest is derived from the run: consumed is the air and water paths actually solved (the controller is listed as a physical component today), and added context is the request used, including its `network` block and the constants at `network_runtime.rs:10-13`.
- [x] The default request runs the default examples: `examples/simulation-request.json` fails on `apar-instrumented-ahu` with `MissingDamperFlowModel`.
- [x] Counts mean what a person would count. Control "reads 1574" is internal block signals; generated control "adds 38" and authored control "adds 95" list block implementations. Report required points read and designer or authored items added, with internals separate.
- [x] Stages agree with the manifest and carry artifacts: the Brick stage is credited with 88 control parameters; HMI reads 61/96 in stages and 60/60 in the manifest.
- [x] Diagnostics carry a layer field at source (tagging is by code substring, default "rdf"), key on IRIs in simulation failures, and name the offending element: a removed S231 class is reported as an unbound input on a downstream block, and `MissingFunctionImplementation` lands under HMI and analytics.
- [x] Minimum outdoor air still has three homes: `economizer-pi yMin`, the default request's `outdoorAirFraction`, and `network.mixingDamper.minimumOutdoorFraction`.
- [x] Control bindings stored once: 48 reified statements in the application graph restate default-graph `hasInput`/`hasOutput`, and corrupting one raises nothing.
- [x] Guideline 36 has its own manifest entry (folded into analytics today); the web calls `lineage` through the protocol (exported, no caller found in `wasm-protocol.ts`).
- [x] Function labels are not emitted as `"urn:pid:apar instrumented ahu:entity:cooling pi hold"`; a Brick wrapper stays listed as added context after plain-Turtle import.

A32 native/API implementation checkpoint: all eleven follow-ups have scoped evidence in [the A32 receipt](../../verification/sixth-pass/a32.md). Coverage now counts explicit requirements, internal implementations are separate, actual physical runs carry their own request manifest, and stages include artifacts. Nine dedicated review regressions pass; the s223-wasm suite passes 59 tests plus the actual four-hour default-analytics integration. Production-WASM/browser integration remains with B28. Earlier acceptance paragraphs retain their original snapshots.

### A33 — Guideline 36 generation, second pass

- [x] Designer-provided values really are the only added context. Today each terminal needs nine placeholder Properties named after Buildings ports (`u1Win`, `u1Occ`, `ppmCO2`, `ppmCO2Set`, `oveFloSet`, `oveDamPos`, `uHeaOff`, `u1HotPla`, `uOpeMod`) and each sequence an operating-mode constant; on asserted Turtle alone 8 of 19 points bind. Import each class with its conditional components selected from the model (no window switch, no CO2 sensor means those branches are off), and derive operating mode from a schedule or mode sequence.
- [x] Keep composite parameters, enumerations and array dimensions through import (flattened to literals today, re-evaluated in `parameters.rs` with a silent fallback); expose `numIgnReq`, `triAmo`, `resAmo`; stop validation-model values leaking in (`floHys=0.01`, `staPreMul`, `hotWatRes`, structural flags).
- [x] Import the multi-zone AHU `Controller` (economizer, minimum outdoor air, valve sequencing, operating mode, zone groups). Today the AHU side is two setpoint blocks around authored PI loops and a fixed outdoor damper, shown under a "generated" badge.
- [x] Static pressure reset responds in the example: with zone 1 at 6 kW it sits 9.5 K over setpoint, damper 100 %, while static stays at 31 of 450 Pa because two zones can never exceed `numIgnReq = 2` by enough.
- [x] A missing point suspends only the sequence that needs it: removing the zone-1 temperature sensor takes down the AHU and the fully bound zone 2 (766 functions to 7).
- [x] Reheat has reference coverage: the Buildings reheat validation never heats (valve and hot-water requests are 0 for 24 h). Use or build a heating case and compare.
- [x] Fix `separateMinimumOutdoorDamper: true` for one ordinary outdoor damper (`recognize.rs`); relief and return fan flags change something or are not reported; add a single-zone answer.
- [ ] The CDL sampler and PID-reset fix goes upstream to `ace-cdl-explorer` and is released; the crates are patched locally while still declared `=0.2.0`.
- [ ] Fault conditions: checked against the Addendum p text by a person (Buildings has no AFDD to compare with), named rather than "Condition 1…15", and evaluated on simulated trends.
- [x] Evidence wording: "independently replayed by the root reviewer" and "someone other than the implementer" describe agent review. Say so, and leave the human check open.

A33 implementation checkpoint (2026-12-12): eight technical findings are addressed within the exact source-profile limits in [the A33 evidence ledger](../../verification/sixth-pass/a33.md) and [requirement audit](../../verification/sixth-pass/a33-acceptance.json). The full AHU Controller and a new reheat heating case compare every original output against actual OpenModelica execution. All 30 focused G36 tests, four source-controlled physical cases and the real simulated-trend AFDD check pass. A single-zone AHU and unsupported return/relief-fan or dedicated-damper alternatives receive explicit source-scope answers; they are not claimed as generated configurations. A33.8 remains open for upstream publication of the later sampler/PID-reset fix, and A33.9 remains open solely for human Addendum-p text approval. Agent replay is not human certification. Production-WASM/browser acceptance is tracked by the coordinating integration gate.

A33 integration correction: source Functions with unused outputs retain those outputs as producer-bound Properties, preserving S223 conformance without suppressing warnings. Host policy `g36-expansion-v3:` refreshes earlier same-pin expansions. Exact source-connector observations and existing flow signals supply runtime ventilation targets through explicit application metadata; they are not static designer values. The new full-AHU reference covers heating, cooling and the minimum-damper connector. The public default gate preserves zero-issue SHACL conformance, real positive main-coil heat delivery and the conservation check. See the A33 ledger for numerical/event bounds and the declared cold-start scenario.

## Seventh review pass: sixth-pass ticks checked (2026-12-12, later, uncommitted working tree)

Re-run independently through a native probe on `apar-instrumented-ahu`,
`guideline36-two-zone`, renamed-IRI imports and `open223-g36-A-2.ttl`, and with
OpenModelica on the pinned Buildings source. What holds now: control, Guideline 36
and simulation coverage count explicit requirements; internals are separate;
bindings are stored once and a corrupted wire is detected; a Guideline 36
manifest entry exists and the web calls `lineage`; the nine port-named
placeholders are gone; the multi-zone AHU `Controller` is imported (14 classes,
317 primitives, no authored PI loops, 947 of 948 Functions generated); both new
reference fixtures match OpenModelica (worst 6e-4); suspension is scoped to the
owner; the recogniser fixes hold with every IRI and label renamed; the emitted
graph (26,987 triples) passes SHACL with no issues. Ticks above are left as found.

### A34 — Manifest and coverage, third pass

- [ ] Count what the user added. Authored control shows "adds 27" (26 parameters and one "authored program"); its 22 blocks sit under internals and its 25 wires appear nowhere. Generated control shows "adds 5 + 3" (four schedule numbers, an "authored control" item, three source hashes) while the 27 `g36.design.*` designer values are counted as reads. Report authored blocks, wires and parameters for authored control and designer values for generated control; detaching already shows the real contrast (5 becomes 265).
- [ ] Analytics "adds 38" on every model, including a blank one and models with no instances: list only the defaults the applicable rules use.
- [ ] Coverage follows the run for simulation and analytics. Still full while failing: A-2 11/11 (`UnsupportedPhysicalObservation`); `economizer-dual-path` 30/30 (`InconsistentFlowConstraints`); any control fault 36/36 with no result and no manifest; analytics 14/14 with all 28 APAR rules `unknown`. HMI, Brick, analytics and RDF coverage is still consumed plus missing (`layer_requirements.rs:68-72`).
- [ ] Missing items point at the element at fault: unknown targets are rewritten to the project root (`layer_requirements.rs:54-58`), so "u1 is unbound" lands on the AHU; a deleted supply sensor reads "Setpoint: expected one semantic property; found 0".
- [ ] A Brick presentation wrapper must not take down other layers: after an IRI rename it fails with `InvalidBrickPresentationGroup`, control reads 0/17 with nothing missing, and the error is filed under simulation and RDF (`pid-model/src/brick_groups.rs:327`).
- [ ] Design values survive plain Turtle: after a round trip CDL emits `LessThreshold(h = 0.5)` without `t = 20.0`, control still reads 17/17, and APAR loses all three values.
- [ ] Project path: one unbound input or unknown class yields 22 `MissingFunctionImplementation` errors and control 0/24; report the one Function.
- [ ] The default request runs every runnable example: it fails on the web default (simulation 70/73, `AmbiguousAirBoundary`), `sequence-supply-reset`, `sequence-fan-pressure` and `economizer-dual-path`. Use each example's own request for its manifest.
- [ ] The pure-S223 stage is right: two-zone shows HMI 207/1059 and analytics 14/863 from 848 "Property ownership is absent" rows on control signals.
- [ ] Minimum outdoor air: `network.mixingDamper.minimumOutdoorFraction` still overrides silently (0.5 moves mixed air 25.2 to 27.6 °C with the command at 0.2). List the unlisted solver constants (valve rangeability 50, default edge resistance 1.0).
- [ ] Labels: the compiler still writes `rdfs:label "urn:pid:…:entity:c1"` on connections and connection points (56 on the AHU example, about 200 on two-zone).
- [ ] Generation time: two-zone takes 4.2 s to compile and 15–24 s to generate 32 MB of JSON natively. About 62 % is in `layer_stages::finish` (three manifest builds, a full store scan per label, baseline graphics regenerated); wire routing is the largest single frame; SHACL is about 17 %. Build the manifest once, index labels, and stop shipping 948 Functions of internals by default.
  - December 14 checkpoint: labels, subjects and root are indexed per snapshot; observation repairs are prepared once per distinct missing Property across evaluated layers. On the frozen full two-zone input, baseline-comparison finishing fell from 9.22 to 3.79 s (59%), with complete normalized output parity. Full current and pure-S223 baseline manifests remain distinct semantic evaluations. Identity-mapped simulation traces skip the redundant JSON value/deserialization pass; imported identifiers retain the original restoration path. A measured routing-cache candidate was removed because it did not help rename latency. Interactive browser timings remain unchanged, so this item stays open. See [performance review](../../verification/performance-generation-2026-12-14/review.md).

### A35 — Guideline 36 generation, third pass

- [ ] Economizer direction. The generated economizer opens the outdoor damper fully at 30 °C and 20 °C outdoors and holds minimum at 17, 10 and 0 °C. OpenModelica on the pinned source does the same. In `Economizers/Subsequences/Enable.mo` the hysteresis on `TOut − TOutCut` feeds `Or or2` and then `not2` with no negation before it, and upstream master has the same wiring. Establish whether this is an upstream defect or a use of the block that the import gets wrong; report upstream if it is theirs. Until then say so in the app. Add a gate that checks damper direction against outdoor temperature (every physical receipt shows the damper at 1.0 and none checks it). Surface Buildings' "Climate zone is not specified!" warning.
- [ ] Operating mode comes from the model or a generated sequence. Today the user must author a pulse Function emitting Buildings mode integers 1 and 7 into a Property typed as a dimensionless ratio; generation never asks for it and simulation fails without it. No setup or setback: after the schedule goes unoccupied zones climb to 182 °C.
- [ ] Bind setpoints and window contacts by S223 role and aspect, not by keys ending in Buildings port names (`#TCooSet`, `#THeaSet`, `#u1Win`). A plain window-contact sensor is ignored today.
- [ ] Required designer values are asked for: `VDesTotOutAir_flow` defaults to 0 m³/s and `pMaxSet` to 1000 Pa silently. Warn when `numIgnReq` is at or above the zone count (the static-reset fix is `pNumIgnReq = 0` in the example plus retuned PI times; with the default of 2 the zone still sits at 33 °C).
- [ ] Configuration options come from the model: the AHU profile is hard-coded in `build-g36-configurations.py` (single damper, barometric relief, no freeze protection, climate zone unspecified); only the heating coil is read. Zone groups and the operating-mode sequence are not imported; correct A33.3's wording.
- [ ] Reference fixtures exercise the logic: the reheat valve is 1.0 at every sample; outdoor temperature, mode, supply setpoint and minimum damper are constant in the AHU case. Add cases that cross economizer enable, modulate the valve and reset supply temperature.
- [ ] A suspended owner does not block simulation of the rest (`simulate-project` returns no result).
- [ ] A day can be simulated at the verified control step (20,000-step cap stops at 5.5 h); zone 1 limit-cycles 23.5–26.1 °C at 10 and 17 °C outdoors.
- [ ] `build-g36-import.py` runs clean (`KeyError: 'cat'` on the trim-and-respond validation import); re-importing asserted Turtle that carries `g36.design.*` Properties fails with `InvalidOrDuplicateId`.
  - December 14 benchmark checkpoint: generic, shape-checked Modelica `cat` evaluation fixes the source-import failure; all four complete validation graphs were freshly recreated and passed published-vector and independent Modelica comparisons. The separate asserted-Turtle re-import finding remains open. [Executed evidence](../../verification/obc-benchmarks-2026-12-14/review.md).
- [ ] Fault conditions on trends: supply-temperature bias and 30 % leaking valves raise nothing; an outdoor-damper stuck fault cannot be injected; the inverted economizer raises nothing. The "declared cold start" is −40 °C outdoors; 0 °C with zone losses gives 41.5 % valve and is the honest case.
- [ ] Still open from A33: upstream CDL release; human check of fault conditions against Addendum p.
