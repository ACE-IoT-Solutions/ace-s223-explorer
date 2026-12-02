# CDL generation and plant simulation verification

## Recorded checks

- `cargo test -p s223-cdl -p s223-plant-sim`: passed (4 generator tests, 1 topology test, 10 simulation tests).
- Tests cover typed Function generation, graph binding and QUDT validation, CDL execution, CXF round-trip, Modelica lowering, hotter-measurement controller response, reference topology mass/energy balances, outdoor-air fractions 0/0.2/1, air and water volume changes, water-loop order perturbation, signed hot-water heat transfer/passivity, extreme finite-input rejection, branch rejection, and graph-derived identity.
- `RUSTC=/Users/acedrew/.rustup/toolchains/stable-aarch64-apple-darwin/bin/rustc /opt/homebrew/bin/cargo check -p s223-plant-sim --target wasm32-unknown-unknown` passed in the preceding implementation pass. The coordinator is rebuilding and checking the integrated WASM artifact after the mixing-topology changes.

The plant simulator derives AHU boundary ports, `mapsTo` dampers and fan, the S223 Junction, serial
supply path through the VAV-contained damper, enclosed DomainSpace, return/exhaust boundaries, and closed water circuit
from compiled graph evidence. Tests perturb topology and rename entities, ports, connections, and
properties to verify the solver follows graph relationships rather than fixture IDs. The VAV is an alias container: its contained damper is the actual finite-volume path node, verified through S223 `contains` and `mapsTo` evidence. Outdoor-air
fractions at both endpoints verify mixer mass and enthalpy closure. Return temperature is a prescribed
DomainSpace boundary, not a dynamic zone prediction.

## Scope and evidence limits

Air path volume, air and water mass flows, temperatures, outdoor fraction, and coil conductance ratio are
explicit caller inputs. Air and water volumes are split equally among graph-derived serial path nodes (the pump is a water
boundary, not a thermal lump). Chilled-water temperature is an ideal fixed-temperature reservoir at
the pump inlet; circulating water stores energy in finite-volume nodes, and reservoir rejection is
computed from the measured return temperature. The bound Function output drives its declared physical valve on the wet path; the valve is verified through `s223:actuatedByProperty`. AHU water boundary ports flatten through coil `mapsTo` aliases, and the AHU is not treated as a storage node. Flow varies linearly with valve opening from the requested fully-open rating. Tests integrate actual circulated mass, prove controller changes wet-path flow, reject an off-path actuator, and check water-only and combined energy residuals. The simulation does not estimate equipment geometry, pressure, fan heat, humidity, zone loads, or
commissioned sequence behavior.

The pinned CXF Core declares `PID.controllerType = SimpleController.PI`; the executor uses the
LimPID PI kernel. The Modelica source was syntax parsed by the coordinator with `pymoca 0.9.3` in a
previous coordinated validation pass. No resolved Buildings-library semantic compilation or numeric
trajectory comparison was performed, so the artifacts do not claim those forms of equivalence.

The legacy JSON name `coilEffectiveness` remains accepted as an alias for `coilConductanceRatio`; it is not heat-exchanger epsilon. `UA = coilConductanceRatio × min(Cdot_air, Cdot_water)` and signed `Q = UA × (T_air_bulk − T_water_bulk)`. Negative Q means heat is transferred from water to air. Explicit advection-plus-UA stability bounds apply to both fluid nodes; unrepresentable numeric ranges are diagnosed.
