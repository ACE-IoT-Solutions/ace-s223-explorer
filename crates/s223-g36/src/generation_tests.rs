use super::*;
use std::collections::BTreeMap;
fn example() -> pid_model::ProjectDocument {
    pid_model::parse(include_str!("../../../examples/guideline36-two-zone.json")).unwrap()
}
#[test]
fn topology_and_generated_requests_survive_arbitrary_display_labels() {
    let mut document = example();
    for equipment in &mut document.equipment {
        equipment.name = "Arbitrary display label".into();
    }
    let inspection = inspect_project(&document).unwrap();
    let ahu = inspection
        .configurations
        .iter()
        .find(|c| c.id.ends_with(":ahu"))
        .unwrap();
    assert_eq!(ahu.served_zones.len(), 2);
    for index in [1, 2] {
        let terminal = inspection
            .configurations
            .iter()
            .find(|c| c.id.ends_with(&format!(":vav-{index}")))
            .unwrap();
        assert_eq!(terminal.served_zones.len(), 1);
        assert!(terminal.served_zones[0]
            .zone_iri
            .ends_with(&format!(":zone-{index}")));
        let point = terminal
            .required_points
            .iter()
            .find(|p| p.port == "TZon")
            .unwrap();
        assert!(point
            .property_iri
            .as_ref()
            .unwrap()
            .ends_with(&format!(":zone-{index}-temperature")));
    }
    assert!(ahu
        .served_zones
        .iter()
        .all(|z| z.request_properties.len() == 2));
    assert!(ahu
        .required_points
        .iter()
        .filter(|p| !matches!(p.port.as_str(), "uZonTemResReq" | "uZonPreResReq"))
        .all(|p| p.missing_reason.is_none()));
}
#[test]
fn generated_parameters_reject_edits_until_explicit_detach() {
    let document = example();
    let source = &document.generated_controls.as_ref().unwrap()[0];
    let function = source
        .function_ids
        .iter()
        .find(|id| {
            document
                .function_blocks
                .iter()
                .any(|f| f.id == **id && f.parameters.as_ref().is_some_and(|p| !p.is_empty()))
        })
        .unwrap();
    let block = document
        .function_blocks
        .iter()
        .find(|f| f.id == *function)
        .unwrap();
    let (name, value) = block.parameters.as_ref().unwrap().iter().next().unwrap();
    let operation = pid_model::editor::EditorOperation::Parameter {
        function_id: function.clone(),
        name: name.clone(),
        value: Some(value.clone()),
    };
    let rejected = pid_model::editor::apply_operation(&pid_model::editor::EditorRequest {
        document: document.clone(),
        operation: operation.clone(),
    });
    assert!(!rejected.applied);
    assert_eq!(rejected.diagnostics[0].code, "GeneratedControlReadOnly");
    let detached = detach_owner_project(&document, &source.owner)
        .document
        .unwrap();
    assert!(!pid_model::generated_function_read_only(
        &detached, function
    ));
    let accepted = pid_model::editor::apply_operation(&pid_model::editor::EditorRequest {
        document: detached,
        operation,
    });
    assert!(accepted
        .diagnostics
        .iter()
        .all(|d| d.code != "GeneratedControlReadOnly"));
}
#[test]
fn designer_value_is_one_model_property_and_refresh_preserves_it() {
    let document = example();
    let owner = "urn:pid:guideline36-two-zone:entity:vav-1";
    let generated = generate_owner_project(
        &document,
        owner,
        &BTreeMap::from([("VMin_flow".into(), 0.17)]),
    );
    assert!(
        generated.diagnostics.is_empty(),
        "{:?}",
        generated.diagnostics
    );
    let document = generated.document.unwrap();
    let key = sequence_parameter_key("vav-reheat", "VMin_flow").unwrap();
    let binding = document
        .design_values
        .as_ref()
        .unwrap()
        .iter()
        .find(|b| {
            b.keys.contains(&key)
                && document
                    .properties
                    .iter()
                    .any(|p| p.id == b.property && p.owner == "vav-1")
        })
        .unwrap();
    let property = document
        .properties
        .iter()
        .find(|p| p.id == binding.property)
        .unwrap();
    assert_eq!(property.value.as_deref(), Some("0.17"));
    let refreshed = refresh_generated_controls(&document);
    assert!(
        refreshed.diagnostics.is_empty(),
        "{:?}",
        refreshed.diagnostics
    );
    assert_eq!(refreshed.document.unwrap(), document);
}
#[test]
fn removing_required_sensor_invalidates_and_removes_generated_control() {
    let mut document = example();
    document
        .sensors
        .retain(|s| s.observes != "vav-1-discharge-airflow");
    let refreshed = refresh_generated_controls(&document);
    assert!(
        refreshed
            .diagnostics
            .iter()
            .any(|d| d.code == "Guideline36MissingPoint"),
        "{:?}",
        refreshed.diagnostics
    );
    let document = refreshed.document.unwrap();
    assert!(document
        .generated_controls
        .iter()
        .flatten()
        .any(|s| s.owner.ends_with(":vav-1")
            && s.suspended == Some(true)
            && s.function_ids.is_empty()));
    assert!(document
        .function_blocks
        .iter()
        .any(|f| f.id == "system-occupancy-schedule"));
}
#[test]
fn named_graph_generation_metadata_recovers_without_source_project() {
    let document = example();
    let graph = pid_model::compile_layers(&document).unwrap();
    let projected = pid_model::project_graph(&graph, None).unwrap();
    assert_eq!(
        projected.document.generated_controls.as_ref().map(Vec::len),
        Some(3),
        "{:?}",
        projected.diagnostics
    );
    assert_eq!(
        projected.document.function_blocks.len(),
        document.function_blocks.len()
    );
}

