//! Rust-owned control-canvas records, separate from physical equipment geometry.
use super::{
    routing::{Rect, RouteMark},
    EditorTarget,
};
use crate::{ControlEndpoint, Diagnostic, Point};
use s223_model::{ControlDirection, ControlParameter, ControlValue};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Compatible actual Property available for one specific connector.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorControlCandidate {
    /// Local authored Property identifier.
    pub id: String,
    /// Actual RDF Property resource.
    pub source_id: String,
    /// Property and owner label for the picker.
    pub label: String,
    /// Physical canvas owner to focus, when available.
    pub owner_canvas_id: Option<String>,
}

/// A resolved scalar, indexed-element or whole-array connector.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorControlPort {
    /// Exact Function and published connector path, including subscripts.
    pub endpoint: ControlEndpoint,
    /// Declared input/output direction.
    pub direction: ControlDirection,
    /// Connector label.
    pub label: String,
    /// Full model Property label wrapped for its reserved half of the block.
    #[serde(default)]
    pub label_lines: Vec<String>,
    /// Native type/shape/unit description.
    pub type_label: String,
    /// Position in world coordinates.
    pub point: Point,
    /// Position relative to this block.
    pub local: Point,
    /// Outward route normal.
    pub normal: Point,
    /// Compatible existing Properties, filtered in Rust.
    pub binding_candidates: Vec<EditorControlCandidate>,
    /// Authored external Property binding, if present.
    pub bound_property: Option<String>,
}

/// One typed parameter, preserving the exact published default and authored override.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorControlParameter {
    /// Registry parameter key.
    pub name: String,
    /// Full pinned declaration, including type, dimensions, units and enum members.
    pub declaration: ControlParameter,
    /// Authored override only; None means use the registry default.
    pub value: Option<ControlValue>,
    /// Override or exact registry default, without materializing defaults in the document.
    pub effective: Option<ControlValue>,
}

/// One authored control block with independent native canvas geometry.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorControlNode {
    /// Generated source sequence must be detached before edits.
    pub read_only: bool,
    /// Generated presentation loop label for a registered PID, not an installed tag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub instrument_tag: Option<String>,
    /// Function target for native selection/deletion/movement.
    pub target: EditorTarget,
    /// Actual Function resource IRI.
    pub source_id: String,
    /// Authored Function identifier/label.
    pub label: String,
    /// Display type from the pinned executable block registry.
    pub block_type: String,
    /// Authored implementation class.
    pub class_iri: String,
    /// Corresponding published CDL class IRI.
    pub cdl_id: String,
    /// Native generated instance identifier, shared with CXF and Modelica.
    pub cdl_instance_id: String,
    /// Protected native block bounds.
    pub bounds: Rect,
    /// Whole-array and in-range indexed-element terminals.
    pub ports: Vec<EditorControlPort>,
    /// Typed parameter descriptors.
    pub parameters: Vec<EditorControlParameter>,
}

/// Authored block-to-block signal route, never a physical S223 Connection.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorControlWire {
    /// Authored wire id, used for native deletion.
    pub id: String,
    /// Actual shared signal Property IRI, including fan-out identity.
    pub source_id: String,
    /// Exact source output connector.
    pub from: ControlEndpoint,
    /// Exact destination input connector.
    pub to: ControlEndpoint,
    /// Native orthogonal route.
    pub points: Vec<Point>,
    /// Native rounded SVG path.
    pub path: String,
    /// Native joins/crossings.
    pub marks: Vec<RouteMark>,
}

/// External Property binding routed to its exact physical owner/connection point.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorControlBinding {
    /// Stable native presentation key.
    pub id: String,
    /// Actual Property IRI.
    pub source_id: String,
    /// Authored Property key.
    pub property: String,
    /// Exact Function connector.
    pub endpoint: ControlEndpoint,
    /// Input or output direction.
    pub direction: ControlDirection,
    /// Exact semantic owner/CP key; not replaced by a guessed physical node.
    pub location_id: String,
    /// Native physical target, including port ownership where applicable.
    pub owner_target: EditorTarget,
    /// Drawable physical owner, when one exists.
    pub owner_canvas_id: Option<String>,
    /// Native routed signal geometry.
    pub points: Vec<Point>,
    /// Native rounded SVG path.
    pub path: String,
}

/// Native control layer; physical fit bounds remain separate.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorControlDiagram {
    /// Explicit partial-view scope for large programs; None is the complete small-program diagram.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional=nullable)]
    pub scope: Option<EditorControlScope>,
    /// Authored control blocks.
    pub nodes: Vec<EditorControlNode>,
    /// Block-to-block signal routes.
    pub wires: Vec<EditorControlWire>,
    /// External semantic Property bindings.
    pub bindings: Vec<EditorControlBinding>,
    /// Control-specific geometry/metadata diagnostics.
    pub diagnostics: Vec<Diagnostic>,
}

/// Explicit bounded primitive view for large programs; the complete model remains authoritative.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorControlScope {
    /// Full-program, primitive-detail, or choose-function mode.
    pub mode: String,
    /// Exact selected Function identifier, when one is visible.
    pub selected_function_id: Option<String>,
    /// Complete program Function count.
    pub total_functions: usize,
    /// Actual visible Function count.
    pub visible_functions: usize,
    /// Exact off-canvas wire IDs attached to this Function, available in the inspector.
    pub connection_ids: Vec<String>,
    /// Native explanation preventing a partial diagram from appearing global.
    pub explanation: String,
}
