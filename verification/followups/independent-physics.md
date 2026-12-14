# Independently executed educational physics

`independent-physics/result.json` records successful execution of all eight cases
using actual OpenModelica `v1.28.0-dev.2226+g4870f778ea.rust`, the DASSL integrator,
and published Modelica4.1.0 and Buildings15.0.0 components. Native comparisons use
immutable CLI `cc3129aab618385a117504d9f957870fa572c3abf493d968daf80214f1dcfd85`.
The standalone checker uses only Python standard-library modules.

The manually authored `ReferenceBalances.mo` states the reference topology and
inputs independently of native output. Published MSL HeatCapacitor components
provide seven air and two water sensible stores; MSL Convection provides signed
coil exchange; MSL PrescribedHeatFlow components provide prescribed advective
heat inputs. MSL VariableConductor, conductors, ConstantVoltage and Ground solve
the three-edge linear hydraulic network by an explicit current/head analogy.
That analogy validates the stated linear pressure/conductance equations; it does
not represent a measured pump curve or introduce mechanical heating. Published
Buildings CDL PID controls the independent plant in the two closed-loop cases.
No native graph solver, integrator, or native trace supplies expected trajectories.

Eight cases compare independently integrated all-node temperatures and flows with
actual native traces and conservation: full opening, partial valve, complete
closure, zero coil conductance, reverse heat transfer, slow-storage refinement,
21°C regulation, and an unreachable13°C target. The reference inputs are30°C
outdoor,24°C return,20% outdoor fraction,1kg/s air,0.2kg/s rated water,6°C water
boundary,120m³ air and0.15m³ water, except explicitly captured case overrides.

The independent full-open solution is20.0195490177°C with0.2kg/s water. Partial
opening0.25 produces0.1kg/s and22.20583917°C. Full closure and zero-UA cases both
approach25.2°C. Warm45°C water reverses signed transfer and yields30.54234008°C.
Each agrees with the independently evaluated mixed-tank steady balance and the
native final state. The actual large-UA execution at UA/Cmin=1e6 gives effectiveness
0.5460266233, below the declared limiting0.5460269214 by2.98e-7. This is a Modelica
limit witness, not a claim that native time stepping supports arbitrary high UA.

The published continuous PID and native sampled PID both settle within0.05°C of
21°C without saturation over6600–7200s; the independent final command is0.5104378.
Both controllers saturate at1 for the unreachable13°C case and remain20.019549°C.
Independent maximum global energy residual across the eight cases is2.62e-6J;
all three native runs per case retain combined residual below1e-3J.

Transient accuracy is measured, not silently equated. At the reference15s sample,
native coil temperature21.98666693°C differs from continuous23.20744453°C by
1.22077760°C. The continuous-versus-sampled regulated trajectories differ by as
much as3.91437471°C; steady regulation is validated, exact closed-loop trajectory
equivalence is not claimed. The explicitly larger-storage case demonstrates
first-order refinement:60/30/15s maximum errors1.01655936/0.44374156/0.20980096°C.
The reference has adaptive passive substeps, so halving the public request step
need not halve its internal thermal step. These are quantified discretization and
sampling limits, not an invented product accuracy requirement.

Actual independent negative controls detect deletion of coil exchange (5.18045°C
steady disagreement) and unintended leakage at a closed valve (0.0005988024kg/s
instead of zero). The model is therefore not accepted merely because execution
returns finite values or the same native code runs twice.

`independent-physics/manifest.json` hashes all165 captured artifacts: original
Modelica fixture, checker and case definitions, exact project/request inputs,
native outputs, actual Modelica harnesses/scripts/compiler logs, compressed CSV,
and result/provenance/matrix. Gzip timestamps are fixed. `provenance.json` records
actual executable, published component, PID, source and input hashes. All artifact
hashes were independently re-read after terminal success and match. The captured
checker matches the current reusable script byte-for-byte.

Scope remains the declared educational reference and explicit perturbations.
This does not establish arbitrary-network behavior, other equipment physics,
installed-building calibration, design-grade prediction, diagram routing,
RDF-import behavior, or all other A19 public claims.
