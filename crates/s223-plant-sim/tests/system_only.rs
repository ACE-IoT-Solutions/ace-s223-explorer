use pid_model::ProjectDocument;
use s223_plant_sim::{simulate, NetworkParameters, SimulationRequest};

fn fixture() -> ProjectDocument {
    pid_model::parse(include_str!(
        "../../../examples/system-only-air-handler.json"
    ))
    .unwrap()
}

fn request() -> SimulationRequest {
    SimulationRequest {
        duration_seconds: 900.0,
        timestep_seconds: 15.0,
        outdoor_air_c: 28.0,
        outdoor_air_fraction: 0.25,
        return_air_c: 22.0,
        initial_supply_air_c: 24.0,
        chilled_water_c: 7.0,
        initial_water_c: 12.0,
        air_mass_flow_kg_s: 1.0,
        air_volume_m3: 20.0,
        water_mass_flow_kg_s: 0.3,
        water_volume_m3: 0.08,
        coil_conductance_ratio: 0.7,
        network: None,
    }
}

#[test]
fn system_boundaries_drive_a_no_aggregate_ahu_controlled_run() {
    let project = fixture();
    assert!(!project
        .equipment
        .iter()
        .any(|equipment| equipment.template == "air-handling-unit"));
    let result = simulate(&project, request()).unwrap();
    for physical_component in [
        "outdoor-air-damper",
        "return-air-damper",
        "mixing-box",
        "filter",
        "coil",
        "fan",
        "vav-damper",
        "zone-air-space",
    ] {
        assert!(result.air_path.iter().any(|id| id == physical_component));
    }
    assert!(!result.air_path.iter().any(|id| id == "ahu"));
    assert!(result.water_path.iter().any(|id| id == "chw-pump"));
    assert!(result.water_path.iter().any(|id| id == "valve"));
    assert_eq!(result.outdoor_damper_id, "outdoor-air-damper");
    assert_eq!(result.return_damper_id, "return-air-damper");
    assert!((result.total_air_mass_kg - 900.0).abs() < 1e-8);
    assert!(result
        .samples
        .iter()
        .any(|sample| sample.cooling_command > 0.0));
    assert!(result.total_cooling_energy_j > 0.0);
    assert!(result.energy_balance_residual_j.abs() < 1e-5);
}

#[test]
fn nested_system_with_the_same_resolved_boundary_does_not_double_flow() {
    let mut project = fixture();
    let inner = project.systems.as_ref().unwrap()[0].clone();
    project.systems.as_mut().unwrap().push(pid_model::System {
        id: "outer".into(),
        name: "Outer system".into(),
        members: vec!["ahu".into()],
        boundary_connection_points: inner.boundary_connection_points,
        assembly_equipment_id: None,
    });
    let baseline = simulate(&fixture(), request()).unwrap();
    let nested = simulate(&project, request()).unwrap();
    assert!((baseline.total_air_mass_kg - nested.total_air_mass_kg).abs() < 1e-8);
    assert!((baseline.total_cooling_energy_j - nested.total_cooling_energy_j).abs() < 1e-4);
}

#[test]
fn empty_or_unrelated_system_declarations_keep_physical_ahu_boundary_adapter() {
    let mut legacy = pid_model::parse(include_str!(
        "../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    legacy.systems = None;
    let baseline = simulate(&legacy, request()).unwrap();

    let mut empty = legacy.clone();
    empty.systems = Some(vec![]);
    let empty_result = simulate(&empty, request()).unwrap();
    assert!((baseline.total_air_mass_kg - empty_result.total_air_mass_kg).abs() < 1e-8);

    let mut unrelated = legacy;
    unrelated.systems = Some(vec![pid_model::System {
        id: "metadata-only".into(),
        name: "Metadata-only system".into(),
        members: vec!["fan".into()],
        boundary_connection_points: vec![],
        assembly_equipment_id: None,
    }]);
    let unrelated_result = simulate(&unrelated, request()).unwrap();
    assert!((baseline.total_air_mass_kg - unrelated_result.total_air_mass_kg).abs() < 1e-8);
}

#[test]
fn distinct_supply_boundary_nodes_need_explicit_per_node_assumptions() {
    let mut project = fixture();
    project
        .equipment
        .iter_mut()
        .find(|equipment| equipment.id == "coil")
        .unwrap()
        .ports
        .iter_mut()
        .find(|port| port.id == "air-out")
        .unwrap()
        .boundary_role = Some("supply-air".into());
    project.systems.as_mut().unwrap()[0]
        .boundary_connection_points
        .push(pid_model::Endpoint {
            equipment: "coil".into(),
            port: "air-out".into(),
        });
    let diagnostics = simulate(&project, request()).unwrap_err();
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "AmbiguousSystemBoundary"));

    let mut explicit = request();
    explicit.network = Some(NetworkParameters {
        boundary_flows_kg_s: std::collections::BTreeMap::from([
            ("outdoor-air-damper".into(), 0.25),
            ("zone-air-space".into(), -0.25),
        ]),
        node_throughflows_kg_s: std::collections::BTreeMap::from([
            ("air:coil".into(), 1.0),
            ("air:fan".into(), 1.0),
        ]),
        ..NetworkParameters::default()
    });
    assert!(simulate(&project, explicit).is_ok());
}
