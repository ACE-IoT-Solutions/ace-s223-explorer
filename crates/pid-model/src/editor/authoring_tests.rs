use super::*;
use crate::ProjectDocument;
use serde_json::json;
fn reference() -> ProjectDocument {
    crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap()
}
fn apply(doc: &ProjectDocument, operation: EditorOperation) -> EditorChange {
    apply_operation(&EditorRequest {
        document: doc.clone(),
        operation,
    })
}
fn create(template: &str) -> EditorOperation {
    EditorOperation::Create {
        kind: EditorKind::Equipment,
        options: CreateOptions {
            template: Some(template.into()),
            ..Default::default()
        },
    }
}
#[test]
fn contextual_sensor_requires_authored_source_and_exact_location_atomically() {
    let mut doc = reference();
    let duplicate = apply(
        &doc,
        EditorOperation::Create {
            kind: EditorKind::Sensor,
            options: CreateOptions {
                template: Some("temperature-sensor".into()),
                observes: Some("supply-temp".into()),
                location: Some("ahu:supply-air-out".into()),
                ..Default::default()
            },
        },
    );
    assert!(!duplicate.applied);
    assert_eq!(duplicate.document, doc);
    assert!(duplicate
        .diagnostics
        .iter()
        .any(|d| d.code == "EditorDuplicateObservation"));
    let mut measurement = doc
        .properties
        .iter()
        .find(|p| p.id == "supply-temp")
        .unwrap()
        .clone();
    measurement.id = "commissioning-temp".into();
    measurement.name = "Distinct commissioning measurement".into();
    doc.properties.push(measurement);
    let choices = sensor_recipes(&doc);
    let temperatures = choices
        .iter()
        .find(|r| r.template == "temperature-sensor")
        .unwrap();
    assert!(!temperatures
        .properties
        .iter()
        .any(|p| p.value == "supply-temp"));
    assert!(temperatures
        .properties
        .iter()
        .any(|p| p.value == "commissioning-temp"));
    let missing = apply(
        &doc,
        EditorOperation::Create {
            kind: EditorKind::Sensor,
            options: CreateOptions {
                template: Some("temperature-sensor".into()),
                observes: Some("commissioning-temp".into()),
                ..Default::default()
            },
        },
    );
    assert!(!missing.applied);
    assert_eq!(missing.document, doc);
    let observed = apply(
        &doc,
        EditorOperation::Create {
            kind: EditorKind::Sensor,
            options: CreateOptions {
                template: Some("temperature-sensor".into()),
                observes: Some("commissioning-temp".into()),
                location: Some("ahu:supply-air-out".into()),
                ..Default::default()
            },
        },
    );
    assert!(observed.applied, "{:?}", observed.diagnostics);
    assert_eq!(observed.document.equipment.len(), doc.equipment.len() + 1);
    let target = observed.created.unwrap();
    let sensor = observed
        .document
        .sensors
        .iter()
        .find(|sensor| sensor.id == target.id)
        .unwrap();
    assert_eq!(sensor.observes, "commissioning-temp");
    assert_eq!(
        sensor.observation_location.as_deref(),
        Some("ahu:supply-air-out")
    );
    let state = state(&observed.document, None);
    let leader = state
        .leaders
        .iter()
        .find(|leader| leader.sensor == sensor.id && leader.kind == "observation")
        .unwrap();
    let anchor = state
        .frames
        .iter()
        .find(|frame| frame.target.id == "ahu")
        .unwrap()
        .boundaries
        .iter()
        .find(|anchor| anchor.endpoint.port == "supply-air-out")
        .unwrap();
    assert_eq!(leader.points.last(), Some(&anchor.point));
    assert!(leader.points.len() >= 2);
}
#[test]
fn native_fragment_creation_and_connection_clear_only_incompatible_boundary_flags() {
    let empty = apply(&reference(), EditorOperation::New).document;
    let fan = apply(&empty, create("fan"));
    assert!(fan.applied, "{:?}", fan.diagnostics);
    let fan_id = fan.created.unwrap().id;
    assert!(fan.document.equipment[0]
        .ports
        .iter()
        .all(|port| port.is_boundary.is_none() && port.is_optional.is_none()));
    let mut damper = apply(&fan.document, create("damper"));
    assert!(damper.applied, "{:?}", damper.diagnostics);
    let damper_id = damper.created.unwrap().id;
    // The author explicitly chooses the fragment boundary after placement.
    for node in &mut damper.document.equipment {
        for port in &mut node.ports {
            port.is_boundary = Some(true);
        }
    }
    let linked = apply(
        &damper.document,
        EditorOperation::Create {
            kind: EditorKind::Connection,
            options: CreateOptions {
                from: Some(crate::Endpoint {
                    equipment: fan_id.clone(),
                    port: "air-out".into(),
                }),
                to: Some(crate::Endpoint {
                    equipment: damper_id.clone(),
                    port: "air-in".into(),
                }),
                ..Default::default()
            },
        },
    );
    assert!(linked.applied, "{:?}", linked.diagnostics);
    for (node_id, cleared, retained) in [
        (&fan_id, "air-out", "air-in"),
        (&damper_id, "air-in", "air-out"),
    ] {
        let node = linked
            .document
            .equipment
            .iter()
            .find(|node| &node.id == node_id)
            .unwrap();
        assert!(node
            .ports
            .iter()
            .find(|port| port.id == cleared)
            .unwrap()
            .is_boundary
            .is_none());
        assert_eq!(
            node.ports
                .iter()
                .find(|port| port.id == retained)
                .unwrap()
                .is_boundary,
            Some(true)
        );
    }
}
#[test]
fn availability_rejection_is_the_actual_palette_recipe_contract() {
    let doc = reference();
    let catalog = super::catalog().unwrap().equipment;
    let unavailable = catalog
        .iter()
        .find(|template| !template.authoring_available)
        .unwrap();
    let rejected = apply(&doc, create(&unavailable.id));
    assert!(!rejected.applied);
    assert_eq!(rejected.document, doc);
    assert_eq!(rejected.diagnostics[0].code, "EditorUnavailableTemplate");
}
#[test]
fn registry_blocks_do_not_fabricate_quantitative_properties_for_boolean_connectors() {
    let doc = reference();
    let catalog = s223_model::control_catalog();
    let spec = catalog
        .iter()
        .find(|control| {
            control.executable && control.ports.iter().any(|port| port.data_type == "boolean")
        })
        .unwrap();
    let block = apply(
        &doc,
        EditorOperation::Create {
            kind: EditorKind::Control,
            options: CreateOptions {
                implementation: Some(spec.class_iri.clone()),
                owner: Some("ahu".into()),
                ..Default::default()
            },
        },
    );
    assert!(block.applied, "{:?}", block.diagnostics);
    assert_eq!(block.document.properties, doc.properties);
    assert!(block
        .document
        .function_blocks
        .last()
        .unwrap()
        .bindings
        .is_empty());
}
#[test]
fn native_optional_and_equipment_roles_fields_are_explicit() {
    let doc = reference();
    let target = EditorTarget {
        kind: EditorKind::Port,
        id: "supply-air-out".into(),
        owner: Some("ahu".into()),
    };
    let changed = apply(
        &doc,
        EditorOperation::Set {
            target,
            field: EditorField::Optional,
            value: json!(true),
        },
    );
    assert!(changed.applied);
    assert_eq!(
        changed
            .document
            .equipment
            .iter()
            .find(|node| node.id == "ahu")
            .unwrap()
            .ports
            .iter()
            .find(|port| port.id == "supply-air-out")
            .unwrap()
            .is_optional,
        Some(true)
    );
}

