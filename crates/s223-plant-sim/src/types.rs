use serde::{Deserialize, Serialize};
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
    /// Prescribed return-air temperature, degrees Celsius; the zone itself is not dynamic.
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
}

/// One timestamped plant result.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Sample {
    /// Time since start, seconds.
    pub time_seconds: f64,
    /// Supply-air temperature, degrees Celsius.
    pub supply_air_c: f64,
    /// Controller output to cooling valve, fraction from 0 to 1.
    pub cooling_command: f64,
    /// Signed heat transferred from air to water during the preceding step, joules; negative heats air.
    pub cooling_energy_j: f64,
    /// Pump discharge after the prescribed reservoir boundary, degrees Celsius.
    pub water_supply_c: f64,
    /// Water temperature at the coil lump, degrees Celsius.
    pub water_coil_c: f64,
    /// Water temperature returning from coil to reservoir, degrees Celsius.
    pub water_return_c: f64,
}

/// Simulation trace and conservation summary.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SimulationResult {
    /// Time series including the initial state.
    pub samples: Vec<Sample>,
    /// Signed heat transferred from air to water; negative total means net heat added to air, joules.
    pub total_cooling_energy_j: f64,
    /// Total air mass carried through the AHU, kilograms.
    pub total_air_mass_kg: f64,
    /// Total water mass circulated, kilograms.
    pub total_water_mass_circulated_kg: f64,
    /// Signed energy rejected by the reservoir; negative means it supplies heat, joules.
    pub reservoir_energy_removed_j: f64,
    /// Water storage change minus coil heat plus reservoir rejection, joules.
    pub water_energy_balance_residual_j: f64,
    /// Combined air and water conservation residual, joules.
    pub combined_energy_balance_residual_j: f64,
    /// Adiabatic mixer outlet temperature, degrees Celsius.
    pub mixed_air_c: f64,
    /// Integrated mass and relative enthalpy exchanges at air boundaries.
    pub boundary_flows: AirBoundaryFlows,
    /// Difference between air energy storage change and boundary advection minus cooling, joules.
    pub energy_balance_residual_j: f64,
    /// Ordered air-side equipment ids used to construct the lumped segments.
    pub air_path: Vec<String>,
    /// Ordered closed-loop water-side equipment ids, with the first pump repeated at end.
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
    /// Fan resolved from its AHU supply-air mapsTo boundary.
    pub supply_fan_id: String,
    /// Control valve owned by the Function's bound output property.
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
    /// Mixed-air enthalpy entering the simulated air path, J relative to 0 °C.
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
    /// Mixer enthalpy-balance residual, J.
    pub mixer_enthalpy_residual_j: f64,
    /// Net supply enthalpy delivered to the prescribed-temperature zone boundary, J.
    pub zone_net_enthalpy_j: f64,
}
