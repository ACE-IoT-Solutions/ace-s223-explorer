//! Native editor presentation snapshots and generic inspector descriptions.
use super::routing::{Rect, RouteMark};
use super::types::{EditorCandidates, EditorChoice, EditorField, EditorOperation, EditorTarget};
use crate::{Diagnostic, Endpoint, Point, ProjectDocument};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// One displayed connection point with native-computed anchors.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorPort {
    /// Original local endpoint identity, never replaced by an alias for editing.
    pub endpoint: Endpoint,
    /// Actual RDF connection-point identity.
    pub source_id: String,
    /// Human-readable identifier/description.
    pub label: String,
    /// Accepted physical direction.
    pub direction: String,
    /// Authored medium.
    pub medium: String,
    /// Functional role authored on this actual interface.
    pub semantic_role: Option<String>,
    /// Native labels of Properties located at this exact interface.
    pub properties: Vec<String>,
    /// Position relative to its displayed node, if visible.
    pub local: Point,
    /// Direct identity position in world coordinates.
    pub point: Point,
    /// Outward axis for routing tangents.
    pub normal: Point,
}

/// Equipment/Connectable display node; symbols and bounds are native-owned.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorNode {
    /// Selectable document target.
    pub target: EditorTarget,
    /// Stable actual resource identity.
    pub source_id: String,
    /// Display name.
    pub label: String,
    /// Catalog class label.
    pub type_label: String,
    /// Native S223 role and Property annotations for the canvas detail strip.
    pub annotations: Vec<String>,
    /// Safe native SVG symbol shared with the generated renderer.
    pub svg: String,
    /// Native node footprint.
    pub bounds: Rect,
    /// A containing frame replaces this duplicate aggregate glyph.
    pub hidden: bool,
    /// Local/world physical ports.
    pub ports: Vec<EditorPort>,
}

/// A frame anchor keeps its original physical CP and explicit alias continuations.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorBoundary {
    /// Actual aggregate/member endpoint identity.
    pub endpoint: Endpoint,
    /// Actual resource IRI.
    pub source_id: String,
    /// Physical direction.
    pub direction: String,
    /// Frame-edge position.
    pub point: Point,
    /// Outward routing axis.
    pub normal: Point,
    /// Entire actual mapsTo alias chain, including hidden intermediate owners.
    pub aliases: Vec<Endpoint>,
    /// Visible leaf-to-anchor continuation polylines, not new semantic Connections.
    pub paths: Vec<Vec<Point>>,
}

/// Physical/logical/semantic-zone container geometry derived in Rust.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorFrame {
    /// Editable semantic target.
    pub target: EditorTarget,
    /// Actual RDF identity.
    pub source_id: String,
    /// Native frame category, used only for visual style and accessible copy.
    pub kind: String,
    /// Authored name.
    pub label: String,
    /// Actual semantic class label.
    pub type_label: String,
    /// Native wrapped full header, including actual class label.
    pub header_lines: Vec<String>,
    /// Actual direct members only; transitive expansion does not invent membership.
    pub members: Vec<String>,
    /// Transitive drawable descendant ids, for native geometry and movement.
    pub descendants: Vec<String>,
    /// Optional aggregate whose duplicate card is hidden.
    pub assembly: Option<String>,
    /// Native enclosure bounds, also defined for an empty authored container.
    pub bounds: Rect,
    /// Physical connection-point anchors.
    pub boundaries: Vec<EditorBoundary>,
}

/// Shared routed coordinates consumed unchanged by editor and generated display.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorLine {
    /// Actual Connection command target; render ids may distinguish additional branches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub connection_id: Option<String>,
    /// Actual outlet direction relative to the authored endpoint order.
    pub flow_direction: String,
    /// Original connection id.
    pub id: String,
    /// Actual resource IRI.
    pub source_id: String,
    /// Authored source endpoint identity.
    pub from: Endpoint,
    /// Authored destination endpoint identity.
    pub to: Endpoint,
    /// Actual medium, never inferred by the browser.
    pub medium: String,
    /// Native line convention key.
    pub line_class: String,
    /// Authored waypoint hints only, separate from computed routing vertices.
    pub authored_points: Vec<Point>,
    /// Orthogonal points, with exact authored waypoints preserved.
    pub points: Vec<Point>,
    /// Native rounded SVG route.
    pub path: String,
    /// Join/crossing decoration data.
    pub marks: Vec<RouteMark>,
}

