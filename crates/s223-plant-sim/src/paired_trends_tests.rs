//! Relationship-derived comparisons survive intermediate controls and graph identity restoration.
use crate::*;
fn project() -> ProjectDocument {
    pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap()
}
fn request() -> SimulationRequest {
    let mut r: SimulationRequest = serde_json::from_str(include_str!(
        "../../../examples/apar-instrumented-ahu-request.json"
    ))
    .unwrap();
    r.duration_seconds = 60.;
    r
}
#[test]
fn actual_apar_intermediate_control_model_has_native_measured_setpoint_pair() {
    let mut model = project();
    assert!(model
        .function_wires
        .iter()
        .flatten()
        .any(|w| w.from.function_id == "cooling-pi-hold" && w.to.function_id == "cooling-pi"));
    for equipment in &mut model.equipment {
        equipment.name = "Unrelated equipment label".into();
    }
    for property in &mut model.properties {
        property.name = "Unrelated property label".into();
    }
    assert_eq!(
        simulation_inputs(&model)
            .unwrap()
            .paired_properties
            .get("supply-temp")
            .map(String::as_str),
        Some("supply-temp-setpoint")
    );
    let result = simulate(&model, request()).unwrap();
    let pair = result
        .paired_trends
        .iter()
        .find(|p| p.measured_property == "supply-temp")
        .unwrap();
    assert_eq!(pair.setpoint_property, "supply-temp-setpoint");
    assert_eq!(pair.measured_label, "Unrelated property label");
    assert_eq!(pair.unit, "http://qudt.org/vocab/unit/DEG_C");
    assert_eq!(pair.samples.len(), result.samples.len());
    for (p, sample) in pair.samples.iter().zip(&result.samples) {
        assert_eq!(
            p.measured,
            sample.property_values.get("supply-temp").copied()
        );
        assert_eq!(p.setpoint, Some(13.));
    }
    model
        .properties
        .iter_mut()
        .find(|p| p.id == "supply-temp")
        .unwrap()
        .setpoint = None;
    assert!(!simulation_inputs(&model)
        .unwrap()
        .paired_properties
        .contains_key("supply-temp"));
    assert!(!simulate(&model, request())
        .unwrap()
        .paired_trends
        .iter()
        .any(|p| p.measured_property == "supply-temp"));
}
#[test]
fn native_common_unit_conversion_and_external_property_identities_are_preserved() {
    let mut model = project();
    let setpoint = model
        .properties
        .iter_mut()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap();
    setpoint.unit = "http://qudt.org/vocab/unit/K".into();
    setpoint.value = Some("286.15".into());
    let graph = pid_model::compile(&model).unwrap();
    let measured_iri = "https://site.example/actual-supply-temperature";
    let setpoint_iri = "https://site.example/actual-supply-setpoint";
    let graph = graph
        .renamed(&std::collections::BTreeMap::from([
            (
                pid_model::resource_iri(&model, "supply-temp"),
                measured_iri.into(),
            ),
            (
                pid_model::resource_iri(&model, "supply-temp-setpoint"),
                setpoint_iri.into(),
            ),
        ]))
        .unwrap();
    let result = simulate_graph(&graph, request()).unwrap();
    let pair = result
        .paired_trends
        .iter()
        .find(|p| p.measured_property == measured_iri)
        .unwrap();
    assert_eq!(pair.setpoint_property, setpoint_iri);
    assert_eq!(pair.unit, "http://qudt.org/vocab/unit/DEG_C");
    assert!(pair
        .samples
        .iter()
        .all(|s| s.setpoint.is_some_and(|v| (v - 13.).abs() < 1e-10)));
}
#[test]
fn missing_samples_remain_null_and_ambiguous_or_incompatible_relations_are_not_fabricated() {
    let mut model = project();
    let mut result = simulate(&model, request()).unwrap();
    result.samples[0].property_values.remove("supply-temp");
    result.samples[0]
        .property_values
        .remove("supply-temp-setpoint");
    model
        .properties
        .iter_mut()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap()
        .value = None;
    let graph = pid_model::compile(&model).unwrap();
    let (pairs, gaps) = paired_trends::derive(&model, &graph, &result.samples);
    assert!(gaps
        .iter()
        .any(|d| d.code == "PairedTrendUnavailable" && d.message.contains("missing")));
    let pair = pairs
        .iter()
        .find(|p| p.measured_property == "supply-temp")
        .unwrap();
    assert_eq!(pair.samples[0].measured, None);
    assert_eq!(pair.samples[0].setpoint, None);
    let mut other = model
        .properties
        .iter()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap()
        .clone();
    other.id = "second-setpoint".into();
    model.properties.push(other);
    let graph = pid_model::compile(&model).unwrap();
    graph
        .load_turtle(&format!(
            "<{}> <http://data.ashrae.org/standard223#hasSetpoint> <{}> .",
            pid_model::resource_iri(&model, "supply-temp"),
            pid_model::resource_iri(&model, "second-setpoint")
        ))
        .unwrap();
    let (pairs, diagnostics) = paired_trends::derive(&model, &graph, &result.samples);
    assert!(!pairs.iter().any(|p| p.measured_property == "supply-temp"));
    assert!(diagnostics
        .iter()
        .any(|d| d.message.contains("multiple setpoint")));
    let graph = pid_model::compile(&model).unwrap();
    model
        .properties
        .iter_mut()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap()
        .unit = "http://qudt.org/vocab/unit/PA".into();
    let (pairs, diagnostics) = paired_trends::derive(&model, &graph, &result.samples);
    assert!(!pairs.iter().any(|p| p.measured_property == "supply-temp"));
    assert!(diagnostics
        .iter()
        .any(|d| d.message.contains("units are incompatible")));
}

#[test]
fn temperature_difference_trend_uses_interval_conversion_and_rejects_absolute_pairing() {
    let mut model = project();
    let mut samples = simulate(&model, request()).unwrap().samples;
    let mut measured = model
        .properties
        .iter()
        .find(|p| p.id == "supply-temp")
        .unwrap()
        .clone();
    measured.id = "calculated-temperature-error".into();
    measured.owner = "ahu-controller".into();
    measured.quantity_kind = "http://qudt.org/vocab/quantitykind/TemperatureDifference".into();
    measured.setpoint = Some("error-target".into());
    let mut setpoint = measured.clone();
    setpoint.id = "error-target".into();
    setpoint.setpoint = None;
    setpoint.unit = "http://qudt.org/vocab/unit/K".into();
    setpoint.value = Some("2".into());
    model.properties.extend([measured, setpoint]);
    let graph = pid_model::compile(&model).unwrap();
    for sample in &mut samples {
        sample
            .property_values
            .insert("calculated-temperature-error".into(), 1.5);
    }
    let (pairs, _) = paired_trends::derive(&model, &graph, &samples);
    let pair = pairs
        .iter()
        .find(|p| p.measured_property == "calculated-temperature-error")
        .unwrap();
    assert!(pair
        .samples
        .iter()
        .all(|s| s.setpoint == Some(2.) && s.measured == Some(1.5)));
    model
        .properties
        .iter_mut()
        .find(|p| p.id == "error-target")
        .unwrap()
        .quantity_kind = "http://qudt.org/vocab/quantitykind/Temperature".into();
    let (pairs, diagnostics) = paired_trends::derive(&model, &graph, &samples);
    assert!(!pairs
        .iter()
        .any(|p| p.measured_property == "calculated-temperature-error"));
    assert!(diagnostics
        .iter()
        .any(|d| d.code == "PairedTrendUnavailable"));
}
