# Building thermal inputs and conservative coupling — December 15, 2026

The viewer now gets a concrete data path in Simulation: source checked geometry,
construction/material data or documented calibration; derive explicit thermal
parameters; add a JSON sidecar referencing the same S223 DomainSpaces; preview
and apply it; inspect results with their parameter source displayed visibly.

The current accepted format is ACE thermal-context JSON (`dynamicZoneIds`,
`nodeVolumesM3`, `thermalEnvelope`). This is a simulation contract, not a new
IFC/gbXML/REC/Brick standard. Automatic BIM conversion is not implemented.
IFC/gbXML can supply source construction data, and REC/Brick can identify/link
metadata. Source files, revisions, element IDs, derivation/calibration methods,
units and assumptions must be retained. A U-value alone does not specify mass.

The worked example is clearly illustrative: air volumes 100/200 m³, an assumed
1 MJ/K internal mass, 50 W/K exchange and 100 W input. Air capacity comes only
from the solver's declared rho=1.2 kg/m³, cp=1006 J/(kg K), and volume. These are
not surveyed building values or material-library defaults. Separate original
VDI fixtures retain published benchmark parameters. Neither supplies the actual
properties of a viewer's building.

## Coupled runtime

An optional explicit envelope shares one finite room-air capacity with the fluid
solver. HVAC advection is explicit; passive thermal exchange is implicit. Common
substeps split at gain events, retaining wall/room and controller state. Joint
conservation includes additional thermal storage and excludes duplicate air
storage. Unsupported bindings, conflicting capacities, initial conditions and
cadences fail with diagnostics. No positive air volume is invented to couple the
standalone massless VDI approximation.

Three independent two-hour Modelica harnesses use unchanged pinned Buildings
MixingVolume and MSL HeatCapacitor/ThermalConductor components. We compare both
room-air temperatures and internal-mass temperature at every one of 121 output
times. Source tolerances were set before comparison: 0.1 K at 15 s, 0.01 K at 1 s,
0.001 J local/joint conservation and at least 1.7x error reduction per halving
between 60/30/15 s. All three project/RDF comparisons and all 12 complete actual
native/WASM comparisons pass.

| Case | Step (s) | Maximum state error (K) | Maximum energy residual (J) |
|---|---:|---:|---:|
| mass-and-ventilation | 60 | 0.01871995 | 0.00000017 |
| mass-and-ventilation | 30 | 0.00918075 | 0.00000036 |
| mass-and-ventilation | 15 | 0.00454657 | 0.00000018 |
| mass-and-ventilation | 1 | 0.00030044 | 0.00000697 |
| off-grid-gain | 60 | 0.01823783 | 0.00000019 |
| off-grid-gain | 30 | 0.00904608 | 0.00000037 |
| off-grid-gain | 15 | 0.00452926 | 0.00000013 |
| off-grid-gain | 1 | 0.00030044 | 0.00000688 |
| interzone-exchange | 60 | 0.01054826 | 0.00000026 |
| interzone-exchange | 30 | 0.00524599 | 0.00000029 |
| interzone-exchange | 15 | 0.00261601 | 0.00000090 |
| interzone-exchange | 1 | 0.00017397 | 0.00000642 |

Five core coupling regressions and additional graph-boundary checks check shared storage/downstream propagation, off-grid gains,
invalid configurations and real-controller feedback. The feedback comparison
uses identical 3-second physics subdivisions and an isolated internal mass in
the baseline, changing only the mass-to-air link. This avoids attributing a
cadence change to thermal feedback.

All eight standalone VDI envelope runs retain their previous results; all 24
room-air runtime comparisons and 16 real-controller closed-loop comparisons pass
on the captured module. Documented fault-detection limits remain unchanged.
The full Rust check passes 599 tests (ignored tests remain recorded). External building URI and citation-preservation checks pass at both core and graph API boundaries. Frontend 69 checks, nine affected
browser checks (including readiness and accessible source/import workflows),
ten packaging integrity tests and actual production-prefix delivery pass.

The production browser check serves exact compiled assets under
`/ace-s223-explorer/` within an isolated browser. It checks all selected receipt
links and runs the worked coupled example. It starts no extra app server.

## Limits

These checks establish equations/numerics and the stated workflows for the
captured cases, not whether illustrative parameters describe a real building.
The harnesses are authored component comparisons, not published whole-building
VDI/BESTEST/BOPTEST cases. Weather/solar/window models, nonlinear radiation,
moisture/infiltration, automatic BIM reduction, annual HVAC energy and field
calibration remain open. Parameter source text is descriptive; cited documents
are not automatically fetched or authenticated. New CI execution is not recorded.
Nothing was deployed or published by this task.

## Evidence and reproduction

- [Independent results and criteria](result.json)
- [Full runtime replay](wasm-parity.json)
- [Source/tool provenance](provenance.json)
- [Standalone VDI regression](standalone-vdi-result.json)
- [Room-air runtime regression](room-wasm.json)
- [Real-controller runtime regression](closed-loop-result.json)
- [Actual thermal sidecar](thermal-context.json)
- [Complete worked simulation request](thermal-coupled-request.json)
- [Exact retained file manifest](manifest.json)

Each case retains its original independent CSV (compressed), harnesses, compiler
process receipt/log, explicit requests and complete compressed native results.
Build artifacts and executables remain in target, outside this reviewed bundle.
Run `scripts/run-building-validation.sh` into a new output directory with the
pinned external tools; the driver now includes coupled and standalone cases.
