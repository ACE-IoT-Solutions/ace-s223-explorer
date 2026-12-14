//! Typed native Brick diagram records.
use crate::EntityKind;
use pid_model::Diagnostic;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Two-dimensional point in the native Brick diagram.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiagramPoint {
    /// Horizontal coordinate.
    pub x: f64,
    /// Vertical coordinate.
    pub y: f64,
}

/// A real Brick Point displayed under one of its actual owners.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BrickPointRow {
    /// Exact Point resource IRI; currently the original S223 Property IRI.
    pub source_id: String,
    /// Exact source IRI retained for selection and provenance.
    pub original_iri: String,
    /// Pinned Brick Point class IRI.
    pub class_iri: String,
    /// Readable display form of the pinned class name.
    pub class_label: String,
    /// Human-readable label.
    pub label: String,
    /// Semantic role derived during projection.
    pub role: String,
    /// Actual QUDT quantity kind, if projected.
    pub quantity_kind: Option<String>,
    /// Actual QUDT unit, if projected.
    pub unit: Option<String>,
    /// Exact owner to which this row is attached.
    pub owner_id: String,
    /// All actual `hasPoint` owners from the projection.
    pub owner_ids: Vec<String>,
}

/// Positioned resource node with actual source identity and Point rows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BrickDiagramNode {
    /// Stable diagram identifier, equal to `source_id`.
    pub id: String,
    /// Original Brick or S223 resource IRI.
    pub source_id: String,
    /// Exact original resource IRI for selection provenance.
    pub original_iri: String,
    /// Pinned Brick/REC class IRI.
    pub class_iri: String,
    /// Readable display form of the pinned class name.
    pub class_label: String,
    /// Semantic rendering category.
    pub kind: EntityKind,
    /// Projected label.
    pub label: String,
    /// Left coordinate.
    pub x: f64,
    /// Top coordinate.
    pub y: f64,
    /// Node width.
    pub width: f64,
    /// Node height including its point rows.
    pub height: f64,
    /// Whether an exact container source ID was requested as expanded.
    pub expanded: bool,
    /// Whether this resource has actual resolved members that can be expanded.
    pub can_expand: bool,
    /// Actual hasPoint rows attached to this displayed resource.
    pub point_rows: Vec<BrickPointRow>,
}

/// Visual frame for one expanded, actual Brick/REC container.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BrickDiagramFrame {
    /// Exact container resource IRI.
    pub source_id: String,
    /// Exact original IRI retained for focus.
    pub original_iri: String,
    /// Pinned Brick/REC class IRI.
    pub class_iri: String,
    /// Readable display form of the pinned class name.
    pub class_label: String,
    /// Container label.
    pub label: String,
    /// Actual member resource IRIs.
    pub member_ids: Vec<String>,
    /// Points owned by the expanded container, retained in its header.
    pub point_rows: Vec<BrickPointRow>,
    /// Frame left coordinate.
    pub x: f64,
    /// Frame top coordinate.
    pub y: f64,
    /// Frame width.
    pub width: f64,
    /// Frame height.
    pub height: f64,
}

/// Routed Brick feeds edge retaining the graph evidence and medium.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BrickDiagramFeed {
    /// Diagram source node ID; an exact source resource IRI.
    pub source_id: String,
    /// Diagram target node ID; an exact target resource IRI.
    pub target_id: String,
    /// Actual S223 medium IRI for this feed path.
    pub medium_iri: String,
    /// Actual connection points, connections, Junctions or aliases supporting the flow.
    pub source_ids: Vec<String>,
    /// Orthogonal routed path points.
    pub points: Vec<DiagramPoint>,
}

/// Result of resolving one caller-supplied exact resource selection.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SelectionProvenance {
    /// Requested exact source IRI.
    pub requested_id: String,
    /// Whether the resource resolved to an expandable container.
    pub accepted: bool,
    /// Short deterministic resolution explanation.
    pub reason: String,
}

/// Native Brick-level diagram including layout, feed routes and diagnostics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BrickDiagram {
    /// Positioned resources and their actual Point rows.
    pub nodes: Vec<BrickDiagramNode>,
    /// Frames for expanded actual containers.
    pub frames: Vec<BrickDiagramFrame>,
    /// Routed equipment-level or leaf-level feeds.
    pub feeds: Vec<BrickDiagramFeed>,
    /// Resolution evidence for exact requested resource IDs.
    pub selection_provenance: Vec<SelectionProvenance>,
    /// Projection and layout issues which limit this diagram.
    pub diagnostics: Vec<Diagnostic>,
    /// Diagram width.
    pub width: f64,
    /// Diagram height.
    pub height: f64,
}
