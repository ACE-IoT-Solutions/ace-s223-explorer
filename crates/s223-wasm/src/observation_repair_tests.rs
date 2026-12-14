//! A missing authored measurement has the same atomic repair as source-generated requirements.
use super::*;
use pid_model::editor::{
    apply_operation, EditorKind, EditorOperation, EditorRequest, EditorTarget, ObservationRecipe,
};
use serde_json::Value;
#[test]
fn authored_sensor_deletion_offers_typed_atomic_repair_of_existing_property_and_cp() {
    let doc =
        pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap();
    let descriptor = doc
        .sensors
        .iter()
        .find(|sensor| sensor.observes == "supply-temp")
        .unwrap();
    let sensor = descriptor.equipment.clone();
    let property = doc
        .properties
        .iter()
        .find(|p| p.id == descriptor.observes)
        .unwrap()
        .clone();
    let expected_location = descriptor.observation_location.clone().unwrap();
    let expected_iri = pid_model::resource_iri(&doc, &property.id);
    let deletion = apply_operation(&EditorRequest {
        document: doc.clone(),
        operation: EditorOperation::Delete {
            target: EditorTarget {
                kind: EditorKind::Equipment,
                id: sensor,
                owner: None,
            },
            cascade: true,
        },
    });
    assert!(deletion.applied, "{:?}", deletion.diagnostics);
    let output: Value = serde_json::from_str(&generate_artifacts(
        &serde_json::to_string(&deletion.document).unwrap(),
    ))
    .unwrap();
    let control = output["layers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|layer| layer["id"] == "control")
        .unwrap();
    let missing = control["coverage"]["missing"]
        .as_array()
        .unwrap()
        .iter()
        .find(|missing| missing["iri"] == expected_iri)
        .unwrap();
    let recipe: ObservationRecipe =
        serde_json::from_value(missing["observationRecipe"].clone()).unwrap();
    assert_eq!(recipe.property.as_deref(), Some(expected_iri.as_str()));
    assert_eq!(
        recipe.location,
        pid_model::resource_iri(&doc, &expected_location)
    );
    assert_eq!(recipe.sensor_template, "temperature-sensor");
    assert_eq!(recipe.quantity_kind, property.quantity_kind);
    assert_eq!(recipe.unit, property.unit);
    let repaired = apply_operation(&EditorRequest {
        document: deletion.document.clone(),
        operation: EditorOperation::Observe { recipe },
    });
    assert!(repaired.applied, "{:?}", repaired.diagnostics);
    assert_eq!(
        repaired.document.properties.len(),
        deletion.document.properties.len() + 1 // The new Sensor owns one reading alias.
    );
    assert_eq!(
        repaired.document.sensors.len(),
        deletion.document.sensors.len() + 1
    );
    assert_eq!(
        repaired
            .document
            .properties
            .iter()
            .find(|p| p.id == property.id),
        Some(&property)
    );
    let observation = repaired
        .document
        .sensors
        .iter()
        .find(|sensor| sensor.observes == property.id)
        .unwrap();
    assert_eq!(
        observation.observation_location.as_deref(),
        Some(expected_location.as_str())
    );
    let reading = repaired
        .document
        .properties
        .iter()
        .find(|p| p.id == observation.property)
        .unwrap();
    assert_eq!(reading.owner, observation.equipment);
    assert_ne!(reading.id, property.id);
    let graph = pid_model::compile(&repaired.document).unwrap();
    assert!(matches!(
        graph.query(&format!(
            "ASK {{ <{}> <{}hasInternalReference> <{}> }}",
            pid_model::resource_iri(&doc, &reading.id),
            s223_rdf::S223_NS,
            expected_iri
        )),
        Ok(s223_rdf::QueryResults::Boolean(true))
    ));

    let recovered: Value = serde_json::from_str(&generate_artifacts(
        &serde_json::to_string(&repaired.document).unwrap(),
    ))
    .unwrap();
    let control = recovered["layers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|layer| layer["id"] == "control")
        .unwrap();
    assert!(
        !control["coverage"]["missing"]
            .as_array()
            .unwrap()
            .iter()
            .any(|missing| missing["iri"] == expected_iri),
        "{control}"
    );
}
#[test]
fn recipes_use_property_facts_and_do_not_duplicate_an_existing_observation() {
    let doc =
        pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap();
    let graph = pid_model::compile(&doc).unwrap();
    let projection = pid_model::project_graph(&graph, None).unwrap();
    let mut layer = layer_manifest::layer("control", "Control");
    layer_manifest::missing(
        &mut layer,
        &pid_model::resource_iri(&doc, "supply-temp"),
        "Arbitrary diagnostic wording",
    );
    layer_observation::apply(&projection, &mut layer);
    assert!(layer.coverage.missing[0].observation_recipe.is_none());
}

#[test]
fn missing_commands_desired_values_and_computed_signals_do_not_offer_sensor_repairs() {
    let mut doc =
        pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap();
    let mut ids = vec![
        "cooling-valve-command",
        "supply-temp-setpoint",
        "sat-deadband",
        "cooling-setpoint",
    ];
    if let Some(value) = doc.design_values.iter().flatten().next() {
        ids.push(&value.property);
    }
    let ids: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
    let design_ids: Vec<_> = doc
        .design_values
        .iter()
        .flatten()
        .map(|binding| binding.property.clone())
        .collect();
    for property in &mut doc.properties {
        if ids.contains(&property.id) && !design_ids.contains(&property.id) {
            property.value = None;
            property.enumeration_value = None;
        }
    }
    let graph = pid_model::compile(&doc).unwrap();
    // Imported RDF can lack a design value even though strict project authoring
    // rejects that incomplete context. Keep the association, remove only its value.
    for quad in graph.store().iter().filter_map(Result::ok) {
        if quad.predicate.as_str() == format!("{}hasValue", s223_rdf::S223_NS)
            && design_ids.iter().any(|id| {
                quad.subject.to_string() == format!("<{}>", pid_model::resource_iri(&doc, id))
            })
        {
            graph.store().remove(&quad).unwrap();
        }
    }
    let projection = pid_model::project_graph(&graph, None).unwrap();
    let mut layer = layer_manifest::layer("control", "Control");
    for id in ids {
        layer_manifest::missing(
            &mut layer,
            &pid_model::resource_iri(&doc, &id),
            "A named prerequisite is missing",
        );
    }
    layer_observation::apply(&projection, &mut layer);
    assert!(
        layer
            .coverage
            .missing
            .iter()
            .all(|item| item.observation_recipe.is_none()),
        "{:?}",
        layer.coverage.missing
    );
}
