use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// Explicit physical inputs; no hidden equipment defaults are inserted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SimulationRequest {
    /// Integration duration, seconds.
    pub duration_seconds: f64,
    /// Requested integration interval, seconds (15 through 300).
    pub timestep_seconds: f64,
    /// Outdoor air dry-bulb temperature, degrees Celsius.
    pub outdoor_air_c: f64,
    /// Fraction of supply mass flow supplied by outdoor air, in [0, 1].
    pub outdoor_air_fraction: f64,
    /// Prescribed return-air boundary temperature, or initial temperature of explicitly dynamic zones, degrees Celsius.
    pub return_air_c: f64,
    /// Initial supply air temperature, degrees Celsius.
    pub initial_supply_air_c: f64,
    /// Chilled-water entering temperature, degrees Celsius.
    pub chilled_water_c: f64,
    /// Initial circulating-water temperature, degrees Celsius.
    pub initial_water_c: f64,
    /// Air mass flow, kilograms per second.
    pub air_mass_flow_kg_s: f64,
    /// Air volume of the declared AHU path, cubic metres.
    pub air_volume_m3: f64,
    /// Fully open rated water mass flow through the valve, kilograms per second.
    pub water_mass_flow_kg_s: f64,
    /// Total water-loop volume, cubic metres, split over non-pump loop nodes.
    pub water_volume_m3: f64,
    /// Lumped UA/min(Cdot_air,Cdot_water), dimensionless and nonnegative.
    /// This is a conductance ratio, not heat-exchanger epsilon effectiveness.
    #[serde(alias = "coilEffectiveness")]
    pub coil_conductance_ratio: f64,
    /// Explicit physical faults. The legacy network.faults field is accepted only when this is absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub faults: Option<PhysicalFaults>,
    /// Occupied operating boundary for this run, independent of authored property constants.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub occupied: Option<bool>,
    /// Optional explicit network flow/thermal inputs. Missing means legacy reference inputs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub network: Option<NetworkParameters>,
}

/// Explicit faults acting on actual measurements or physical valve positions.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PhysicalFaults {
    /// Calibration offsets in Celsius differences, keyed by actual scalar Temperature Sensor Property.
    #[serde(default)]
    pub temperature_sensor_bias_c: BTreeMap<String, f64>,
    /// Actual stuck positions in [0,1], keyed by connected water control valves; commands remain unchanged.
    #[serde(default)]
    pub stuck_valve_positions: BTreeMap<String, f64>,
    /// Actual stuck outdoor-damper positions; requires the declared mixing model.
    #[serde(default)]
    pub stuck_damper_positions: BTreeMap<String, f64>,
    /// Actual fan speed fraction relative to command/rated flow, keyed by one connected fan.
    /// Zero is a failed/stopped fan; command and measured operating proof remain separate.
    #[serde(default)]
    pub fan_speed_multipliers: BTreeMap<String, f64>,
}

/// Declared linear outdoor-fraction model at the request's rated supply mass flow.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct MixingDamperModel {
    /// Actual connected outdoor-air Damper identifier.
    pub damper_id: String,
    /// Actual dimensionless actuation Property providing position from zero to one.
    pub command_property: String,
    /// Outdoor fraction at zero position; fraction(p)=minimum+(1-minimum)*p.
    pub minimum_outdoor_fraction: f64,
}

