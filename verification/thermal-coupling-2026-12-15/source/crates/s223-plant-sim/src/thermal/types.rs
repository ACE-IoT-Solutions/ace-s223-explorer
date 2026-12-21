//! Explicit sensible thermal-network contracts; no inferred material defaults.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// Interpolation between distinct schedule times; step values are right-continuous.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ThermalInterpolation {
    /// Hold the last value until the next knot.
    Step,
    /// Interpolate linearly, holding the final value for a nonperiodic schedule.
    Linear,
}
/// One scheduled temperature (Celsius) or signed power (watts).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ThermalKnot {
    /// Seconds from the start of the schedule or period.
    pub time_seconds: f64,
    /// Value in the units of the containing input.
    pub value: f64,
}
/// Explicit schedule, beginning at zero with strictly increasing knot times.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ThermalSignal {
    /// Schedule knots; a single knot specifies a constant.
    pub points: Vec<ThermalKnot>,
    /// Behavior between knots.
    pub interpolation: ThermalInterpolation,
    /// Optional positive repeat period. A linear periodic schedule must close at its first value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub period_seconds: Option<f64>,
}
/// One physical storage state or massless surface/air junction.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ThermalNode {
    /// Numerical state identifier, distinct from the owning RDF resource.
    pub id: String,
    /// Actual S223 PhysicalSpace or DomainSpace source IRI.
    pub space_id: String,
    /// Explicit heat capacity in J/K. Zero means an algebraic heat balance.
    pub capacity_j_per_k: f64,
    /// Initial Celsius temperature; algebraic nodes are equilibrated at time zero.
    pub initial_temperature_c: f64,
    /// Optional prescribed temperature reservoir; requires zero capacity and no heat input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub prescribed_temperature_c: Option<ThermalSignal>,
    /// Optional signed heat input in W. Radiant gains belong on surface nodes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub heat_input_w: Option<ThermalSignal>,
}
/// Physical interpretation of a linear heat-exchange path.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ThermalExchangeKind {
    /// Material heat conduction.
    Conduction,
    /// Explicit surface-to-air conductance.
    Convection,
    /// Linearized surface radiation with a declared W/K coefficient; not Stefan–Boltzmann exchange.
    LinearizedRadiation,
}
/// Bidirectional passive heat transfer G*(T_from-T_to).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ThermalLink {
    /// Unique exchange-path identifier.
    pub id: String,
    /// Source numerical node.
    pub from: String,
    /// Destination numerical node.
    pub to: String,
    /// Explicit positive conductance, W/K.
    pub conductance_w_per_k: f64,
    /// Declared physical exchange mechanism.
    pub kind: ThermalExchangeKind,
}
/// Standalone sensible envelope network. Air/water and controller coupling is not implied.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ThermalNetworkRequest {
    /// Traceable source of the explicitly supplied physical parameters.
    pub parameter_source: String,
    /// Positive simulation duration in seconds.
    pub duration_seconds: f64,
    /// Maximum backward-Euler integration interval; events and output boundaries split steps.
    pub timestep_seconds: f64,
    /// Output interval in seconds; must divide the duration.
    pub output_interval_seconds: f64,
    /// At most 128 explicit thermal nodes.
    pub nodes: Vec<ThermalNode>,
    /// Passive exchange paths, including interzone links when supplied.
    pub links: Vec<ThermalLink>,
}
/// Timestamped temperatures and preceding-interval numerical means.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ThermalSample {
    /// Elapsed seconds.
    pub time_seconds: f64,
    /// Right-continuous point temperatures in Celsius, keyed by numerical node ID.
    pub temperatures_c: BTreeMap<String, f64>,
    /// Backward-Euler quadrature means over the preceding output interval; absent at time zero.
    pub interval_mean_temperatures_c: BTreeMap<String, f64>,
}
/// Independent storage and exchange accounting for a numerical node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ThermalBalance {
    /// Owning S223 space resource.
    pub space_id: String,
    /// Capacity times final-minus-initial temperature, J.
    pub storage_change_j: f64,
    /// Net heat received over passive links, J.
    pub link_heat_j: f64,
    /// Explicit scheduled and, in a coupled run, declared HVAC heat input, J.
    pub input_heat_j: f64,
    /// Heat supplied by a prescribed-temperature reservoir, J.
    pub reservoir_heat_j: f64,
    /// Storage minus all net inputs, J.
    pub residual_j: f64,
}
/// Full sensible thermal result, including wall storage and algebraic balances.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ThermalNetworkResult {
    /// Parameter provenance supplied by the caller.
    pub parameter_source: String,
    /// Actual completed integration steps, including event subdivisions.
    pub integration_steps: u32,
    /// Point samples and interval means.
    pub samples: Vec<ThermalSample>,
    /// Per-node independent conservation terms.
    pub balances: BTreeMap<String, ThermalBalance>,
    /// Integrated heat from each link's from node to its to node, J.
    pub link_heat_j: BTreeMap<String, f64>,
    /// Sum of all storage changes minus external heat inputs, J.
    pub energy_residual_j: f64,
}

/// Explicit envelope attached to dynamic fluid-network DomainSpaces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ThermalCoupling {
    /// Explicit thermal network, with duration and output cadence matching the HVAC run.
    pub network: ThermalNetworkRequest,
    /// Thermal node ID to actual dynamic air DomainSpace. These share one air heat capacity.
    pub air_node_bindings: BTreeMap<String, String>,
}

/// Conservative HVAC/envelope accounting with each shared air capacity counted once.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CoupledThermalResult {
    /// Thermal states, traces and balances; inputHeatJ includes the declared HVAC inputs below.
    pub network: ThermalNetworkResult,
    /// Thermal state to fluid DomainSpace identity.
    pub air_node_bindings: BTreeMap<String, String>,
    /// Integrated HVAC advection and existing sensible loads, by thermal node, J.
    pub hvac_heat_input_j: BTreeMap<String, f64>,
    /// Integrated additional envelope heat delivered to shared air nodes, J.
    pub heat_to_air_j: BTreeMap<String, f64>,
    /// Storage change of thermal states excluding shared room-air capacities, J.
    pub additional_storage_change_j: f64,
    /// Scheduled thermal gains and prescribed thermal reservoirs, excluding HVAC exchange, J.
    pub external_thermal_heat_j: f64,
    /// All fluid storage plus additional envelope storage, J.
    pub combined_storage_change_j: f64,
    /// All external fluid and thermal boundary energy, J.
    pub combined_external_heat_j: f64,
    /// Combined storage minus external energy, J; no shared air storage is counted twice.
    pub combined_energy_residual_j: f64,
}
