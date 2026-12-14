//! A fan's continuous speed command and Boolean start/stop command are separate signals.
use s223_model::ControlValue;
use s223_plant_sim::{simulate, SimulationRequest};
use serde_json::json;
fn function(
    id: &str,
    class: &str,
    property: &str,
    value: ControlValue,
) -> pid_model::FunctionBlock {
    serde_json::from_value(json!({"id":id,"equipment":"ahu-controller","classIri":format!("http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.{class}"),"parameters":{"k":value},"bindings":[{"port":"y","property":property}]})).unwrap()
}
fn add_enable(p: &mut pid_model::ProjectDocument, on: bool) {
    if !p.properties.iter().any(|p| p.id == "fan-enable-command") {
        p.properties.push(serde_json::from_value(json!({"id":"fan-enable-command","owner":"fan","name":"Fan start/stop","enumerationKind":"Binary-OnOff","behavior":"actuatable"})).unwrap());
    }

    p.function_blocks.push(function(
        "enable",
        "Logical.Sources.Constant",
        "fan-enable-command",
        ControlValue::Boolean(on),
    ));
}
#[test]
fn true_enable_preserves_point_three_speed_and_false_enable_stops_actual_flow() {
    for enabled in [true, false] {
        let mut p =
            pid_model::parse(include_str!("../../../examples/sequence-fan-pressure.json")).unwrap();
        p.function_blocks = vec![function(
            "speed",
            "Reals.Sources.Constant",
            "fan-speed-command",
            ControlValue::Real(0.3),
        )];
        p.function_wires = None;
        add_enable(&mut p, enabled);
        let mut r: SimulationRequest = serde_json::from_str(include_str!(
            "../../../examples/sequence-fan-pressure-plant-request.json"
        ))
        .unwrap();
        r.duration_seconds = 60.;
        let run = simulate(&p, r).unwrap();
        let last = run.samples.last().unwrap();
        assert_eq!(
            last.typed_control_values["fan-enable-command"],
            ControlValue::Boolean(enabled)
        );
        assert_eq!(
            last.property_values["fan-speed-command"], 0.3,
            "Boolean command must not overwrite the real source speed"
        );
        let expected = if enabled { 0.3 } else { 0. };
        assert!((last.edge_mass_flows_kg_s["c5"] - expected).abs() < 1e-12);
        assert!(
            (last.property_values["duct-static-pressure"] - 500. * expected * expected).abs()
                < 1e-10
        );
        assert!(run.combined_energy_balance_residual_j.abs() < 1e-4);
    }
}
#[test]
fn a_boolean_only_fan_still_operates_at_the_declared_rated_flow_or_stops() {
    for enabled in [true, false] {
        let mut p =
            pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
        p.function_blocks.clear();
        p.function_wires = None;
        add_enable(&mut p, enabled);
        let mut r: SimulationRequest =
            serde_json::from_str(include_str!("../../../examples/simulation-request.json"))
                .unwrap();
        r.duration_seconds = 60.;
        let run = simulate(&p, r).unwrap();
        let flow = run.samples.last().unwrap().edge_mass_flows_kg_s["c5"];
        assert!((flow - if enabled { 1. } else { 0. }).abs() < 1e-12);
        assert!(run.combined_energy_balance_residual_j.abs() < 1e-4);
    }
}
#[test]
fn two_speed_drivers_for_one_fan_are_a_named_conflict() {
    let mut p =
        pid_model::parse(include_str!("../../../examples/sequence-fan-pressure.json")).unwrap();
    let mut second = p
        .properties
        .iter()
        .find(|p| p.id == "fan-speed-command")
        .unwrap()
        .clone();
    second.id = "second-speed".into();
    p.properties.push(second);
    p.function_blocks = vec![
        function(
            "speed",
            "Reals.Sources.Constant",
            "fan-speed-command",
            ControlValue::Real(0.3),
        ),
        function(
            "other-speed",
            "Reals.Sources.Constant",
            "second-speed",
            ControlValue::Real(0.7),
        ),
    ];
    p.function_wires = None;
    let r: SimulationRequest = serde_json::from_str(include_str!(
        "../../../examples/sequence-fan-pressure-plant-request.json"
    ))
    .unwrap();
    let errors = simulate(&p, r).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.code == "ConflictingControllerActuation"
                && e.targets.contains(&"fan".into())
                && e.targets.contains(&"fan-speed-command".into())
                && e.targets.contains(&"second-speed".into())),
        "{errors:?}"
    );
}
