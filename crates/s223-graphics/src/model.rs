//! Renderer-neutral, RDF-derived generated diagram records.
use super::{Deserialize, Diagnostic, Serialize, SystemFrame, TS};

/// Scene coordinate used by symbols and route vertices.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Point {
    #[doc = "Horizontal position."]
    pub x: f64,
    #[doc = "Vertical position."]
    pub y: f64,
}
/// Equipment symbol supported by this renderer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Symbol {
    /// All registered PID presentation labels hosted by this actual Controller equipment.
    /// Multiple loops render an explicit aggregate, never an arbitrary first loop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub controller_loops: Option<Vec<pid_model::ControllerLoop>>,
    /// Generated presentation loop label, not an installed asset tag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub instrument_tag: Option<String>,
    /// Measurement first-letter code derived from the actual observed Property.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub measurement_code: Option<String>,
    #[doc = "RDF resource id."]
    pub id: String,
    #[doc = "Local S223 class name."]
    pub kind: String,
    #[doc = "Human readable label."]
    pub label: String,
    #[doc = "Horizontal coordinate."]
    pub x: f64,
    #[doc = "Vertical coordinate."]
    pub y: f64,
}
/// Routed graph connection.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    /// True only when actual inlet/outlet semantics establish flow direction.
    #[serde(default)]
    pub directed: bool,
    /// Native engineering service classification of the actual medium.
    #[serde(default)]
    pub line_class: String,
    /// Actual S223 medium of this connection, used for engineering port placement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub medium_iri: Option<String>,
    /// Exact source `ConnectionPoint` resource from the RDF connection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub from_connection_point_id: Option<String>,
    /// Exact target `ConnectionPoint` resource from the RDF connection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub to_connection_point_id: Option<String>,
    #[doc = "S223 connection id."]
    pub id: String,
    #[doc = "Source symbol."]
    pub from: String,
    #[doc = "Destination symbol."]
    pub to: String,
    #[doc = "Route geometry."]
    pub path: Vec<Point>,
}
/// Semantic property shown on a symbol.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PointBinding {
    /// This binding comes from Sensor observes, rather than equipment hasProperty metadata.
    #[serde(default)]
    pub observation: bool,
    /// Explicit numeric hasValue in the model, distinct from sampled live telemetry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub static_value: Option<f64>,
    /// Actual hasAspect Aspect-OperatingStatus evidence; unqualified Boolean values do not establish operating state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub operating_status: Option<bool>,
    /// True only for an actual observable Property, never inferred from its label or value.
    #[serde(default)]
    pub observable: bool,
    /// Actual S223 enumeration kind, when this Property is enumerated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub enumeration_kind: Option<String>,
    /// Actual QUDT quantity kind; needed to distinguish affine from delta conversion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub quantity_kind: Option<String>,
    #[doc = "Property resource."]
    pub property_id: String,
    #[doc = "Bound equipment or logical System resource."]
    pub symbol_id: String,
    /// Exact observation/property owner resource when it is a port or connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub location_id: Option<String>,
    #[doc = "Display label."]
    pub label: String,
    #[doc = "QUDT unit IRI."]
    pub unit_iri: String,
}
/// Complete renderer-neutral scene.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    /// Graph-derived logical System assembly frames.
    pub groups: Vec<SystemFrame>,
    #[doc = "Scene width."]
    pub width: f64,
    #[doc = "Scene height."]
    pub height: f64,
    #[doc = "Renderable symbols."]
    pub symbols: Vec<Symbol>,
    #[doc = "Connections."]
    pub lines: Vec<Line>,
    #[doc = "Property bindings."]
    pub bindings: Vec<PointBinding>,
    #[doc = "Focusable diagnostics."]
    pub diagnostics: Vec<Diagnostic>,
}
