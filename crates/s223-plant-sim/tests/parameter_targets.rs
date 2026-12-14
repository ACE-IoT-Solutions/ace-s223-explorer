use pid_model::ProjectDocument;
use s223_plant_sim::{simulate, NetworkParameters, SimulationRequest};
use std::collections::BTreeMap;

fn project() -> ProjectDocument {
    pid_model::parse(include_str!("../../../examples/branched-air-water.json")).unwrap()
}

fn request() -> SimulationRequest {
    serde_json::from_str(include_str!(
        "../../../examples/branched-simulation-request.json"
    ))
    .unwrap()
}

fn errors_for(network: NetworkParameters) -> Vec<pid_model::Diagnostic> {
    let mut input = request();
    input.network = Some(network);
    simulate(&project(), input).unwrap_err()
}

fn has_code(errors: &[pid_model::Diagnostic], code: &str) -> bool {
    errors.iter().any(|diagnostic| diagnostic.code == code)
}

#[test]
fn cleaned_branch_fixture_preserves_supported_air_split_and_reference_flow() {
    let input = request();
    let result = simulate(&project(), input.clone()).unwrap();
    let last = result.samples.last().unwrap();
    assert!(last.edge_mass_flows_kg_s["air-to-coil-a"] > 0.0);
    assert!(last.edge_mass_flows_kg_s["air-to-coil-b"] > 0.0);
    assert!(last.edge_mass_flows_kg_s["air-to-coil-a"].is_finite());
    assert!(
        (result.total_air_mass_kg - input.air_mass_flow_kg_s * input.duration_seconds).abs() < 1e-6
    );
    assert!(result
        .node_balances
        .iter()
        .all(|b| b.mass_residual_kg.abs() < 1e-8));

    let mut weighted = input;
    weighted.network.as_mut().unwrap().split_weights =
        BTreeMap::from([("air-to-coil-a".into(), 3.0), ("air-to-coil-b".into(), 1.0)]);
    // Changing the split while retaining equal explicit fan throughflows is
    // contradictory. Reject it before testing a consistent 3:1 request.
    let errors = simulate(&project(), weighted.clone()).unwrap_err();
    assert!(has_code(&errors, "InconsistentFlowConstraints"));
    weighted.network.as_mut().unwrap().node_throughflows_kg_s = BTreeMap::from([
        ("air-merge".into(), 1.0),
        ("fan".into(), 0.75),
        ("fan-2".into(), 0.25),
    ]);
    let weighted = simulate(&project(), weighted).unwrap();
    let final_flows = &weighted.samples.last().unwrap().edge_mass_flows_kg_s;
    assert!(final_flows["air-to-coil-a"] > final_flows["air-to-coil-b"]);
    assert!((final_flows["air-to-coil-a"] - 0.75).abs() < 1e-10);
    assert!((final_flows["air-to-coil-b"] - 0.25).abs() < 1e-10);
}

#[test]
fn parameter_targets_reject_unknown_or_wrong_medium_edges_and_nodes() {
    let mut params = NetworkParameters::default();
    params.split_weights.insert("missing-edge".into(), 1.0);
    assert!(has_code(&errors_for(params), "UnknownSplitWeightTarget"));

    let mut params = NetworkParameters::default();
    params.split_weights.insert("split-to-valve-a".into(), 1.0);
    assert!(has_code(&errors_for(params), "WrongSplitWeightMedium"));

    let mut params = NetworkParameters::default();
    params.edge_resistances.insert("air-to-coil-a".into(), 2.0);
    assert!(has_code(&errors_for(params), "WrongEdgeResistanceMedium"));

    let mut params = NetworkParameters::default();
    params.edge_resistances.insert("no-such-edge".into(), 2.0);
    assert!(has_code(&errors_for(params), "UnknownEdgeResistanceTarget"));

    let mut params = NetworkParameters::default();
    params.pump_rated_flows_kg_s.insert("coil".into(), 0.2);
    assert!(has_code(&errors_for(params), "InvalidPumpTarget"));

    let mut params = NetworkParameters::default();
    params.pump_heads.insert("fan".into(), 1.0);
    let errors = errors_for(params);
    assert!(has_code(&errors, "InvalidPumpTarget") || has_code(&errors, "UnknownPumpTarget"));

    let mut params = NetworkParameters::default();
    params
        .node_throughflows_kg_s
        .insert("water:coil".into(), 0.2);
    assert!(has_code(&errors_for(params), "WrongThroughflowMedium"));

    let mut params = NetworkParameters::default();
    params
        .node_throughflows_kg_s
        .insert("steam:coil".into(), 0.2);
    assert!(has_code(&errors_for(params), "InvalidNetworkQualifier"));
}

