//! Explicit analytics context; source/control design values remain in the model.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;
/// Adjustable G36-2021 Addendum p (2024) AHU AFDD defaults in SI units.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Parameters {
    /// Supply sensor uncertainty, Celsius difference.
    pub supply_error_c: f64,
    /// Return sensor uncertainty, Celsius difference.
    pub return_error_c: f64,
    /// Mixed sensor uncertainty, Celsius difference.
    pub mixed_error_c: f64,
    /// Outdoor sensor uncertainty; global-sensor default, Celsius difference.
    pub outdoor_error_c: f64,
    /// Supply fan temperature rise, Celsius difference.
    pub fan_rise_c: f64,
    /// Duct static pressure uncertainty in pascals.
    pub pressure_error_pa: f64,
    /// Normalized fan speed uncertainty.
    pub fan_speed_error: f64,
    /// Outdoor-return separation required for outdoor fraction tests.
    pub minimum_temperature_difference_c: f64,
    /// Normalized outdoor airflow fraction uncertainty.
    pub airflow_error: f64,
    /// Maximum operating-state transitions in the preceding hour.
    pub maximum_state_changes: usize,
    /// Suspend reporting after any served zone-group mode transition (not an AHU operating-state transition).
    #[ts(type = "number")]
    pub mode_delay_seconds: i64,
    /// Required continuous condition duration before an alarm.
    #[ts(type = "number")]
    pub alarm_delay_seconds: i64,
    /// Common default measurement sampling interval.
    #[ts(type = "number")]
    pub sampling_seconds: i64,
    /// Common default trailing measurement average window.
    #[ts(type = "number")]
    pub averaging_seconds: i64,
    /// Cooling coil entering sensor uncertainty.
    pub cooling_entering_error_c: f64,
    /// Cooling coil leaving sensor uncertainty.
    pub cooling_leaving_error_c: f64,
    /// Heating coil entering sensor uncertainty.
    pub heating_entering_error_c: f64,
    /// Heating coil leaving sensor uncertainty.
    pub heating_leaving_error_c: f64,
    /// Signed fan heat correction for actual cooling-coil sensor positions.
    pub cooling_sensor_fan_correction_c: f64,
    /// Signed fan heat correction for actual heating-coil sensor positions.
    pub heating_sensor_fan_correction_c: f64,
    /// Optional explicit start timestamp for expiring commissioning test mode.
    #[ts(type = "number | null")]
    pub test_mode_started_at: Option<i64>,
    /// Maximum test-mode duration; default120 minutes, never indefinite.
    #[ts(type = "number")]
    pub test_mode_duration_seconds: i64,
    /// Point-role sampling/averaging overrides; unspecified roles use common defaults.
    pub point_windows: BTreeMap<String, PointWindow>,
    /// Operator-suppressed condition numbers, 1 through 15.
    pub suppressed_conditions: Vec<u8>,
}
/// Per-point sampling and averaging, in seconds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PointWindow {
    /// Positive sampling period.
    #[ts(type = "number")]
    pub sampling_seconds: i64,
    /// Positive trailing measurement averaging duration.
    #[ts(type = "number")]
    pub averaging_seconds: i64,
}
impl Default for Parameters {
    fn default() -> Self {
        Self {
            supply_error_c: 1.,
            return_error_c: 1.,
            mixed_error_c: 3.,
            outdoor_error_c: 3.,
            fan_rise_c: 1.,
            pressure_error_pa: 25.,
            fan_speed_error: 0.05,
            minimum_temperature_difference_c: 6.,
            airflow_error: 0.3,
            maximum_state_changes: 7,
            mode_delay_seconds: 1800,
            alarm_delay_seconds: 1800,
            sampling_seconds: 60,
            averaging_seconds: 300,
            cooling_entering_error_c: 3.,
            cooling_leaving_error_c: 1.,
            heating_entering_error_c: 3.,
            heating_leaving_error_c: 1.,
            cooling_sensor_fan_correction_c: 0.,
            heating_sensor_fan_correction_c: 0.,
            test_mode_started_at: None,
            test_mode_duration_seconds: 7200,
            point_windows: BTreeMap::new(),
            suppressed_conditions: vec![],
        }
    }
}
/// One topology-bound AHU; all identifiers are original RDF IRIs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Instance {
    /// Stable independent analytics instance identity.
    pub id: String,
    /// AHU or logical handler resource.
    pub handler_id: String,
    /// Semantic input role to actual Property IRI.
    pub bindings: BTreeMap<String, String>,
    /// Proven model values or structural absences; never missing-point substitutes.
    pub model_values: BTreeMap<String, f64>,
    /// Configuration selected from actual graph topology.
    pub configuration: String,
    /// Named prerequisite and binding diagnostics.
    pub diagnostics: Vec<pid_model::Diagnostic>,
}
/// One explained Guideline36 fault condition, separate from NIST APAR numbering.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ResultRow {
    /// Original handler identity.
    pub handler_id: String,
    /// G36 AHU condition number (1 through 15).
    pub condition_number: u8,
    /// Plain-language description of the evaluated predicate, separate from its source number.
    pub label: String,
    /// Whether current mode/prerequisites support evaluation.
    pub applicability: crate::Applicability,
    /// Alarm, healthy, or unknown; persistence is applied independently from APAR.
    pub state: crate::State,
    /// Native explanation of gating and outcome.
    pub explanation: String,
    /// Missing semantic channel roles; never silently treated as zero.
    pub missing: Vec<String>,
    /// Continuous condition duration at the final sample.
    #[ts(type = "number")]
    pub violation_seconds: i64,
}
/// Native G36 AHU analytics results and source scope.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Evaluation {
    /// Actual native analytics context after applying explicit overrides.
    pub parameters: Parameters,
    /// The exact published reference; independent of the Buildings control-source edition.
    pub source: String,
    /// Relationship to NIST APAR, whose results and numbering remain separate.
    pub relationship: String,
    /// Actual graph bindings available for inspection and lineage.
    pub instances: Vec<Instance>,
    /// Fifteen explained conditions per AHU, including prerequisites and mode exclusions.
    pub results: Vec<ResultRow>,
    /// Binding, data quality, units, or context errors.
    pub diagnostics: Vec<pid_model::Diagnostic>,
}
