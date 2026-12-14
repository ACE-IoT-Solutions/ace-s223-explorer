//! Regression for the actual blank-canvas FCU + generic Pump + DomainSpace flow loop.
use s223_plant_sim::{simulate, simulation_inputs, SimulationRequest};
#[test]
fn generic_pump_service_and_closed_fcu_fan_circuit_run_without_invented_boundaries() {
    let doc = pid_model::parse(include_str!(
        "../../../verification/fixtures/fourth-blank-fcu.json"
    ))
    .unwrap();
    let before = serde_json::to_value(&doc).unwrap();
    let inputs = simulation_inputs(&doc).unwrap();
    assert!(inputs.supported, "{:?}", inputs.diagnostics);
    let request: SimulationRequest =
        serde_json::from_str(include_str!("../../../examples/simulation-request.json")).unwrap();
    let result = simulate(&doc, request).unwrap();
    assert!(!result.samples.is_empty());
    assert!(result.samples.iter().all(|s| s.supply_air_c.is_finite()));
    assert!(result
        .samples
        .last()
        .unwrap()
        .edge_mass_flows_kg_s
        .values()
        .any(|q| *q > 0.5));
    assert!(result.combined_energy_balance_residual_j.abs() < 1e-3);
    assert_eq!(
        serde_json::to_value(&doc).unwrap(),
        before,
        "Flow assumptions must not rewrite authored semantic boundaries"
    );
}
