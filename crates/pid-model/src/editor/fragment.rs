//! Explicit fragment qualifiers authored by the create recipe, removed when topology makes them invalid.
use super::types::{EditorField, EditorOperation};
use crate::{Equipment, Port, ProjectDocument};
use std::collections::BTreeSet;

fn exposed(
    document: &ProjectDocument,
    node: &Equipment,
    port: &Port,
    catalog: &[s223_model::EquipmentTemplate],
) -> bool {
    node.contained_in.is_none()
        && port.maps_to.is_none()
        && !crate::endpoint_connected(document, &node.id, &port.id)
        && catalog.iter().any(|entry| {
            entry.id == node.template && !s223_model::class_is_a(&entry.s223_class, "DomainSpace")
        })
}

/// Explicit authoring recipe for newly created/pasted fragment equipment only.
/// Optionality is preserved exactly; it is never inferred from disconnection.
pub(super) fn author_exposed(document: &mut ProjectDocument, ids: &BTreeSet<String>) {
    let before = document.clone();
    let catalog = s223_model::equipment_catalog();
    for node in &mut document.equipment {
        if !ids.contains(&node.id) {
            continue;
        }
        let source = before
            .equipment
            .iter()
            .find(|e| e.id == node.id)
            .expect("cloned equipment");
        for port in &mut node.ports {
            if exposed(&before, source, port, &catalog) {
                port.is_boundary = Some(true)
            }
        }
    }
}
pub(super) fn reconcile(document: &mut ProjectDocument, operation: &EditorOperation) {
    let changes_topology = matches!(
        operation,
        EditorOperation::Create { .. }
            | EditorOperation::Contain { .. }
            | EditorOperation::Preset { .. }
            | EditorOperation::Paste { .. }
            | EditorOperation::Set {
                field: EditorField::ContainedIn | EditorField::Mapping | EditorField::Members,
                ..
            }
    );
    if !changes_topology {
        return;
    }
    let before = document.clone();
    let catalog = s223_model::equipment_catalog();
    for node in &mut document.equipment {
        for port in &mut node.ports {
            let source = before
                .equipment
                .iter()
                .find(|e| e.id == node.id)
                .expect("current equipment");
            if port.is_boundary == Some(true) && !exposed(&before, source, port, &catalog) {
                port.is_boundary = None;
            }
        }
    }
    for system in document.systems.iter_mut().flatten() {
        system.boundary_connection_points.retain(|endpoint| {
            before
                .equipment
                .iter()
                .find(|node| node.id == endpoint.equipment)
                .is_some_and(|node| {
                    node.contained_in.is_none()
                        && node
                            .ports
                            .iter()
                            .find(|port| port.id == endpoint.port)
                            .is_some_and(|port| port.maps_to.is_none())
                })
                && !crate::endpoint_connected(&before, &endpoint.equipment, &endpoint.port)
        });
    }
}
