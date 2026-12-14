use super::*;
use crate::editor::{apply_operation, EditorKind, EditorOperation, EditorRequest};
use crate::parse;

fn target(kind: EditorKind, id: &str) -> EditorTarget {
    EditorTarget {
        kind,
        id: id.into(),
        owner: None,
    }
}

fn branched() -> ProjectDocument {
    parse(include_str!(
        "../../../../../examples/branched-air-water.json"
    ))
    .unwrap()
}

fn sequence() -> ProjectDocument {
    parse(include_str!(
        "../../../../../examples/sequence-heating-cooling.json"
    ))
    .unwrap()
}

#[test]
fn compound_equipment_copy_keeps_typed_closure_and_pastes_as_one_document() {
    let source = branched();
    let clipboard = editor_copy(&source, &[target(EditorKind::Equipment, "ahu")]).unwrap();
    assert!(clipboard
        .document
        .equipment
        .iter()
        .any(|item| item.id == "fan"));
    assert!(clipboard
        .document
        .equipment
        .iter()
        .any(|item| item.id == "coil"));
    assert!(!clipboard.document.connections.is_empty());
    assert!(clipboard
        .document
        .sensors
        .iter()
        .any(|sensor| sensor.equipment == "sensor"));
    assert!(clipboard
        .document
        .properties
        .iter()
        .any(|property| property.owner == "fan:air-out"));

    let (pasted, roots) = editor_paste(
        &source,
        &clipboard,
        &crate::Point {
            x: 1200.0,
            y: 800.0,
        },
        false,
    )
    .unwrap();
    assert_eq!(roots.len(), 1);
    assert_ne!(roots[0].id, "ahu");
    let copied_root = pasted
        .equipment
        .iter()
        .find(|item| item.id == roots[0].id)
        .unwrap();
    assert!(copied_root.layout.x >= 1200.0);
    assert!(pasted
        .equipment
        .iter()
        .any(|item| item.contained_in.as_deref() == Some(&copied_root.id)));
    assert_eq!(
        pasted.connections.len(),
        source.connections.len() + clipboard.document.connections.len()
    );
}

#[test]
fn control_copy_preserves_parameters_fanout_and_rejects_cross_project_external_bindings() {
    let source = sequence();
    let block = source.function_blocks.first().unwrap();
    let clipboard = editor_copy(&source, &[target(EditorKind::Control, &block.id)]).unwrap();
    assert_eq!(clipboard.document.function_blocks.len(), 1);
    assert!(clipboard.document.function_blocks[0].parameters == block.parameters);

    // A single selected block does not copy its external host or bound Properties.
    let mut other = source.clone();
    other.project.id.push_str("-other");
    let result = editor_paste(
        &other,
        &clipboard,
        &crate::Point { x: 900.0, y: 700.0 },
        false,
    );
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .iter()
        .any(|item| item.code.contains("CrossProject")));
}

#[test]
fn paste_is_one_atomic_operation_and_returns_every_remapped_root() {
    let source = branched();
    let clipboard = editor_copy(
        &source,
        &[
            target(EditorKind::Equipment, "ahu"),
            target(EditorKind::Equipment, "vav"),
        ],
    )
    .unwrap();
    let copied_equipment_count = clipboard.document.equipment.len();
    let change = apply_operation(&EditorRequest {
        document: source.clone(),
        operation: EditorOperation::Paste {
            clipboard,
            point: crate::Point {
                x: 1400.0,
                y: 900.0,
            },
            snap: true,
        },
    });
    assert!(change.applied, "{:?}", change.diagnostics);
    assert_eq!(
        change.document.equipment.len(),
        source.equipment.len() + copied_equipment_count
    );
    assert!(change.created.is_some());
    assert_eq!(change.created_targets.len(), 2);
    assert!(change
        .diagnostics
        .iter()
        .all(|diagnostic| diagnostic.severity != crate::Severity::Error));
}

#[test]
fn external_physical_links_are_cut_and_exposed_ports_become_native_boundaries() {
    let source = branched();
    let clipboard = editor_copy(&source, &[target(EditorKind::Equipment, "coil")]).unwrap();
    assert!(clipboard.document.connections.is_empty());
    assert!(clipboard.document.equipment[0]
        .ports
        .iter()
        .any(|port| port.is_boundary == Some(true)));
    let (pasted, roots) = editor_paste(
        &source,
        &clipboard,
        &crate::Point { x: 500.0, y: 500.0 },
        false,
    )
    .unwrap();
    let pasted_coil = pasted
        .equipment
        .iter()
        .find(|item| item.id == roots[0].id)
        .unwrap();
    assert!(pasted_coil
        .ports
        .iter()
        .any(|port| port.is_boundary == Some(true)));
    assert!(pasted
        .connections
        .iter()
        .all(|connection| connection.from.equipment != pasted_coil.id
            && connection.to.equipment != pasted_coil.id));
}

#[test]
fn exact_sensor_observation_alias_survives_same_project_but_blocks_cross_project_paste() {
    let source = branched();
    let clipboard = editor_copy(&source, &[target(EditorKind::Equipment, "sensor")]).unwrap();
    assert_eq!(clipboard.document.sensors.len(), 1);
    let (same_project, roots) = editor_paste(
        &source,
        &clipboard,
        &crate::Point { x: 700.0, y: 700.0 },
        false,
    )
    .unwrap();
    let pasted_sensor = same_project
        .sensors
        .iter()
        .find(|sensor| sensor.equipment == roots[0].id)
        .unwrap();
    assert_eq!(pasted_sensor.observes, "supply-temp");
    assert_eq!(
        pasted_sensor.observation_location.as_deref(),
        Some("fan:air-out")
    );

    let mut other_project = source.clone();
    other_project.project.id.push_str("-different");
    let error = editor_paste(
        &other_project,
        &clipboard,
        &crate::Point { x: 700.0, y: 700.0 },
        false,
    )
    .unwrap_err();
    assert!(error
        .iter()
        .any(|item| item.code == "EditorClipboardCrossProjectSensor"));
}