#[test]
fn boundary_flow_targets_require_known_nodes_and_unambiguous_qualifiers() {
    let mut params = NetworkParameters::default();
    params
        .boundary_flows_kg_s
        .insert("missing-node".into(), 0.1);
    assert!(has_code(&errors_for(params), "UnknownBoundaryFlowTarget"));

    let mut params = NetworkParameters::default();
    params.boundary_flows_kg_s.insert("steam:coil".into(), 0.1);
    assert!(has_code(&errors_for(params), "InvalidNetworkQualifier"));

    let mut params = NetworkParameters::default();
    params.boundary_flows_kg_s.insert("coil".into(), 0.1);
    assert!(has_code(&errors_for(params), "AmbiguousBoundaryFlowTarget"));
}

#[test]
fn shared_air_water_ids_accept_medium_specific_parameters() {
    // These are real physical override targets in the shared coil nodes. Air and
    // water can be addressed independently when the physical ID is reused.
    let mut params = request().network.unwrap();
    params.node_volumes_m3.insert("air:coil".into(), 4.0);
    params.node_volumes_m3.insert("water:coil".into(), 0.02);
    params.coil_conductance_ratios.insert("coil".into(), 0.7);
    let mut input = request();
    input.network = Some(params);
    let result = simulate(&project(), input).unwrap();
    assert!(result
        .samples
        .last()
        .unwrap()
        .node_temperatures_c
        .contains_key("air:coil"));
    assert!(result
        .samples
        .last()
        .unwrap()
        .node_temperatures_c
        .contains_key("water:coil"));
}

#[test]
fn qualified_air_and_water_boundary_injections_use_their_medium_temperatures() {
    let mut input = request();
    input.outdoor_air_c = 40.0;
    input.return_air_c = 40.0;
    input.initial_supply_air_c = 40.0;
    input.chilled_water_c = 6.0;
    input.initial_water_c = 6.0;
    input.coil_conductance_ratio = 0.0;
    let params = input.network.as_mut().unwrap();
    params.coil_conductance_ratios = BTreeMap::from([("coil".into(), 0.0), ("coil-2".into(), 0.0)]);
    params.boundary_flows_kg_s.insert("water:coil".into(), 0.01);
    params
        .boundary_flows_kg_s
        .insert("water:water-merge".into(), -0.01);

    let result = simulate(&project(), input).unwrap();
    let last = result.samples.last().unwrap();
    assert!(last
        .node_temperatures_c
        .iter()
        .filter(|(id, _)| id.starts_with("water:"))
        .all(|(_, t)| (*t - 6.0).abs() < 1e-6));
    assert!(last
        .node_temperatures_c
        .iter()
        .filter(|(id, _)| id.starts_with("air:"))
        .all(|(_, t)| (*t - 40.0).abs() < 1e-6));
    assert!(result
        .node_balances
        .iter()
        .all(|b| b.mass_residual_kg.abs() < 1e-8));
    assert!(result
        .node_balances
        .iter()
        .all(|b| b.energy_residual_j.abs() < 1e-3));
}

#[test]
fn duplicate_qualified_and_unqualified_node_aliases_are_rejected() {
    let mut params = NetworkParameters::default();
    params
        .boundary_flows_kg_s
        .insert("outdoor-air-damper".into(), 0.1);
    params
        .boundary_flows_kg_s
        .insert("air:outdoor-air-damper".into(), 0.1);
    assert!(has_code(
        &errors_for(params),
        "ConflictingNetworkNodeAliases"
    ));

    let mut params = NetworkParameters::default();
    params.pump_heads.insert("chw-pump".into(), 1.0);
    params.pump_heads.insert("water:chw-pump".into(), 1.0);
    assert!(has_code(
        &errors_for(params),
        "ConflictingNetworkNodeAliases"
    ));

    let mut params = NetworkParameters::default();
    params.pump_rated_flows_kg_s.insert("chw-pump".into(), 0.2);
    params
        .pump_rated_flows_kg_s
        .insert("water:chw-pump".into(), 0.2);
    assert!(has_code(
        &errors_for(params),
        "ConflictingNetworkNodeAliases"
    ));
}

#[test]
fn qualified_pump_rate_matches_unqualified_override_and_changes_flow() {
    let run_with_rate = |key: &str| {
        let mut input = request();
        let params = input.network.as_mut().unwrap();
        params.pump_rated_flows_kg_s.clear();
        params.pump_rated_flows_kg_s.insert(key.into(), 0.4);
        simulate(&project(), input).unwrap()
    };
    let unqualified = run_with_rate("chw-pump");
    let qualified = run_with_rate("water:chw-pump");
    assert_eq!(
        qualified.total_water_mass_circulated_kg,
        unqualified.total_water_mass_circulated_kg
    );
    let default_rate = simulate(&project(), request()).unwrap();
    assert_ne!(
        qualified.total_water_mass_circulated_kg,
        default_rate.total_water_mass_circulated_kg
    );
}
