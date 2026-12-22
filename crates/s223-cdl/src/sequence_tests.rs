use super::*;
use s223_model::ControlValue;
struct Trace {
    result: ControlRunResult,
    projection: pid_model::GraphProjection,
}
impl std::ops::Deref for Trace {
    type Target = ControlRunResult;
    fn deref(&self) -> &Self::Target {
        &self.result
    }
}
fn run(name: &str) -> Trace {
    run_with_input_hold(name, 1)
}
fn run_with_input_hold(name: &str, hold_steps: usize) -> Trace {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let p = pid_model::parse(
        &std::fs::read_to_string(base.join(format!("sequence-{name}.json"))).unwrap(),
    )
    .unwrap();
    let graph = pid_model::compile(&p).unwrap();
    let mut request: ControlRunRequest = serde_json::from_str(
        &std::fs::read_to_string(base.join(format!("sequence-{name}-request.json"))).unwrap(),
    )
    .unwrap();
    // Physical-loop tuning uses longer integral times. Preserve the authored
    // input changes and one-second slew sampling while holding each frame long
    // enough to verify the standalone controller's eventual response.
    request.steps *= hold_steps;
    for frames in request.inputs.values_mut() {
        *frames = frames
            .iter()
            .flat_map(|frame| std::iter::repeat_n(frame.clone(), hold_steps))
            .collect();
    }
    let result = run_controls_graph(&graph, &request).unwrap();
    let artifact = generate_graph(&graph).unwrap();
    assert_eq!(
        artifact.document,
        cxf::from_json(&artifact.cxf_json, &cxf::core_library()).unwrap()
    );
    std::fs::write(
        base.join(format!("../target/sequence-{name}-control.mo")),
        artifact.modelica,
    )
    .unwrap();
    Trace {
        result,
        projection: pid_model::project_graph(&graph, None).unwrap(),
    }
}
fn value(result: &Trace, index: usize, id: &str) -> f64 {
    match result.samples[index]
        .values
        .get(&result.projection.source_iri(id))
        .unwrap()
    {
        ControlValue::Real(v) => *v,
        other => panic!("Expected real {id}: {other:?}"),
    }
}
#[test]
fn heating_cooling_deadband_splits_the_shared_setpoint_and_reverses_action() {
    let r = run_with_input_hold("heating-cooling", 40);
    assert_eq!(value(&r, 4799, "heating-setpoint"), 12.5);
    assert_eq!(value(&r, 4799, "cooling-setpoint"), 13.5);
    assert!(value(&r, 4799, "cooling-valve-command") > 0.99);
    assert!(value(&r, 4799, "heating-valve-command") < 0.01);
    assert!(value(&r, 14399, "heating-valve-command") > 0.6);
    assert!(value(&r, 14399, "cooling-valve-command") < 0.01);
}
#[test]
fn economizer_changeover_restores_minimum_and_complementary_dampers() {
    let r = run("economizer");
    assert!(value(&r, 119, "outdoor-damper-command") > 0.2);
    assert!((value(&r, 239, "outdoor-damper-command") - 0.2).abs() < 1e-12);
    for s in &r.samples {
        let ControlValue::Real(oa) = s.values[&r.projection.source_iri("outdoor-damper-command")]
        else {
            panic!()
        };
        let ControlValue::Real(ra) = s.values[&r.projection.source_iri("return-damper-command")]
        else {
            panic!()
        };
        let ControlValue::Real(relief) =
            s.values[&r.projection.source_iri("relief-damper-command")]
        else {
            panic!()
        };
        assert!((oa + ra - 1.).abs() < 1e-12);
        assert_eq!(oa, relief);
    }
}
#[test]
fn pressure_controller_reverses_action_with_a_real_slew_limit() {
    let r = run_with_input_hold("fan-pressure", 40);
    assert!(value(&r, 4799, "fan-speed-command") > 0.85);
    assert!(value(&r, 9599, "fan-speed-command") < 0.21);
    for pair in r.samples.windows(2) {
        let a = if let ControlValue::Real(v) =
            pair[0].values[&r.projection.source_iri("fan-speed-command")]
        {
            v
        } else {
            panic!()
        };
        let b = if let ControlValue::Real(v) =
            pair[1].values[&r.projection.source_iri("fan-speed-command")]
        {
            v
        } else {
            panic!()
        };
        assert!((b - a).abs() <= 0.0500001);
    }
}
#[test]
fn indexed_multi_zone_demand_resets_both_real_branch_controller_setpoints() {
    let r = run_with_input_hold("supply-reset", 40);
    assert!((value(&r, 4799, "reset-supply-setpoint") - 16.).abs() < 1e-12);
    assert!((value(&r, 9599, "reset-supply-setpoint") - 12.).abs() < 1e-12);
    for id in ["cooling-valve-command", "valve-2-command"] {
        assert!(value(&r, 4799, id) < 0.01);
        assert!(value(&r, 9599, id) > 0.4, "{id}: {}", value(&r, 9599, id));
    }
}

#[test]
fn deleting_the_entire_application_graph_preserves_standard_block_execution_and_cxf_identity() {
    for name in [
        "heating-cooling",
        "economizer",
        "fan-pressure",
        "supply-reset",
    ] {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let project = pid_model::parse(
            &std::fs::read_to_string(base.join(format!("sequence-{name}.json"))).unwrap(),
        )
        .unwrap();
        let graph = pid_model::compile(&project).unwrap();
        let request = serde_json::from_str(
            &std::fs::read_to_string(base.join(format!("sequence-{name}-request.json"))).unwrap(),
        )
        .unwrap();
        let before = generate_graph(&graph).unwrap();
        let expected = run_controls_graph(&graph, &request).unwrap();
        let pure = s223_rdf::Graph::new().unwrap();
        pure.load_turtle(&graph.to_turtle().unwrap()).unwrap();
        let actual = generate_graph(&pure).unwrap();
        assert_eq!(
            before.document, actual.document,
            "{name}: pure S223/S231 must retain exact executed/exported graph"
        );
        assert_eq!(
            expected,
            run_controls_graph(&pure, &request).unwrap(),
            "{name}"
        );
    }
}
