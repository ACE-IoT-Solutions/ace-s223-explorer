use pid_model::ProjectDocument;
use s223_plant_sim::{simulate, SimulationRequest, SimulationResult};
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

fn run(project: &ProjectDocument, request: &SimulationRequest) -> SimulationResult {
    simulate(project, request.clone()).unwrap()
}

fn assert_ledgers(result: &SimulationResult) {
    assert!(result
        .node_balances
        .iter()
        .any(|b| b.storage_change_j.abs() > 1.0));
    assert!(result
        .node_balances
        .iter()
        .any(|b| b.net_advection_j.abs() > 1.0));
    assert!(result
        .node_balances
        .iter()
        .any(|b| b.coupling_heat_j.abs() > 1.0));
    for node in &result.node_balances {
        assert!(
            node.mass_residual_kg.abs() < 1e-8,
            "{} {} mass {}",
            node.medium,
            node.node_id,
            node.mass_residual_kg
        );
        let recomputed = node.storage_change_j
            - node.net_advection_j
            - node.boundary_energy_j
            - node.coupling_heat_j;
        assert!((node.energy_residual_j - recomputed).abs() < 1e-8);
        assert!(
            recomputed.abs() < 1e-3,
            "{} {} energy {}",
            node.medium,
            node.node_id,
            recomputed
        );
    }
    for medium in ["air", "water"] {
        let total = result
            .node_balances
            .iter()
            .filter(|b| b.medium == medium)
            .map(|b| {
                b.storage_change_j - b.net_advection_j - b.boundary_energy_j - b.coupling_heat_j
            })
            .sum::<f64>();
        assert!(total.abs() < 1e-3, "{medium} ledger {total}");
    }
    assert!(result.combined_energy_balance_residual_j.abs() < 1e-3);
}

struct RenameMaps {
    equipment: BTreeMap<String, String>,
    connections: BTreeMap<String, String>,
    properties: BTreeMap<String, String>,
    functions: BTreeMap<String, String>,
}

