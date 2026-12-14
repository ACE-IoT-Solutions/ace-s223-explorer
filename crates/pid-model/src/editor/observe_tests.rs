use super::*;
fn reference() -> crate::ProjectDocument {
    crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap()
}
fn recipe() -> ObservationRecipe {
    ObservationRecipe {
        location: "urn:pid:reference-vav:port:chwp:water-out".into(),
        property: None,
        sensor_template: "temperature-sensor".into(),
        quantity_kind: "http://qudt.org/vocab/quantitykind/Temperature".into(),
        unit: "http://qudt.org/vocab/unit/DEG_C".into(),
        enumeration_kind: None,
        name: "Pump leaving water temperature".into(),
    }
}
#[test]
fn one_observation_command_creates_property_sensor_and_exact_cp_location() {
    let doc = reference();
    let pump = doc.equipment.iter().find(|e| e.template == "pump").unwrap();
    let port = pump.ports.iter().find(|p| p.role == "outlet").unwrap();
    let location = format!("{}:{}", pump.id, port.id);
    let mut recipe = recipe();
    recipe.location = crate::resource_iri(&doc, &location);
    let result = apply_operation(&EditorRequest {
        document: doc.clone(),
        operation: EditorOperation::Observe { recipe },
    });
    assert!(result.applied, "{:?}", result.diagnostics);
    assert_eq!(result.document.sensors.len(), doc.sensors.len() + 1);
    let observed = result.document.sensors.last().unwrap();
    let property = result
        .document
        .properties
        .iter()
        .find(|p| p.id == observed.observes)
        .unwrap();
    assert_eq!(property.owner, location);
    assert_eq!(
        observed.observation_location.as_deref(),
        Some(location.as_str())
    );
    let graph = crate::compile(&result.document).unwrap();
    let turtle = graph.to_turtle().unwrap();
    assert!(turtle.contains(&crate::resource_iri(&doc, &location)));
    assert!(!result
        .diagnostics
        .iter()
        .any(|d| d.code == "MissingObservationLocation"));
}
#[test]
fn incompatible_observation_recipe_is_atomic() {
    let doc = reference();
    let mut recipe = recipe();
    recipe.location = "fan:air-out".into();
    recipe.quantity_kind = "http://qudt.org/vocab/quantitykind/Pressure".into();
    let result = apply_operation(&EditorRequest {
        document: doc.clone(),
        operation: EditorOperation::Observe { recipe },
    });
    assert!(!result.applied);
    assert_eq!(result.document, doc);
}
#[test]
fn sensor_choices_do_not_duplicate_actual_classes() {
    let choices = sensor_recipes(&reference());
    let labels: std::collections::BTreeSet<_> = choices.iter().map(|c| &c.label).collect();
    assert_eq!(choices.len(), labels.len());
}

#[test]
fn repairing_missing_sensor_keeps_existing_property_identity_and_setpoint() {
    let mut doc = reference();
    let descriptor = doc
        .sensors
        .iter()
        .find(|sensor| sensor.observes == "supply-temp")
        .unwrap()
        .clone();
    doc.sensors.retain(|s| s.id != descriptor.id);
    doc.equipment.retain(|e| e.id != descriptor.equipment);
    doc.properties.retain(|p| p.owner != descriptor.equipment);
    let original = doc
        .properties
        .iter()
        .find(|p| p.id == descriptor.observes)
        .unwrap()
        .clone();
    let mut recipe = recipe();
    recipe.location = descriptor.observation_location.unwrap();
    recipe.property = Some(crate::resource_iri(&doc, &original.id));
    let result = apply_operation(&EditorRequest {
        document: doc.clone(),
        operation: EditorOperation::Observe { recipe },
    });
    assert!(result.applied, "{:?}", result.diagnostics);
    assert!(result
        .document
        .sensors
        .iter()
        .any(|s| s.observes == original.id));
    assert_eq!(
        result
            .document
            .properties
            .iter()
            .find(|p| p.id == original.id),
        Some(&original)
    );
}
