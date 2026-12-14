use super::*;
use crate::{ProjectDocument, Severity};

fn edit(doc: &ProjectDocument, operation: EditorOperation) -> EditorChange {
    apply_operation(&EditorRequest {
        document: doc.clone(),
        operation,
    })
}
fn record(name: &str, doc: &ProjectDocument) {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/a13-native-composites");
    std::fs::create_dir_all(&path).unwrap();
    std::fs::write(
        path.join(format!("{name}.json")),
        serde_json::to_vec_pretty(doc).unwrap(),
    )
    .unwrap();
    std::fs::write(
        path.join(format!("{name}.ttl")),
        crate::compile(doc).unwrap().to_turtle().unwrap(),
    )
    .unwrap();
}
fn create(template: &str, mode: Option<&str>) -> EditorOperation {
    EditorOperation::Create {
        kind: EditorKind::Equipment,
        options: CreateOptions {
            id: Some("assembly".into()),
            template: Some(template.into()),
            thermal_mode: mode.map(str::to_owned),
            ..Default::default()
        },
    }
}
#[test]
fn all_native_composite_modes_have_real_members_and_interfaces() {
    let empty = super::session::empty();
    for (name, template, mode, children, maps) in [
        ("vav", "vav-terminal", None, 1, 2),
        ("fan-powered", "fan-powered-terminal", None, 1, 2),
        ("fcu-cooling", "fan-coil-unit", Some("cooling"), 2, 4),
        ("fcu-heating", "fan-coil-unit", Some("heating"), 2, 4),
    ] {
        let result = edit(&empty, create(template, mode));
        assert!(result.applied, "{name}: {:?}", result.diagnostics);
        assert!(!result
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error));
        let members: Vec<_> = result
            .document
            .equipment
            .iter()
            .filter(|e| e.contained_in.as_deref() == Some("assembly"))
            .collect();
        assert_eq!(members.len(), children);
        assert_eq!(
            members
                .iter()
                .flat_map(|e| &e.ports)
                .filter(|p| p.maps_to.is_some())
                .count(),
            maps
        );
        assert!(members
            .iter()
            .flat_map(|e| &e.ports)
            .all(|p| p.is_boundary != Some(true) && p.is_optional != Some(true)));
        if mode.is_some() {
            assert_eq!(result.document.connections.len(), 1);
        }
        record(name, &result.document);
    }
}
#[test]
fn brick_presets_use_the_same_complete_native_compositions() {
    let empty = super::session::empty();
    for (name, class, mode) in [
        ("preset-vav", "VAV", None),
        ("preset-fcu-cooling", "Fan_Coil_Unit", Some("cooling")),
        ("preset-fcu-heating", "Fan_Coil_Unit", Some("heating")),
    ] {
        let op:EditorOperation=serde_json::from_value(serde_json::json!({"op":"preset","class":format!("https://brickschema.org/schema/Brick#{class}"),"point":null,"thermalMode":mode})).unwrap();
        let result = edit(&empty, op);
        assert!(result.applied, "{name}: {:?}", result.diagnostics);
        assert!(result
            .document
            .equipment
            .iter()
            .any(|e| e.contained_in.is_some()));
        record(name, &result.document);
    }
}
#[test]
fn invalid_contexts_leave_the_input_unchanged_and_global_ids_do_not_collide() {
    let empty = super::session::empty();
    for mode in [None, Some("both"), Some("humidification")] {
        let result = edit(&empty, create("fan-coil-unit", mode));
        assert!(!result.applied);
        assert_eq!(result.document, empty);
        assert!(result
            .diagnostics
            .iter()
            .any(|d| d.code == "MissingThermalMode"));
    }
    let mut doc = empty.clone();
    doc.project.id = "assembly-fan".into();
    let result = edit(&doc, create("fan-powered-terminal", None));
    assert!(result.applied);
    assert!(result
        .document
        .equipment
        .iter()
        .all(|e| e.id != doc.project.id));
    let failed = edit(
        &doc,
        EditorOperation::Actuator {
            target: "missing".into(),
            signal: "modulating".into(),
            point: None,
        },
    );
    assert!(!failed.applied);
    assert_eq!(failed.document, doc);
}
#[test]
fn contextual_actuators_have_an_explicit_new_command_without_rehoming() {
    let empty = super::session::empty();
    let valve = edit(&empty, create("control-valve", None)).document;
    for signal in ["modulating", "binary"] {
        let result = edit(
            &valve,
            EditorOperation::Actuator {
                target: "assembly".into(),
                signal: signal.into(),
                point: None,
            },
        );
        assert!(result.applied, "{:?}", result.diagnostics);
        let actuator = result
            .document
            .equipment
            .iter()
            .find(|e| e.template == "actuator")
            .unwrap();
        assert_eq!(actuator.actuates.as_deref(), Some("assembly"));
        let command = result
            .document
            .properties
            .iter()
            .find(|p| p.owner == actuator.id)
            .unwrap();
        assert_eq!(command.behavior.as_deref(), Some("actuatable"));
        assert_eq!(result.document.properties.len(), valve.properties.len() + 1);
        record(&format!("actuator-{signal}"), &result.document);
    }
    let bad = edit(
        &valve,
        EditorOperation::Actuator {
            target: "assembly".into(),
            signal: "temperature".into(),
            point: None,
        },
    );
    assert!(!bad.applied);
    assert_eq!(bad.document, valve);
    assert!(!edit(&empty, create("actuator", None)).applied);
    assert!(edit(&empty, create("zone-air-space", None)).applied);
    assert!(!edit(&empty, create("temperature-sensor", None)).applied);
}
#[test]
fn new_composite_placement_uses_its_whole_frame_and_legacy_groups_do_not_gain_children() {
    let doc = crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap();
    let before = state(&doc, None);
    let result = edit(&doc, create("fan-coil-unit", Some("cooling")));
    assert!(result.applied);
    let after = state(&result.document, None);
    let frame = &after
        .frames
        .iter()
        .find(|f| f.target.id == "assembly")
        .unwrap()
        .bounds;
    for old in &before.frames {
        assert!(
            frame.x + frame.width <= old.bounds.x
                || old.bounds.x + old.bounds.width <= frame.x
                || frame.y + frame.height <= old.bounds.y
                || old.bounds.y + old.bounds.height <= frame.y
        );
    }
    let mut legacy = edit(&super::session::empty(), create("damper", None)).document;
    legacy.brick_containers.push(crate::BrickContainer {
        id: "old-vav".into(),
        brick_class_iri: "https://brickschema.org/schema/Brick#VAV".into(),
        name: "Old VAV".into(),
        members: vec!["assembly".into()],
    });
    let migrated = crate::brick_authoring::materialize_legacy(&legacy).unwrap();
    assert_eq!(
        migrated.equipment.len(),
        2,
        "legacy migration must not add new physical devices"
    );
    assert_eq!(
        migrated
            .equipment
            .iter()
            .find(|e| e.id == "assembly")
            .unwrap()
            .contained_in
            .as_deref(),
        Some("old-vav")
    );
    let bad = edit(
        &super::session::empty(),
        create("vav-terminal", Some("heating")),
    );
    assert!(!bad.applied);
    assert!(bad
        .diagnostics
        .iter()
        .any(|d| d.code == "UnexpectedThermalMode"));
}