#[test]
fn property_unit_edits_preserve_absolute_and_difference_values() {
    let mut doc = reference();
    let property = doc
        .properties
        .iter_mut()
        .find(|property| property.id == "supply-temp-setpoint")
        .unwrap();
    property.value = Some("20".into());
    let target = EditorTarget {
        kind: EditorKind::Property,
        id: "supply-temp-setpoint".into(),
        owner: None,
    };
    let converted = apply(
        &doc,
        EditorOperation::Set {
            target: target.clone(),
            field: EditorField::Unit,
            value: json!("http://qudt.org/vocab/unit/K"),
        },
    );
    assert!(converted.applied, "{:?}", converted.diagnostics);
    let p = converted
        .document
        .properties
        .iter()
        .find(|p| p.id == target.id)
        .unwrap();
    assert!((p.value.as_deref().unwrap().parse::<f64>().unwrap() - 293.15).abs() < 1e-9);
    let p = doc
        .properties
        .iter_mut()
        .find(|p| p.id == target.id)
        .unwrap();
    p.quantity_kind = "http://qudt.org/vocab/quantitykind/TemperatureDifference".into();
    p.value = Some("0.5".into());
    let difference = apply(
        &doc,
        EditorOperation::Set {
            target: target.clone(),
            field: EditorField::Unit,
            value: json!("http://qudt.org/vocab/unit/K"),
        },
    );
    assert!(difference.applied, "{:?}", difference.diagnostics);
    let p = difference
        .document
        .properties
        .iter()
        .find(|p| p.id == target.id)
        .unwrap();
    assert_eq!(p.value.as_deref(), Some("0.5"));
}
#[test]
fn explicitly_linked_legacy_deadband_uses_interval_conversion() {
    let mut doc = reference();
    let mut deadband = doc
        .properties
        .iter()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap()
        .clone();
    deadband.id = "legacy-deadband".into();
    deadband.value = Some("0.5".into());
    doc.properties.push(deadband);
    doc.properties
        .iter_mut()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap()
        .deadband = Some("legacy-deadband".into());
    let changed = apply(
        &doc,
        EditorOperation::Set {
            target: EditorTarget {
                kind: EditorKind::Property,
                id: "legacy-deadband".into(),
                owner: None,
            },
            field: EditorField::Unit,
            value: json!("http://qudt.org/vocab/unit/K"),
        },
    );
    assert!(changed.applied, "{:?}", changed.diagnostics);
    assert_eq!(
        changed
            .document
            .properties
            .iter()
            .find(|p| p.id == "legacy-deadband")
            .unwrap()
            .value
            .as_deref(),
        Some("0.5")
    );
}

