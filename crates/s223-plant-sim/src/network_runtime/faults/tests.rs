use crate::{simulate, PhysicalFaults, SimulationRequest};
use std::collections::BTreeMap;
fn fixture() -> (pid_model::ProjectDocument, SimulationRequest) {
    let project = pid_model::parse(include_str!(
        "../../../../../examples/apar-instrumented-ahu.json"
    ))
    .unwrap();
    let mut request: SimulationRequest = serde_json::from_str(include_str!(
        "../../../../../examples/apar-instrumented-ahu-request.json"
    ))
    .unwrap();
    request.duration_seconds = 7200.;
    (project, request)
}
#[test]
fn calibration_changes_actual_measurement_and_feedback_without_rewriting_truth() {
    let (project, mut request) = fixture();
    let healthy = simulate(&project, request.clone()).unwrap();
    request.network.as_mut().unwrap().faults = Some(PhysicalFaults {
        temperature_sensor_bias_c: BTreeMap::from([("mixed-temperature".into(), -10.)]),
        ..Default::default()
    });
    let biased = simulate(&project, request.clone()).unwrap();
    for (normal, fault) in healthy.samples.iter().zip(&biased.samples) {
        assert_eq!(normal.node_temperatures_c, fault.node_temperatures_c);
        assert_eq!(normal.controller_commands, fault.controller_commands);
        assert!(
            (fault.property_values["mixed-temperature"]
                - normal.property_values["mixed-temperature"]
                + 10.)
                .abs()
                < 1e-10
        );
    }
    request
        .network
        .as_mut()
        .unwrap()
        .faults
        .as_mut()
        .unwrap()
        .temperature_sensor_bias_c = BTreeMap::from([("supply-temp".into(), -3.)]);
    let biased_feedback = simulate(&project, request).unwrap();
    let last = biased_feedback.samples.last().unwrap();
    assert!((last.property_values["supply-temp"] - last.supply_air_c + 3.).abs() < 1e-10);
    assert!((last.supply_air_c - healthy.samples.last().unwrap().supply_air_c).abs() > 1.);
    assert!(biased_feedback.combined_energy_balance_residual_j.abs() < 1e-3);
}
#[test]
fn stuck_valve_changes_actual_flow_while_retaining_commanded_telemetry() {
    let (project, mut request) = fixture();
    // The fixture uses this actual valve identity, not the output Property identity.
    let valve = project
        .properties
        .iter()
        .find(|p| p.id == "cooling-valve-command")
        .unwrap()
        .owner
        .clone();
    request.network.as_mut().unwrap().faults = Some(PhysicalFaults {
        stuck_valve_positions: BTreeMap::from([(valve.clone(), 0.)]),
        ..Default::default()
    });
    let result = simulate(&project, request).unwrap();
    let last = result.samples.last().unwrap();
    assert!(last.property_values["cooling-valve-command"] > 0.99);
    assert_eq!(last.actual_valve_positions[&valve], 0.);
    assert!(last.supply_air_c > 24.);
    assert!(result.combined_energy_balance_residual_j.abs() < 1e-3);
}
#[test]
fn faults_reject_missing_wrong_kind_and_off_path_targets() {
    let (project, request) = fixture();
    for fault in [
        PhysicalFaults {
            temperature_sensor_bias_c: BTreeMap::from([("missing".into(), 1.)]),
            ..Default::default()
        },
        PhysicalFaults {
            temperature_sensor_bias_c: BTreeMap::from([("cooling-valve-command".into(), 1.)]),
            ..Default::default()
        },
        PhysicalFaults {
            stuck_valve_positions: BTreeMap::from([("fan".into(), 0.)]),
            ..Default::default()
        },
        PhysicalFaults {
            stuck_valve_positions: BTreeMap::from([("valve".into(), 1.1)]),
            ..Default::default()
        },
    ] {
        let mut request = request.clone();
        request.network.as_mut().unwrap().faults = Some(fault);
        assert!(simulate(&project, request).is_err());
    }
}
