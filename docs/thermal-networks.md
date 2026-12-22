# Explicit sensible thermal networks

The `s223-plant-sim` Rust kernel exposes `simulate_thermal` and the space-checked
`simulate_thermal_graph`. The same kernel is available as WASM
`simulate_thermal_from_graph(graphText, requestJson)` and through the native CLI:

```sh
target/release/s223-cli simulate-thermal-graph model.trig thermal-request.json
```

The graph boundary uses the portal's official semantic validation gate. Every
numerical node's `spaceId` must be an actual S223 PhysicalSpace or DomainSpace
source IRI. Numerical IDs identify simulation states, not new S223 classes.
Parameters remain explicit simulation context: S223 topology does not determine
material properties, dimensions, conductances, view factors or weather.

The generated contract is [thermal-generated.ts](../contracts/thermal-generated.ts).
The checked-in benchmark adapter in `scripts/check-thermal-envelope.py` constructs
complete examples from published physical parameters. Captures retain the exact
JSON requests alongside full results.

Each node specifies a nonnegative heat capacity in J/K and initial Celsius
temperature. Positive capacities represent stored sensible energy; zero denotes
an algebraic surface or air node. Every connected component of massless nodes
must reach a positive capacity or a prescribed-temperature reservoir. A reservoir
has zero capacity and supplies whatever heat its temperature constraint requires.
An isolated positive-capacity body is valid. Initial massless temperatures are
solved from their balances while finite-capacity initial temperatures are retained.

Each passive link exchanges `G * (T_from - T_to)` watts, with explicit positive
`conductanceWPerK`. Links identify conduction, convection or **linearized**
radiation. The latter requires a supplied coefficient; it does not calculate
emissivity, view factors or fourth-power Stefan–Boltzmann exchange. A prescribed
radiant gain is applied to its receiving surface states, with explicit power
fractions, separately from convective gains applied to air. The VDI fixture uses
the published area split, not a universal assumption about radiant distribution.
Multiple rooms, wall layers and interzone paths use the same equations.

Heat inputs (W) and prescribed temperatures (°C) accept piecewise-constant or
piecewise-linear schedules. Knots start at zero and increase strictly; step
values are right-continuous. A periodic linear schedule must end at its period
and return to its initial value. A periodic step schedule resets to its first
value at each period boundary. Nonperiodic schedules hold their final value.
Every knot, period boundary and output time splits integration: no load event is
shifted to a later reporting tick. Within each split interval, midpoint sampling
integrates either supported input interpolation exactly.

Backward Euler solves the full linear thermal system, including massless nodes.
Factorizations are cached in a bounded cache by integration interval. The maximum
requested step is independent of output cadence; all state and integrated energy
remain continuous across output intervals. There are at most 128 nodes, 8,192
links, 20,000 output intervals and 2,000,000 actual integration steps. Invalid,
unanchored, nonfinite, overflowing or below-absolute-zero solutions fail explicitly.

Results include point temperatures and preceding-interval means, integrated heat
for every link, wall/air storage changes, scheduled inputs, reservoir heat and
per-node/global energy residuals. Interval means use backward-Euler quadrature,
so their discretization error must be evaluated with timestep refinement. At an
event, point temperatures of massless nodes use the new input; the preceding
interval mean uses the preceding input. No instantaneous energy is assigned to
that zero-capacity jump.

The standalone API above remains available. The air/water/CDL simulation also
accepts an explicitly configured `network.thermalEnvelope`, comprising a thermal
network and `airNodeBindings` from numerical air states to actual dynamic S223
DomainSpaces. A bound air state must match the existing positive room volume's
`rho*cp*volume` capacity, source space IRI and initial room temperature. It shares
that one capacity with the fluid solver. No artificial air volume is introduced
to couple the zero-capacity VDI approximation.

HVAC advection is explicit and passive envelope exchanges are implicit. The common
physics grid splits at thermal schedule events and stability subdivisions while
the controller retains its declared cadence and state. All room and wall states
persist between steps. HVAC power enters the same air state used for observations
and downstream transport. Per-node balances account for the interface heat;
the joint balance counts shared air once and includes additional wall storage,
scheduled gains and thermal reservoirs. Results retain parameter provenance.

The selected independent coupled cases cover two rooms, internal mass, a gain
event and interzone exchange; real-controller feedback has separate regression
coverage. They do not establish arbitrary-building or annual performance. See
[supplying building thermal properties](../web/public/thermal-inputs/README.md)
for sources, current JSON format, worked examples and source/derivation records.
Automatic IFC/gbXML conversion is not implemented. Weather/solar/window
calculations, nonlinear radiation, humidity, latent loads, infiltration and
whole-building HVAC energy performance remain open.

Run `scripts/run-building-validation.sh` with pinned Modelica tools to reproduce
room-air checks, unchanged external VDI references, the native envelope comparison
and actual WASM replay. The earlier air/water API's blocked VDI admission remains
an intentional separate diagnostic. See the portal's final Validation page for
captured results, numerical criteria, binary identities and remaining limits.
