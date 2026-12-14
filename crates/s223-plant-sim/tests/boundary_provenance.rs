//! Physical lineage follows the very same selected Property as the boundary temperature.
use s223_plant_sim::{simulate, simulation_inputs, SimulationRequest};
fn project() -> pid_model::ProjectDocument {
    pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap()
}
#[test]
fn selected_model_temperature_is_reported_and_drives_the_pump_boundary() {
    let mut model = project();
    let mut request: SimulationRequest = serde_json::from_str(include_str!(
        "../../../examples/apar-instrumented-ahu-request.json"
    ))
    .unwrap();
    request.duration_seconds = 60.;
    // Model boundary takes precedence over educational request context.
    request
        .network
        .as_mut()
        .unwrap()
        .boundary_temperatures_c
        .insert("heating-pump".into(), 12.);
    for temperature in [45., 50.] {
        model
            .properties
            .iter_mut()
            .find(|p| p.id == "heating-pump-supply-temperature")
            .unwrap()
            .value = Some(temperature.to_string());
        let inputs = simulation_inputs(&model).unwrap();
        assert!(inputs.supported, "{:?}", inputs.diagnostics);
        assert_eq!(inputs.model_properties.len(), 1);
        assert_eq!(
            inputs.model_properties["heating-pump-supply-temperature"],
            "heating-pump"
        );
        let result = simulate(&model, request.clone()).unwrap();
        assert_eq!(
            result.samples.last().unwrap().node_temperatures_c["water:heating-pump"],
            temperature
        );
    }
}
#[test]
fn unconnected_and_unused_valued_properties_are_not_physical_consumption() {
    let mut model = project();
    let selected = model
        .properties
        .iter()
        .find(|p| p.id == "heating-pump-supply-temperature")
        .unwrap()
        .clone();
    let mut orphan = model
        .equipment
        .iter()
        .find(|e| e.id == "heating-pump")
        .unwrap()
        .clone();
    orphan.id = "unconnected-pump".into();
    orphan.contained_in = None;
    model.equipment.push(orphan);
    for (id, owner) in [
        ("unconnected-pump-temperature", "unconnected-pump"),
        ("unused-air-fan-temperature", "fan"),
        ("unused-coil-temperature", "coil"),
        ("unused-second-pump-temperature", "heating-pump"),
    ] {
        let mut property = selected.clone();
        property.id = id.into();
        property.owner = owner.into();
        property.value = Some("99".into());
        model.properties.push(property);
    }
    let inputs = simulation_inputs(&model).unwrap();
    assert!(inputs.supported, "{:?}", inputs.diagnostics);
    assert_eq!(
        inputs.model_properties,
        std::collections::BTreeMap::from([(selected.id, "heating-pump".into())])
    );
    // Reordering changes the chosen numeric boundary and provenance together.
    let other = model
        .properties
        .iter()
        .position(|p| p.id == "unused-second-pump-temperature")
        .unwrap();
    let selected_index = model
        .properties
        .iter()
        .position(|p| p.id == "heating-pump-supply-temperature")
        .unwrap();
    model.properties.swap(other, selected_index);
    let inputs = simulation_inputs(&model).unwrap();
    assert!(inputs.supported, "{:?}", inputs.diagnostics);
    assert_eq!(
        inputs.model_properties,
        std::collections::BTreeMap::from([(
            "unused-second-pump-temperature".into(),
            "heating-pump".into()
        )])
    );
}