#[test]
fn detached_request_with_removed_producer_is_missing_evidence_not_static_zero() {
    let original = example();
    let mut document = detach_owner_project(&original, "vav-1").document.unwrap();
    let source = document
        .generated_controls
        .as_ref()
        .unwrap()
        .iter()
        .find(|s| s.owner.ends_with(":vav-1"))
        .unwrap();
    let iri = &source.output_properties["vav-reheat.yZonPreResReq"];
    let property = document
        .properties
        .iter()
        .find(|p| pid_model::resource_iri(&document, &p.id) == *iri)
        .unwrap();
    let id = property.id.clone();
    assert!(
        property.value.is_none() && property.enumeration_value.is_none(),
        "Runtime output must not invent a fallback value"
    );
    let producer = document
        .function_blocks
        .iter()
        .find(|f| {
            f.bindings.iter().any(|b| {
                b.property == id
                    && s223_model::function_interface(&f.class_iri)
                        .is_some_and(|i| i.outputs.contains(&b.port))
            })
        })
        .unwrap()
        .id
        .clone();
    // Remove the actual Property producer binding after detachment, retaining the
    // source's unrelated internal wires so missing external evidence is isolated.
    document
        .function_blocks
        .iter_mut()
        .find(|f| f.id == producer)
        .unwrap()
        .bindings
        .retain(|binding| binding.property != id);
    let mut request: s223_plant_sim::SimulationRequest = serde_json::from_str(include_str!(
        "../../../examples/guideline36-two-zone-plant-request.json"
    ))
    .unwrap();
    request.duration_seconds = 15.0;
    request.timestep_seconds = 15.0;
    let errors = s223_plant_sim::simulate(&document, request).unwrap_err();
    assert!(
        errors.iter().any(|e| e.code == "MissingControlInput"
            && e.targets
                .iter()
                .any(|target| target == &id || target.ends_with(&format!(":{id}")))),
        "{errors:?}"
    );
}

#[test]
fn entity_binding_and_design_key_order_do_not_regenerate_source() {
    let initial = refresh_generated_controls(&example());
    assert!(initial.diagnostics.is_empty(), "{:?}", initial.diagnostics);
    let mut document = initial.document.unwrap();
    document.equipment.reverse();
    document.properties.reverse();
    document.sensors.reverse();
    document.function_blocks.reverse();
    if let Some(wires) = &mut document.function_wires {
        wires.reverse();
    }
    if let Some(bindings) = &mut document.design_values {
        bindings.reverse();
        for binding in bindings {
            binding.keys.reverse();
        }
    }
    for function in &mut document.function_blocks {
        function.bindings.reverse();
    }
    for equipment in &mut document.equipment {
        equipment.ports.reverse();
        equipment.layout.x += 32.;
    }
    let result = refresh_generated_controls(&document);
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    assert!(result.sequence_ids.is_empty());
    assert_eq!(result.document.unwrap(), document);
}
