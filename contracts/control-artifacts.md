# CDL and simulation artifact contract

## Source semantics

The project editor's `functionBlocks` array compiles to official `s223:Function` resources. The
application implementation IRI is stored in `urn:ace:s223-portal:implementationClass`; each editor
binding compiles to S223 `hasInput` or `hasOutput`, plus app metadata for connector name, direction,
and the bound property. The generator reads the compiled RDF graph and verifies these relationships
against the editor records before it emits control artifacts. See
[`semantic-mapping.md`](semantic-mapping.md) for the RDF predicates.

The first supported implementation is an actual generated CDL Composite class at
`urn:ace:s223-cdl:SupplyAirTemperatureControl`, with `u_s` (setpoint) and `u_m` (measured
temperature) inputs and `y` (cooling valve command) output. Each `GeneratedControl` root instance
uses that application class and retains the existing function-prefixed boundary port names. The
application composite contains one pinned `cdl-blocks` 0.1.2 editor `LimPID` kernel child wired to
those three interfaces. Its Modelica counterpart is the `SupplyAirTemperatureControl` block, which
contains one `Buildings.Controls.OBC.CDL.Reals.PID` child. The CDL executor evaluates this same
nested LimPID PI kernel. This avoids a reset-input mismatch with `PIDWithReset`. Parameters are
explicit: `k = 0.5`, `Ti = 60 s`, output limits `[0, 1]`, and
`reverseActing = false` so hotter measured air increases the cooling command. The pinned bundled
`cdl-cxf 0.1.2` core declares `PID.controllerType = SimpleController.PI`; `Td` remains inactive under
PI. That default matches the executor's LimPID PI behavior. The model does not claim a complete
numeric trajectory equivalence between Modelica tools and `cdl-exec`. This is an educational
sequence, not a G36 conformance claim.

## Generation API

Rust API:

```rust,ignore
s223_cdl::generate(&graph, &project) -> Result<ControlArtifacts, Vec<Diagnostic>>
```

`ControlArtifacts` contains the typed `cdl_model::Document`, serialized CXF JSON-LD, Modelica text,
and `bindings: Vec<PropertyBinding>`. Each binding is `{ propertyId, portName, direction }`; the
browser response omits the typed document and returns `{ cxfJson, modelica, bindings }`. The typed
document is validated, CXF serializes it, `cdl-exec` compiles it against the `cdl-blocks` registry,
and the `.mo` writer rejects unsupported constructs. The Modelica writer maps the known app
application composite and LimPID alias to safe Modelica class names; arbitrary extension classes
remain errors. The application connectors declare the registry's QUDT quantity kinds and units.

All failures are `pid_model::Diagnostic` values with `code`, `severity`, `message`, and editor
`targets`. Unsupported functions, missing graph metadata, inconsistent property bindings, invalid
CDL, executor compile failures, and unsupported Modelica lowering fail generation rather than
producing partial artifacts. The generator requires `u_s` and `u_m` properties to be QUDT
Temperature in `DEG_C`, and `y` to be DimensionlessRatio in `UNITLESS`; it rejects graph/project unit
disagreement because it does not insert conversions.

## Simulation API

```rust,ignore
s223_plant_sim::simulate(&project, request) -> Result<SimulationResult, Vec<Diagnostic>>
```

Request JSON uses camelCase and requires every physical assumption:

| Field | Unit / accepted range |
| --- | --- |
| `durationSeconds` | finite, positive; no more than 20,000 requested steps |
| `timestepSeconds` | integer seconds, 15 through 300; duration must be a multiple |
| `outdoorAirC` | degrees Celsius; inlet-air boundary temperature |
| `outdoorAirFraction` | fraction `[0, 1]` of supply mass flow drawn from outdoors |
| `returnAirC` | degrees Celsius; prescribed DomainSpace return-air boundary temperature |
| `initialSupplyAirC` | degrees Celsius; initial temperature of each lumped segment |
| `chilledWaterC` | degrees Celsius; fixed-temperature reservoir outlet/pump-inlet boundary |
| `initialWaterC` | degrees Celsius; initial temperature of each water lump |
| `airMassFlowKgS` | positive kg/s |
| `airVolumeM3` | positive m³; total declared AHU path volume |
| `waterMassFlowKgS` | positive kg/s; fully-open rated water flow, modulated by the bound valve command |
| `waterVolumeM3` | positive m³; total water volume split over non-pump loop nodes |
| `coilConductanceRatio` | dimensionless, finite and nonnegative |

