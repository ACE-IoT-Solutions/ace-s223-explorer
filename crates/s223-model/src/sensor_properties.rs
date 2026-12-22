//! Pinned Sensor observation compatibility shared by authoring and validation.
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Constraint {
    value_type: String,
    quantity_kinds: Vec<String>,
    enumeration_kinds: Vec<String>,
}
#[derive(Deserialize)]
struct Source {
    classes: BTreeMap<String, Constraint>,
}
fn constraints() -> &'static BTreeMap<String, Constraint> {
    static SOURCE: OnceLock<Source> = OnceLock::new();
    &SOURCE
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../../ontology/sensor-constraints.json"))
                .expect("generated pinned Sensor constraints")
        })
        .classes
}
/// Whether the pinned Sensor class declares a specific observed quantity or enumeration.
/// An unrestricted quantifiable Sensor does not identify a quantity-specific repair.
#[must_use]
pub fn sensor_has_typed_property_constraint(class: &str) -> bool {
    let class = class.strip_prefix(s223_rdf::S223_NS).unwrap_or(class);
    constraints().get(class).is_some_and(|constraint| {
        !constraint.quantity_kinds.is_empty() || !constraint.enumeration_kinds.is_empty()
    })
}
/// Whether the actual Property value class, quantity and `EnumerationKind` satisfy
/// the pinned Sensor's observes constraints. This does not invent a measurement.
#[must_use]
pub fn sensor_property_compatible(
    class: &str,
    quantity_kind: &str,
    enumeration_kind: Option<&str>,
) -> bool {
    let class = class.strip_prefix(s223_rdf::S223_NS).unwrap_or(class);
    let Some(constraint) = constraints().get(class) else {
        return false;
    };
    match (constraint.value_type.as_str(), enumeration_kind) {
        ("incompatible", _) | ("quantifiable", Some(_)) | ("enumerated", None) => return false,
        _ => {}
    }
    if let Some(kind) = enumeration_kind {
        let kind = kind.strip_prefix(s223_rdf::S223_NS).unwrap_or(kind);
        constraint
            .enumeration_kinds
            .iter()
            .all(|required| kind == required || crate::class_is_a(kind, required))
    } else {
        !quantity_kind.is_empty()
            && (constraint.quantity_kinds.is_empty()
                || constraint
                    .quantity_kinds
                    .iter()
                    .any(|kind| kind == quantity_kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn motion_presence_and_quantitative_sensor_require_the_actual_value_class() {
        assert!(!sensor_property_compatible(
            "OccupantMotionSensor",
            "http://qudt.org/vocab/quantitykind/Temperature",
            None
        ));
        assert!(sensor_property_compatible(
            "OccupantMotionSensor",
            "",
            Some("Occupancy-Motion")
        ));
        assert!(!sensor_property_compatible(
            "OccupantMotionSensor",
            "",
            Some("Occupancy-Presence")
        ));
        assert!(!sensor_property_compatible(
            "FlowSensor",
            "",
            Some("Occupancy-Occupied")
        ));
        assert!(sensor_property_compatible(
            "FlowSensor",
            "http://qudt.org/vocab/quantitykind/VolumeFlowRate",
            None
        ));
        assert!(sensor_property_compatible(
            "Sensor",
            "",
            Some("Occupancy-Occupied")
        ));
    }
}
