use pid_model::ProjectDocument;
use s223_plant_sim::{simulate, NetworkParameters, SimulationRequest, SimulationResult};
use std::collections::BTreeMap;

fn reference() -> ProjectDocument {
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
fn explicit_request() -> SimulationRequest {
    let mut r = request();
    r.network = Some(NetworkParameters {
        boundary_flows_kg_s: BTreeMap::from([
            ("outdoor-air-damper".into(), 0.25),
            ("zone-air-space".into(), -0.25),
        ]),
        node_throughflows_kg_s: BTreeMap::from([("fan".into(), 1.0)]),
        pump_rated_flows_kg_s: BTreeMap::from([("chw-pump".into(), 0.3)]),
        ..Default::default()
    });
    r
}
fn prefixed(mut p: ProjectDocument, prefix: &str) -> ProjectDocument {
    let ids = p
        .equipment
        .iter()
        .map(|e| (e.id.clone(), format!("{prefix}-{}", e.id)))
        .collect::<BTreeMap<_, _>>();
    let links = p
        .connections
        .iter()
        .map(|c| (c.id.clone(), format!("{prefix}-{}", c.id)))
        .collect::<BTreeMap<_, _>>();
    let props = p
        .properties
        .iter()
        .map(|x| (x.id.clone(), format!("{prefix}-{}", x.id)))
        .collect::<BTreeMap<_, _>>();
    let zones = p
        .zones
        .iter()
        .map(|x| (x.id.clone(), format!("{prefix}-{}", x.id)))
        .collect::<BTreeMap<_, _>>();
    let functions = p
        .function_blocks
        .iter()
        .map(|x| (x.id.clone(), format!("{prefix}-{}", x.id)))
        .collect::<BTreeMap<_, _>>();
    let containers = p
        .brick_containers
        .iter()
        .map(|x| (x.id.clone(), format!("{prefix}-{}", x.id)))
        .collect::<BTreeMap<_, _>>();
    let systems = p
        .systems
        .iter()
        .flatten()
        .map(|x| (x.id.clone(), format!("{prefix}-{}", x.id)))
        .collect::<BTreeMap<_, _>>();
    for system in p.systems.iter_mut().flatten() {
        system.id = systems[&system.id].clone();
        for member in &mut system.members {
            if let Some(id) = ids.get(member).or_else(|| systems.get(member)) {
                *member = id.clone();
            }
        }
        if let Some(assembly) = system.assembly_equipment_id.as_mut() {
            *assembly = ids[assembly].clone();
        }
        for endpoint in &mut system.boundary_connection_points {
            endpoint.equipment = ids[&endpoint.equipment].clone();
        }
    }
    for e in &mut p.equipment {
        e.id = ids[&e.id].clone();
        if let Some(x) = e.contained_in.as_mut() {
            *x = ids[x].clone()
        }
        if let Some(x) = e.brick_container.as_mut() {
            *x = containers[x].clone()
        }
        for port in &mut e.ports {
            if let Some(m) = port.maps_to.as_mut() {
                m.equipment = ids[&m.equipment].clone()
            }
        }
    }
    for c in &mut p.connections {
        c.id = links[&c.id].clone();
        for ep in [&mut c.from, &mut c.to] {
            ep.equipment = ids[&ep.equipment].clone()
        }
    }
    for z in &mut p.zones {
        z.id = zones[&z.id].clone();
        if let Some(space) = z.air_space.as_mut() {
            *space = ids[space].clone()
        }
    }
    let remap_resource = |key: &str| -> String {
        if let Some((owner, port)) = key.split_once(':') {
            if let Some(id) = ids.get(owner) {
                return format!("{id}:{port}");
            }
        }
        ids.get(key)
            .or_else(|| links.get(key))
            .or_else(|| zones.get(key))
            .or_else(|| systems.get(key))
            .cloned()
            .unwrap_or_else(|| key.into())
    };
    for x in &mut p.properties {
        x.id = props[&x.id].clone();
        x.owner = remap_resource(&x.owner);
        if let Some(id) = x.setpoint.as_mut() {
            *id = props[id].clone();
        }
        if let Some(id) = x.deadband.as_mut() {
            *id = props[id].clone();
        }
        if let Some(id) = ids.get(&x.owner).or_else(|| systems.get(&x.owner)) {
            x.owner = id.clone()
        } else if let Some(id) = zones.get(&x.owner) {
            x.owner = id.clone()
        }
    }
    for x in &mut p.sensors {
        if let Some(location) = x.observation_location.as_mut() {
            *location = remap_resource(location);
        }
        if let Some(location) = x.reference_location.as_mut() {
            *location = remap_resource(location);
        }
        x.id = format!("{prefix}-{}", x.id);
        x.equipment = ids
            .get(&x.equipment)
            .or_else(|| systems.get(&x.equipment))
            .cloned()
            .unwrap_or_else(|| x.equipment.clone());
        x.observes = props[&x.observes].clone();
        x.property = props[&x.property].clone()
    }
    for x in &mut p.function_blocks {
        x.id = functions[&x.id].clone();
        x.equipment = ids
            .get(&x.equipment)
            .or_else(|| systems.get(&x.equipment))
            .cloned()
            .unwrap_or_else(|| x.equipment.clone());
        for b in &mut x.bindings {
            b.property = props[&b.property].clone()
        }
    }
    for x in &mut p.brick_containers {
        x.id = containers[&x.id].clone();
        for m in &mut x.members {
            *m = ids[m].clone()
        }
    }
    p.project.id = format!("{prefix}-{}", p.project.id);
    p
}
fn combine(mut a: ProjectDocument, b: ProjectDocument) -> ProjectDocument {
    a.equipment.extend(b.equipment);
    a.connections.extend(b.connections);
    a.zones.extend(b.zones);
    a.properties.extend(b.properties);
    a.sensors.extend(b.sensors);
    a.function_blocks.extend(b.function_blocks);
    a.brick_containers.extend(b.brick_containers);
    a.systems
        .get_or_insert_with(Vec::new)
        .extend(b.systems.unwrap_or_default());
    a
}
fn combined_request(mut r: SimulationRequest) -> SimulationRequest {
    let n = r.network.as_mut().unwrap();
    n.boundary_flows_kg_s
        .insert("plant2-outdoor-air-damper".into(), 0.25);
    n.boundary_flows_kg_s
        .insert("plant2-zone-air-space".into(), -0.25);
    n.node_throughflows_kg_s.insert("plant2-fan".into(), 1.0);
    n.pump_rated_flows_kg_s
        .insert("plant2-chw-pump".into(), 0.3);
    r.air_volume_m3 *= 2.0;
    r.water_volume_m3 *= 2.0;
    r
}
fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() < tol, "{a} != {b}")
}
fn simulate_project(p: &ProjectDocument, r: &SimulationRequest) -> SimulationResult {
    simulate(p, r.clone()).unwrap()
}

