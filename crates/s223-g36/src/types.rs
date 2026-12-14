//! Public model facts and source-derived Guideline36 sequence coverage.
use serde::{Deserialize, Serialize};
use ts_rs::TS;
/// A model assertion that explains a recognised configuration.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelFact {
    /// Original resource IRI.
    pub iri: String,
    /// Model label.
    pub label: String,
    /// Structural reason this resource matters.
    pub reason: String,
}
/// One sequence connector's semantic binding requirement.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RequiredPoint {
    /// Source sequence identifier.
    pub sequence_id: String,
    /// Input or output at the sequence boundary.
    pub direction: String,
    /// Original Buildings connector name.
    pub port: String,
    /// Human-readable source connector label.
    pub label: String,
    /// Unique source Property IRI, when available.
    #[ts(optional=nullable)]
    pub property_iri: Option<String>,
    /// Equipment, space or ConnectionPoint that locates the required observation.
    pub location_iri: String,
    /// Whether this connector genuinely requires a Sensor observation, rather than a command, setpoint or derived request.
    #[serde(default)]
    pub can_add_observation: bool,
    /// Native catalogue template for repairing this actual observation requirement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sensor_template: Option<String>,
    /// Source connector quantity kind for an atomic observation repair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub quantity_kind: Option<String>,
    /// Source connector unit for an atomic observation repair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub unit: Option<String>,
    /// Enumeration kind for a non-quantifiable observation repair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub enumeration_kind: Option<String>,
    /// Explicit missing or ambiguous prerequisite.
    #[ts(optional=nullable)]
    pub missing_reason: Option<String>,
}
/// An explicitly supplied design quantity, separate from measured inputs.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DesignValue {
    /// Exact source parameter name.
    pub key: String,
    /// Source parameter description.
    pub label: String,
    /// Model-authored value, when present.
    #[ts(optional=nullable)]
    pub value: Option<f64>,
    /// Source unit symbol.
    pub unit: String,
    /// Exact S223 Property supplying this value, when present.
    #[ts(optional=nullable)]
    pub source_iri: Option<String>,
}
/// Physical options read from topology, never from equipment names.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StructuralOptions {
    /// Reheat or AHU heating coil exists.
    pub heating_coil: bool,
    /// Return fan exists on the return path.
    pub return_fan: bool,
    /// Relief fan exists on the exhaust path.
    pub relief_fan: bool,
    /// Separate outdoor-air intake damper exists.
    pub separate_minimum_outdoor_damper: bool,
    /// Terminal contains a fan.
    pub fan_powered: bool,
}
/// Topology-derived terminal/zone/AHU request route.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServedZone {
    /// Original directed air Connection IRIs from handler through terminal to zone.
    /// A request overlay follows these exact native routes in the reverse direction.
    pub connection_iris: Vec<String>,
    /// Actual served DomainSpace IRI.
    pub zone_iri: String,
    /// Actual terminal IRI.
    pub terminal_iri: String,
    /// Actual serving AHU or logical System IRI.
    pub handler_iri: String,
    /// Actual generated request Property IRIs, when these sequences exist in the model.
    #[serde(default)]
    pub request_properties: std::collections::BTreeMap<String, String>,
}
/// A recognised configuration, with evidence and every required model point.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct G36Configuration {
    /// Actual owning Equipment or System IRI.
    pub id: String,
    /// Label from RDF.
    pub label: String,
    /// Stable configuration identifier.
    pub kind: String,
    /// Structural evidence resources.
    pub facts: Vec<ModelFact>,
    /// Model-derived structural options.
    pub options: StructuralOptions,
    /// Actual source input/output connector requirements.
    pub required_points: Vec<RequiredPoint>,
    /// Required designer values, supplied once from model Properties where possible.
    pub design_values: Vec<DesignValue>,
    /// Source-imported sequence identifiers used by this configuration.
    pub sequence_ids: Vec<String>,
    /// Actual serving connections for request aggregation.
    pub served_zones: Vec<ServedZone>,
    /// Explicit reasons a requested configuration cannot be generated.
    pub reasons: Vec<String>,
}
/// An actual source-generated terminal fault-condition channel, distinct from AHU AFDD/APAR.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct G36AnalyticsChannel {
    /// Actual generated model Property IRI.
    pub property_iri: String,
    /// Source-declared fault condition description.
    pub label: String,
    /// Actual terminal owner resource IRI.
    pub owner_iri: String,
    /// Exact source sequence identifier.
    pub source_sequence: String,
    /// Exact imported root connector name.
    pub source_port: String,
    /// Explicit source scope, currently terminal.
    pub scope: String,
}
/// Source provenance and all recognised configurations in a model.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct G36Inspection {
    /// Original imported source composite graphs for compact read-only drilldown.
    pub sequence_diagrams: Vec<G36SourceComposite>,
    /// Actual generated terminal alarm channels; AHU AFDD coverage is separately sourced.
    #[serde(default)]
    pub analytics_channels: Vec<G36AnalyticsChannel>,
    /// Source pin, including edition boundaries and licence attribution.
    #[ts(type = "Record<string, unknown>")]
    pub source: serde_json::Value,
    /// Recognised candidate equipment, including incomplete candidates with reasons.
    pub configurations: Vec<G36Configuration>,
}

/// Exact source composite child, including its drilldown target when non-elementary.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct G36SourceChild {
    /// Original instance name in the Modelica source.
    pub name: String,
    /// Exact imported class identity.
    pub class_iri: String,
    /// Original Modelica class or CDL class description.
    pub label: String,
    /// Explicit native child path; generated primitive ids retain this hierarchy.
    pub source_path: String,
    /// Whether this class has an imported composite diagram to open.
    pub composite: bool,
}
/// Original source connection; root boundaries have no child instance prefix.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct G36SourceWire {
    /// Native source endpoint name, including indexed connectors.
    pub from: String,
    /// Native destination endpoint name, including indexed connectors.
    pub to: String,
}
/// Compact read-only original source graph; no frontend semantic/layout inference is needed.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct G36SourceComposite {
    /// Stable source sequence identifier.
    pub sequence_id: String,
    /// Exact imported class identity and drilldown key.
    pub class_iri: String,
    /// Original Buildings Modelica class.
    pub source_class: String,
    /// Original class description.
    pub label: String,
    /// Source instance hierarchy, rooted at root.
    pub source_path: String,
    /// Whether this is the selected sequence root.
    pub root: bool,
    /// Actual source input connector names.
    pub inputs: Vec<String>,
    /// Actual source output connector names.
    pub outputs: Vec<String>,
    /// Actual directly contained source blocks.
    pub children: Vec<G36SourceChild>,
    /// Original direct source connections; child diagrams retain their own internal wiring.
    pub wires: Vec<G36SourceWire>,
}
