use pid_model::ProjectDocument;
use s223_plant_sim::{simulate, SimulationRequest};

#[test]
fn reversed_water_edge_uses_upwind_temperature_and_preserves_bounds_and_ledgers() {
    let project: ProjectDocument =
        pid_model::parse(include_str!("../../../examples/branched-air-water.json")).unwrap();
    let mut request: SimulationRequest = serde_json::from_str(include_str!(
        "../../../examples/branched-simulation-request.json"
    ))
    .unwrap();
    request.outdoor_air_c = 25.0;
    request.return_air_c = 25.0;
    request.initial_supply_air_c = 25.0;
    request.initial_water_c = 30.0;
    request.chilled_water_c = 6.0;
    request.water_volume_m3 = 0.05;
    request.coil_conductance_ratio = 1.2;
    let network = request.network.as_mut().unwrap();
    network.pump_heads.insert("chw-pump".into(), -3.5);
    network.coil_conductance_ratios.insert("coil".into(), 1.2);
    network.coil_conductance_ratios.insert("coil-2".into(), 1.2);

    let result = simulate(&project, request.clone()).unwrap();
    let mut forward_request = request;
    forward_request
        .network
        .as_mut()
        .unwrap()
        .pump_heads
        .insert("chw-pump".into(), 3.5);
    let forward = simulate(&project, forward_request).unwrap();
    assert!(result.samples.iter().any(|sample| {
        sample
            .edge_mass_flows_kg_s
            .iter()
            .any(|(edge, flow)| edge.contains("water") && *flow < -1e-8)
    }));
    for sample in &result.samples {
        for (node, temperature) in &sample.node_temperatures_c {
            assert!(
                (6.0 - 1e-8..=30.0 + 1e-8).contains(temperature),
                "{node} escaped the initial and boundary range at t={}: {temperature}",
                sample.time_seconds
            );
        }
    }
    let reverse_final = &result.samples.last().unwrap().node_temperatures_c;
    let forward_final = &forward.samples.last().unwrap().node_temperatures_c;
    assert!(
        reverse_final
            .iter()
            .any(|(node, temperature)| { (temperature - forward_final[node]).abs() > 1e-5 }),
        "reversing the loop must change temperatures through upwind advection"
    );
    assert!(result.combined_energy_balance_residual_j.abs() < 1e-3);
    for node in &result.node_balances {
        assert!(node.mass_residual_kg.abs() < 1e-8, "{}", node.node_id);
        assert!(node.energy_residual_j.abs() < 1e-3, "{}", node.node_id);
    }
    assert!(forward.combined_energy_balance_residual_j.abs() < 1e-3);
    for node in &forward.node_balances {
        assert!(node.energy_residual_j.abs() < 1e-3, "{}", node.node_id);
    }
    assert!(result
        .boundary_exchanges
        .iter()
        .filter(|b| b.medium == "water")
        .any(|b| b.mass_in_kg > 0.0 && b.mass_out_kg > 0.0));
}
