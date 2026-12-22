# Sensible envelope physics — December 15, 2026

The general Rust/WASM thermal-network API now represents explicit wall/internal
capacities, massless air and surface balances, conduction, convection, linearized
surface radiation, prescribed temperature reservoirs and event-aligned periodic
or nonperiodic step/linear gains. Space ownership is checked against real S223
resources. No VDI-specific equipment IDs or equations are embedded in the kernel.

Two unmodified published Buildings VDI 6007 models were independently run for
60 days with their own original continuous terminal assertions. Their original
physical parameters, zero air capacity, surface paths and gain schedules were
translated to the general API without fitting. Case 1 deposits convective gains
in air; Case 2 distributes radiant gains to surfaces by the published areas.

## Captured numerical comparisons

Each run compares all 1,440 hourly means and point air temperatures with actual
Modelica, plus 72 hourly entries in the published rounded table (days 1/10/60).
These are native hourly comparisons, not native execution of the source's
continuous filtered/hysteresis assertion. The unchanged source executes that
assertion externally. Criteria were declared before comparison: 0.02 K maximum
point/mean error at 60/30 s, 0.15 K against the published hourly table, 0.05 J
per-node/global conservation residual and first-order timestep refinement.

| Case | Step (s) | Hourly mean error (K) | Point error (K) | Published hourly error (K) | Max energy residual (J) |
|---|---:|---:|---:|---:|---:|
| TestCase1 | 300 | 0.00917569 | 0.00181306 | 0.05076915 | 0.001223 |
| TestCase1 | 150 | 0.00458911 | 0.00090662 | 0.05304101 | 0.001536 |
| TestCase1 | 60 | 0.00183590 | 0.00036264 | 0.05440416 | 0.002917 |
| TestCase1 | 30 | 0.00091795 | 0.00018129 | 0.05485854 | 0.004689 |
| TestCase2 | 300 | 0.00913014 | 0.00180073 | 0.05181706 | 0.001186 |
| TestCase2 | 150 | 0.00456615 | 0.00090045 | 0.04921823 | 0.002637 |
| TestCase2 | 60 | 0.00182668 | 0.00036017 | 0.05065451 | 0.004084 |
| TestCase2 | 30 | 0.00091334 | 0.00018006 | 0.05113334 | 0.006656 |

The maximum hourly-mean error is 0.00183590 K at 60 s and 0.00091795 K at
30 s. Refinement roughly halves error when the step is halved. Integrated wall
storage, reservoir energy, scheduled inputs and every passive link are retained.

![Published day comparisons](hourly-means.svg)

![Convergence across four steps](convergence.svg)

## Checks and limits

- All eight complete native/WASM thermal results agree. Maximum observed
  temperature and residual differences in this capture are both zero.
- Wrong exterior-wall capacity produces 1.145 K hourly disagreement; replacing
  radiant gains with convective gains produces 5.071 K. Conserving wrong physics
  does not pass the independent reference gate.
- Eight kernel tests cover analytical two-body storage, algebraic radiation,
  off-grid periodic gain energy and event right limits, linear boundaries,
  interzone/permutation invariance, invalid assumptions, source ownership and
  fractional-period rounding. The WASM boundary additionally checks semantic
  prerequisites, unknown fields and missing owners.
- All 24 existing room-air native/WASM traces and all 16 real-controller
  closed-loop physical/observation/APAR comparisons still pass on the captured
  new module. Existing documented undetected fault scenarios remain limits.
- The workspace-wide Rust check passed before the fractional-period fix; the
  plant and WASM suites were rerun after that fix. Frontend 69 tests, the three
  Validation-page browser checks, production-prefix delivery and packaging
  integrity checks pass. Logs retain actual counts and ignored tests.
- The graph's earlier air/water API still rejects the VDI zero-air-capacity
  assumption. The new API is standalone and is not automatically attached to
  workspace HVAC or controller simulation.
- This is not a whole-building pass or VDI/ASHRAE certification. Weather/solar
  and window models, nonlinear long-wave radiation, moisture, infiltration,
  two-way HVAC coupling, HVAC energy, BESTEST/BOPTEST and field validation remain
  open. Interzone conservation has analytical coverage, not an independent
  multi-room building benchmark. Source CSV checks observe air/mean responses;
  they do not independently compare every wall-state trajectory.
- Remote execution of the expanded CI job has not been recorded. All new
  evidence here is local. Nothing was published by this task.

## Inspect and reproduce

- [Results and criteria](result.json)
- [Native/WASM comparison](wasm-parity.json)
- [Tool/source provenance and commands](provenance.json)
- [Current room-air regressions](room-regressions.json), [runtime replay](room-wasm.json)
- [Real-controller replay](closed-loop-result.json)
- [Earlier air/water admission, freshly rerun](air-water-admission.json)
- [Exact file manifest](manifest.json)

Each case directory contains the unmodified Modelica source, compiler process
receipt/log, reference CSV, all requests and full compressed native results,
including wrong-physics runs. Source snapshots include the kernel, graph API,
contracts, tests and comparison tools. Run `scripts/run-building-validation.sh`
with the pinned compiler/source tools into a fresh output directory; it now
executes the envelope gate as well as the existing room-air/admission checks.