#[test]
fn two_independent_ahu_zone_pump_circuits_match_isolated_trajectories() {
    let baseline = reference();
    let alone = simulate_project(&baseline, &explicit_request());
    let second = prefixed(baseline.clone(), "plant2");
    let combined = combine(baseline, second);
    let result = simulate_project(&combined, &combined_request(explicit_request()));
    close(
        result.total_air_mass_kg,
        2.0 * alone.total_air_mass_kg,
        1e-8,
    );
    close(
        result.total_water_mass_circulated_kg,
        2.0 * alone.total_water_mass_circulated_kg,
        1e-7,
    );
    close(
        result.total_cooling_energy_j,
        2.0 * alone.total_cooling_energy_j,
        1e-4,
    );
    assert!(result.combined_energy_balance_residual_j.abs() < 1e-3);
    assert!(result
        .node_balances
        .iter()
        .all(|n| n.mass_residual_kg.abs() < 1e-8 && n.energy_residual_j.abs() < 1e-3));
    for (single, two) in alone.samples.iter().zip(&result.samples) {
        close(
            single.property_values["supply-temp"],
            two.property_values["supply-temp"],
            1e-8,
        );
        close(
            single.property_values["cooling-valve-command"],
            two.property_values["plant2-cooling-valve-command"],
            1e-8,
        );
        for medium in ["air", "water"] {
            for id in &alone
                .air_path
                .iter()
                .chain(&alone.water_path)
                .collect::<Vec<_>>()
            {
                let key = format!("{medium}:{id}");
                if let (Some(a), Some(b)) = (
                    single.node_temperatures_c.get(&key),
                    two.node_temperatures_c
                        .get(&format!("{medium}:plant2-{id}")),
                ) {
                    close(*a, *b, 1e-8);
                }
            }
        }
        for (edge, q) in &single.edge_mass_flows_kg_s {
            close(
                *q,
                two.edge_mass_flows_kg_s[&format!("plant2-{edge}")],
                1e-8,
            )
        }
    }
    let pump = result
        .boundary_exchanges
        .iter()
        .find(|b| b.boundary_id == "plant2-chw-pump")
        .unwrap();
    close(pump.mass_in_kg, alone.total_water_mass_circulated_kg, 1e-7);
    close(pump.mass_out_kg, alone.total_water_mass_circulated_kg, 1e-7);
}

#[test]
fn missing_second_pump_anchor_is_a_specific_diagnostic() {
    let combined = combine(reference(), prefixed(reference(), "plant2"));
    let mut input = combined_request(explicit_request());
    let n = input.network.as_mut().unwrap();
    n.pump_rated_flows_kg_s.clear();
    n.pump_heads.insert("chw-pump".into(), 1.0);
    let errors = simulate(&combined, input).unwrap_err();
    assert!(
        errors.iter().any(|d| d.code == "MissingPumpHead"),
        "{errors:?}"
    );
}