/// Explicit educational flow and thermal assumptions for a composable branched network.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct NetworkParameters {
    /// Optional explicitly sourced envelope coupled conservatively to dynamic room air.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub thermal_envelope: Option<crate::ThermalCoupling>,
    /// Optional whole-second internal physics cadence for open-loop models.
    /// Must divide the output interval; cannot be combined with controller execution.
    /// Output sampling and the maximum 20,000 internal steps remain unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub physics_timestep_seconds: Option<f64>,
    /// Optional explicit whole-second control/physics cadence within the requested output interval.
    /// Useful for fast source controllers; output samples retain request.timestepSeconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub control_timestep_seconds: Option<f64>,
    /// Optional pressure-coupled parallel VAV duct model; replaces fixed rated airflow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub air_duct_model: Option<crate::AirDuctModel>,
    /// Air DomainSpaces with finite thermal storage rather than prescribed return temperatures.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub dynamic_zone_ids: Vec<String>,
    /// Explicit signed sensible heat loads in watts at dynamic DomainSpaces, with no mass source.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<BTreeMap<String, f64>>", optional)]
    pub zone_heat_loads_w: BTreeMap<String, f64>,
    /// Explicit full-speed static pressure in Pa for each actuated Fan. The educational model uses pressure=rated*speed² and flow=ratedFlow*speed.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fan_rated_pressures_pa: BTreeMap<String, f64>,
    /// Optional rated-flow mixing model. When enabled, replaces the global fixed outdoor fraction; conflicts with explicit boundary/throughflow maps are errors.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub mixing_damper: Option<MixingDamperModel>,
    /// Explicit nonnegative sensible fan heat in watts at connected Fan nodes. This does not model fan pressure or motor efficiency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub fan_sensible_heat_w: Option<BTreeMap<String, f64>>,
    /// Optional explicitly configured measurement and actuator faults.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub faults: Option<PhysicalFaults>,
    /// Celsius overrides for actual ideal pump/zone temperature reservoirs. Qualify shared IDs as air:ID or water:ID.
    #[serde(default)]
    pub boundary_temperatures_c: BTreeMap<String, f64>,
    /// Per-node signed flow injection in kg/s; sources are positive and sinks negative. Keys must name a node in the derived fluid network. Qualify a physical ID shared by air and water as `air:ID` or `water:ID`; valid qualifiers are only `air` and `water`.
    #[serde(default)]
    pub boundary_flows_kg_s: BTreeMap<String, f64>,
    /// Relative flow weights for air edges leaving a split node; normalized at each split. Keys must be known edge IDs.
    #[serde(default)]
    pub split_weights: BTreeMap<String, f64>,
    /// Explicit node volume overrides in cubic metres. Keys must name a derived network node. Qualify a physical ID shared by air and water as `air:ID` or `water:ID`; valid qualifiers are only `air` and `water`. Ideal pump reservoir nodes have no volume.
    #[serde(default)]
    pub node_volumes_m3: BTreeMap<String, f64>,
    /// Per-coil UA/Cmin conductance ratio overrides.
    #[serde(default)]
    pub coil_conductance_ratios: BTreeMap<String, f64>,
    /// Default boundary loop flow in kg/s when explicit boundary flow is absent.
    #[serde(default)]
    pub default_flow_kg_s: Option<f64>,
    /// Rated all-open circulation for each ideal constant-head water pump, kilograms per second. Keys must be water pump node IDs.
    #[serde(default)]
    pub pump_rated_flows_kg_s: BTreeMap<String, f64>,
    /// Relative hydraulic resistance for each water connection edge. Keys must be known edge IDs.
    #[serde(default)]
    pub edge_resistances: BTreeMap<String, f64>,
    /// Optional explicit dimensionless heads for water pump node IDs in multi-pump loops.
    #[serde(default)]
    pub pump_heads: BTreeMap<String, f64>,
    /// Prescribed total throughflow at air nodes; anchors recirculating air circuits. Qualify a physical ID shared by air and water as `air:ID` or `water:ID` (only air nodes are supported).
    #[serde(default)]
    pub node_throughflows_kg_s: BTreeMap<String, f64>,
}

/// Metadata for a function-bound property trace.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PropertyTraceMetadata {
    /// Pinned human-readable QUDT symbol or label, absent for unknown/non-numeric units.
    #[serde(default)]
    pub unit_label: Option<String>,
    /// Local property identifier.
    pub property_id: String,
    /// Owning physical or logical entity.
    pub owner_id: String,
    /// Bound control port.
    pub port: String,
    /// Property unit IRI.
    pub unit: String,
    /// Property quantity kind IRI.
    pub quantity_kind: String,
    /// Binding direction relative to function.
    pub direction: String,
}

