# Building simulation validation — December 14, 2026

**The current sensible room-air model passes the independent checks. Full building/envelope validation remains blocked.** This is separate from the prior CDL control benchmarks. [Rendered report](review.html), [comparison plots](building-validation.svg), [captured provenance](provenance.json).

## Executed room-physics results

A minimal S223 model contains a supply transport fan, two serial room-air DomainSpaces, and explicit inlet/outlet reservoirs. Each DomainSpace has a PhysicalSpace; the actual compiler and official semantic engine report zero findings. Room volumes, initial conditions, heat loads and mass flow are explicit. The comparison does not test how fans or dampers determine that airflow.

The independent reference uses actual `Buildings.Fluid.MixingVolumes.MixingVolume` components, published MSL fluid/heat sources, and a declared constant-density sensible medium matching this model's stated 1.2 kg/m³ density and 1006 J/(kg·K) heat capacity. It does not use native solver output as expected temperatures. This is an authored component-based physical reference, not a published whole-building validation model.

| Case | Maximum error at 60 s | 30 s | 15 s | 1 s |
| --- | ---: | ---: | ---: | ---: |
| Sealed equilibrium | 0 | 0 | 0 | 0 |
| Sealed gains | <1e-9 K | <1e-9 K | <1e-9 K | <1e-9 K |
| Sealed cooling | <1e-9 K | <1e-9 K | <1e-9 K | <1e-9 K |
| Ventilation cooling | 0.11272 K | 0.05576 K | 0.02774 K | 0.001840 K |
| Gains with ventilation | 0.01513 K | 0.00752 K | 0.003752 K | 0.000250 K |
| Higher flow, unequal rooms | 0.22110 K | 0.10817 K | 0.05351 K | 0.003533 K |

These are maxima across both rooms and every emitted timestamp during two-hour runs. The flowing cases show approximately first-order convergence. Predeclared gates were 0.5 K at 15 seconds, 0.05 K at one second, a minimum 1.7 refinement ratio for each 60→30→15-second halving above roundoff, 0.001 J energy residual, and 1e-8 kg mass residual. The measured maximum native energy residual is about 6.1e-6 J, with zero mass residual in the fixture. Independent Modelica energy conservation is checked separately.

All six project/RDF comparisons agree exactly after removing only the exact application `sourceProject` predicate. Actual WASM matches complete native physical results for **all 24 case/cadence combinations**, using the existing strict state and energy-ledger comparison policy. That parity is portability evidence; the independent Modelica runs supply physical reference trajectories.

Negative controls deliberately omit a room heat load or triple one room's volume. Both still conserve energy, but the unchanged independent reference rejects them with **2.36 K** and **4.61 K** disagreement. Passing conservation alone is therefore insufficient.

## Published building cases: reference passes, native blocked

Unmodified pinned Buildings 15 implementations of [VDI 6007 case 1](https://github.com/lbl-srg/modelica-buildings/blob/d3d8e6f76514dfbc7d65574c6b5a777b686fe1b7/Buildings/ThermalZones/ReducedOrder/Validation/VDI6007/TestCase1.mo) and [case 2](https://github.com/lbl-srg/modelica-buildings/blob/d3d8e6f76514dfbc7d65574c6b5a777b686fe1b7/Buildings/ThermalZones/ReducedOrder/Validation/VDI6007/TestCase2.mo) were actually executed for **60 days**. They retain their original internal-gain tables, wall parameters, hourly mean and built-in checks for days 1, 10 and 60. Their original criterion uses a 0.15 K threshold, 60-second filtering and 1% hysteresis. Both complete successfully with their original terminal assertions; no replacement criterion is substituted. Maximum recorded filtered differences are **0.05531 K** and **0.05161 K**.

These are successes of the independently executed published reference, **not native building-solver passes**. The source models use zero air thermal capacity plus separate exterior and interior wall capacities. Our current dynamic-room model requires positive air volume and has no equivalent wall states, surface radiative/conductive paths, or periodic heat-load schedule. A direct native admission probe is rejected with `InvalidNetworkParameters`; no native temperature curve is fabricated.

Replacing wall storage with extra air volume, changing the zero-capacity approximation, or treating radiant heat as a convective room-air load would change the benchmark. These substitutions were not made. The plotted VDI curves are labeled external reference only. No BOPTEST score, BESTEST/ASHRAE 140 pass, envelope accuracy or field calibration is claimed.

## Implementation and tool reliability

The validation exposed a numerical API limitation: only controller-driven models could select a sub-15-second internal interval. `network.physicsTimestepSeconds` now explicitly supports open-loop refinement. It must be a positive whole second that divides the output interval, cannot be combined with controller execution/control cadence, and retains the 20,000 internal-step limit. Output timestamps and normal default integration are unchanged. The one-second runs are explicit convergence experiments, not a silent replacement of the default 15-second runs.

The macOS OpenModelica development compiler exited with SIGSEGV after producing room-reference output. Those failed outputs were not accepted. Final references use the official stable **OpenModelica 1.27.1 Linux arm64 container**, pinned by immutable digest, with the exact Modelica 4.1.0 prerequisites loaded explicitly. Compiler exit status, successful integration and requested stop time are all required. The container mounts source read-only, writes only the selected scratch directory and exposes no service or network port.

The final one-command driver passed. Checks include **584 Rust tests**, **69 frontend tests**, frontend typecheck/build, **34 Python tests**, 24 complete room native/WASM comparisons and all **16 existing real-controller closed-loop WASM regressions**. Rust regressions cover output cadence, conservation, invalid intervals, alignment, step limits and rejection when a controller exists. CI is configured but the new building-physics job has not yet run remotely. Nothing was published for this work.

## Reproduction and next acceptance gate

Install the pinned Modelica tools/libraries first. On macOS with Podman:

```sh
RUSTUP_TOOLCHAIN=1.85.0 S223_ORACLE_PYTHON=.venv/bin/python \
  S223_BUILDING_OMC=scripts/omc-building-reference-container.sh \
  sh scripts/run-building-validation.sh target/building-validation-new-run
```

On Linux with the pinned compiler installed, omit `S223_BUILDING_OMC`. Use a new output directory. The driver builds the actual CLI and WASM module, runs the independent room references, reports VDI admission as blocked, executes negative controls and compares complete native/WASM results. Its success is scoped to room physics and an accurate admission audit; each VDI receipt retains `nativeBuildingBenchmarkPass: false`.

The [benchmark plan](../../docs/plans/05-published-benchmark-validation.md) now specifies the next implementation: explicit wall/internal-mass thermal states and conductances, distinct convective/radiative gains, schedules, massless algebraic room support, conserved coupling to HVAC, and long-run state continuity. Those must pass the unchanged VDI cases before proceeding to weather-driven BESTEST and BOPTEST building comparisons.