fn renamed(project: &mut ProjectDocument, request: &mut SimulationRequest) -> RenameMaps {
    let equipment = project
        .equipment
        .iter()
        .enumerate()
        .map(|(i, e)| (e.id.clone(), format!("unit-{i}")))
        .collect::<BTreeMap<_, _>>();
    let connection = project
        .connections
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id.clone(), format!("link-{i}")))
        .collect::<BTreeMap<_, _>>();
    let properties = project
        .properties
        .iter()
        .enumerate()
        .map(|(i, p)| (p.id.clone(), format!("signal-{i}")))
        .collect::<BTreeMap<_, _>>();
    let functions = project
        .function_blocks
        .iter()
        .enumerate()
        .map(|(i, f)| (f.id.clone(), format!("loop-{i}")))
        .collect::<BTreeMap<_, _>>();
    let zones = project
        .zones
        .iter()
        .enumerate()
        .map(|(i, z)| (z.id.clone(), format!("space-{i}")))
        .collect::<BTreeMap<_, _>>();
    let containers = project
        .brick_containers
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id.clone(), format!("group-{i}")))
        .collect::<BTreeMap<_, _>>();
    let systems = project
        .systems
        .iter()
        .flatten()
        .enumerate()
        .map(|(i, system)| (system.id.clone(), format!("system-{i}")))
        .collect::<BTreeMap<_, _>>();
    let mut ports = BTreeMap::new();
    for (ei, e) in project.equipment.iter().enumerate() {
        for (pi, p) in e.ports.iter().enumerate() {
            ports.insert((e.id.clone(), p.id.clone()), format!("port-{ei}-{pi}"));
        }
    }
    for system in project.systems.iter_mut().flatten() {
        let old_id = system.id.clone();
        system.id = systems[&old_id].clone();
        for member in &mut system.members {
            if let Some(mapped) = equipment.get(member).or_else(|| systems.get(member)) {
                *member = mapped.clone();
            }
        }
        if let Some(assembly) = system.assembly_equipment_id.as_mut() {
            *assembly = equipment[assembly].clone();
        }
        for endpoint in &mut system.boundary_connection_points {
            let old_equipment = endpoint.equipment.clone();
            let old_port = endpoint.port.clone();
            endpoint.equipment = equipment[&old_equipment].clone();
            endpoint.port = ports[&(old_equipment, old_port)].clone();
        }
    }
    project.project.id = "renamed-project".into();
    for e in &mut project.equipment {
        let old = e.id.clone();
        e.id = equipment[&old].clone();
        if let Some(parent) = e.contained_in.as_mut() {
            *parent = equipment[parent].clone();
        }
        if let Some(container) = e.brick_container.as_mut() {
            *container = containers[container].clone();
        }
        for p in &mut e.ports {
            let old_port = p.id.clone();
            p.id = ports[&(old.clone(), old_port)].clone();
            if let Some(target) = p.maps_to.as_mut() {
                let old_eq = target.equipment.clone();
                let old_id = target.port.clone();
                target.equipment = equipment[&old_eq].clone();
                target.port = ports[&(old_eq, old_id)].clone();
            }
        }
    }
    for c in &mut project.connections {
        c.id = connection[&c.id].clone();
        for ep in [&mut c.from, &mut c.to] {
            let old_eq = ep.equipment.clone();
            let old_port = ep.port.clone();
            ep.equipment = equipment[&old_eq].clone();
            ep.port = ports[&(old_eq, old_port)].clone();
        }
    }
    for z in &mut project.zones {
        let old = z.id.clone();
        z.id = zones[&old].clone();
        if let Some(space) = z.air_space.as_mut() {
            *space = equipment[space].clone();
        }
    }
    for p in &mut project.properties {
        p.id = properties[&p.id].clone();
        if let Some(owner) = equipment.get(&p.owner).or_else(|| systems.get(&p.owner)) {
            p.owner = owner.clone()
        } else if let Some(owner) = zones.get(&p.owner) {
            p.owner = owner.clone()
        }
    }
    for s in &mut project.sensors {
        s.equipment = equipment[&s.equipment].clone();
        s.observes = properties[&s.observes].clone();
        s.property = properties[&s.property].clone();
    }
    for f in &mut project.function_blocks {
        f.id = functions[&f.id].clone();
        f.equipment = equipment
            .get(&f.equipment)
            .or_else(|| systems.get(&f.equipment))
            .cloned()
            .unwrap_or_else(|| f.equipment.clone());
        for b in &mut f.bindings {
            b.property = properties[&b.property].clone();
        }
    }
    for c in &mut project.brick_containers {
        c.id = containers[&c.id].clone();
        for member in &mut c.members {
            *member = equipment[member].clone();
        }
    }
    if let Some(n) = request.network.as_mut() {
        let map_node = |id: &str| equipment.get(id).cloned().unwrap_or_else(|| id.to_string());
        n.boundary_flows_kg_s = n
            .boundary_flows_kg_s
            .iter()
            .map(|(id, v)| (map_node(id), *v))
            .collect();
        n.node_throughflows_kg_s = n
            .node_throughflows_kg_s
            .iter()
            .map(|(id, v)| (map_node(id), *v))
            .collect();
        n.split_weights = n
            .split_weights
            .iter()
            .map(|(id, v)| {
                (
                    connection.get(id).cloned().unwrap_or_else(|| id.clone()),
                    *v,
                )
            })
            .collect();
        n.edge_resistances = n
            .edge_resistances
            .iter()
            .map(|(id, v)| {
                (
                    connection.get(id).cloned().unwrap_or_else(|| id.clone()),
                    *v,
                )
            })
            .collect();
        n.pump_rated_flows_kg_s = n
            .pump_rated_flows_kg_s
            .iter()
            .map(|(id, v)| (map_node(id), *v))
            .collect();
        n.pump_heads = n
            .pump_heads
            .iter()
            .map(|(id, v)| (map_node(id), *v))
            .collect();
        n.coil_conductance_ratios = n
            .coil_conductance_ratios
            .iter()
            .map(|(id, v)| (map_node(id), *v))
            .collect();
        n.node_volumes_m3 = n
            .node_volumes_m3
            .iter()
            .map(|(id, v)| {
                let mut parts = id.splitn(2, ':');
                let medium = parts.next().unwrap();
                let node = parts.next().unwrap_or(id);
                (format!("{medium}:{}", map_node(node)), *v)
            })
            .collect();
    }
    project.equipment.reverse();
    project.connections.reverse();
    project.properties.reverse();
    project.sensors.reverse();
    project.function_blocks.reverse();
    RenameMaps {
        equipment,
        connections: connection,
        properties,
        functions,
    }
}

