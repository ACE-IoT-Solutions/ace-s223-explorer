use super::{Deserialize, Diagnostic, Serialize, State, TS};
/// Canonical APAR input channel; command signals are normalized fractions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Signal {
    /// Supply outlet dry-bulb temperature.
    Supply,
    /// Supply temperature setpoint.
    Setpoint,
    /// Mixed air dry-bulb temperature.
    Mixed,
    /// Outdoor air dry-bulb temperature.
    Outdoor,
    /// Return air dry-bulb temperature before return fan heat correction.
    Return,
    /// Heating coil command fraction.
    Heating,
    /// Cooling coil command fraction.
    Cooling,
    /// Mixing damper opening fraction, before minimum-position normalization.
    Damper,
    /// Occupancy proof, zero or one.
    Occupied,
    /// Supply fan running proof, zero or one.
    Fan,
}
/// Explicit source-produced context channels, separate from fixed commissioning values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum AparParameter {
    /// Actual minimum outdoor damper position produced by the controller.
    MinimumDamperPosition,
    /// Required effective outdoor volume flow produced by the controller.
    MinimumOutdoorAirflow,
    /// Actual total supply volume flow used to normalize the required minimum.
    SupplyAirflow,
}
/// One graph-matched supply outlet and its independently bound APAR signals.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AparInstance {
    /// Source threshold context is declared, even if a required binding is ambiguous or absent.
    #[serde(default)]
    pub uses_runtime_parameters: bool,
    /// Source-produced thresholds and their actual Property identities.
    #[serde(default)]
    pub parameter_bindings: std::collections::BTreeMap<AparParameter, String>,
    /// Model-authored design values, retaining original Property identity and unit.
    #[serde(default)]
    pub model_values: std::collections::BTreeMap<String, pid_model::NumericDesignValue>,
    /// Stable instance identifier.
    pub id: String,
    /// Physical AHU or logical System resource.
    pub handler_id: String,
    /// Exact downstream supply measurement CP.
    pub location_id: String,
    /// Unique semantic property resource per available channel.
    pub bindings: std::collections::BTreeMap<Signal, String>,
    /// Explicit missing or ambiguous graph prerequisites.
    pub diagnostics: Vec<Diagnostic>,
}
/// Adjustable NIST IR7365 Table4.1 defaults with commissioned quantities explicit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct AparParameters {
    /// Heating signal deadband, normalized fraction.
    pub heating_tolerance: f64,
    /// Cooling signal deadband, normalized fraction.
    pub cooling_tolerance: f64,
    /// Damper signal deadband, normalized fraction.
    pub damper_tolerance: f64,
    /// Temperature uncertainty, degrees Celsius difference.
    pub temperature_tolerance_c: f64,
    /// Outdoor fraction uncertainty.
    pub fraction_tolerance: f64,
    /// Supply fan temperature rise, degrees Celsius difference.
    pub supply_fan_rise_c: f64,
    /// Return fan temperature rise, degrees Celsius difference.
    pub return_fan_rise_c: f64,
    /// Minimum outdoor-return difference for fraction inference.
    pub minimum_temperature_difference_c: f64,
    /// Allowed transitions in a rolling hour.
    pub maximum_transitions_per_hour: usize,
    /// Required occupied/fan-running duration before mode detection.
    #[ts(type = "number")]
    pub occupancy_delay_seconds: i64,
    /// Required unchanged mode duration.
    #[ts(type = "number")]
    pub mode_delay_seconds: i64,
    /// Continuous violation persistence after steady mode.
    #[ts(type = "number")]
    pub rule_delay_seconds: i64,
    /// Expected sampling period; missing intervals reset temporal evidence.
    #[ts(type = "number")]
    pub sample_period_seconds: i64,
    /// Exponential moving-average weight at each sample.
    pub smoothing: f64,
    /// Commissioned minimum outside air fraction, needed by rules2/18.
    pub minimum_outdoor_fraction: Option<f64>,
    /// Commissioned minimum damper position used to normalize opening.
    pub minimum_damper_position: Option<f64>,
    /// Economizer changeover temperature, needed by rules9/15.
    pub cooling_changeover_c: Option<f64>,
}
impl Default for AparParameters {
    fn default() -> Self {
        Self {
            heating_tolerance: 0.02,
            cooling_tolerance: 0.02,
            damper_tolerance: 0.02,
            temperature_tolerance_c: 2.0,
            fraction_tolerance: 0.3,
            supply_fan_rise_c: 1.1,
            return_fan_rise_c: 1.1,
            minimum_temperature_difference_c: 5.6,
            maximum_transitions_per_hour: 7,
            occupancy_delay_seconds: 5400,
            mode_delay_seconds: 3600,
            rule_delay_seconds: 3600,
            sample_period_seconds: 60,
            smoothing: 0.1,
            minimum_outdoor_fraction: None,
            minimum_damper_position: None,
            cooling_changeover_c: None,
        }
    }
}
/// Applicability is distinct from whether sufficient data establishes a fault state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Applicability {
    /// Physical/configuration/mode prerequisites are met.
    Applicable,
    /// A known prerequisite or operating mode excludes evaluation.
    NotApplicable,
    /// Available data cannot establish applicability yet.
    Unknown,
}
/// Per-rule result with temporal and applicability evidence.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AparResult {
    /// Instance identifier.
    pub instance_id: String,
    /// NIST TN1924 Table2 rule number1–28.
    pub rule_number: u8,
    /// True fault, healthy, or unavailable evidence.
    pub state: State,
    /// Separate physical/configuration/mode applicability.
    pub applicability: Applicability,
    /// Known exclusion or unavailable prerequisite, when present.
    pub prerequisite_reason: Option<String>,
    /// Last evaluated operating mode1–5; absent during startup/unoccupied.
    pub mode: Option<u8>,
    /// Continuous applicable violation duration.
    #[ts(type = "number")]
    pub violation_seconds: i64,
    /// Human-readable prerequisite or temporal explanation.
    pub explanation: String,
}
/// APAR outcomes and actionable input diagnostics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AparEvaluation {
    /// Exactly28 results per supplied instance.
    pub results: Vec<AparResult>,
    /// Configuration, bindings and data diagnostics.
    pub diagnostics: Vec<Diagnostic>,
}
