use s223_model::ControlValue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;
/// Explicit inputs for the actual exported CDL controller graph.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ControlRunRequest {
    /// Whole-second interval; it must align exactly with published timed-block events.
    #[ts(type = "number")]
    pub timestep_seconds: u64,
    /// Number of requested steps,1–20000.
    pub steps: usize,
    /// Exact semantic Property IDs; one typed scalar/nested-array frame per step.
    pub inputs: BTreeMap<String, Vec<ControlValue>>,
}
/// One post-step observation of the same graph exported as CXF/Modelica.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ControlRunSample {
    /// Time after the executed step.
    pub time_seconds: f64,
    /// External and internal wire properties retain types and array order/rank.
    pub values: BTreeMap<String, ControlValue>,
}
/// Typed graph execution; no physical plant behavior is implied by this standalone API.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ControlRunResult {
    /// Actual aligned interval; never silently substituted for the request.
    #[ts(type = "number")]
    pub timestep_seconds: u64,
    /// Resolved dimensions for each emitted property (empty means scalar).
    pub dimensions: BTreeMap<String, Vec<usize>>,
    /// Post-step typed values.
    pub samples: Vec<ControlRunSample>,
}