fn remap_node_key(key: &str, reverse: &BTreeMap<String, String>) -> String {
    let mut parts = key.splitn(2, ':');
    let medium = parts.next().unwrap();
    let id = parts.next().unwrap_or(key);
    format!(
        "{medium}:{}",
        reverse.get(id).map(String::as_str).unwrap_or(id)
    )
}

#[test]
fn renamed_and_permuted_project_keeps_physical_traces_and_ledgers() {
    let source = project();
    let input = request();
    let expected = run(&source, &input);
    let mut renamed_project = source.clone();
    let mut renamed_input = input.clone();
    let maps = renamed(&mut renamed_project, &mut renamed_input);
    let reverse = maps
        .equipment
        .iter()
        .map(|(a, b)| (b.clone(), a.clone()))
        .collect::<BTreeMap<_, _>>();
    let actual = run(&renamed_project, &renamed_input);
    assert!((expected.total_air_mass_kg - actual.total_air_mass_kg).abs() < 1e-9);
    assert!(
        (expected.total_water_mass_circulated_kg - actual.total_water_mass_circulated_kg).abs()
            < 1e-8
    );
    assert!((expected.total_cooling_energy_j - actual.total_cooling_energy_j).abs() < 1e-5);
    for (a, b) in expected.samples.iter().zip(&actual.samples) {
        assert_eq!(a.time_seconds, b.time_seconds);
        assert!((a.supply_air_c - b.supply_air_c).abs() < 1e-8);
        for (id, v) in &a.property_values {
            assert!((v - b.property_values[&maps.properties[id]]).abs() < 1e-8);
        }
        for (id, v) in &a.controller_commands {
            assert!((v - b.controller_commands[&maps.functions[id]]).abs() < 1e-8);
        }
        for (id, v) in &a.edge_mass_flows_kg_s {
            assert!((v - b.edge_mass_flows_kg_s[&maps.connections[id]]).abs() < 1e-8);
        }
        let mapped_temps = b
            .node_temperatures_c
            .iter()
            .map(|(id, v)| (remap_node_key(id, &reverse), *v))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(a.node_temperatures_c.len(), mapped_temps.len());
        for (id, v) in &a.node_temperatures_c {
            assert!((v - mapped_temps[id]).abs() < 1e-8, "{id}");
        }
    }
    assert_ledgers(&actual);
}

#[test]
fn supply_measurement_tracks_ahu_supply_node_and_not_downstream_terminal() {
    let result = run(&project(), &request());
    let sample = result.samples.last().unwrap();
    let measured = sample.property_values["supply-temp"];
    assert!((measured - sample.node_temperatures_c["air:fan"]).abs() < 1e-10);
    assert!((measured - sample.node_temperatures_c["air:vav-damper"]).abs() > 1e-5);
}

#[test]
fn branched_run_closes_local_global_and_boundary_ledgers() {
    let result = run(&project(), &request());
    assert_ledgers(&result);
    assert!(result
        .boundary_exchanges
        .iter()
        .any(|b| b.medium == "air" && b.mass_in_kg > 0.0));
    assert!(result
        .boundary_exchanges
        .iter()
        .any(|b| b.medium == "air" && b.mass_out_kg > 0.0));
    assert!(result
        .boundary_exchanges
        .iter()
        .any(|b| b.medium == "water" && b.energy_from_boundary_j.abs() > 1.0));
    assert!(result.total_cooling_energy_j > 0.0);
    assert!(result.total_water_mass_circulated_kg > 0.0);
}

