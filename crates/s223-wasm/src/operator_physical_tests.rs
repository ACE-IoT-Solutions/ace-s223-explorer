//! End-to-end physical observations, native APAR and native operator SVG.
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[test]
fn physical_sensor_fault_is_visible_on_exact_handler_in_native_operator_svg() {
    let source = include_str!("../../../examples/apar-instrumented-ahu.json");
    let project = pid_model::parse(source).unwrap();
    let artifacts: Value = serde_json::from_str(&crate::generate_artifacts(source)).unwrap();
    assert_eq!(artifacts["semanticConformance"], "official-shacl-conforms");
    let scene: s223_graphics::Scene = serde_json::from_value(artifacts["scene"].clone()).unwrap();
    let instances: Vec<s223_fdd::AparInstance> =
        serde_json::from_value(artifacts["fdd"]["aparInstances"].clone()).unwrap();
    assert_eq!(instances.len(), 1);
    assert!(scene
        .bindings
        .iter()
        .any(|b| b.quantity_kind.as_deref()
            == Some("http://qudt.org/vocab/quantitykind/Temperature")));
    let asserted = pid_model::compile(&project).unwrap();
    let graph = pid_model::project_graph(&asserted, None).unwrap().graph;
    let parameters: s223_fdd::AparParameters = serde_json::from_str(include_str!(
        "../../../examples/apar-instrumented-ahu-parameters.json"
    ))
    .unwrap();
    let request: s223_plant_sim::SimulationRequest = serde_json::from_str(include_str!(
        "../../../examples/apar-instrumented-ahu-request.json"
    ))
    .unwrap();
    let directory = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/operator-physical-native");
    std::fs::create_dir_all(&directory).unwrap();
    for (name, bias, expected) in [
        ("healthy", 0., s223_fdd::State::Healthy),
        ("fault", 10., s223_fdd::State::Fault),
    ] {
        let mut request = request.clone();
        request.network.as_mut().unwrap().faults = Some(s223_plant_sim::PhysicalFaults {
            temperature_sensor_bias_c: BTreeMap::from([("mixed-temperature".into(), bias)]),
            ..Default::default()
        });
        let physical = s223_plant_sim::simulate_validated(&project, &graph, request).unwrap();
        assert!(physical.combined_energy_balance_residual_j.abs() < 1e-3);
        let series = crate::generated_api::trace_series(&project, &physical);
        let evaluation = s223_fdd::evaluate_apar(&instances, &series, &parameters);
        assert_eq!(evaluation.results[26].state, expected);
        let now = series
            .iter()
            .filter_map(|s| s.samples.last().map(|s| s.timestamp))
            .max()
            .unwrap();
        let options = json!({"currentTimeSeconds":now,"staleAfterSeconds":60,"aparInstances":instances,"aparEvaluation":evaluation});
        let output: Value = serde_json::from_str(&crate::render_operator(
            &scene_json(&scene),
            &serde_json::to_string(&series).unwrap(),
            &options.to_string(),
        ))
        .unwrap();
        let svg = output["svg"].as_str().unwrap();
        assert_eq!(
            svg.contains("operator-apar-fault"),
            expected == s223_fdd::State::Fault
        );
        if expected == s223_fdd::State::Fault {
            assert!(svg.contains(&format!("data-handler-id=\"{}\"", instances[0].handler_id)));
            assert!(svg.contains("data-rule-number=\"27\""));
        }
        assert!(output["readings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["quality"] == "good"
                && r["unitLabel"].as_str().is_some_and(|s| s.contains('°'))));
        assert!(output["readings"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["faultState"].is_null()));
        assert!(!svg.contains("UNITLESS"));
        let unbound_design = [
            "urn:pid:apar-instrumented-ahu:entity:economizer-changeover-design-value",
            "urn:pid:apar-instrumented-ahu:entity:heating-pump-supply-temperature",
        ];
        let readings = output["readings"].as_array().unwrap();
        for reading in readings {
            let id = reading["propertyId"].as_str().unwrap();
            let expected_quality = if unbound_design.contains(&id) {
                "model-value"
            } else {
                "good"
            };
            assert_eq!(reading["quality"], expected_quality, "{reading}");
        }
        for id in unbound_design {
            assert!(readings
                .iter()
                .any(|r| r["propertyId"] == id && r["quality"] == "model-value"));
        }
        assert!(output["readings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["formattedValue"] == "true"));
        assert_eq!(
            svg.matches("class=\"operator-apar-fault\"").count(),
            if expected == s223_fdd::State::Fault {
                1
            } else {
                0
            }
        );
        assert!(!svg.contains("#555"));
        std::fs::write(directory.join(format!("{name}.svg")), svg).unwrap();
        std::fs::write(directory.join(format!("{name}.json")),serde_json::to_vec_pretty(&json!({"output":output,"apar":evaluation,"parameters":parameters,"source":source,"energyResidualJ":physical.combined_energy_balance_residual_j})).unwrap()).unwrap();
    }
}
fn scene_json(scene: &s223_graphics::Scene) -> String {
    serde_json::to_string(scene).unwrap()
}