/// Sensor leader terminating at its exact observation/reference resource.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorLeader {
    /// Sensor descriptor id.
    pub sensor: String,
    /// Exact named measurement or reference location key.
    pub location: String,
    /// Actual observation-location resource IRI.
    pub source_id: String,
    /// Distinguishes observation from reference; does not change ownership.
    pub kind: String,
    /// Native routed leader geometry.
    pub points: Vec<Point>,
    /// Native SVG path.
    pub path: String,
}

/// Field descriptor rendered by generic controls; all choices/rules are native.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorFieldView {
    /// Actual edited record.
    pub target: EditorTarget,
    /// Typed native field operation.
    pub field: EditorField,
    /// Learner-facing label.
    pub label: String,
    /// Generic widget kind: text, number, select, checkbox, or multiselect.
    pub input: String,
    /// Current serialized value.
    #[ts(type = "unknown")]
    pub value: serde_json::Value,
    /// Accepted native choices; invalid imported current values stay removable.
    pub choices: Vec<EditorChoice>,
    /// Generic required-input rule, supplied by Rust rather than inferred by UI.
    pub required: bool,
    /// Native explanation or missing prerequisite diagnostic.
    pub help: Option<String>,
}

/// A native-authored action invokes a typed command without client construction rules.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorAction {
    /// Stable UI action key.
    pub id: String,
    /// Visible action label.
    pub label: String,
    /// Command to invoke.
    pub operation: EditorOperation,
    /// Whether required native prerequisites exist.
    pub enabled: bool,
}

/// Selectable/focusable entity and its generic native inspector description.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorEntity {
    /// Stable edit target.
    pub target: EditorTarget,
    /// Actual resource identity, also used for generated-view navigation.
    pub source_id: String,
    /// Editable/displayed name.
    pub label: String,
    /// Catalog/semantic type label.
    pub type_label: String,
    /// Canvas entity to focus for properties/CPs/control diagnostics.
    pub focus: Option<String>,
    /// Valid Equipment/System host for subsequent control creation.
    pub authoring_host: Option<String>,
    /// Generic native fields.
    pub fields: Vec<EditorFieldView>,
    /// Native creation/deletion actions.
    pub actions: Vec<EditorAction>,
}

/// Complete cheap snapshot; no SHACL or graph generator is invoked for pointer previews.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorState {
    /// Actual legal Equipment or logical System hosts, with Controllers preferred.
    pub control_hosts: Vec<super::EditorChoice>,
    /// Native control layer, separate from physical equipment routing.
    pub controls: super::EditorControlDiagram,
    /// Native control-layer fit bounds; physical fit is unchanged.
    pub control_bounds: Rect,
    /// Native nodes and physical ports.
    pub nodes: Vec<EditorNode>,
    /// Native semantic containers, including marked empty frames.
    pub frames: Vec<EditorFrame>,
    /// Native physical/signal routes.
    pub lines: Vec<EditorLine>,
    /// Exact measurement/reference leader paths.
    pub leaders: Vec<EditorLeader>,
    /// Source-id/focus/inspector records.
    pub entities: Vec<EditorEntity>,
    /// Native compatibility and membership choices.
    pub candidates: Vec<EditorCandidates>,
    /// Native fit-to-view enclosure.
    pub bounds: Rect,
    /// Structural/geometry/editor diagnostics, not a semantic conformance claim.
    pub diagnostics: Vec<Diagnostic>,
}

/// Edit response; the browser may commit only an applied document and matching state.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorResponse {
    /// Only known editor geometry changed; execution inputs remain identical.
    #[serde(default)]
    pub presentation_only: bool,
    /// Next document, or unchanged input when a command is rejected.
    pub document: ProjectDocument,
    /// Action/structural diagnostics.
    pub diagnostics: Vec<Diagnostic>,
    /// Geometry and inspector state for that exact document.
    pub state: EditorState,
    /// Whether this request changed the authored document.
    pub applied: bool,
    /// Native allocated target for create actions; UI may select it directly.
    pub created: Option<EditorTarget>,
    /// Every exact root created by a multi-target paste, or the singleton created target.
    #[serde(default)]
    pub created_targets: Vec<EditorTarget>,
}
