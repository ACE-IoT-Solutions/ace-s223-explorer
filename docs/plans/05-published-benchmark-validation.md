# Published control and building-model benchmarks

December 14, 2026. This extends independent numerical and semantic evidence; it does not replace either. [Executed evidence](../../verification/obc-benchmarks-2026-12-14/review.md).

## Acceptance layers

| Layer | Reference | Status |
| --- | --- | --- |
| CDL import, composition, parameters and execution | Pinned Buildings 15 published Dymola regression vectors for four G36 validation families | Passed locally: every published signal, 63 signals and 5,868 values |
| Independent controller execution | Fresh OpenModelica execution of the same unmodified models; exact discrete values and 0.001 absolute real tolerance, at most one second of event alignment | Passed locally: 117,903 comparisons |
| S223 modeling and derived-artifact consistency | Existing official SHACL/AF, Brick and complete native/WASM artifact gates | Separate evidence; the CDL benchmark does not prove S223 physical topology or binding correctness |
| Educational air/water physics | Existing independently integrated published-component Modelica balances, perturbations, conservation and refinement | Existing scoped evidence; not a published whole-building benchmark |
| Whole-building control performance | BOPTEST `multizone_office_simple_air` scenarios, embedded baseline, framework KPIs | Not executed; implementation and evaluation work below |
| Building-envelope simulation accuracy | Published VDI 6007 room cases, then Buildings BESTEST/ASHRAE 140 | VDI cases 1 and 2 pass selected 60-day native standalone envelope/hourly comparisons. Original source assertions pass externally. HVAC coupling and BESTEST remain open; earlier air/water admission is still blocked |

