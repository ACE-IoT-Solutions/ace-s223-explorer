//! Internal physics refinement must preserve requested output and controller semantics.
use s223_plant_sim::{simulate, SimulationRequest};
fn setup() -> (pid_model::ProjectDocument, SimulationRequest) {
    let project = pid_model::parse(include_str!(
        "../../../verification/fixtures/building-thermal/project.json"
    ))
    .unwrap();
    let mut request: SimulationRequest =
        serde_json::from_str(include_str!("../../../examples/simulation-request.json")).unwrap();
    request.duration_seconds = 120.;
    request.timestep_seconds = 60.;
    request.initial_supply_air_c = 16.;
    request
        .network
        .get_or_insert_with(Default::default)
        .physics_timestep_seconds = Some(1.);
    (project, request)
}
#[test]
fn physics_refinement_retains_output_cadence_and_conservation() {
    let (project, mut request) = setup();
    // No controller is introduced merely to refine physical integration.
    assert!(project.function_blocks.is_empty());
    let parameters = request.network.as_mut().unwrap();
    parameters.boundary_flows_kg_s = [("inlet".into(), 0.1), ("outlet".into(), -0.1)].into();
    parameters.boundary_temperatures_c = [("inlet".into(), 16.), ("outlet".into(), 24.)].into();
    parameters.dynamic_zone_ids = vec!["room-a".into(), "room-b".into()];
    parameters.node_volumes_m3 = [("room-a".into(), 100.), ("room-b".into(), 200.)].into();
    let result = simulate(&project, request).unwrap();
    assert_eq!(
        result
            .samples
            .iter()
            .map(|s| s.time_seconds)
            .collect::<Vec<_>>(),
        vec![0., 60., 120.]
    );
    assert!(
        result.samples.last().unwrap().node_temperatures_c["air:room-a"]
            < result.samples[0].node_temperatures_c["air:room-a"]
    );
    assert!(result.combined_energy_balance_residual_j.abs() < 1e-3);
    assert!(result
        .node_balances
        .iter()
        .all(|n| n.mass_residual_kg.abs() < 1e-8 && n.energy_residual_j.abs() < 1e-3));
}
#[test]
fn invalid_refinement_cannot_change_control_cadence_or_exceed_step_budget() {
    let (project, request) = setup();
    for value in [0., 0.5, 61., f64::NAN] {
        let mut next = request.clone();
        next.network.as_mut().unwrap().physics_timestep_seconds = Some(value);
        assert!(simulate(&project, next)
            .unwrap_err()
            .iter()
            .any(|d| d.code == "InvalidPhysicsSubstep"));
    }
    let mut unaligned = request.clone();
    unaligned.network.as_mut().unwrap().physics_timestep_seconds = Some(7.);
    assert!(simulate(&project, unaligned)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "UnalignedOutputInterval"));
    let mut too_long = request.clone();
    too_long.duration_seconds = 20_040.;
    assert!(simulate(&project, too_long)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "UnalignedDuration"));
    let controlled =
        pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    assert!(simulate(&controlled, request)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "InvalidPhysicsSubstep"));
}
