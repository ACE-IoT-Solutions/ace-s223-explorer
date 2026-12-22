//! Native telemetry and operator display contracts.
use super::{Deserialize, Diagnostic, Serialize, TS};
/// Timestamped scalar used by the renderer, independent of the FDD crate.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OperatorSample {
    /// Timestamp in seconds.
    #[ts(type = "number")]
    pub timestamp: i64,
    /// Numeric reading.
    pub value: f64,
}

/// Time series keyed by the exact S223 Property resource IRI.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OperatorSeries {
    /// Exact S223 Property resource IRI.
    pub property_id: String,
    /// QUDT unit IRI of all samples.
    pub unit_iri: String,
    /// Timestamped readings.
    pub samples: Vec<OperatorSample>,
}

/// Alarm annotation derived by the caller from exact FDD/APAR ownership.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AlarmAnnotation {
    /// Exact APAR handler resource IRI.
    pub handler_id: String,
    /// APAR rule number when supplied by the result.
    pub rule_number: Option<u8>,
    /// Fault, healthy, or unknown; only `fault` receives alarm styling.
    pub fault_state: String,
}

/// Options for selecting and annotating a timestamped operator sample.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OperatorOptions {
    /// Zero-based sample index; defaults to the latest available sample.
    pub sample_index: Option<usize>,
    /// Current time on the sample clock in seconds for staleness checks.
    #[ts(type = "number | null")]
    pub current_time_seconds: Option<i64>,
    /// Maximum accepted sample age in seconds.
    #[ts(type = "number | null")]
    pub stale_after_seconds: Option<i64>,
    /// Handler annotations derived from actual APAR ownership.
    #[serde(default)]
    pub alarms: Vec<AlarmAnnotation>,
}

/// One property reading rendered and returned to operator clients.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OperatorReading {
    /// Exact S223 Property resource IRI.
    pub property_id: String,
    /// Exact symbol or frame resource IRI.
    pub symbol_id: String,
    /// Display name from the independent scene.
    pub label: String,
    /// Pinned human-readable QUDT unit label, when known.
    pub unit_label: Option<String>,
    /// Converted numeric value, absent when unavailable or invalid.
    pub value: Option<f64>,
    /// Concise display value.
    pub formatted_value: String,
    /// Timestamp in seconds.
    #[ts(type = "number | null")]
    pub timestamp: Option<i64>,
    /// `good`, `missing`, `stale`, or `invalid`.
    pub quality: String,
    /// `fault`, `healthy`, `unknown`, or absent.
    pub fault_state: Option<String>,
}

/// Native operator output; no browser-side value or alarm inference is required.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OperatorOutput {
    /// Engineering scene with native collision-avoiding live callouts.
    pub spatial_svg: String,
    /// Spatial viewBox width, including annotation margins.
    pub spatial_width: f64,
    /// Spatial viewBox height, including annotation margins.
    pub spatial_height: f64,
    /// Native operator layout width, independent of engineering scene coordinates.
    pub width: f64,
    /// Native operator layout height.
    pub height: f64,
    /// Independently generated SVG with value overlays.
    pub svg: String,
    /// One typed reading for every scene property binding.
    pub readings: Vec<OperatorReading>,
    /// Conversion and sample diagnostics.
    pub diagnostics: Vec<Diagnostic>,
}
