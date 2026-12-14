use s223_plant_sim::{simulate, simulate_graph, PhysicalFaults, SimulationRequest};
use std::collections::BTreeMap;
fn fixture() -> (pid_model::ProjectDocument, SimulationRequest) {
    let mut doc = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let mut reading = doc
        .properties
        .iter()
        .find(|p| p.id == "supply-temp")
        .unwrap()
        .clone();
    reading.id = "sat-reading".into();
    reading.owner = "sensor".into();
    reading.unit = "http://qudt.org/vocab/unit/K".into();
    reading.behavior = None;
    reading.value = None;
    reading.setpoint = None;
    reading.deadband = None;
    doc.properties.push(reading);
    doc.sensors[0].property = "sat-reading".into();
    let mut request: SimulationRequest =
        serde_json::from_str(include_str!("../../../examples/simulation-request.json")).unwrap();
    request.duration_seconds = 120.;
    (doc, request)
}
#[test]
fn real_observed_property_and_standard_reading_alias_survive_app_graph_deletion() {
    let (doc, request) = fixture();
    let named = simulate(&doc, request.clone()).unwrap();
    let asserted = pid_model::compile(&doc).unwrap();
    let pure = s223_rdf::Graph::new().unwrap();
    pure.load_turtle(&asserted.to_turtle().unwrap()).unwrap();
    let projection = pid_model::project_graph(&pure, None).unwrap();
    assert_eq!(projection.document.sensors[0].property, "sat-reading");
    let bare = simulate_graph(&pure, request).unwrap();
    let mut expected_source = named.clone();
    expected_source.restore_source_ids(&projection);
    assert_eq!(expected_source, bare);
    for sample in &named.samples {
        assert!(
            (sample.property_values["sat-reading"]
                - sample.property_values["supply-temp"]
                - 273.15)
                .abs()
                < 1e-10
        );
        assert!((sample.property_values["supply-temp"] - sample.supply_air_c).abs() < 1e-10);
    }
}
#[test]
fn calibration_applies_to_the_actual_sensor_across_both_property_ids_and_units() {
    let (doc, mut request) = fixture();
    let mut results = vec![];
    for property in ["supply-temp", "sat-reading"] {
        request.network.get_or_insert_with(Default::default).faults = Some(PhysicalFaults {
            temperature_sensor_bias_c: BTreeMap::from([(property.into(), 3.)]),
            ..Default::default()
        });
        results.push(simulate(&doc, request.clone()).unwrap());
    }
    assert_eq!(results[0], results[1]);
    for sample in &results[0].samples {
        assert!((sample.property_values["supply-temp"] - sample.supply_air_c - 3.).abs() < 1e-10);
        assert!(
            (sample.property_values["sat-reading"]
                - sample.property_values["supply-temp"]
                - 273.15)
                .abs()
                < 1e-10
        );
    }
}
#[test]
fn differential_temperature_is_not_silently_sampled_as_absolute_temperature() {
    let (mut doc, request) = fixture();
    doc.sensors[0].reference_location = Some("zone-air-space".into());
    let errors = simulate(&doc, request).unwrap_err();
    assert!(errors
        .iter()
        .any(|d| d.code == "UnsupportedDifferentialObservation"));
}
