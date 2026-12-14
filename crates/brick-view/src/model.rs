//! Serializable graph-derived Brick view records.
use pid_model::Diagnostic;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Rendering category derived by Rust from the mapped ontology class.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum EntityKind {
    /// Physical equipment resource.
    Equipment,
    /// Logical collection or system.
    Collection,
    /// REC space or zone.
    Space,
    /// Sensor, setpoint, command or parameter.
    Point,
}

/// A projected class retaining its original S223 subject IRI.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Entity {
    /// Original S223 resource IRI.
    pub source_id: String,
    /// Pinned Brick or REC class IRI.
    pub class_iri: String,
    /// Graph label, falling back to the resource local name.
    pub label: String,
    /// Semantic rendering category.
    pub kind: EntityKind,
}

/// A projected S223 property with its measurement/control metadata.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "BrickPoint")]
pub struct Point {
    /// S223 property IRI, reused as the Brick Point identity.
    pub source_id: String,
    /// Pinned Brick Point subclass.
    pub class_iri: String,
    /// Human-readable graph label.
    pub label: String,
    /// Sensor, setpoint, command or parameter semantic role.
    pub role: String,
    /// QUDT quantity-kind IRI when declared.
    pub quantity_kind: Option<String>,
    /// QUDT unit IRI when declared.
    pub unit: Option<String>,
    /// Projected resources connected by hasPoint.
    pub owner_ids: Vec<String>,
    /// Source property, sensor and location resources supporting this projection.
    pub source_ids: Vec<String>,
}

/// A projected relation with source-graph provenance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Relationship {
    /// Source entity IRI.
    pub source_id: String,
    /// Pinned relation IRI.
    pub predicate_iri: String,
    /// Target entity IRI.
    pub target_id: String,
    /// Original graph resources explaining the relation.
    pub source_ids: Vec<String>,
}

/// Directed equipment adjacency at one explicitly selected physical scale.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "BrickFlow")]
pub struct Flow {
    /// Actual upstream resource IRI.
    pub source_id: String,
    /// Actual downstream resource IRI.
    pub target_id: String,
    /// S223 medium IRI supporting this particular path.
    pub medium_iri: String,
    /// Source connection points, connections and Junctions explaining the path.
    pub source_ids: Vec<String>,
}

/// A projected entity composed of member resources.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Container {
    /// Exact selected source resources before semantic owner resolution.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_members: Vec<String>,
    /// True for authored view grouping, with no asserted S223 physical/logical membership.
    #[serde(default)]
    pub presentation_only: bool,
    /// True only for the graph-marked compiler project bookkeeping System.
    /// It is transparent in presentation while retaining its RDF provenance.
    #[serde(default)]
    pub project_root: bool,
    /// Actual S223 equipment, System, Zone or space IRI.
    pub source_id: String,
    /// Mapped Brick/REC class.
    pub class_iri: String,
    /// Human-readable graph label.
    pub label: String,
    /// Members derived from physical containment or collection membership.
    pub members: Vec<String>,
}

/// Complete derived presentation and interoperable RDF export.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BrickArtifact {
    /// Pinned ontology identity.
    pub source_ontology: String,
    /// Pinned release.
    pub source_version: String,
    /// Mapped resources, including Points.
    pub entities: Vec<Entity>,
    /// Resource composition derived from semantic relations.
    pub containers: Vec<Container>,
    /// Measurement and control Points.
    pub points: Vec<Point>,
    /// Projected relations.
    pub relationships: Vec<Relationship>,
    /// Internal equipment adjacency, kept separate from aggregate presentation.
    pub leaf_flows: Vec<Flow>,
    /// Adjacency after lifting physical Equipment to its outermost assembly.
    /// These flows supply the artifact's default Brick feeds relationships.
    pub aggregate_flows: Vec<Flow>,
    /// Brick/REC Turtle containing these same resources and relations.
    pub turtle: String,
    /// Missing/ambiguous or deliberately unsupported projections.
    pub diagnostics: Vec<Diagnostic>,
}
