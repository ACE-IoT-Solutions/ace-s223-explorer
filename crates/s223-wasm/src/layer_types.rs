//! Shared model-to-layer provenance, coverage and incremental-generation contracts.
use pid_model::Diagnostic;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
/// A model resource actually consumed by a layer.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LayerResource {
    /// Original RDF identity.
    pub iri: String,
    /// Model label, shared between all layers.
    pub label: String,
    /// Use within this layer.
    pub role: String,
}
/// Consumer settings or implementation context with an explicit source.
/// Records may reference model values, software defaults or request overrides.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LayerContext {
    /// Stable form field or model Property identity.
    pub key: String,
    /// Readable field label.
    pub label: String,
    /// Model IRI, caller request path, or declared default source.
    pub source: String,
    /// Exact typed context value.
    #[ts(type = "unknown")]
    pub value: serde_json::Value,
}
/// An additional designer value still required after model values and supplied
/// settings have been considered. Optional overrides and implementation records
/// are excluded; model relationship repairs remain coverage prerequisites.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DesignerInput {
    /// Stable setting or assumption key.
    pub key: String,
    /// Human-readable input name.
    pub label: String,
    /// Resource that needs this value.
    pub owner: String,
    /// Native requirement or form source, not a guessed UI count.
    pub source: String,
}
/// A prerequisite that prevents support for an actual model resource.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MissingLayerResource {
    /// Exact typed atomic repair when an existing unobserved Property identifies its location.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub observation_recipe: Option<pid_model::editor::ObservationRecipe>,
    /// Model resource to inspect or repair.
    pub iri: String,
    /// Concrete missing or conflicting requirement.
    pub reason: String,
}
/// Uniform coverage, with named rather than silently omitted prerequisites.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LayerCoverage {
    /// Distinct model requirements, independent of projection implementation size.
    #[serde(default)]
    pub required: Vec<LayerResource>,
    /// Supported model items.
    pub supported: usize,
    /// All requested items including unsupported prerequisites.
    pub total: usize,
    /// Actual model targets and repair reasons.
    pub missing: Vec<MissingLayerResource>,
}
/// Manifest for one independent projection or execution layer.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LayerManifest {
    /// Designer values still needed; supplied defaults are not manual work.
    #[serde(default)]
    pub designer_inputs: Vec<DesignerInput>,
    /// This consumer has not been evaluated for the current dataset yet.
    #[serde(default)]
    pub pending: bool,
    /// Stable hmi, analytics, simulation, control, brick or rdf identifier.
    pub id: String,
    /// Layer display label.
    pub label: String,
    /// Actual source resources consumed by this generator.
    pub consumed: Vec<LayerResource>,
    /// Internal implementation resources, separate from externally required model points.
    #[serde(default)]
    pub implementation: Vec<LayerResource>,
    /// Context records supplied for this consumer, including defaults and model-backed settings.
    /// The record count is not a count of required manual inputs.
    pub added_context: Vec<LayerContext>,
    /// Uniform supported/required report.
    pub coverage: LayerCoverage,
    /// Failures belonging to this layer; never a global blanking switch.
    pub diagnostics: Vec<Diagnostic>,
}
/// One occurrence of an RDF resource in a layer.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LayerUse {
    /// Manifest layer identifier.
    pub layer: String,
    /// Binding/reading/series role.
    pub role: String,
    /// Exact generated object or connector identity.
    pub target: String,
}
/// Joined uses of one original resource across every layer.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LineageEntry {
    /// Shared original RDF identity.
    pub iri: String,
    /// Shared model label.
    pub label: String,
    /// Actual occurrences, not a list of hypothetical integrations.
    pub uses: Vec<LayerUse>,
}
/// A measured projection change between model-only and added-context stages.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LayerDelta {
    /// Layer identifier.
    pub layer: String,
    /// Coverage at this stage.
    pub coverage: LayerCoverage,
    /// Newly consumed source resources.
    pub added: Vec<String>,
    /// No-longer consumed source resources.
    pub removed: Vec<String>,
}
/// Generation stage with its own source context and exact layer deltas.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GenerationStage {
    /// Stable stage identifier.
    pub id: String,
    /// Plain-language explanation.
    pub label: String,
    /// Supplied context records represented at this comparison stage.
    pub added_context: Vec<LayerContext>,
    /// Actual generated artifacts available at this stage, keyed by producing layer.
    #[serde(default)]
    #[ts(type = "Record<string, unknown>")]
    pub artifacts: std::collections::BTreeMap<String, serde_json::Value>,
    /// Measured changes from the previous stage.
    pub layers: Vec<LayerDelta>,
}
/// Explicit physical fault provenance, distinct from analytics detection.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InjectedFault {
    /// Observed model Property affected by the injection.
    pub iri: String,
    /// Physical fault field identifier.
    pub kind: String,
    /// Actual injected magnitude/position and source target.
    pub description: String,
}

/// On-demand native model-only/context comparison, without client-inferred deltas.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GenerationStagesResult {
    /// Native model-backed starting point and subsequent context snapshots.
    pub stages: Vec<GenerationStage>,
    /// Model preparation or stage projection diagnostics.
    pub diagnostics: Vec<Diagnostic>,
}