OpenBuildingControl explicitly distinguishes verification of a controller implementation from validation of the controlled building system. Its [verification method](https://obc.lbl.gov/specification/verification.html) compares common input/parameter trajectories with declared value and time tolerances. Its [controls library](https://obc.lbl.gov/specification/controlsLibrary.html) publishes validation and closed-loop examples. Our control gate uses the source commit already pinned by this project, not an untracked latest library.

## Implemented

- [x] Rebuild complete validation graphs from unmodified compiler ASTs and round-trip them through the current CXF reader before native CDL execution.
- [x] Verify imported source files and published expected vectors against the checksum-pinned Buildings archive, download the expected files from their immutable upstream URLs and retain their hashes.
- [x] Check every published input, internal signal and output, including all reference timestamps and compressed constant series. Preserve the original values and report errors; never regenerate expected vectors from native output.
- [x] Separately execute the four original validation models with OpenModelica, compare every published signal on the regular 30-second grid, and retain exact Boolean/integer comparisons against raw source results.
- [x] Cover negative controls for wrong values, discrete changes, missing signals, late events, nonfinite data and malformed references.
- [x] Fix source `cat` evaluation generically for Modelica's one-based array dimension, including table construction and invalid-shape rejection. Rebuild all four source imports successfully.
- [x] Provide `scripts/run-obc-benchmarks.sh` and a called CI workflow. Local execution passed; the new Linux CI job has not yet run.

## BOPTEST execution plan

The [published simple-air office case](https://ibpsa.github.io/project1-boptest/testcases/ibpsa/testcases_ibpsa_multizone_office_simple_air/) is a five-zone Chicago office with VAV terminal reheat, chiller and heat-pump equipment. Its published scenarios and embedded baseline are the comparison, rather than this project's illustrative two-zone design or the savings reported for a different OBC case study.

- [ ] Pin a BOPTEST release, FMU, weather, scenario definitions, baseline receipts, API metadata and KPI-calculator version with checksums. Preserve heating, cooling and mixed-day scenarios, initialization and warm-up; do not publish to the public results dashboard automatically.
- [ ] Model the five-zone case in S223 from its authoritative topology. Retain AHU equipment/component containment separately from System membership, medium-specific connection points, served DomainSpaces, explicit measurement locations and controller bindings. Check it through the official semantic and independent artifact gates.
- [ ] Build a stateful adapter between the compiled Rust controller and the emulator API. Resolve input/output points explicitly through model Properties and units. Reject missing/ambiguous bindings. Preserve controller state, timers, resets and operation modes over every step and across any execution chunks. Avoid rebuilding the controller for each REST call.
- [ ] Execute our controller against the same external plant, weather and occupancy as the embedded baseline. Use BOPTEST's own discomfort, energy, peak power, cost and emissions calculations with the same scenario configuration, normalization, sample period and warm-up. This evaluates controls against an external plant; it does not establish native-plant equivalence.
- [ ] Validate native plant components separately under matching prescribed boundaries and perturbations before attempting plant-level comparisons. Establish tolerances and convergence tests before evaluating the results. Keep supported-model limits and failed cases visible.
- [ ] Add explicit models or unsupported diagnostics for envelope thermal mass, solar/window loads, weather/schedules, humidity/latent effects, infiltration, chiller/heat-pump performance and electrical fan/pump power as needed by the chosen benchmark. An S223 equipment class being representable does not mean its complete physics is implemented.
- [ ] Support the benchmark duration without resetting state or silently stretching the timestep. The current 20,000-step request limit is a constraint; chunking must preserve all plant/controller state. No timestep or equation changes simply to fit the test.
- [ ] Publish a per-scenario comparison with provenance, numerical residuals, comfort/energy tradeoffs and explicit failures. Keep BOPTEST scores separate from controller-trajectory agreement and from field calibration.

BESTEST is a later envelope-simulation gate. Do not claim ASHRAE 140 compliance from successful CDL comparisons or from the existing mixed-tank/linear-network reference models. See the [Buildings BESTEST method](https://build.openmodelica.org/Documentation/Buildings%40master.ThermalZones.Detailed.Validation.BESTEST.UsersGuide.html) and [BOPTEST KPI definitions](https://ibpsa.github.io/project1-boptest/docs-design/core_kpi.html).

## Executed building-physics checkpoint — December 14, 2026

[Building validation report](../../verification/building-validation-2026-12-14/review.html) and [source report](../../verification/building-validation-2026-12-14/review.md).

- [x] Validate a zero-finding S223 model with two independently stored room-air domains against actual published Buildings mixing-volume components, using explicitly declared constant-density sensible-medium parameters.
- [x] Execute sealed equilibrium, heating, cooling, ventilated cooling, gains with ventilation, and unequal-room/higher-flow cases. Check temperatures, mass and energy balances at 60/30/15 seconds and an explicitly selected 1-second internal physics interval.
- [x] Add `network.physicsTimestepSeconds` for open-loop refinement, retaining the requested output interval, controller scheduling restrictions and 20,000 internal-step limit. Normal default integration remains unchanged.
- [x] Verify project/RDF equivalence without embedded sourceProject and full native/WASM result equivalence for all 24 room/cadence combinations. Retain all 16 existing real-controller closed-loop regressions.
- [x] Execute negative controls: omitted room gain and incorrect room volume remain conserving but disagree with the unchanged independent reference by 2.36 K and 4.61 K respectively.
- [x] Execute original published VDI 6007 cases 1 and 2, including their own filtered 0.15 K criterion and days 1/10/60, using unmodified pinned Buildings models. Both external references pass; neither is represented faithfully by the native solver.
- [x] Retain blocked native admission explicitly. Do not replace the source's zero air capacity with artificial air mass, omit wall capacities, or route radiant gains into the convective room-air load.
- [x] Provide a reproducible local driver, source/binary hashes, full traces and review plots, plus a CI job that distinguishes room-physics success from blocked building validation. New CI execution remains pending.

### Building-model implementation and acceptance

December 15: [general thermal-network checkpoint](06-building-thermal-networks.md)
implements wall capacities, massless nodes, linearized surface radiation and
event-aligned schedules through a standalone native/WASM API. Selected VDI
hourly comparisons now pass. Selected coupled room/mass/interzone checks and a viewer sourcing/import guide are implemented; longer building references and native execution of the original
continuous filtered/hysteresis assertion remain separate open work. Preserve the
December 14 blocked air/water admission as historical evidence.

- [x] Add general thermal capacitance/conductance networks tied to actual PhysicalSpaces/DomainSpaces with explicit parameters and provenance. Wall and internal-mass states are thermal states, not fictional air volumes. Reject unanchored massless algebraic states and unsupported nonlinear exchange instead of guessing.
- [x] Preserve separate convective and radiative gain paths, interior/exterior wall storage, surface exchange and outdoor boundary conditions. Implement periodic schedules and explicitly defined interpolation/event behavior. VDI cases 1 and 2 are first acceptance fixtures; their topologies and input tables must remain unchanged.
- [ ] Run the full 60-day published cases natively, retaining hourly means, initial conditions, event samples, and the original day-1/day-10/day-60 criterion. Demonstrate timestep convergence and conservation with wall energy included. Compare exact same results in actual WASM.
- [ ] Couple the validated thermal network to graph-derived air/water equipment while preserving all wall/room/controller states across long runs. Add multi-room envelope/interzone tests before weather-driven BESTEST and BOPTEST evaluation. This checkpoint does not complete those later building, weather, HVAC-energy or field-validation gates.
