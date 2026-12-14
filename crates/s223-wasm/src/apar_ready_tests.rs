use s223_fdd::{AparParameters, Signal, State};
#[test]
fn fully_graph_bound_apar_is_reachable_from_actual_physics_without_injected_bindings() {
    let project = pid_model::parse(include_str!(
        "../../../verification/fixtures/apar-instrumented-ahu.json"
    ))
    .unwrap();
    let graph = pid_model::compile(&project).unwrap();
    let report = s223_shacl::Engine::official()
        .unwrap()
        .validate_infer(&graph)
        .unwrap();
    assert!(
        report.complete && report.applicable && report.conforms,
        "{:?}",
        report.issues
    );
    let inferred = s223_rdf::Graph::new().unwrap();
    inferred.load_turtle(&report.model_turtle).unwrap();
    inferred.copy_named_from(&graph).unwrap();
    let instances = s223_fdd::generate_graph(&inferred).unwrap().apar_instances;
    assert_eq!(instances.len(), 1, "{instances:?}");
    let instance = &instances[0];
    for signal in [
        Signal::Supply,
        Signal::Setpoint,
        Signal::Mixed,
        Signal::Outdoor,
        Signal::Return,
        Signal::Heating,
        Signal::Cooling,
        Signal::Damper,
        Signal::Fan,
        Signal::Occupied,
    ] {
        assert!(
            instance.bindings.contains_key(&signal),
            "{signal:?}: {instance:?}"
        );
    }
    assert_eq!(
        instance.location_id,
        "urn:pid:reference-vav:port:ahu:supply-air-out"
    );
    let parameters: AparParameters = serde_json::from_str(include_str!(
        "../../../verification/fixtures/apar-instrumented-ahu-parameters.json"
    ))
    .unwrap();
    let mut request: s223_plant_sim::SimulationRequest = serde_json::from_str(include_str!(
        "../../../verification/fixtures/apar-instrumented-ahu-request.json"
    ))
    .unwrap();
    // Retained old-design fixture now states the operating boundary and damper
    // adapter explicitly; authored status constants are not physical proof.
    request.occupied = Some(true);
    request.network.as_mut().unwrap().mixing_damper = Some(s223_plant_sim::MixingDamperModel {
        damper_id: "outdoor-air-damper".into(),
        command_property: "outdoor-damper-command".into(),
        minimum_outdoor_fraction: 0.,
    });
    for (water, expected) in [(6., State::Healthy), (24., State::Fault)] {
        request
            .network
            .as_mut()
            .unwrap()
            .boundary_temperatures_c
            .insert("chw-pump".into(), water);
        let result =
            s223_plant_sim::simulate_validated(&project, &inferred, request.clone()).unwrap();
        assert!(result.combined_energy_balance_residual_j.abs() < 1e-3);
        let series = crate::generated_api::trace_series(&project, &result);
        for signal in instance.bindings.values() {
            assert!(
                series
                    .iter()
                    .any(|s| s.property_id == *signal && !s.samples.is_empty()),
                "No actual trace for {signal}"
            );
        }
        let evaluation = s223_fdd::evaluate_apar(&instances, &series, &parameters);
        let rule = &evaluation.results[24];
        assert_eq!(rule.state, expected, "water={water}: {rule:?}");
        assert!(rule.violation_seconds >= 3600 || expected == State::Healthy);
    }
}
