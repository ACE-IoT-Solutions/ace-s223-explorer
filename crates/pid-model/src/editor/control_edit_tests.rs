use super::*;
use crate::{ControlEndpoint, FunctionBlock, Point, ProjectDocument};
use s223_model::ControlValue as V;
use std::collections::BTreeMap;

const CORE: &str = "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.";
fn block(id: &str, class: &str, parameters: &[(&str, V)]) -> FunctionBlock {
    FunctionBlock {
        id: id.into(),
        equipment: "ahu".into(),
        class_iri: format!("{CORE}{class}"),
        bindings: vec![],
        layout: None,
        parameters: (!parameters.is_empty()).then(|| {
            parameters
                .iter()
                .map(|(k, v)| (k.to_string(), v.clone()))
                .collect()
        }),
    }
}
fn doc(blocks: Vec<FunctionBlock>) -> ProjectDocument {
    let mut d = crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap();
    d.function_blocks = blocks;
    d.function_wires = None;
    d
}
fn ep(function: &str, port: &str) -> ControlEndpoint {
    ControlEndpoint {
        function_id: function.into(),
        port: port.into(),
    }
}
fn edit(d: &ProjectDocument, operation: EditorOperation) -> EditorChange {
    apply_operation(&EditorRequest {
        document: d.clone(),
        operation,
    })
}
fn wire(d: &ProjectDocument, from: ControlEndpoint, to: ControlEndpoint) -> ProjectDocument {
    let result = edit(
        d,
        EditorOperation::Wire {
            from,
            to,
            property: None,
        },
    );
    assert!(result.applied, "{:?}", result.diagnostics);
    result.document
}
fn unchanged(d: &ProjectDocument, result: &EditorChange) {
    assert!(!result.applied);
    assert_eq!(
        serde_json::to_value(d).unwrap(),
        serde_json::to_value(&result.document).unwrap()
    );
}

#[test]
fn wire_fanout_preserves_one_signal_and_replaces_only_its_destination() {
    let d = doc(vec![
        block("one", "Reals.Sources.Constant", &[]),
        block("two", "Reals.Sources.Constant", &[]),
        block("add", "Reals.Add", &[]),
    ]);
    let d = wire(&d, ep("one", "y"), ep("add", "u1"));
    let d = wire(&d, ep("one", "y"), ep("add", "u2"));
    let wires = d.function_wires.as_ref().unwrap();
    assert_eq!(
        crate::control_signal_iri(&d, &wires[0]),
        crate::control_signal_iri(&d, &wires[1])
    );
    let changed = wire(&d, ep("two", "y"), ep("add", "u2"));
    assert_eq!(changed.function_wires.as_ref().unwrap().len(), 2);
    assert!(changed
        .function_wires
        .as_ref()
        .unwrap()
        .iter()
        .any(|w| w.from.function_id == "one" && w.to.port == "u1"));
    assert_eq!(changed.properties, d.properties);
}

#[test]
fn whole_array_and_indexed_input_drivers_cannot_overlap_after_native_edits() {
    let d = doc(vec![
        block(
            "repeat",
            "Routing.RealScalarReplicator",
            &[("nout", V::Integer(3))],
        ),
        block("sum", "Reals.MultiSum", &[("nin", V::Integer(3))]),
        block("one", "Reals.Sources.Constant", &[]),
    ]);
    let d = wire(&d, ep("repeat", "y"), ep("sum", "u"));
    let d = wire(&d, ep("one", "y"), ep("sum", "u[2]"));
    assert_eq!(d.function_wires.as_ref().unwrap().len(), 1);
    assert_eq!(d.function_wires.as_ref().unwrap()[0].to.port, "u[2]");
    let d = wire(&d, ep("one", "y"), ep("sum", "u[1]"));
    let d = wire(&d, ep("one", "y"), ep("sum", "u[3]"));
    assert_eq!(d.function_wires.as_ref().unwrap().len(), 3);
    let normalized = wire(&d, ep("one", "y"), ep("sum", "u[ 02 ]"));
    assert_eq!(normalized.function_wires.as_ref().unwrap().len(), 3);
    assert!(normalized
        .function_wires
        .as_ref()
        .unwrap()
        .iter()
        .all(|w| !w.to.port.contains(' ')));
    let wrong = edit(
        &d,
        EditorOperation::Wire {
            from: ep("one", "y"),
            to: ep("sum", "u"),
            property: None,
        },
    );
    unchanged(&d, &wrong);
}

