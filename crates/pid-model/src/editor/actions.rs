//! Authoritative record actions: the UI forwards commands without ownership rules.
use super::{state_types::EditorAction, types::*};
use crate::ProjectDocument;
fn create(kind: EditorKind, owner: &str) -> EditorOperation {
    EditorOperation::Create {
        kind,
        options: CreateOptions {
            owner: Some(owner.into()),
            ..Default::default()
        },
    }
}
fn action(id: &str, label: &str, operation: EditorOperation) -> EditorAction {
    EditorAction {
        id: id.into(),
        label: label.into(),
        operation,
        enabled: true,
    }
}
pub(super) fn actions(doc: &ProjectDocument, target: &EditorTarget) -> Vec<EditorAction> {
    let mut result = Vec::new();
    if target.kind == EditorKind::Equipment && super::actuator::target_exists(doc, &target.id) {
        for (signal, label) in [
            ("modulating", "Add modulating ratio Actuator"),
            ("binary", "Add binary on/off Actuator"),
        ] {
            result.push(action(
                &format!("actuator-{signal}"),
                label,
                EditorOperation::Actuator {
                    target: target.id.clone(),
                    signal: signal.into(),
                    point: None,
                },
            ));
        }
    }
    if target.kind == EditorKind::Project {
        return vec![action("new", "New project", EditorOperation::New)];
    }
    if matches!(
        target.kind,
        EditorKind::Equipment | EditorKind::System | EditorKind::Connection | EditorKind::Port
    ) {
        let key = if target.kind == EditorKind::Port {
            format!("{}:{}", target.owner.as_deref().unwrap_or(""), target.id)
        } else {
            target.id.clone()
        };
        result.push(action(
            "addProperty",
            "Add property",
            create(EditorKind::Property, &key),
        ));
    }
    if target.kind == EditorKind::Equipment {
        result.push(action(
            "addPort",
            "Add port",
            create(EditorKind::Port, &target.id),
        ));
        let catalog = s223_model::equipment_catalog();
        if let Some(node) = doc.equipment.iter().find(|node| node.id == target.id) {
            if let Some(template) = catalog.iter().find(|entry| {
                entry.id == node.template && entry.sensor && !entry.requires_reference_location
            }) {
                for property in doc.properties.iter().filter(|property| {
                    !doc.sensors.iter().any(|sensor| sensor.equipment == node.id)
                        && !doc
                            .sensors
                            .iter()
                            .any(|sensor| sensor.observes == property.id)
                        && s223_model::sensor_property_compatible(
                            &template.s223_class,
                            &property.quantity_kind,
                            property.enumeration_kind.as_deref(),
                        )
                }) {
                    result.push(action(
                        &format!("observe-{}", property.id),
                        &format!("Observe {}", property.name),
                        EditorOperation::Create {
                            kind: EditorKind::Sensor,
                            options: CreateOptions {
                                owner: Some(node.id.clone()),
                                observes: Some(property.id.clone()),
                                location: Some(property.owner.clone()),
                                ..Default::default()
                            },
                        },
                    ));
                }
            }
        }
    }
    if target.kind == EditorKind::Connection {
        result.push(action(
            "waypoint",
            "Add waypoint",
            EditorOperation::Waypoint {
                id: target.id.clone(),
                index: None,
                point: None,
            },
        ));
        result.push(action(
            "repairRoute",
            "Make room and reroute",
            EditorOperation::RepairRoute {
                id: target.id.clone(),
            },
        ));
        let has_waypoints = doc
            .connections
            .iter()
            .any(|c| c.id == target.id && !c.route.is_empty());
        let mut clear = action(
            "resetRoute",
            "Clear route waypoints",
            EditorOperation::Route {
                id: target.id.clone(),
                points: vec![],
            },
        );
        clear.enabled = has_waypoints;
        result.push(clear);
    }
    result.push(action(
        "delete",
        "Delete",
        EditorOperation::Delete {
            target: target.clone(),
            cascade: false,
        },
    ));
    result.push(action(
        "deleteCascade",
        "Delete with dependent records",
        EditorOperation::Delete {
            target: target.clone(),
            cascade: true,
        },
    ));
    result
}