#[test]
fn internal_connection_owned_properties_and_property_relations_are_preserved() {
    let mut source = branched();
    let internal_connection = source
        .connections
        .iter()
        .find(|connection| connection.id == "c1")
        .unwrap()
        .clone();
    let mut connection_property = source.properties[0].clone();
    connection_property.id = "connection-owner-property".into();
    connection_property.owner = internal_connection.id.clone();
    source.properties.push(connection_property);
    let mut linked_property = source.properties[0].clone();
    linked_property.id = "linked-property".into();
    linked_property.owner = "ahu".into();
    linked_property.setpoint = Some("supply-temp-setpoint".into());
    source.properties.push(linked_property);
    let mut external_setpoint = source.properties[0].clone();
    external_setpoint.id = "external-only-setpoint".into();
    external_setpoint.owner = "vav".into();
    source.properties.push(external_setpoint);
    source
        .properties
        .iter_mut()
        .find(|property| property.id == "linked-property")
        .unwrap()
        .deadband = Some("external-only-setpoint".into());

    let clipboard = editor_copy(&source, &[target(EditorKind::Equipment, "ahu")]).unwrap();
    assert!(clipboard
        .document
        .properties
        .iter()
        .any(|p| p.id == "connection-owner-property"));
    assert_eq!(
        clipboard
            .document
            .properties
            .iter()
            .find(|p| p.id == "linked-property")
            .unwrap()
            .setpoint
            .as_deref(),
        Some("supply-temp-setpoint")
    );
    assert_eq!(
        clipboard
            .document
            .properties
            .iter()
            .find(|p| p.id == "linked-property")
            .unwrap()
            .deadband
            .as_deref(),
        Some("external-only-setpoint")
    );
    let (pasted, _) = editor_paste(
        &source,
        &clipboard,
        &crate::Point {
            x: 1100.0,
            y: 900.0,
        },
        false,
    )
    .unwrap();
    let connection_property = pasted
        .properties
        .iter()
        .find(|p| p.id == "connection-owner-property-copy")
        .unwrap();
    assert_ne!(connection_property.owner, "c1");
    let linked = pasted
        .properties
        .iter()
        .find(|p| p.id == "linked-property-copy")
        .unwrap();
    assert_eq!(
        linked.setpoint.as_deref(),
        Some("supply-temp-setpoint-copy")
    );
    assert_eq!(linked.deadband.as_deref(), Some("external-only-setpoint"));

    let mut other_project = source.clone();
    other_project.project.id.push_str("-different");
    let error = editor_paste(
        &other_project,
        &clipboard,
        &crate::Point {
            x: 1100.0,
            y: 900.0,
        },
        false,
    )
    .unwrap_err();
    assert!(error
        .iter()
        .any(|item| item.code == "EditorClipboardExternalReference"));
}

#[test]
fn full_control_closure_preserves_fanout_parameters_labels_and_repeat_paste_ids() {
    let mut source = sequence();
    source
        .equipment
        .iter_mut()
        .find(|item| item.id == "ahu")
        .unwrap()
        .name = "ahu".into();
    let clipboard = editor_copy(&source, &[target(EditorKind::Equipment, "ahu")]).unwrap();
    assert_eq!(
        clipboard.document.function_blocks.len(),
        source.function_blocks.len()
    );
    let outgoing = clipboard
        .document
        .function_wires
        .as_ref()
        .unwrap()
        .iter()
        .filter(|wire| wire.from.function_id == "half-deadband")
        .count();
    assert_eq!(outgoing, 2);
    let (first, first_roots) = editor_paste(
        &source,
        &clipboard,
        &crate::Point {
            x: 1300.0,
            y: 900.0,
        },
        false,
    )
    .unwrap();
    let copied_root = first
        .equipment
        .iter()
        .find(|item| item.id == first_roots[0].id)
        .unwrap();
    assert_eq!(copied_root.name, "ahu");
    let copied_pid = first
        .function_blocks
        .iter()
        .find(|block| block.id == "heating-pi-copy")
        .unwrap();
    assert_eq!(
        copied_pid.parameters,
        source
            .function_blocks
            .iter()
            .find(|block| block.id == "heating-pi")
            .unwrap()
            .parameters
    );
    let pasted_fanout = first
        .function_wires
        .as_ref()
        .unwrap()
        .iter()
        .filter(|wire| wire.from.function_id == "half-deadband-copy")
        .collect::<Vec<_>>();
    assert_eq!(pasted_fanout.len(), 2);
    assert!(pasted_fanout
        .iter()
        .all(|wire| wire.property == pasted_fanout[0].property));
    let (second, second_roots) = editor_paste(
        &first,
        &clipboard,
        &crate::Point {
            x: 1900.0,
            y: 900.0,
        },
        false,
    )
    .unwrap();
    assert_ne!(first_roots[0].id, second_roots[0].id);
    let wires = second.function_wires.as_ref().unwrap();
    assert!(wires.iter().any(|wire| wire.id == "upper-band-copy-2"));
    assert!(wires.iter().any(|wire| wire.id == "upper-band-copy"));
}