#[test]
fn incompatible_direction_type_shape_units_and_indices_leave_the_document_unchanged() {
    let mut legacy = block("legacy", "Reals.PID", &[]);
    legacy.class_iri = s223_model::SUPPLY_AIR_CONTROL.into();
    let d = doc(vec![
        block("boolean", "Logical.Sources.Constant", &[]),
        block("one", "Reals.Sources.Constant", &[]),
        block("add", "Reals.Add", &[]),
        block("sum", "Reals.MultiSum", &[("nin", V::Integer(2))]),
        legacy,
    ]);
    for (from, to) in [
        (ep("boolean", "y"), ep("add", "u1")),
        (ep("add", "u1"), ep("one", "y")),
        (ep("one", "y"), ep("sum", "u")),
        (ep("one", "y"), ep("sum", "u[3]")),
        (ep("legacy", "y"), ep("legacy", "u_m")),
    ] {
        unchanged(
            &d,
            &edit(
                &d,
                EditorOperation::Wire {
                    from,
                    to,
                    property: None,
                },
            ),
        );
    }
}

#[test]
fn explicit_fanout_property_survives_replacing_the_last_edge() {
    let d = doc(vec![
        block("one", "Reals.Sources.Constant", &[]),
        block("add", "Reals.Add", &[]),
    ]);
    let property = d
        .properties
        .iter()
        .find(|p| p.enumeration_kind.is_none())
        .unwrap()
        .id
        .clone();
    let result = edit(
        &d,
        EditorOperation::Wire {
            from: ep("one", "y"),
            to: ep("add", "u1"),
            property: Some(property.clone()),
        },
    );
    assert!(result.applied, "{:?}", result.diagnostics);
    let changed = wire(&result.document, ep("one", "y"), ep("add", "u1"));
    assert_eq!(
        changed.function_wires.as_ref().unwrap()[0]
            .property
            .as_deref(),
        Some(property.as_str())
    );
}

#[test]
fn property_binding_replaces_the_overlapping_wire_and_enforces_single_producer() {
    let d = doc(vec![
        block("one", "Reals.Sources.Constant", &[]),
        block("two", "Reals.Sources.Constant", &[]),
        block("add", "Reals.Add", &[]),
    ]);
    let d = wire(&d, ep("one", "y"), ep("add", "u1"));
    let property = d
        .properties
        .iter()
        .find(|p| p.enumeration_kind.is_none())
        .unwrap()
        .id
        .clone();
    let result = edit(
        &d,
        EditorOperation::Bind {
            endpoint: ep("add", "u1"),
            property: Some(property.clone()),
        },
    );
    assert!(result.applied, "{:?}", result.diagnostics);
    assert!(result.document.function_wires.as_ref().unwrap().is_empty());
    let result = edit(
        &result.document,
        EditorOperation::Bind {
            endpoint: ep("one", "y"),
            property: Some(property.clone()),
        },
    );
    assert!(result.applied);
    unchanged(
        &result.document,
        &edit(
            &result.document,
            EditorOperation::Bind {
                endpoint: ep("two", "y"),
                property: Some(property),
            },
        ),
    );
}

#[test]
fn parameter_overrides_are_typed_and_reset_without_materializing_defaults() {
    let d = doc(vec![block("one", "Reals.Sources.Constant", &[])]);
    let result = edit(
        &d,
        EditorOperation::Parameter {
            function_id: "one".into(),
            name: "k".into(),
            value: Some(V::Real(7.0)),
        },
    );
    assert!(result.applied, "{:?}", result.diagnostics);
    assert_eq!(
        result.document.function_blocks[0]
            .parameters
            .as_ref()
            .unwrap(),
        &BTreeMap::from([("k".into(), V::Real(7.0))])
    );
    let reset = edit(
        &result.document,
        EditorOperation::Parameter {
            function_id: "one".into(),
            name: "k".into(),
            value: None,
        },
    );
    assert!(reset.applied);
    assert!(reset.document.function_blocks[0].parameters.is_none());
    for value in [
        V::Boolean(true),
        V::Real(f64::NAN),
        V::Expression("ambient()".into()),
    ] {
        unchanged(
            &d,
            &edit(
                &d,
                EditorOperation::Parameter {
                    function_id: "one".into(),
                    name: "k".into(),
                    value: Some(value),
                },
            ),
        );
    }
}