The supported air topology is derived from compiled S223 links: two AHU boundary ports mapped to
outdoor and return dampers, both damper outlets connected to one S223 Junction, then one serial path
through the coil and fan to the damper contained by the VAV terminal, then to an enclosed S223 DomainSpace. The VAV container is an alias boundary, not an extra thermal volume; its child damper is the simulated flow component. S223 `contains`, `mapsTo`, and compiled Connection evidence must agree for both VAV ports. The DomainSpace has
explicit return and exhaust boundaries; its return connects to the AHU return damper. The supported
water topology is one closed circuit from one pump through its valve and coil back to the pump. AHU water boundary connection points are flattened through the contained coil’s verified `mapsTo` ports; the AHU is not a water storage lump. Every
declared air/water component must belong to these paths. Unsupported equipment, branches, cycles,
disconnected components, missing boundaries, and invalid medium links produce diagnostics.

Outdoor and return streams mix adiabatically at the Junction. With `α = outdoorAirFraction`,
`m_outdoor = α m_supply`, `m_return = (1−α) m_supply`, and equal dry-air heat capacity gives
`T_mix = α T_outdoor + (1−α) T_return`. The DomainSpace boundary uses `m_exhaust = m_outdoor`,
so its supply, return, and exhaust mass balance closes. The return temperature is prescribed: the
DomainSpace is not a dynamic zone model. Results report outdoor, return, supply, and exhaust mass
and relative enthalpy, mixer residuals, and net enthalpy delivered to the prescribed zone boundary.

The simulator uses constant dry-air density `1.2 kg/m³`, air heat capacity `1006 J/(kg·K)`, and
water heat capacity `4182 J/(kg·K)`. It splits the user-declared air volume equally among the
series equipment nodes resolved from the graph, including the VAV-contained damper and excluding the VAV alias container. Segment energy changes use conservative advective transfer
between adjacent nodes; internal transfers cancel in the whole-path balance. The bound output property
identifies the physical control valve, which must be the valve on the compiled water loop. Its output
is a linear opening fraction: `m_water = waterMassFlowKgS × valveCommand`, where the requested flow
is the fully-open rating. Signed coil heat from air to water is `q = conductanceRatio × min(m_air·cp_air, m_water·cp_water) ×
(T_coilAir − T_water)`. The same signed `q` is removed from air and added to water; negative `q`
means water heats the air. There is no one-way heat clamp; valve command affects exchange through
actual loop flow. The circulating water has finite-volume lumped states derived in water-path order, excluding the
pump boundary. The coil transfers exactly the same heat removed from air into the water node; water
advection carries that heat around the actual closed path. AHU boundary connection points are
flattened through verified coil `mapsTo` ports; the AHU is not a water storage lump. `chilledWaterC`
is an ideal reservoir at the unique pump inlet. Reservoir rejection is integrated as
`m_water·cp_water·(T_return−T_chilled)·dt`, with the same command-modulated mass flow;
it is a boundary exchange, not cooling attributed to the pump. `initialWaterC` initializes every
water lump. The returned trace includes supply, coil, and return temperatures, circulated water mass,
signed reservoir energy exchange, the water storage change, and separate water and combined air-plus-water energy residuals. The numerical integration subdivides each control interval to maintain explicit
passive advection-plus-coil bounds for both air and water nodes; non-finite derived quantities and
integration ranges requiring more than 10,000 substeps per control interval are diagnosed. `cdl-exec` supplies the controller output at its aligned timestep.

Result JSON contains `samples` (`timeSeconds`, `supplyAirC`, `coolingCommand`, `coolingEnergyJ`,
`waterSupplyC`, `waterCoilC`, `waterReturnC`), `totalCoolingEnergyJ` (signed; negative means net heat added to air), `totalAirMassKg`,
`totalWaterMassCirculatedKg`, `reservoirEnergyRemovedJ`, `waterEnergyBalanceResidualJ`,
`combinedEnergyBalanceResidualJ`, `mixedAirC`, `boundaryFlows`, `actuatedValveId`, and resolved topology IDs. The water
residual compares water storage change against coil heat addition and reservoir rejection. The combined
residual also includes air boundary advection and storage change. This model demonstrates conservation and control response;
it is not a design-grade plant model.

The legacy JSON name `coilEffectiveness` remains accepted as an alias for `coilConductanceRatio`; it is not heat-exchanger epsilon. `UA = coilConductanceRatio × min(Cdot_air, Cdot_water)` and signed `Q = UA × (T_air_bulk − T_water_bulk)`. Negative Q means heat is transferred from water to air. Explicit advection-plus-UA stability bounds apply to both fluid nodes; unrepresentable numeric ranges are diagnosed.