#[test]
fn contextual_motion_sensor_rejects_quantitative_temperature_before_creating_equipment() {
    let mut doc = reference();
    let mut p = doc
        .properties
        .iter()
        .find(|p| p.id == "supply-temp")
        .unwrap()
        .clone();
    p.id = "unclaimed-temperature".into();
    doc.properties.push(p);
    let template = s223_model::equipment_catalog()
        .into_iter()
        .find(|t| t.s223_class == "OccupantMotionSensor")
        .unwrap();
    let recipes = sensor_recipes(&doc);
    let recipe = recipes.iter().find(|r| r.template == template.id).unwrap();
    assert!(!recipe
        .properties
        .iter()
        .any(|p| p.value == "unclaimed-temperature"));
    let change = apply(
        &doc,
        EditorOperation::Create {
            kind: EditorKind::Sensor,
            options: CreateOptions {
                template: Some(template.id),
                observes: Some("unclaimed-temperature".into()),
                location: Some("ahu:supply-air-out".into()),
                ..Default::default()
            },
        },
    );
    assert!(!change.applied);
    assert_eq!(change.document, doc);
    assert!(change
        .diagnostics
        .iter()
        .any(|d| d.code == "EditorIncompatibleObservation"));
}

#[test]
fn physical_space_and_direct_domain_creation_supply_explicit_zone_context() {
    let empty = apply(&reference(), EditorOperation::New).document;
    let domain_creation = apply(&empty, create("zone-air-space"));
    assert!(domain_creation.applied, "{:?}", domain_creation.diagnostics);
    assert!(domain_creation.document.equipment[0].ports.is_empty());
    assert_eq!(
        domain_creation.document.semantic_zones.as_ref().unwrap()[0].domain_spaces,
        vec![domain_creation.document.equipment[0].id.clone()]
    );
    assert_eq!(
        domain_creation.document.zones[0].air_space.as_deref(),
        Some(domain_creation.document.equipment[0].id.as_str())
    );
    let change = apply(
        &empty,
        EditorOperation::Create {
            kind: EditorKind::Space,
            options: CreateOptions::default(),
        },
    );
    assert!(change.applied, "{:?}", change.diagnostics);
    assert_eq!(change.document.zones.len(), 1);
    assert_eq!(change.document.equipment.len(), 1);
    let domain = &change.document.equipment[0];
    assert_eq!(
        change.document.zones[0].air_space.as_deref(),
        Some(domain.id.as_str())
    );
    assert_eq!(domain.template, "zone-air-space");
    assert!(domain
        .ports
        .iter()
        .all(|p| p.is_boundary.is_none() && p.is_optional.is_none()));
    assert!(change.document.systems.as_ref().is_none_or(Vec::is_empty));
    // A PhysicalSpace context must not unlock unavailable bare Sensor recipes.
    let sensor = s223_model::equipment_catalog()
        .into_iter()
        .find(|t| t.sensor)
        .unwrap();
    assert!(!apply(&change.document, create(&sensor.id)).applied);
}