#[test]
fn matrix_rank_element_type_and_enum_members_use_actual_published_declarations() {
    let d = doc(vec![
        block("gain", "Reals.MatrixGain", &[]),
        block("pid", "Reals.PID", &[]),
    ]);
    let matrix = V::Array(vec![
        V::Array(vec![V::Real(1.0), V::Real(2.0)]),
        V::Array(vec![V::Real(3.0), V::Real(4.0)]),
    ]);
    let result = edit(
        &d,
        EditorOperation::Parameter {
            function_id: "gain".into(),
            name: "K".into(),
            value: Some(matrix),
        },
    );
    assert!(result.applied, "{:?}", result.diagnostics);
    for value in [
        V::Array(vec![V::Boolean(true)]),
        V::Array(vec![V::Array(vec![V::Real(1.0)]), V::Array(vec![])]),
    ] {
        unchanged(
            &d,
            &edit(
                &d,
                EditorOperation::Parameter {
                    function_id: "gain".into(),
                    name: "K".into(),
                    value: Some(value),
                },
            ),
        );
    }
    unchanged(
        &d,
        &edit(
            &d,
            EditorOperation::Parameter {
                function_id: "pid".into(),
                name: "controllerType".into(),
                value: Some(V::Enumeration("Invented".into())),
            },
        ),
    );
}

#[test]
fn dimension_edit_cannot_silently_drop_an_existing_indexed_wire() {
    let d = doc(vec![
        block("one", "Reals.Sources.Constant", &[]),
        block("sum", "Reals.MultiSum", &[("nin", V::Integer(3))]),
    ]);
    let d = wire(&d, ep("one", "y"), ep("sum", "u[3]"));
    unchanged(
        &d,
        &edit(
            &d,
            EditorOperation::Parameter {
                function_id: "sum".into(),
                name: "nin".into(),
                value: Some(V::Integer(2)),
            },
        ),
    );
}

#[test]
fn deleting_a_signal_wire_never_deletes_a_same_named_physical_connection() {
    let d = doc(vec![
        block("one", "Reals.Sources.Constant", &[]),
        block("add", "Reals.Add", &[]),
    ]);
    let mut d = wire(&d, ep("one", "y"), ep("add", "u1"));
    let name = d.connections[0].id.clone();
    d.function_wires.as_mut().unwrap()[0].id = name.clone();
    let result = edit(
        &d,
        EditorOperation::Delete {
            target: EditorTarget {
                kind: EditorKind::ControlWire,
                id: name,
                owner: None,
            },
            cascade: false,
        },
    );
    assert!(result.applied);
    assert_eq!(result.document.connections, d.connections);
    assert!(result.document.function_wires.as_ref().unwrap().is_empty());
    let result = edit(
        &d,
        EditorOperation::Delete {
            target: EditorTarget {
                kind: EditorKind::Control,
                id: "one".into(),
                owner: None,
            },
            cascade: true,
        },
    );
    assert!(result.applied);
    assert_eq!(result.document.connections, d.connections);
    assert!(result.document.function_wires.as_ref().unwrap().is_empty());
}

#[test]
fn control_positions_and_camel_case_parameter_requests_are_native() {
    let d = doc(vec![block("one", "Reals.Sources.Constant", &[])]);
    let result = edit(
        &d,
        EditorOperation::MoveTo {
            id: "one".into(),
            point: Point {
                x: 113.25,
                y: 412.5,
            },
            snap: false,
        },
    );
    assert!(result.applied);
    assert_eq!(
        result.document.function_blocks[0].layout,
        Some(Point {
            x: 113.25,
            y: 412.5
        })
    );
    let operation:EditorOperation=serde_json::from_value(serde_json::json!({"op":"parameter","functionId":"one","name":"k","value":{"type":"real","value":2.0}})).unwrap();
    assert!(edit(&d, operation).applied);
    assert!(serde_json::from_value::<EditorOperation>(
        serde_json::json!({"op":"parameter","function_id":"one","name":"k","value":null})
    )
    .is_err());
}

#[test]
fn keyboard_preset_creation_uses_its_actual_frame_footprint() {
    let d = doc(vec![]);
    let before = state(&d, None);
    let result = edit(
        &d,
        EditorOperation::Preset {
            thermal_mode: None,
            class: "https://brickschema.org/schema/Brick#Boiler".into(),
            point: None,
        },
    );
    assert!(result.applied, "{:?}", result.diagnostics);
    let id = &result.created.as_ref().unwrap().id;
    let after = state(&result.document, None);
    let rect = &after
        .frames
        .iter()
        .find(|f| f.target.id == *id)
        .unwrap()
        .bounds;
    for other in before
        .frames
        .iter()
        .map(|f| &f.bounds)
        .chain(before.nodes.iter().filter(|n| !n.hidden).map(|n| &n.bounds))
    {
        assert!(
            rect.x + rect.width + 24.0 <= other.x
                || other.x + other.width + 24.0 <= rect.x
                || rect.y + rect.height + 24.0 <= other.y
                || other.y + other.height + 24.0 <= rect.y
        );
    }
}
