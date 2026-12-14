use super::{fixture, request};
use s223_plant_sim::simulate;

#[test]
fn topology_identity_comes_from_graph_links_not_fixture_ids() {
    let mut project = fixture();
    let entity_ids = project
        .equipment
        .iter()
        .map(|e| e.id.clone())
        .collect::<Vec<_>>();
    let entity_map = entity_ids
        .iter()
        .enumerate()
        .map(|(i, id)| (id.clone(), format!("renamed-equipment-{i}")))
        .collect::<std::collections::BTreeMap<_, _>>();
    let container_map = project
        .brick_containers
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id.clone(), format!("renamed-container-{i}")))
        .collect::<std::collections::BTreeMap<_, _>>();
    let system_map = project
        .systems
        .iter()
        .flatten()
        .enumerate()
        .map(|(i, system)| (system.id.clone(), format!("renamed-system-{i}")))
        .collect::<std::collections::BTreeMap<_, _>>();
    let mut port_map = std::collections::BTreeMap::new();
    for equipment in &mut project.equipment {
        for (i, port) in equipment.ports.iter_mut().enumerate() {
            port_map.insert(
                (equipment.id.clone(), port.id.clone()),
                format!("renamed-port-{i}"),
            );
            port.id = format!("renamed-port-{i}");
        }
    }
    for system in project.systems.iter_mut().flatten() {
        system.id = system_map[&system.id].clone();
        for member in &mut system.members {
            if let Some(mapped) = entity_map.get(member).or_else(|| system_map.get(member)) {
                *member = mapped.clone();
            }
        }
        if let Some(assembly) = system.assembly_equipment_id.as_mut() {
            *assembly = entity_map[assembly].clone();
        }
        for endpoint in &mut system.boundary_connection_points {
            let old_equipment = endpoint.equipment.clone();
            let old_port = endpoint.port.clone();
            endpoint.equipment = entity_map[&old_equipment].clone();
            endpoint.port = port_map[&(old_equipment, old_port)].clone();
        }
    }
    for zone in project.semantic_zones.iter_mut().flatten() {
        for space in &mut zone.domain_spaces {
            *space = entity_map[space].clone();
        }
    }
    for equipment in &mut project.equipment {
        let old_id = equipment.id.clone();
        equipment.id = entity_map[&old_id].clone();
        equipment.contained_in = equipment
            .contained_in
            .as_ref()
            .map(|id| entity_map[id].clone());
        equipment.brick_container = equipment
            .brick_container
            .as_ref()
            .map(|id| container_map[id].clone());
        for port in &mut equipment.ports {
            if let Some(mapping) = &mut port.maps_to {
                let old_target = mapping.equipment.clone();
                let old_port = mapping.port.clone();
                mapping.equipment = entity_map[&old_target].clone();
                mapping.port = port_map[&(old_target, old_port)].clone();
            }
        }
    }
    for connection in &mut project.connections {
        connection.id = format!("renamed-connection-{}", connection.id);
        for endpoint in [&mut connection.from, &mut connection.to] {
            let old_entity = endpoint.equipment.clone();
            let old_port = endpoint.port.clone();
            endpoint.equipment = entity_map[&old_entity].clone();
            endpoint.port = port_map[&(old_entity, old_port)].clone();
        }
    }
    for zone in &mut project.zones {
        zone.air_space = zone.air_space.as_ref().map(|id| entity_map[id].clone());
        zone.id = format!("renamed-{}", zone.id);
    }
    let property_map = project
        .properties
        .iter()
        .enumerate()
        .map(|(i, p)| (p.id.clone(), format!("renamed-property-{i}")))
        .collect::<std::collections::BTreeMap<_, _>>();
    let resource = |key: &str| -> String {
        if let Some((owner, port)) = key.split_once(':') {
            if let (Some(e), Some(p)) = (
                entity_map.get(owner),
                port_map.get(&(owner.into(), port.into())),
            ) {
                return format!("{e}:{p}");
            }
        }
        entity_map
            .get(key)
            .or_else(|| system_map.get(key))
            .cloned()
            .unwrap_or_else(|| key.into())
    };
    for property in &mut project.properties {
        property.owner = resource(&property.owner);
        property.id = property_map[&property.id].clone();
        for link in [&mut property.setpoint, &mut property.deadband] {
            if let Some(id) = link {
                *id = property_map[id].clone();
            }
        }
    }
    for (i, sensor) in project.sensors.iter_mut().enumerate() {
        sensor.id = format!("renamed-sensor-{i}");
        sensor.equipment = entity_map[&sensor.equipment].clone();
        sensor.observes = property_map[&sensor.observes].clone();
        sensor.property = property_map[&sensor.property].clone();
        for location in [
            &mut sensor.observation_location,
            &mut sensor.reference_location,
        ] {
            if let Some(id) = location {
                *id = resource(id);
            }
        }
    }
    for (i, function) in project.function_blocks.iter_mut().enumerate() {
        function.id = format!("renamed-function-{i}");
        function.equipment = entity_map
            .get(&function.equipment)
            .or_else(|| system_map.get(&function.equipment))
            .cloned()
            .unwrap_or_else(|| function.equipment.clone());
        for binding in &mut function.bindings {
            binding.property = property_map[&binding.property].clone();
        }
    }
    for container in &mut project.brick_containers {
        container.id = container_map[&container.id].clone();
        for member in &mut container.members {
            *member = entity_map[member].clone();
        }
    }
    project.project.id = "renamed-project".into();
    let result = simulate(&project, request()).unwrap();
    assert!(result
        .air_path
        .iter()
        .all(|id| id.starts_with("renamed-equipment-")));
    assert!(result.mixer_id.starts_with("renamed-equipment-"));
    assert!(result.zone_space_id.starts_with("renamed-equipment-"));
}