/// Independently accumulated conservation terms for one finite-volume node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NodeBalance {
    /// Physical node identifier.
    pub node_id: String,
    /// Flowing medium.
    pub medium: String,
    /// Inflow minus outflow and boundary injection, kilograms.
    pub mass_residual_kg: f64,
    /// Storage change minus net advection, boundary exchange, and coil transfer, joules.
    pub energy_residual_j: f64,
    /// Integrated internal energy storage change, joules.
    pub storage_change_j: f64,
    /// Integrated net advective enthalpy transfer into the node, joules.
    pub net_advection_j: f64,
    /// Integrated heat exchange with named external boundaries, joules.
    pub boundary_energy_j: f64,
    /// Integrated signed heat transferred into the node by coils, joules.
    pub coupling_heat_j: f64,
}

/// Integrated mass and energy exchange at one named boundary.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BoundaryExchange {
    /// Boundary node identifier.
    pub boundary_id: String,
    /// Flowing medium.
    pub medium: String,
    /// Total mass entering from this boundary, kilograms.
    pub mass_in_kg: f64,
    /// Total mass leaving through this boundary, kilograms.
    pub mass_out_kg: f64,
    /// Net external energy at this node, including mass enthalpy and prescribed-temperature holding, joules.
    pub energy_from_boundary_j: f64,
}

/// One timestamped plant result.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Sample {
    /// Time since start, seconds.
    pub time_seconds: f64,
    /// Mass-weighted temperature at modeled supply-air boundaries, degrees Celsius; zero when no air network is present.
    pub supply_air_c: f64,
    /// Mean of active controller outputs, fraction from 0 to 1; zero when no controllers are present.
    pub cooling_command: f64,
    /// Signed heat transferred from air to water during the preceding step, joules; negative heats air.
    pub cooling_energy_j: f64,
    /// Pump discharge after the prescribed reservoir boundary, degrees Celsius.
    pub water_supply_c: f64,
    /// Flow-weighted water-coil temperature, degrees Celsius; zero when no water coil is present.
    pub water_coil_c: f64,
    /// Flow-weighted water temperature entering ideal pump reservoirs, degrees Celsius; zero when no water network is present.
    pub water_return_c: f64,
    /// Resolved values keyed by actual bound property identifiers.
    #[serde(default)]
    pub property_values: BTreeMap<String, f64>,
    /// Typed controller inputs and outputs; arrays and Boolean values retain their types.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub typed_control_values: BTreeMap<String, s223_model::ControlValue>,
    /// Finite-volume temperatures keyed by physical node identifiers.
    #[serde(default)]
    pub node_temperatures_c: BTreeMap<String, f64>,
    /// Signed edge mass flows keyed by connection identifier.
    #[serde(default)]
    pub edge_mass_flows_kg_s: BTreeMap<String, f64>,
    /// Executed controller outputs keyed by function identifiers.
    #[serde(default)]
    pub controller_commands: BTreeMap<String, f64>,
    /// Actual water-valve positions used by the hydraulic solve; kept separate from commands.
    #[serde(default)]
    pub actual_valve_positions: BTreeMap<String, f64>,
    /// Actual outdoor-damper positions used by an explicitly enabled mixing model.
    #[serde(default)]
    pub actual_damper_positions: BTreeMap<String, f64>,
}

