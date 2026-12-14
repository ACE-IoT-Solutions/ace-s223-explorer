use s223_plant_sim::{simulate, SimulationRequest};
#[test]
fn reference_declared_operating_point_regulates_without_saturation_and_conserves() {
    let project = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let setpoint = project
        .properties
        .iter()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap()
        .value
        .as_ref()
        .unwrap()
        .parse::<f64>()
        .unwrap();
    assert_eq!(setpoint, 13.0);
    let mut request: SimulationRequest =
        serde_json::from_str(include_str!("../../../examples/simulation-request.json")).unwrap();
    assert_eq!(request.duration_seconds, 21600.);
    let duration = request.duration_seconds;
    let result = simulate(&project, request).unwrap();
    for sample in result
        .samples
        .iter()
        .filter(|sample| sample.time_seconds >= duration - 600.)
    {
        assert!(
            (sample.supply_air_c - setpoint).abs() < 0.05,
            "Default demo must regulate during its final600 seconds"
        );
    }
    let settled = result
        .samples
        .iter()
        .filter(|sample| sample.time_seconds >= duration - 600.)
        .collect::<Vec<_>>();
    assert!(settled.len() >= 40);
    for sample in settled {
        assert!(
            (sample.supply_air_c - setpoint).abs() < 0.05,
            "{}: {}",
            sample.time_seconds,
            sample.supply_air_c
        );
        assert!(
            sample.cooling_command > 0.01 && sample.cooling_command < 0.99,
            "Regulation must have physical command headroom"
        );
    }
    assert!(result.combined_energy_balance_residual_j.abs() < 1e-4);
}
