use s223_fdd::{AparParameters, State};
use std::collections::BTreeMap;
#[test]
fn actual_thermal_feedback_instability_reaches_rule28_without_substituted_commands() {
    let directory = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/apar-physical-instability");
    std::fs::create_dir_all(&directory).unwrap();
    let engine = s223_shacl::Engine::official().unwrap();
    for (unstable, expected) in [(false, State::Healthy), (true, State::Fault)] {
        let mut project =
            pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap();
        for function in &mut project.function_blocks {
            let parameters = function.parameters.as_mut().unwrap();
            if unstable && function.class_iri.ends_with(".PID") {
                parameters.insert(
                    "controllerType".into(),
                    s223_model::ControlValue::Enumeration("P".into()),
                );
                parameters.insert("k".into(), s223_model::ControlValue::Real(10.));
                parameters.insert("Ti".into(), s223_model::ControlValue::Real(60.));
            }
        }
        let asserted = pid_model::compile(&project).unwrap();
        let semantic = engine.validate_infer(&asserted).unwrap();
        assert!(
            semantic.complete && semantic.applicable && semantic.conforms,
            "{:?}",
            semantic.issues
        );
        let graph = pid_model::project_graph(&asserted, None).unwrap().graph;
        let instances = s223_fdd::generate_graph(&graph).unwrap().apar_instances;
        assert_eq!(instances.len(), 1);
        assert_eq!(instances[0].bindings.len(), 10);
        let mut request: s223_plant_sim::SimulationRequest = serde_json::from_str(include_str!(
            "../../../examples/apar-instrumented-ahu-request.json"
        ))
        .unwrap();
        request.network.as_mut().unwrap().fan_sensible_heat_w =
            Some(BTreeMap::from([("fan".into(), 1106.6)]));
        request.network.as_mut().unwrap().mixing_damper = Some(s223_plant_sim::MixingDamperModel {
            damper_id: "outdoor-air-damper".into(),
            command_property: "outdoor-damper-command".into(),
            minimum_outdoor_fraction: 0.,
        });
        let parameters = AparParameters {
            minimum_outdoor_fraction: Some(0.2),
            minimum_damper_position: Some(0.2),
            cooling_changeover_c: Some(20.),
            sample_period_seconds: 15,
            smoothing: 1. - 0.9_f64.powf(0.25),
            ..Default::default()
        };
        let trace = s223_plant_sim::simulate_validated(&project, &graph, request.clone()).unwrap();
        assert!(trace.combined_energy_balance_residual_j.abs() < 1e-3);
        let series = crate::generated_api::trace_series(&project, &trace);
        let evaluation = s223_fdd::evaluate_apar(&instances, &series, &parameters);
        let rule = evaluation.results[27].clone();
        let record = serde_json::json!({"project":project,"request":request,"parameters":parameters,"instances":instances,"evaluation":evaluation,"trace":trace,"semantic":semantic});
        std::fs::write(
            directory.join(if unstable {
                "unstable.json"
            } else {
                "healthy.json"
            }),
            serde_json::to_vec(&record).unwrap(),
        )
        .unwrap();
        // Use the actual new damper command calibration. The deliberate P
        // tuning fault must cause real thermal hunting and enough filtered mode
        // transitions; no controller outputs or APAR thresholds are substituted.
        let tail = trace
            .samples
            .iter()
            .filter(|s| s.time_seconds >= request.duration_seconds - 3600.)
            .collect::<Vec<_>>();
        let min = tail
            .iter()
            .map(|s| s.supply_air_c)
            .fold(f64::INFINITY, f64::min);
        let max = tail
            .iter()
            .map(|s| s.supply_air_c)
            .fold(f64::NEG_INFINITY, f64::max);
        if unstable {
            assert!(
                max - min > 0.1,
                "The actual high-gain thermal loop must hunt: range={}",
                max - min
            );
            let changes = tail
                .windows(2)
                .filter(|pair| {
                    pair[0].property_values["cooling-valve-command"]
                        != pair[1].property_values["cooling-valve-command"]
                })
                .count();
            assert!(
                changes > 20,
                "Actual commands must vary, not a prescribed constant"
            );
        } else {
            assert!(max - min < 0.05, "Declared stable thermal loop must settle");
        }
        assert_eq!(rule.state, expected, "unstable={unstable}: {rule:?}");
    }
}