/// Simulation trace and conservation summary.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SimulationResult {
    /// Additional envelope states and joint conservation accounting, only when explicitly configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub thermal_envelope: Option<crate::CoupledThermalResult>,
    /// Nonfatal declared-model assumptions, retained in the simulation envelope.
    #[serde(default)]
    pub diagnostics: Vec<pid_model::Diagnostic>,
    /// Label of the actual air-temperature aggregate; null when no air network exists.
    pub air_summary_label: Option<String>,
    /// Label of the actual water-temperature aggregate; null when no water network exists.
    pub water_summary_label: Option<String>,
    /// Label of the controller-output aggregate; null for open-loop models.
    pub control_summary_label: Option<String>,
    /// Time series including the initial state.
    pub samples: Vec<Sample>,
    /// Signed heat transferred from air to water; negative total means net heat added to air, joules.
    pub total_cooling_energy_j: f64,
    /// Total air mass carried through the AHU, kilograms.
    pub total_air_mass_kg: f64,
    /// Integrated water mass through actual pump discharge edges, kilograms.
    pub total_water_mass_circulated_kg: f64,
    /// Signed energy rejected by the reservoir; negative means it supplies heat, joules.
    pub reservoir_energy_removed_j: f64,
    /// Water storage change minus coil heat plus reservoir rejection, joules.
    pub water_energy_balance_residual_j: f64,
    /// Combined fluid and, when configured, additional envelope conservation residual, joules.
    pub combined_energy_balance_residual_j: f64,
    /// Actual outdoor/return mass-weighted inlet temperature, degrees Celsius.
    pub mixed_air_c: f64,
    /// Integrated mass and relative enthalpy exchanges at air boundaries.
    pub boundary_flows: AirBoundaryFlows,
    /// Difference between air energy storage change and boundary advection minus cooling, joules.
    pub energy_balance_residual_j: f64,
    /// Function-bound properties and their physical meaning.
    #[serde(default)]
    pub property_metadata: Vec<PropertyTraceMetadata>,
    /// Native comparisons following actual S223 hasSetpoint relationships, independent of CDL wiring.
    #[serde(default)]
    pub paired_trends: Vec<crate::PairedTrend>,
    /// Local finite-volume conservation summaries.
    #[serde(default)]
    pub node_balances: Vec<NodeBalance>,
    /// Named source/sink energy and mass exchanges.
    #[serde(default)]
    pub boundary_exchanges: Vec<BoundaryExchange>,
    /// Canonical air-side node identifiers in graph extraction order; use per-node traces for topology.
    pub air_path: Vec<String>,
    /// Canonical water-side node identifiers in graph extraction order; ideal reservoir pumps are listed once.
    pub water_path: Vec<String>,
    /// Compiled S223 air mixing Junction resource id.
    pub mixer_id: String,
    /// Served S223 DomainSpace resource id.
    pub zone_space_id: String,
    /// DomainSpace exhaust boundary connection point id.
    pub exhaust_boundary_id: String,
    /// Outdoor-air damper resolved from its AHU mapsTo boundary.
    pub outdoor_damper_id: String,
    /// Return-air damper resolved from its AHU mapsTo boundary.
    pub return_damper_id: String,
    /// Legacy field: physical Connectable behind the sole AHU supply boundary; empty for multiple AHUs.
    pub supply_fan_id: String,
    /// Legacy field: sole actuated valve ID; empty when multiple valves are controlled.
    pub actuated_valve_id: String,
}

/// Integrated air mass and enthalpy through outdoor, return, supply and exhaust boundaries.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AirBoundaryFlows {
    /// Outdoor-air mass entering the AHU, kg.
    pub outdoor_in_mass_kg: f64,
    /// Return-air mass recirculated from the DomainSpace, kg.
    pub return_in_mass_kg: f64,
    /// Supply-air mass delivered to the DomainSpace, kg.
    pub supply_to_zone_mass_kg: f64,
    /// Exhaust-air mass leaving the DomainSpace, kg.
    pub exhaust_out_mass_kg: f64,
    /// Outdoor-air enthalpy, J relative to 0 °C.
    pub outdoor_in_enthalpy_j: f64,
    /// Return-air enthalpy entering the AHU, J relative to 0 °C.
    pub return_in_enthalpy_j: f64,
    /// Integrated outlet enthalpy at air merge Junctions; multiple merge locations may contribute.
    pub mixed_in_enthalpy_j: f64,
    /// Supply-air enthalpy delivered to the DomainSpace, J relative to 0 °C.
    pub supply_to_zone_enthalpy_j: f64,
    /// Return-air enthalpy leaving the DomainSpace, J relative to 0 °C.
    pub return_from_zone_enthalpy_j: f64,
    /// Exhaust-air enthalpy leaving the DomainSpace, J relative to 0 °C.
    pub exhaust_out_enthalpy_j: f64,
    /// Mixer mass-balance residual, kg.
    pub mixer_mass_residual_kg: f64,
    /// DomainSpace mass-balance residual, kg.
    pub zone_mass_residual_kg: f64,
    /// Sum of independently accumulated air merge-node energy residuals, including storage, J.
    pub mixer_enthalpy_residual_j: f64,
    /// Net supply enthalpy delivered to the prescribed-temperature zone boundary, J.
    pub zone_net_enthalpy_j: f64,
}
