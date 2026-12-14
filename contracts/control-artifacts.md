# CDL and simulation artifact contract

## Semantic source and exchange

`generate_graph(&Graph)` and `simulate_graph(&Graph, request)` derive their semantic
inputs from RDF. They do not deserialize `app:sourceProject`. The default graph
contains S223 facts and structured S231 implementation/parameter/connector data.
Turtle retains this standards-only control profile; TriG additionally preserves
lossless editor metadata and layout. The cross-vocabulary Property binding bridge
is documented explicitly in control-graph-a15.md.
The project APIs remain compatibility entry points. Editor layout metadata affects
only the authoring canvas. Generated P&ID placement and routes are independently
derived from RDF; editor coordinates and authored waypoints are ignored.

A sensor's `hasObservationLocation` identifies its actual measurement resource.
The reference supply temperature property and sensor both name the AHU's
`supply-air-out` ConnectionPoint. The two-branch fixture names two distinct fan
outlet ConnectionPoints. Containment alone does not identify a measurement point.

## Current control generation

`ControlArtifacts` contains a typed CDL document, CXF JSON-LD, Modelica source and
property bindings. A binding carries `functionId`, `cdlPort`, `propertyId`,
`portName`, and `direction`, so multiple control instances remain distinguishable.
The shipped reference, branched, system-only and economizer examples author the
actual standard `S231#Buildings.Controls.OBC.CDL.Reals.PID` with explicit PI tuning.
The private `urn:ace:s223-cdl:SupplyAirTemperatureControl` remains supported for
legacy documents and the legacy fixture. Standard-only exports include the core
library and authored composite, without the unused private wrapper. Unsupported
implementations, missing bindings and contradictory graph facts are diagnostics.

All four published CDL crates are pinned to0.2.0. The compatibility implementation
contains standard S231 Reals.PID with explicit PI parameters k=0.5, Ti=60 seconds,
r=1, reverseActing=false and bounds0–1. Generic generation uses the132 registered
core elementary interfaces, typed parameters, indexed/whole-array connectors and
explicit authored Function wires. No private LimPID substitution remains.

Preparation exports CXF, reads it with the published reader, requires identical
typed Document identity, and executes that parsed graph. Standalone graph control
simulation returns typed scalar/array telemetry, concrete dimensions and explicit
request/type/shape diagnostics. Four authored sequence examples pass native
behavior and strict CXF identity tests, including removal of the entire application
graph. Root's actual OpenModelica/Buildings15 translation evidence is recorded
under verification/followups/sequence-buildings/. No upstream checkout is vendored.

## Current simulation

`simulate_graph` uses graph-derived air and water networks, verified containment
and mapsTo aliases, Function/property bindings, and explicit request assumptions.
It supports multiple bound loops and branched networks; unsupported equipment,
ambiguous measurement-to-coil paths, incomplete boundaries and invalid hydraulic
networks produce diagnostics. DomainSpaces are prescribed thermal boundaries,
not dynamic zones. Aggregate equipment aliases are not extra fluid storage lumps.

The request declares duration/timestep, outdoor/return/initial temperatures,
outdoor fraction, air/water mass-flow ratings and volumes, chilled-water reservoir
temperature and coil conductance ratio. Optional network parameters specify
individual boundary flows, pump heads/ratings, component resistance/volume
assumptions and independent finite Celsius pump/zone reservoir temperatures; see generated SimulationRequest and NetworkParameters types for the
complete schema. Requests use finite values, 15–300-second integer timesteps,
positive flows/volumes and an outdoor fraction in [0,1].

The solver balances network pressure/flow and conservative finite-volume air/water
energy. Each valve multiplies the conductance of one canonical incident edge by command
`y`. For a single loop, `m(y) = m_rated * (R_fixed + R_valve) /
(R_fixed + R_valve/y)` for `y > 0`; at zero the valve edge is closed. The pump's
constant head is calibrated at the all-open rated flow. In a branched network,
`q_edge = conductance * (p_from - p_to + pumpHead)` and node mass balances are
solved together. These are relative linear resistances, not commissioned pump
curves or quadratic pressure-loss data. Coil exchange uses signed
`Q = UA * (T_air - T_water)`, with
`UA = coilConductanceRatio * min(m_air*cp_air, m_water*cp_water)`.
Negative Q heats air. Air density is 1.2 kg/m³; heat capacities are 1006 J/(kg K)
for air and 4182 J/(kg K) for water. Explicit integration subdivides control
intervals to preserve passive stability. The pump-inlet reservoir is a declared
boundary exchange. Results expose node/edge traces, observation series, boundary
flows, controller commands and separate air/water/combined conservation residuals.
`coilEffectiveness` remains a legacy input alias; it does not mean exchanger epsilon.

The coil is two well-mixed fluid tanks coupled by UA. Its steady exchange is
`Q = (T_air,in - T_water,in) / (1/C_air + 1/UA + 1/C_water)`.
With `r = UA/C_min`, effectiveness is `1/(1 + C_min/C_max + 1/r)`;
even infinite UA is limited to `1/(1+C_min/C_max)`. It is not a counterflow coil.
At the reference's original full-open capacities and r=0.8, the lowest steady
outlet is about 20.02°C. The former 13°C target was unreachable.

The shipped reference target is 21°C with the original physical assumptions.
The actual published-controller7200-second native regression settles at21°C
with command headroom and checks final600seconds within0.05°C and conservation. This
sensible educational target avoids hiding changed physical sizing. Physical heating/reverse and cooling/direct action now pass through the generic
multi-block graph, using separate explicit45°C hot and6°C cold reservoirs and
commissioned gains. Both regulate with headroom and conservation. Full APAR
fault-injection acceptance and browser/API integration remain active work;
regulation does not establish design-grade accuracy.

## Modelica unit lowering

The root's known absolute-temperature interfaces use Modelica unit K with the
original supported display unit (degC for Celsius). The authored/native/CXF
connectors retain their actual QUDT DEG_C or DEG_F units. Only root connection
equations convert between those representations, using pinned shared QUDT affine
factors. Internal CDL classes, assignments, constants and connections are not
mutated. Thus an internal23°C constant remains23, while its public Modelica output
is296.15 K. Array offsets use shaped fill expressions and array attributes use
the Modelica each modifier.

TemperatureDifference is handled separately: public K, scaling only, no absolute
offset, and no misleading absolute degC display conversion. Missing or ambiguous
quantity metadata never receives a guessed affine shift; its original interface
metadata and numeric semantics are retained. Unsupported unit scales still fail.

Actual OpenModelica execution, beyond translation, matches manually normalized
native results for scalar Celsius, vector Celsius and Fahrenheit differences with
zero error. Exact source/witness/log/CSV/provenance snapshots are in
verification/followups/modelica-unit-boundary-execution/. This establishes the
interface adapter's scoped equivalence, not a new plant-physics accuracy claim.

## Standalone source identifiers

Standalone RDF simulation translates explicit request assumption keys from original
resource IRIs into the reversible internal projection, including air:/water:
qualified node keys. Duplicate aliases for one target are diagnostics. Results
restore source identities in Property metadata, scalar paths/boundaries and all
Property/controller/edge/node trace map keys; canonical authored local-ID results
retain compatibility. This is explicit resource-key translation, not a generic
replacement of arbitrary JSON literals.
