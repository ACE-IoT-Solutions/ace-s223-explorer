//! Explicit, opt-in parallel terminal duct assumptions.
use serde::{Deserialize, Serialize};
use ts_rs::TS;
/// Quasi-steady fan curve coupled to parallel terminal branch resistances.
/// Supports one physical AHU, unique supply/return paths and one outdoor intake.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AirDuctModel {
    /// Optional explicit first-order rotor/speed response time constant in seconds.
    /// Absent preserves instantaneous quasi-steady fan speed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub fan_speed_time_constant_seconds: Option<f64>,
    /// Physical supply Fan identifier.
    pub fan_id: String,
    /// Full-speed shutoff pressure, Pa.
    pub shutoff_pressure_pa: f64,
    /// Fan curve coefficient, Pa/(kg/s)²: pressure=head*speed²-coefficient*totalFlow².
    pub fan_curve_coefficient: f64,
    /// Minimum effective opening fraction, strictly positive and at most one.
    pub leakage_fraction: f64,
    /// Parallel branches, each controlled by one real Damper and serving one DomainSpace.
    pub branches: Vec<AirDuctBranch>,
}
/// Lumped supply/return resistance of one actual parallel terminal branch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AirDuctBranch {
    /// Physical terminal Damper identifier.
    pub damper_id: String,
    /// Served air DomainSpace identifier.
    pub zone_id: String,
    /// All-open lumped branch resistance, Pa/(kg/s)².
    pub resistance_pa_per_kg_s2: f64,
}
