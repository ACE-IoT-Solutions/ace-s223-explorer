//! Shared exported sequence behaviour, without a hand-authored controller substitute.
use super::*;
use s223_model::ControlValue;
#[test]
fn showcase_interlock_holds_integral_and_gates_commands_while_disabled() {
    let project =
        pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap();
    let graph = pid_model::compile(&project).unwrap();
    let artifact = generate(&graph, &project).unwrap();
    let mut inputs = std::collections::BTreeMap::new();
    for binding in artifact.bindings.iter().filter(|b| b.direction == "input") {
        let p = project
            .properties
            .iter()
            .find(|p| p.id == binding.property_id)
            .unwrap();
        let frames = (0..180)
            .map(|i| {
                if p.id == "occupied-proof" {
                    ControlValue::Boolean(!(60..120).contains(&i))
                } else if p.enumeration_kind.is_some() {
                    ControlValue::Boolean(true)
                } else {
                    ControlValue::Real(match p.id.as_str() {
                        "supply-temp" => 10.,
                        "outdoor-temperature" => 30.,
                        "return-temperature" => 24.,
                        "mixed-temperature" => 25.2,
                        _ => p.value.as_deref().unwrap().parse().unwrap(),
                    })
                }
            })
            .collect();
        inputs.insert(p.id.clone(), frames);
    }
    let result = run_controls_graph(
        &graph,
        &ControlRunRequest {
            timestep_seconds: 1,
            steps: 180,
            inputs,
        },
    )
    .unwrap();
    let wire = project
        .function_wires
        .as_ref()
        .unwrap()
        .iter()
        .find(|w| w.from.function_id == "heating-pi" && w.from.port == "y")
        .unwrap();
    let projection = pid_model::project_graph(&graph, None).unwrap();
    let projected_wire = projection
        .document
        .function_wires
        .as_ref()
        .unwrap()
        .iter()
        .find(|w| w.from.function_id == wire.from.function_id && w.from.port == wire.from.port)
        .unwrap();
    let signal = projection.source_iri(&pid_model::control_signal_iri(
        &projection.document,
        projected_wire,
    ));
    let real = |i: usize, id: &str| match result.samples[i].values[&projection.source_iri(id)] {
        ControlValue::Real(v) => v,
        _ => panic!("Real signal required"),
    };
    let before = real(59, &signal);
    assert!(before > 0.1);
    let held_integral = real(60, &signal);
    assert!(
        held_integral > 0.,
        "Hold must preserve accumulated state, not reset it"
    );
    for i in 60..120 {
        assert!(
            (real(i, &signal) - held_integral).abs() < 1e-10,
            "Integrator changed while disabled at{i}"
        );
        assert_eq!(real(i, "heating-valve-command"), 0.);
        assert_eq!(real(i, "cooling-valve-command"), 0.);
        assert_eq!(
            result.samples[i].values[&projection.source_iri("fan-enable-command")],
            ControlValue::Boolean(false)
        );
    }
    assert!(
        (real(120, &signal) - before).abs() < 0.001,
        "Re-enable must resume retained integral state"
    );
    assert!(real(120, "heating-valve-command") > 0.1);
}
