//! Physical observation-path witnesses; no substituted series or APAR bindings.
use s223_fdd::{AparParameters, State};
use std::collections::BTreeMap;

#[test]
fn actual_mixed_air_sensor_calibration_faults_reach_rules_26_and_27() {
    let project =
        pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap();
    let asserted = pid_model::compile(&project).unwrap();
    let graph = pid_model::project_graph(&asserted, None).unwrap().graph;
    let instances = s223_fdd::generate_graph(&graph).unwrap().apar_instances;
    assert_eq!(instances.len(), 1);
    let parameters: AparParameters = serde_json::from_str(include_str!(
        "../../../examples/apar-instrumented-ahu-parameters.json"
    ))
    .unwrap();
    let request: s223_plant_sim::SimulationRequest = serde_json::from_str(include_str!(
        "../../../examples/apar-instrumented-ahu-request.json"
    ))
    .unwrap();
    let mut healthy_truth = None;
    let mut evidence = vec![];
    for (bias, expected_26, expected_27) in [
        (0., State::Healthy, State::Healthy),
        (-10., State::Fault, State::Healthy),
        (10., State::Healthy, State::Fault),
    ] {
        let mut request = request.clone();
        request.network.as_mut().unwrap().faults = Some(s223_plant_sim::PhysicalFaults {
            temperature_sensor_bias_c: BTreeMap::from([("mixed-temperature".into(), bias)]),
            ..Default::default()
        });
        let result = s223_plant_sim::simulate_validated(&project, &graph, request.clone()).unwrap();
        let truth = result
            .samples
            .iter()
            .map(|sample| sample.node_temperatures_c.clone())
            .collect::<Vec<_>>();
        if let Some(healthy) = &healthy_truth {
            assert_eq!(
                &truth, healthy,
                "Calibration offsets must not rewrite physical node truth"
            );
        } else {
            healthy_truth = Some(truth);
        }
        assert!(result.combined_energy_balance_residual_j.abs() < 1e-3);
        let series = crate::generated_api::trace_series(&project, &result);
        for id in instances[0].bindings.values() {
            assert!(series
                .iter()
                .any(|series| series.property_id == *id && !series.samples.is_empty()));
        }
        let evaluation = s223_fdd::evaluate_apar(&instances, &series, &parameters);
        assert_eq!(
            evaluation.results[25].state, expected_26,
            "bias={bias}: {:?}",
            evaluation.results[25]
        );
        assert_eq!(
            evaluation.results[26].state, expected_27,
            "bias={bias}: {:?}",
            evaluation.results[26]
        );
        for rule in [25, 26] {
            if evaluation.results[rule].state == State::Fault {
                assert!(evaluation.results[rule].violation_seconds >= 3600);
            }
        }
        evidence.push(serde_json::json!({
            "biasC": bias, "request": request, "parameters": parameters,
            "instances": instances, "evaluation": evaluation,
            "trace": result,
        }));
    }
    let directory = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/apar-physical-sensor-faults");
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(
        directory.join("cases.json"),
        serde_json::to_vec_pretty(&evidence).unwrap(),
    )
    .unwrap();
}
