use super::*;
pub(super) struct RenameMaps {
    pub(super) equipment: BTreeMap<String, String>,
    pub(super) connections: BTreeMap<String, String>,
    pub(super) properties: BTreeMap<String, String>,
    pub(super) functions: BTreeMap<String, String>,
}

pub(super) fn renamed(
    project: &mut ProjectDocument,
    request: &mut SimulationRequest,
) -> RenameMaps {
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
    for zone in project.semantic_zones.iter_mut().flatten() {
        for space in &mut zone.domain_spaces {
            *space = equipment[space].clone();
        }
    }
    for z in &mut project.zones {
        let old = z.id.clone();
        z.id = zones[&old].clone();
        if let Some(space) = z.air_space.as_mut() {
            *space = equipment[space].clone();
        }
    }
    let resource = |key: &str| -> String {
        if let Some((owner, port)) = key.split_once(':') {
            if let (Some(owner_id), Some(port_id)) = (
                equipment.get(owner),
                ports.get(&(owner.into(), port.into())),
            ) {
                return format!("{owner_id}:{port_id}");
            }
        }
        equipment
            .get(key)
            .or_else(|| systems.get(key))
            .or_else(|| zones.get(key))
            .cloned()
            .unwrap_or_else(|| key.into())
    };
    for p in &mut project.properties {
        p.id = properties[&p.id].clone();
        p.owner = resource(&p.owner);
        for link in [&mut p.setpoint, &mut p.deadband] {
            if let Some(id) = link {
                *id = properties[id].clone();
            }
        }
    }
    for s in &mut project.sensors {
        s.equipment = equipment[&s.equipment].clone();
        s.observes = properties[&s.observes].clone();
        s.property = properties[&s.property].clone();
        for location in [&mut s.observation_location, &mut s.reference_location] {
            if let Some(id) = location {
                *id = resource(id);
            }
        }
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

pub(super) fn remap_node_key(key: &str, reverse: &BTreeMap<String, String>) -> String {
    let mut parts = key.splitn(2, ':');
    let medium = parts.next().unwrap();
    let id = parts.next().unwrap_or(key);
    format!(
        "{medium}:{}",
        reverse.get(id).map(String::as_str).unwrap_or(id)
    )
}
