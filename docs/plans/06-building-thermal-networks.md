# Building thermal networks — implementation handoff

The December 14 room-air validation passed six constant-density sensible cases.
The original Buildings VDI 6007 cases 1 and 2 ran successfully externally, but
native admission was blocked: the air/water solver lacks wall storage, massless
air nodes, surface radiation and periodic gains. Historical evidence is immutable
in `verification/building-validation-2026-12-14/`.

Implement the missing physics as a general Rust thermal-network kernel exposed
through the native and WASM boundaries. Nodes carry explicit J/K capacities
(including zero for algebraic surfaces/air), links carry explicit W/K
conductances, and prescribed temperatures and heat inputs use event-aligned
piecewise schedules. Distinguish conduction, convection and **linearized** radiant
exchange. Never simulate wall capacity by inflating an air volume or deposit a
radiant gain directly in the air node. Space ownership is checked against S223;
these numerical states do not introduce fictional standard classes.

The first acceptance gate is the unchanged, checksum-pinned published VDI 6007
cases 1 and 2 over 60 days, including hourly means and days 1/10/60, numerical
refinement, all-state conservation, negative controls and actual native/WASM
parity. A selected room-envelope pass is not whole-building validation.

Keep this new explicit thermal API separate from the existing air/water and CDL
execution until two-way coupling has its own conservation and controller-state
tests. Existing simulation output must retain its previous behavior. Weather,
windows/solar models, nonlinear long-wave exchange, moisture, infiltration and
HVAC energy models remain subsequent work. Prescribed power can represent a
declared gain; it does not validate the upstream solar or occupancy calculation.

Every feature release must update the final portal Validation page and its
whitelisted receipts, following root `AGENTS.md`. Do not replace earlier blocked
receipts with a later pass. Preview stays on port 4191; no publication is implied.

## Implemented checkpoint

- General capacity/conductance networks, algebraic nodes, independently tracked
  heat exchanges, prescribed reservoirs and interzone links run in Rust/WASM.
- Step/linear schedules split integration at events and preserve right limits.
  Fractional-period roundoff has a dedicated regression test.
- Native CLI and WASM graph boundaries enforce semantic prerequisites and actual
  space ownership; generated TypeScript describes the explicit parameters.
- Both selected 60-day VDI cases pass comparisons over all 1,440 hourly means and
  point temperatures at four cadences, plus 72 published hourly table entries.
  External source models still run their original continuous assertions.
  We do not claim a native implementation of that continuous filtered assertion.
- Wrong wall mass and a convective replacement of radiant gains fail the
  independent comparison despite conserving energy.
- [API and equations](../thermal-networks.md),
  [captured evidence](../../verification/thermal-envelope-2026-12-15/review.html).

## Coupling and viewer input workflow

Explicit `network.thermalEnvelope` now couples the thermal kernel to dynamic
room-air states. Both solvers share one air capacity; joint conservation includes
additional wall storage and external gains. Four regression tests cover shared
storage/downstream propagation, event timing, invalid bindings and actual CDL
feedback. Three independently executed two-hour Modelica harnesses compare both
room temperatures and internal mass at four cadences, including interzone exchange.
These are illustrative component-based cases, not a published whole-building case.

Simulation now explains how to source geometry/material or calibrated parameters,
which units to use, what IFC/gbXML and REC/Brick can contribute, and the current
ACE thermal-context JSON contract. Matching worked inputs are explicitly
illustrative. A file preview precedes applying context; a sidecar export preserves
it separately from the authored S223 graph. Automatic BIM conversion remains open.

Next: independent construction-data conversion/reduction methods, longer coupled
building references, weather/solar/moisture and whole-building energy benchmarks.
The original zero-air-capacity VDI cases remain standalone tests.
