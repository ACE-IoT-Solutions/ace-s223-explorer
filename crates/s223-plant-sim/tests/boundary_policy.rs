use s223_plant_sim::{simulate, NetworkParameters, SimulationRequest};

fn reference() -> pid_model::ProjectDocument {
    pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap()
}
fn request() -> SimulationRequest {
    serde_json::from_str(include_str!("../../../examples/simulation-request.json")).unwrap()
}

#[test]
fn automatic_outdoor_fraction_uses_actual_overridden_supply_rate() {
    for key in ["fan", "air:fan"] {
        let mut input = request();
        input.duration_seconds = 60.0;
        let mut network = NetworkParameters::default();
        network.node_throughflows_kg_s.insert(key.into(), 2.0);
        input.network = Some(network);
        let result = simulate(&reference(), input.clone()).unwrap();
        assert!((result.boundary_flows.supply_to_zone_mass_kg - 120.0).abs() < 1e-8);
        assert!((result.boundary_flows.outdoor_in_mass_kg - 24.0).abs() < 1e-8);
        assert!((result.boundary_flows.exhaust_out_mass_kg - 24.0).abs() < 1e-8);
    }
}

#[test]
fn prescribed_zone_is_held_and_named_even_without_net_boundary_mass() {
    let mut input = request();
    input.duration_seconds = 60.0;
    let mut network = NetworkParameters::default();
    network
        .boundary_flows_kg_s
        .insert("outdoor-air-damper".into(), 0.0);
    input.network = Some(network);
    let result = simulate(&reference(), input.clone()).unwrap();
    for sample in &result.samples {
        assert_eq!(
            sample.node_temperatures_c["air:zone-air-space"],
            input.return_air_c
        );
    }
    let zone = result
        .node_balances
        .iter()
        .find(|node| node.node_id == "zone-air-space")
        .unwrap();
    assert_eq!(zone.storage_change_j, 0.0);
    assert!(zone.energy_residual_j.abs() < 1e-6);
    let exchange = result
        .boundary_exchanges
        .iter()
        .find(|boundary| boundary.boundary_id == "zone-air-space")
        .unwrap();
    assert!(exchange.energy_from_boundary_j.abs() > 1.0);
    assert!((exchange.mass_in_kg - 60.0).abs() < 1e-8);
    assert!((exchange.mass_out_kg - 60.0).abs() < 1e-8);
    // These legacy integrated terms must use the actual changing supply trajectory,
    // rather than its final temperature multiplied by the entire delivered mass.
    let final_only = result.boundary_flows.supply_to_zone_mass_kg
        * 1006.0
        * result.samples.last().unwrap().supply_air_c;
    assert!((result.boundary_flows.supply_to_zone_enthalpy_j - final_only).abs() > 1.0);
    assert!(
        (result.boundary_flows.zone_net_enthalpy_j + exchange.energy_from_boundary_j).abs() < 1e-5
    );
}

#[test]
fn unknown_coil_override_is_a_targeted_error() {
    let mut input = request();
    let mut network = NetworkParameters::default();
    network
        .coil_conductance_ratios
        .insert("typo-coil".into(), 1.0);
    input.network = Some(network);
    let errors = simulate(&reference(), input).unwrap_err();
    assert!(errors.iter().any(
        |diagnostic| diagnostic.code == "UnknownCoilConductanceTarget"
            && diagnostic.targets == ["typo-coil"]
    ));
}

#[test]
fn equal_advection_and_coil_losses_need_the_sum_for_passive_substeps() {
    let mut project = reference();
    project.equipment.retain(|node| {
        ["coil", "chw-pump", "outdoor-air-damper", "zone-air-space"].contains(&node.id.as_str())
    });
    project.systems = None;
    for node in &mut project.equipment {
        node.contained_in = None;
        node.brick_container = None;
        for port in &mut node.ports {
            port.maps_to = None;
        }
    }
    project
        .equipment
        .iter_mut()
        .find(|node| node.id == "outdoor-air-damper")
        .unwrap()
        .ports
        .iter_mut()
        .find(|port| port.id == "air-in")
        .unwrap()
        .boundary_role = Some("outdoor-air".into());
    project.connections = serde_json::from_value(serde_json::json!([
        {"id":"a0","from":{"equipment":"outdoor-air-damper","port":"air-out"},"to":{"equipment":"coil","port":"air-in"},"route":[]},
        {"id":"a1","from":{"equipment":"coil","port":"air-out"},"to":{"equipment":"zone-air-space","port":"supply-in"},"route":[]},
        {"id":"w0","from":{"equipment":"chw-pump","port":"water-out"},"to":{"equipment":"coil","port":"water-in"},"route":[]},
        {"id":"w1","from":{"equipment":"coil","port":"water-out"},"to":{"equipment":"chw-pump","port":"water-in"},"route":[]}
    ])).unwrap();
    project.zones.clear();
    project.brick_containers.clear();
    project.properties.clear();
    project.sensors.clear();
    project.function_blocks.clear();
    let mut input = request();
    input.duration_seconds = 30.0;
    input.outdoor_air_c = 30.0;
    input.return_air_c = 30.0;
    input.initial_supply_air_c = 30.0;
    input.initial_water_c = 6.0;
    input.chilled_water_c = 6.0;
    input.air_mass_flow_kg_s = 100.0 / 1006.0;
    input.water_mass_flow_kg_s = 100.0 / 4182.0;
    input.coil_conductance_ratio = 1.0;
    let air_volume = 1000.0 / (1.2 * 1006.0);
    let water_volume = 1000.0 / (998.0 * 4182.0);
    input.air_volume_m3 = air_volume + 4.0;
    input.water_volume_m3 = water_volume;
    let mut network = NetworkParameters::default();
    network
        .boundary_flows_kg_s
        .insert("outdoor-air-damper".into(), input.air_mass_flow_kg_s);
    network
        .boundary_flows_kg_s
        .insert("zone-air-space".into(), -input.air_mass_flow_kg_s);
    network
        .node_volumes_m3
        .insert("air:coil".into(), air_volume);
    network
        .node_volumes_m3
        .insert("water:coil".into(), water_volume);
    input.network = Some(network);
    let result = simulate(&project, input).unwrap();
    // Both coil capacities are1000J/K and advection/UA are100W/K each.
    // Bounding each loss separately permits a negative self coefficient;
    // their sum must set the explicit integration interval.
    for sample in &result.samples {
        for value in sample.node_temperatures_c.values() {
            assert!(
                (6.0 - 1e-9..=30.0 + 1e-9).contains(value),
                "nonpassive temperature {value}"
            );
        }
    }
    assert!(result.combined_energy_balance_residual_j.abs() < 1e-5);
}