#[test]
fn bound_controller_properties_drive_their_own_parallel_valve_branches() {
    let project = project();
    let baseline = run(&project, &request());
    let base = baseline.samples.last().unwrap();
    assert_eq!(
        base.property_values["cooling-valve-command"],
        base.controller_commands["cooling-loop"]
    );
    assert_eq!(
        base.property_values["valve-2-command"],
        base.controller_commands["cooling-loop-2"]
    );
    assert_ne!(
        base.controller_commands["cooling-loop"],
        base.controller_commands["cooling-loop-2"]
    );
    assert_ne!(
        base.edge_mass_flows_kg_s["split-to-valve-a"],
        base.edge_mass_flows_kg_s["split-to-valve-b"]
    );

    let mut changed = project.clone();
    changed
        .properties
        .iter_mut()
        .find(|p| p.id == "branch-2-setpoint")
        .unwrap()
        .value = Some("14".into());
    let steered = run(&changed, &request());
    let after = steered.samples.last().unwrap();
    assert_ne!(
        after.controller_commands["cooling-loop-2"],
        base.controller_commands["cooling-loop-2"]
    );
    assert_ne!(
        after.edge_mass_flows_kg_s["split-to-valve-b"],
        base.edge_mass_flows_kg_s["split-to-valve-b"]
    );
    assert_ne!(
        after.property_values["valve-2-command"],
        base.property_values["valve-2-command"]
    );
}

#[test]
fn zero_ua_at_equal_boundary_temperatures_has_zero_exchange_and_storage_drift() {
    let project = project();
    let mut input = request();
    input.outdoor_air_c = 20.0;
    input.return_air_c = 20.0;
    input.initial_supply_air_c = 20.0;
    input.initial_water_c = 20.0;
    input.chilled_water_c = 20.0;
    let network = input.network.as_mut().unwrap();
    network.coil_conductance_ratios.insert("coil".into(), 0.0);
    network.coil_conductance_ratios.insert("coil-2".into(), 0.0);
    let result = run(&project, &input);
    assert!(result.total_cooling_energy_j.abs() < 1e-8);
    assert!(result
        .node_balances
        .iter()
        .all(|b| b.storage_change_j.abs() < 1e-7));
    assert!(result
        .node_balances
        .iter()
        .all(|b| b.coupling_heat_j.abs() < 1e-8));
    assert!(result.combined_energy_balance_residual_j.abs() < 1e-6);
}

#[test]
fn local_branch_volume_changes_its_temperature_response_and_keeps_ledger_closed() {
    let project = project();
    let baseline = run(&project, &request());
    let mut input = request();
    input
        .network
        .as_mut()
        .unwrap()
        .node_volumes_m3
        .insert("air:coil".into(), 24.0);
    let larger = run(&project, &input);
    let t0 = baseline.samples[20].node_temperatures_c["air:coil"];
    let t1 = larger.samples[20].node_temperatures_c["air:coil"];
    assert!((t0 - t1).abs() > 1e-4);
    assert!(baseline.samples[20].node_temperatures_c["air:coil-2"].is_finite());
    assert_ledgers(&larger);
}

#[test]
fn warm_water_reversal_is_passive_and_stiff_small_volumes_remain_bounded() {
    let project = project();
    let mut input = request();
    input.outdoor_air_c = 25.0;
    input.return_air_c = 25.0;
    input.initial_supply_air_c = 25.0;
    input.initial_water_c = 30.0;
    input.chilled_water_c = 30.0;
    input.water_volume_m3 = 0.05;
    input.coil_conductance_ratio = 2.0;
    input
        .network
        .as_mut()
        .unwrap()
        .coil_conductance_ratios
        .insert("coil".into(), 2.0);
    input
        .network
        .as_mut()
        .unwrap()
        .coil_conductance_ratios
        .insert("coil-2".into(), 2.0);
    let result = run(&project, &input);
    assert!(result.total_cooling_energy_j < 0.0);
    for sample in &result.samples {
        assert!((25.0 - 1e-9..=30.0 + 1e-9).contains(&sample.supply_air_c));
        assert!((25.0 - 1e-9..=30.0 + 1e-9).contains(&sample.water_coil_c));
        for (node, temperature) in &sample.node_temperatures_c {
            assert!(
                (25.0 - 1e-9..=30.0 + 1e-9).contains(temperature),
                "{node} escaped initial and boundary range at t={}: {temperature}",
                sample.time_seconds
            );
        }
    }
    assert_ledgers(&result);
}
