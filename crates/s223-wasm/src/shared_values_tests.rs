//! One model Property supplies actual control parameters, analytics and water boundaries.
use super::*;
use serde_json::Value;
fn model() -> pid_model::ProjectDocument {
    pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap()
}
#[test]
fn shared_outdoor_fraction_and_changeover_values_reach_native_consumers_once() {
    let mut project = model();
    for (id, value) in [
        ("minimum-outdoor-design-value", "0.35"),
        ("economizer-changeover-design-value", "22"),
    ] {
        project
            .properties
            .iter_mut()
            .find(|p| p.id == id)
            .unwrap()
            .value = Some(value.into());
    }
    let graph = pid_model::compile(&project).unwrap();
    let control = s223_cdl::generate_graph(&graph).unwrap();
    let root = control
        .document
        .library
        .classes
        .get(&control.document.root.class)
        .unwrap();
    for (function, parameter, expected) in [
        ("minimum-outdoor", "k", 0.35),
        ("economizer-changeover", "t", 22.),
    ] {
        let child = root
            .body
            .as_ref()
            .unwrap()
            .instances
            .iter()
            .find(|child| child.name == s223_model::control_instance_name(function))
            .unwrap();
        let assignment = child
            .assignments
            .iter()
            .find(|a| a.name == parameter)
            .unwrap();
        assert_eq!(assignment.value, cdl_model::Value::Real(expected));
        assert!(!project
            .function_blocks
            .iter()
            .find(|f| f.id == function)
            .unwrap()
            .parameters
            .as_ref()
            .unwrap()
            .contains_key(parameter));
    }
    let output: Value = serde_json::from_str(&generate_artifacts(
        &serde_json::to_string(&project).unwrap(),
    ))
    .unwrap();
    let instances = output["fdd"]["aparInstances"].as_array().unwrap();
    assert!(!instances.is_empty());
    for instance in instances {
        assert_eq!(
            instance["modelValues"]["minimumOutdoorFraction"]["value"],
            0.35
        );
        assert_eq!(
            instance["modelValues"]["minimumDamperPosition"]["value"],
            0.35
        );
        assert_eq!(instance["modelValues"]["coolingChangeoverC"]["value"], 22.);
    }
}
#[test]
fn hot_water_model_value_controls_actual_pump_temperature_without_context_duplicate() {
    let mut project = model();
    let mut request: s223_plant_sim::SimulationRequest = serde_json::from_str(include_str!(
        "../../../examples/apar-instrumented-ahu-request.json"
    ))
    .unwrap();
    request.duration_seconds = 60.;
    assert!(!request
        .network
        .as_ref()
        .unwrap()
        .boundary_temperatures_c
        .contains_key("heating-pump"));
    let original = s223_plant_sim::simulate(&project, request.clone()).unwrap();
    project
        .properties
        .iter_mut()
        .find(|p| p.id == "heating-pump-supply-temperature")
        .unwrap()
        .value = Some("50".into());
    let changed = s223_plant_sim::simulate(&project, request).unwrap();
    assert_eq!(
        original.samples.last().unwrap().node_temperatures_c["water:heating-pump"],
        45.
    );
    assert_eq!(
        changed.samples.last().unwrap().node_temperatures_c["water:heating-pump"],
        50.
    );
    let output: Value = serde_json::from_str(&generate_artifacts(
        &serde_json::to_string(&project).unwrap(),
    ))
    .unwrap();
    let iri = pid_model::resource_iri(&project, "heating-pump-supply-temperature");
    let simulation = output["layers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["id"] == "simulation")
        .unwrap();
    assert!(simulation["consumed"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["iri"] == iri));
    let joined = output["lineage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["iri"] == iri)
        .unwrap();
    assert!(joined["uses"]
        .as_array()
        .unwrap()
        .iter()
        .any(|u| u["layer"] == "simulation"
            && u["target"] == pid_model::resource_iri(&project, "heating-pump")));
}
#[test]
fn duplicate_return_observations_are_reported_as_ambiguous_in_analytics() {
    let mut project = model();
    let mut observation = project
        .sensors
        .iter()
        .find(|s| s.property == "return-temperature")
        .unwrap()
        .clone();
    let mut equipment = project
        .equipment
        .iter()
        .find(|e| e.id == observation.equipment)
        .unwrap()
        .clone();
    equipment.id = "second-return-sensor".into();
    project.equipment.push(equipment.clone());
    let mut property = project
        .properties
        .iter()
        .find(|p| p.id == observation.property)
        .unwrap()
        .clone();
    property.id = "second-return-temperature".into();
    project.properties.push(property.clone());
    observation.id = "second-return-observation".into();
    observation.equipment = equipment.id;
    observation.observes = property.id.clone();
    observation.property = property.id;
    project.sensors.push(observation);
    let artifacts: Value = serde_json::from_str(&generate_artifacts(
        &serde_json::to_string(&project).unwrap(),
    ))
    .unwrap();
    let instances: Vec<s223_fdd::AparInstance> =
        serde_json::from_value(artifacts["fdd"]["aparInstances"].clone()).unwrap();
    assert!(!instances.is_empty());
    let evaluated = s223_fdd::evaluate_apar(&instances, &[], &s223_fdd::AparParameters::default());
    assert!(evaluated.results.iter().any(|result| result
        .prerequisite_reason
        .as_ref()
        .is_some_and(|reason| reason.contains("Return (ambiguous observations"))));
}
#[test]
fn removing_heating_valve_names_the_unmapped_boundary_instead_of_an_unimplemented_ahu() {
    use pid_model::editor::{EditorKind, EditorOperation, EditorRequest, EditorTarget};
    let deleted = pid_model::editor::apply_operation(&EditorRequest {
        document: model(),
        operation: EditorOperation::Delete {
            target: EditorTarget {
                kind: EditorKind::Equipment,
                id: "heating-valve".into(),
                owner: None,
            },
            cascade: true,
        },
    });
    assert!(deleted.applied, "{:?}", deleted.diagnostics);
    let mut request: s223_plant_sim::SimulationRequest = serde_json::from_str(include_str!(
        "../../../examples/apar-instrumented-ahu-request.json"
    ))
    .unwrap();
    request.duration_seconds = 60.;
    let diagnostics = s223_plant_sim::simulate(&deleted.document, request).unwrap_err();
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("unmapped physical boundary")),
        "{diagnostics:?}"
    );
    assert!(diagnostics.iter().all(|d| !d
        .message
        .contains("No thermal/actuation model is implemented for AHU")));
}
