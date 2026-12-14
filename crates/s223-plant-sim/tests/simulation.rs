use pid_model::ProjectDocument;
use s223_plant_sim::{simulate, SimulationRequest};

fn fixture() -> ProjectDocument {
    pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap()
}

fn request() -> SimulationRequest {
    SimulationRequest {
        faults: None,
        occupied: None,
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
fn reference_loop_runs_cdl_and_balances_energy_and_mass() {
    let result = simulate(&fixture(), request()).unwrap();
    assert!(result.air_path.len() >= 4);
    assert!(result.air_path.iter().any(|id| id == "vav-damper"));
    assert!(!result.air_path.iter().any(|id| id == "vav"));
    assert!(result.water_path.iter().any(|id| id == "chw-pump"));
    assert!((result.total_air_mass_kg - 900.0).abs() < 1e-8);
    assert!((result.mixed_air_c - 23.5).abs() < 1e-12);
    assert!(result.boundary_flows.mixer_mass_residual_kg.abs() < 1e-9);
    assert!(result.boundary_flows.zone_mass_residual_kg.abs() < 1e-9);
    assert!(result.boundary_flows.mixer_enthalpy_residual_j.abs() < 1e-6);
    assert!(result.energy_balance_residual_j.abs() < 1e-5);
    assert!(result.combined_energy_balance_residual_j.abs() < 1e-4);
    assert!(result.water_energy_balance_residual_j.abs() < 1e-4);
    assert!(result.samples.iter().any(|s| s.cooling_command > 0.0));
    assert!(result.total_cooling_energy_j > 0.0);
    assert!(result.reservoir_energy_removed_j > 0.0);
    assert!(
        result.total_water_mass_circulated_kg
            < request().water_mass_flow_kg_s * request().duration_seconds
    );
    let measured_mass = result
        .samples
        .iter()
        .take(result.samples.len() - 1)
        .map(|sample| sample.edge_mass_flows_kg_s["c6"] * request().timestep_seconds)
        .sum::<f64>();
    assert!((result.total_water_mass_circulated_kg - measured_mass).abs() < 1e-8);
    assert_eq!(result.actuated_valve_id, "valve");
    assert!(
        result
            .samples
            .iter()
            .map(|s| s.supply_air_c)
            .fold(f64::INFINITY, f64::min)
            < request().initial_supply_air_c
    );
}

#[test]
fn branched_project_runs_independent_controllers_and_emits_local_traces() {
    let project =
        pid_model::parse(include_str!("../../../examples/branched-air-water.json")).unwrap();
    let request: SimulationRequest = serde_json::from_str(include_str!(
        "../../../examples/branched-simulation-request.json"
    ))
    .unwrap();
    let result = simulate(&project, request).unwrap();
    assert!((result.mixed_air_c - 25.5).abs() < 1e-6);
    assert_eq!(result.property_metadata.len(), 6);
    assert_eq!(
        result
            .property_metadata
            .iter()
            .find(|p| p.property_id == "supply-temp")
            .unwrap()
            .unit_label
            .as_deref(),
        Some("°C")
    );
    assert!(result
        .property_metadata
        .iter()
        .all(|p| p.unit_label.as_deref() != Some("UNITLESS")));
    let last = result.samples.last().unwrap();
    assert!(last.controller_commands.contains_key("cooling-loop"));
    assert!(last.controller_commands.contains_key("cooling-loop-2"));
    assert!(last.property_values.contains_key("supply-temp"));
    assert!(last.property_values.contains_key("branch-2-temp"));
    assert_ne!(
        last.property_values["supply-temp"],
        last.property_values["branch-2-temp"]
    );
    assert_ne!(
        last.controller_commands["cooling-loop"],
        last.controller_commands["cooling-loop-2"]
    );
    assert!(last.node_temperatures_c.contains_key("air:coil"));
    assert!(last.node_temperatures_c.contains_key("water:coil-2"));
    assert!(last.edge_mass_flows_kg_s.contains_key("air-to-coil-a"));
    assert!(last.edge_mass_flows_kg_s.contains_key("air-to-coil-b"));
    assert!(last.edge_mass_flows_kg_s.contains_key("split-to-valve-a"));
    assert!(last.edge_mass_flows_kg_s.contains_key("split-to-valve-b"));
    let pump_boundary = result
        .boundary_exchanges
        .iter()
        .find(|b| b.boundary_id == "chw-pump")
        .unwrap();
    assert!(pump_boundary.mass_in_kg > 0.0);
    assert!((pump_boundary.mass_in_kg - pump_boundary.mass_out_kg).abs() < 1e-8);
    assert_eq!(result.samples.first().unwrap().time_seconds, 0.0);
    assert_eq!(result.samples.last().unwrap().time_seconds, 21600.0);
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
fn end_member_mixing_fractions_conserve_mass_and_enthalpy() {
    for fraction in [0.0, 0.2, 1.0] {
        let mut input = request();
        input.outdoor_air_fraction = fraction;
        let result = simulate(&fixture(), input.clone()).unwrap();
        let expected = fraction * input.outdoor_air_c + (1.0 - fraction) * input.return_air_c;
        assert!((result.mixed_air_c - expected).abs() < 1e-12);
        assert!(result.boundary_flows.mixer_mass_residual_kg.abs() < 1e-9);
        assert!(result.boundary_flows.zone_mass_residual_kg.abs() < 1e-9);
        assert!(result.boundary_flows.mixer_enthalpy_residual_j.abs() < 1e-6);
    }
}

#[test]
fn topology_changes_segment_equations_and_unsupported_edges_diagnose() {
    let base = fixture();
    let base_result = simulate(&base, request()).unwrap();
    let mut shorter = base.clone();
    shorter.equipment.retain(|e| e.id != "filter");
    for system in shorter.systems.iter_mut().flatten() {
        system.members.retain(|id| id != "filter");
    }
    shorter.connections.retain(|c| c.id != "c2" && c.id != "c3");
    shorter.connections.push(pid_model::Connection {
        id: "c2-rewire".into(),
        branches: None,
        from: pid_model::Endpoint {
            equipment: "mixing-box".into(),
            port: "mixed-out".into(),
        },
        to: pid_model::Endpoint {
            equipment: "coil".into(),
            port: "air-in".into(),
        },
        route: vec![],
    });
    let changed = simulate(&shorter, request()).unwrap();
    assert_eq!(changed.air_path.len(), base_result.air_path.len() - 1);
    assert_ne!(
        changed.samples.last().unwrap().supply_air_c,
        base_result.samples.last().unwrap().supply_air_c
    );
    shorter.connections.retain(|c| c.id != "c8");
    let errors = simulate(&shorter, request()).unwrap_err();
    assert!(!errors.is_empty());
}

#[test]
fn branched_edges_run_and_duplicate_actuation_is_diagnosed() {
    let mut project = fixture();
    let mut branch = project.connections[0].clone();
    branch.id = "extra-branch".into();
    branch.from.equipment = "coil".into();
    branch.from.port = "air-out".into();
    branch.to.equipment = "vav".into();
    branch.to.port = "air-in".into();
    project.connections.push(branch);
    assert!(simulate(&project, request()).is_ok());
    let mut project = fixture();
    let mut controller = project.function_blocks[0].clone();
    controller.id = "second-loop".into();
    project.function_blocks.push(controller);
    let semantic_errors = simulate(&project, request()).unwrap_err();
    assert!(
        semantic_errors
            .iter()
            .any(|d| d.code.eq("MultipleControlProducers")
                && d.targets
                    .iter()
                    .any(|target| target == "cooling-valve-command")),
        "{semantic_errors:#?}"
    );

    // Distinct semantic outputs can still conflict at the physical valve.
    let mut output = project
        .properties
        .iter()
        .find(|property| property.id == "cooling-valve-command")
        .unwrap()
        .clone();
    output.id = "second-valve-command".into();
    project.properties.push(output);
    project
        .function_blocks
        .last_mut()
        .unwrap()
        .bindings
        .iter_mut()
        .find(|binding| binding.port == "y")
        .unwrap()
        .property = "second-valve-command".into();
    let errors = simulate(&project, request()).unwrap_err();
    let conflict = errors
        .iter()
        .find(|d| d.code == "ConflictingControllerActuation")
        .expect("distinct outputs targeting the same valve must report physical conflict");
    for id in ["valve", "cooling-valve-command", "second-valve-command"] {
        assert!(conflict.targets.iter().any(|target| target == id));
    }
}

#[test]
fn bound_valve_command_modulates_the_wet_path_flow() {
    let project = fixture();
    let actuated = simulate(&project, request()).unwrap();
    let mut no_call = project;
    no_call
        .properties
        .iter_mut()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap()
        .value = Some("100".into());
    let closed = simulate(&no_call, request()).unwrap();
    assert!(actuated.total_water_mass_circulated_kg > 0.0);
    assert_eq!(closed.total_water_mass_circulated_kg, 0.0);
    assert_eq!(closed.total_cooling_energy_j, 0.0);

    let mut disconnected = fixture();
    disconnected
        .connections
        .retain(|connection| connection.id != "c8");
    disconnected
        .connections
        .iter_mut()
        .for_each(|connection| match connection.id.as_str() {
            "c6" => {
                connection.to.equipment = "coil".into();
                connection.to.port = "water-in".into();
            }
            "c7" => {
                connection.from.equipment = "coil".into();
                connection.from.port = "water-out".into();
                connection.to.equipment = "chw-pump".into();
                connection.to.port = "water-in".into();
            }
            _ => {}
        });
    let errors = simulate(&disconnected, request()).unwrap_err();
    assert!(errors.iter().any(|d| d.code == "UnconnectedActuator"
        || d.code.contains("Flow")
        || d.code.contains("Hydraulic")));

    let mut off_path = fixture();
    let mut spare = off_path
        .equipment
        .iter()
        .find(|e| e.id == "valve")
        .unwrap()
        .clone();
    spare.id = "off-path-valve".into();
    spare.ports.clear();
    spare.contained_in = None;
    off_path.equipment.push(spare);
    off_path
        .properties
        .iter_mut()
        .find(|p| p.id == "cooling-valve-command")
        .unwrap()
        .owner = "off-path-valve".into();
    let errors = simulate(&off_path, request()).unwrap_err();
    assert!(errors.iter().any(|d| d.code == "UnconnectedActuator"));
}

#[test]
fn signed_coil_transfer_is_passive_for_hot_water_and_small_volume() {
    let mut input = request();
    input.air_volume_m3 = 1000.0;
    input.water_volume_m3 = 0.01;
    input.coil_conductance_ratio = 20.0;
    input.outdoor_air_c = 15.0;
    input.return_air_c = 15.0;
    input.initial_supply_air_c = 15.0;
    input.initial_water_c = 30.0;
    input.chilled_water_c = 30.0;
    // Deliberately demand cooling below inlet temperature to hold the valve open:
    // this tests signed/passive transfer with a wrong-temperature water boundary.
    let mut project = fixture();
    project
        .properties
        .iter_mut()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap()
        .value = Some("13.0".into());
    let result = simulate(&project, input).unwrap();
    assert!(result
        .samples
        .iter()
        .any(|sample| sample.cooling_command > 0.0));
    assert!(result
        .samples
        .iter()
        .any(|sample| sample.cooling_energy_j < 0.0));
    assert!(result.total_cooling_energy_j < 0.0);
    assert!(result.combined_energy_balance_residual_j.abs() < 1e-4);
    assert!(result.water_energy_balance_residual_j.abs() < 1e-4);
    assert!(result
        .samples
        .iter()
        .all(|sample| (15.0 - 1e-10..=30.0 + 1e-10).contains(&sample.supply_air_c)));
    assert!(result
        .samples
        .iter()
        .all(|sample| (15.0 - 1e-10..=30.0 + 1e-10).contains(&sample.water_coil_c)));
}

#[test]
fn extreme_finite_inputs_and_nonfinite_setpoint_are_diagnosed() {
    let mut huge_volume = request();
    huge_volume.water_volume_m3 = f64::MAX;
    assert!(simulate(&fixture(), huge_volume)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "SimulationNumericRange"));

    let mut huge_ratio = request();
    huge_ratio.coil_conductance_ratio = f64::MAX;
    assert!(simulate(&fixture(), huge_ratio)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "SimulationNumericRange" || d.code == "UnstableNetworkVolume"));

    let mut invalid_setpoint = fixture();
    invalid_setpoint
        .properties
        .iter_mut()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap()
        .value = Some("1e999".into());
    let setpoint_errors = simulate(&invalid_setpoint, request()).unwrap_err();
    assert!(setpoint_errors
        .iter()
        .any(|d| d.code == "InvalidNumericValue"));
}

#[test]
fn explicit_volume_changes_dynamic_equations_without_changing_mass_flow() {
    let small = simulate(&fixture(), request()).unwrap();
    let mut larger = request();
    larger.air_volume_m3 = 120.0;
    let large = simulate(&fixture(), larger).unwrap();
    assert_ne!(small.samples[3].supply_air_c, large.samples[3].supply_air_c);
    assert!((small.total_air_mass_kg - large.total_air_mass_kg).abs() < 1e-8);
    assert!(large.energy_balance_residual_j.abs() < 1e-5);
}

#[test]
fn water_volume_and_loop_order_change_water_dynamics() {
    let base = fixture();
    let baseline = simulate(&base, request()).unwrap();
    let mut larger_volume = request();
    larger_volume.water_volume_m3 = 0.8;
    let larger = simulate(&base, larger_volume).unwrap();
    // Volume changes storage; circulation changes only if controller commands change.
    assert!(baseline.total_water_mass_circulated_kg > 0.0);
    assert!(larger.total_water_mass_circulated_kg > 0.0);
    assert_ne!(
        baseline.samples.last().unwrap().water_return_c,
        larger.samples.last().unwrap().water_return_c
    );
    assert!(larger.combined_energy_balance_residual_j.abs() < 1e-4);
    assert!(larger.water_energy_balance_residual_j.abs() < 1e-4);

    let mut reordered = base;
    reordered
        .connections
        .iter_mut()
        .for_each(|connection| match connection.id.as_str() {
            "c6" => {
                connection.to.equipment = "coil".into();
                connection.to.port = "water-in".into();
            }
            "c7" => {
                connection.from.equipment = "coil".into();
                connection.from.port = "water-out".into();
                connection.to.equipment = "valve".into();
                connection.to.port = "water-in".into();
            }
            "c8" => {
                connection.from.equipment = "valve".into();
                connection.from.port = "water-out".into();
            }
            _ => {}
        });
    let reordered = simulate(&reordered, request()).unwrap();
    assert_ne!(
        baseline.samples.last().unwrap().node_temperatures_c,
        reordered.samples.last().unwrap().node_temperatures_c
    );
    assert_ne!(
        baseline.samples.last().unwrap().water_return_c,
        reordered.samples.last().unwrap().water_return_c
    );
    assert!(reordered.combined_energy_balance_residual_j.abs() < 1e-4);
    assert!(reordered.water_energy_balance_residual_j.abs() < 1e-4);
}

#[path = "support/identity.rs"]
mod identity;
