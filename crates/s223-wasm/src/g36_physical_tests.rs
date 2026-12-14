//! Native AFDD consumes the actual source-controlled physical simulation trends.
use serde_json::json;
use std::collections::BTreeMap;
#[test]
fn full_source_ahu_fault_conditions_evaluate_actual_simulated_measurements() {
    let project =
        pid_model::parse(include_str!("../../../examples/guideline36-two-zone.json")).unwrap();
    let graph = pid_model::compile_layers(&project).unwrap();
    let instances = s223_fdd::guideline36::generate(&graph).unwrap();
    assert_eq!(instances.len(), 1);
    for role in [
        "minimumDamperPosition",
        "minimumOutdoorAirflow",
        "supplyAirflow",
    ] {
        assert!(
            instances[0].bindings.contains_key(role),
            "Source-derived runtime target missing: {role}"
        );
    }
    assert!(!instances[0]
        .model_values
        .contains_key("minimumDamperPosition"));
    let request: s223_plant_sim::SimulationRequest = serde_json::from_str(include_str!(
        "../../../examples/guideline36-two-zone-plant-request.json"
    ))
    .unwrap();
    let mut cases = Vec::new();
    for (case, bias, expected) in [
        ("healthy", 0., s223_fdd::State::Healthy),
        ("mixed-temperature-bias", 10., s223_fdd::State::Fault),
    ] {
        let mut request = request.clone();
        request.network.as_mut().unwrap().faults = Some(s223_plant_sim::PhysicalFaults {
            temperature_sensor_bias_c: BTreeMap::from([("mixed-temperature".into(), bias)]),
            ..Default::default()
        });
        let physical = s223_plant_sim::simulate(&project, request).unwrap();
        let series = crate::generated_api::trace_series(&project, &physical);
        let evaluation = s223_fdd::guideline36::evaluate(&instances, &series, &Default::default());
        assert_eq!(evaluation.results.len(), 15);
        assert!(evaluation
            .results
            .iter()
            .all(|r| !r.label.is_empty() && !r.label.starts_with("Condition ")));
        let mixed = evaluation
            .results
            .iter()
            .find(|r| r.condition_number == 3)
            .unwrap();
        assert_eq!(mixed.state, expected, "{case}: {mixed:?}");
        cases.push(json!({"case":case,"sourcePin":include_str!("../../../data/g36/source-pin.sha256").trim(),"simulationSamples":physical.samples.len(),"seriesCount":series.len(),"evaluation":evaluation}));
    }
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../verification/sixth-pass/g36/ahu-afdd-simulated.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path,serde_json::to_vec_pretty(&json!({"status":"pass","scope":"Actual4hsourcecontrolledphysicaltrends, healthy and injected10degCmixedsensorbias; functional agent verification, human Addendum-p text approval remains open.","cases":cases})).unwrap()).unwrap();
}
