//! Typed, application-facing views of an S223 graph.
#![deny(missing_docs)]
mod control_parameters;
mod control_ports;
mod control_values;
pub use control_parameters::resolved_control_parameter;
pub use control_ports::{
    control_implementation, control_library, control_port_elements, resolved_control_port,
};
mod functions;
mod legacy_control;
mod sensor_properties;
pub use control_values::{
    control_data_type, control_dimensions, control_qudt_iri, ControlParameter, ControlValue,
};
pub use legacy_control::legacy_supply_control_parameters;
pub use sensor_properties::{sensor_has_typed_property_constraint, sensor_property_compatible};
pub mod glyphs;
mod graph_views;
pub mod qudt;
mod vocabulary;
pub use functions::{
    control_catalog, control_instance_name, function_interface, ControlDirection,
    ControlImplementation, ControlPortSpec, FunctionInterface, SUPPLY_AIR_CONTROL,
};
pub use graph_views::{read_model, write_equipment, ConnectableView, ModelView};
pub use vocabulary::{accepted_media, accepted_semantic_roles, media_compatible};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Canonical S223 namespace used by the published draft ontology.
pub const S223_NS: &str = "http://data.ashrae.org/standard223#";

/// Supported S223 equipment or Connectable template used by the editor catalog.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct EquipmentTemplate {
    /// Stable editor catalog key.
    pub id: String,
    /// S223 class local name, verified against the pinned ontology before emission.
    pub s223_class: String,
    /// Whether this recipe creates a standalone instance conforming to the pinned S223 shapes.
    #[serde(rename = "authoringAvailable")]
    #[ts(rename = "authoringAvailable")]
    pub authoring_available: bool,
    /// Why the palette must keep this recipe disabled, when unavailable.
    #[serde(
        default,
        rename = "availabilityReason",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional = nullable, rename = "availabilityReason")]
    pub availability_reason: Option<String>,
    /// Required equipment-level S223 roles emitted by this recipe.
    #[serde(default, rename = "equipmentRoles")]
    #[ts(rename = "equipmentRoles")]
    pub equipment_roles: Vec<String>,
    /// Connection-point id pairs linked by `pairedConnectionPoint`.
    #[serde(default, rename = "pairedPorts")]
    #[ts(rename = "pairedPorts")]
    pub paired_ports: Vec<[String; 2]>,
    /// Whether the pinned class is a Sensor subclass.
    pub sensor: bool,
    /// Whether this authored sensor template requires a differential reference.
    #[serde(rename = "requiresReferenceLocation")]
    #[ts(rename = "requiresReferenceLocation")]
    pub requires_reference_location: bool,
    /// Quantity-kind IRIs constrained by the sensor class's pinned SHACL shape.
    #[serde(rename = "quantityKinds")]
    #[ts(rename = "quantityKinds")]
    pub quantity_kinds: Vec<String>,
    /// Port templates supported by this equipment.
    pub ports: Vec<PortTemplate>,
}

/// Connection point template.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PortTemplate {
    /// Optional physical air-boundary meaning supplied by this template.
    #[serde(
        default,
        rename = "boundaryRole",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional = nullable,rename="boundaryRole")]
    pub boundary_role: Option<String>,
    /// Stable port key.
    pub id: String,
    /// S223 medium identifier, e.g. air or water.
    pub medium: String,
    /// `inlet`, `outlet`, or `bidirectional`.
    pub role: String,
}

/// Deterministic graph compiler output, expressed as triples to keep this crate RDF-engine agnostic.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct S223Graph {
    /// Subject, predicate, object triples as absolute IRIs.
    pub triples: Vec<(String, String, String)>,
}

/// Physical medium carried by a connection point, retained as an ontology IRI.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, TS)]
pub struct Medium(pub String);

/// Typed view of an equipment resource.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, TS)]
pub struct Equipment {
    /// Resource IRI.
    pub id: String,
    /// RDF class IRI.
    pub class_iri: String,
    /// Name when present.
    pub name: Option<String>,
    /// Connection points.
    pub connection_points: Vec<ConnectionPoint>,
}

/// Typed view of an S223 connection point.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, TS)]
pub struct ConnectionPoint {
    /// Resource IRI.
    pub id: String,
    /// Medium IRI when modeled.
    pub medium: Option<Medium>,
}

/// Typed view of a connection resource.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, TS)]
pub struct Connection {
    /// Resource IRI.
    pub id: String,
    /// Endpoints, if available from the graph.
    pub endpoints: Vec<String>,
}

/// Typed view of a property resource.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, TS)]
pub struct Property {
    /// Resource IRI.
    pub id: String,
    /// Quantity kind IRI when modeled.
    pub quantity_kind: Option<String>,
    /// Unit IRI when modeled.
    pub unit: Option<String>,
}

/// Typed view of a sensor resource.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, TS)]
pub struct Sensor {
    /// Resource IRI.
    pub id: String,
    /// Properties observed, if modeled.
    pub observes: Vec<String>,
}

/// Application-facing view of an official S223 Function resource.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, TS)]
pub struct FunctionBlock {
    /// Resource IRI.
    pub id: String,
    /// Implementation class IRI when present.
    pub implementation: Option<String>,
}

/// System grouping of typed equipment views.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, TS)]
pub struct System {
    /// Resource IRI.
    pub id: String,
    /// Equipment members.
    pub equipment: Vec<Equipment>,
}

/// Generated catalog module sourced from the pinned S223 ontology.
mod catalog;
/// Generated templates for supported S223 authoring classes.
pub use catalog::equipment_catalog;
/// Pinned ontology subclass depth for deterministic most-specific class selection.
pub use catalog::{class_ancestors, class_descendants, class_is_a, class_priority};

/// Pinned S223 medium local name for an editor medium key.
#[must_use]
pub fn medium_class(key: &str) -> Option<&'static str> {
    vocabulary::medium_class(key)
}
/// Physical family used by the thermal solver, retaining service in the RDF model.
#[must_use]
pub fn medium_family(key: &str) -> &str {
    match key {
        "chilled-water" | "hot-water" => "water",
        other => other,
    }
}

mod boolean;
pub use boolean::{boolean_enumeration_value, is_boolean_enumeration_kind};
