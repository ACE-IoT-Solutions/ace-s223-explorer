//! Typed, application-facing views of an S223 graph.
#![deny(missing_docs)]
mod functions;
mod graph_views;
pub use functions::{
    control_catalog, control_instance_name, function_interface, ControlDirection,
    ControlImplementation, ControlPortSpec, FunctionInterface, SUPPLY_AIR_CONTROL,
};
pub use graph_views::{read_model, write_equipment, ConnectableView, ModelView};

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

/// Built-in templates using verified classes in the pinned ASHRAE ontology.
/// Junction and DomainSpace templates are Connectables, never asserted as Equipment.
pub fn equipment_catalog() -> Vec<EquipmentTemplate> {
    let classes = [
        (
            "air-handling-unit",
            "AirHandlingUnit",
            vec![
                ("outdoor-air-in", "air", "inlet"),
                ("return-air-in", "air", "inlet"),
                ("supply-air-out", "air", "outlet"),
                ("chilled-water-in", "water", "inlet"),
                ("chilled-water-out", "water", "outlet"),
            ],
        ),
        (
            "damper",
            "Damper",
            vec![("air-in", "air", "inlet"), ("air-out", "air", "outlet")],
        ),
        (
            "air-filter",
            "Filter",
            vec![("air-in", "air", "inlet"), ("air-out", "air", "outlet")],
        ),
        (
            "water-coil",
            "Coil",
            vec![
                ("air-in", "air", "inlet"),
                ("air-out", "air", "outlet"),
                ("water-in", "water", "inlet"),
                ("water-out", "water", "outlet"),
            ],
        ),
        (
            "control-valve",
            "TwoWayValve",
            vec![
                ("water-in", "water", "inlet"),
                ("water-out", "water", "outlet"),
            ],
        ),
        (
            "fan",
            "Fan",
            vec![("air-in", "air", "inlet"), ("air-out", "air", "outlet")],
        ),
        (
            "pump",
            "Pump",
            vec![
                ("water-in", "water", "inlet"),
                ("water-out", "water", "outlet"),
            ],
        ),
        (
            "vav-terminal",
            "SingleDuctTerminal",
            vec![("air-in", "air", "inlet"), ("air-out", "air", "outlet")],
        ),
        ("temperature-sensor", "TemperatureSensor", vec![]),
        (
            "junction",
            "Junction",
            vec![
                ("outside-in", "air", "inlet"),
                ("return-in", "air", "inlet"),
                ("mixed-out", "air", "outlet"),
            ],
        ),
        (
            "zone-air-space",
            "DomainSpace",
            vec![
                ("supply-in", "air", "inlet"),
                ("return-out", "air", "outlet"),
                ("exhaust-out", "air", "outlet"),
            ],
        ),
    ];
    classes
        .into_iter()
        .map(|(id, class, ports)| EquipmentTemplate {
            id: id.into(),
            s223_class: class.into(),
            ports: ports
                .into_iter()
                .map(|(id, medium, role)| PortTemplate {
                    id: id.into(),
                    medium: medium.into(),
                    role: role.into(),
                    boundary_role: match (class, id) {
                        ("AirHandlingUnit", "outdoor-air-in") => Some("outdoor-air".into()),
                        ("AirHandlingUnit", "return-air-in") => Some("return-air".into()),
                        ("AirHandlingUnit", "supply-air-out") => Some("supply-air".into()),
                        ("DomainSpace", "exhaust-out") => Some("exhaust-air".into()),
                        _ => None,
                    },
                })
                .collect(),
        })
        .collect()
}
