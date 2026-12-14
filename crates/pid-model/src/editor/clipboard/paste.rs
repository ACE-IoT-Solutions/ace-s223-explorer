use super::EditorClipboard;
mod geometry;
mod id_map;
use crate::editor::EditorTarget;
use crate::{Binding, Diagnostic, Endpoint, Point, ProjectDocument};
use id_map::{allocate_ids, property_ids, remap_required, resource_key_map};
use std::collections::BTreeMap;

fn error(code: &str, message: impl Into<String>, ids: Vec<String>) -> Diagnostic {
    super::super::records::error(code, message, ids)
}
fn fail(code: &str, message: impl Into<String>, ids: Vec<String>) -> Vec<Diagnostic> {
    vec![error(code, message, ids)]
}
fn host_exists(doc: &ProjectDocument, id: &str) -> bool {
    doc.equipment.iter().any(|x| x.id == id)
        || doc
            .systems
            .as_ref()
            .is_some_and(|xs| xs.iter().any(|x| x.id == id))
}
fn location_exists(doc: &ProjectDocument, id: &str) -> bool {
    doc.equipment.iter().any(|x| x.id == id)
        || doc.connections.iter().any(|x| x.id == id)
        || doc.zones.iter().any(|x| x.id == id)
        || doc.semantic_zones.iter().flatten().any(|x| x.id == id)
        || doc.systems.iter().flatten().any(|x| x.id == id)
        || doc
            .equipment
            .iter()
            .any(|x| x.ports.iter().any(|p| id == format!("{}:{}", x.id, p.id)))
}
fn map_external(
    value: &str,
    map: &BTreeMap<String, String>,
    cross_project: bool,
    target_exists: bool,
    kind: &str,
) -> Result<String, Vec<Diagnostic>> {
    if let Some(next) = map.get(value) {
        return Ok(next.clone());
    }
    if cross_project {
        return Err(fail(
            "EditorClipboardExternalReference",
            format!("Cross-project paste cannot resolve external {kind} reference"),
            vec![value.into()],
        ));
    }
    if !target_exists {
        return Err(fail(
            "EditorClipboardMissingReference",
            format!("Same-project paste requires the exact referenced {kind} to still exist"),
            vec![value.into()],
        ));
    }
    Ok(value.into())
}
fn rewrite_binding(
    bindings: &mut [Binding],
    map: &BTreeMap<String, String>,
    target: &ProjectDocument,
    cross: bool,
) -> Result<(), Vec<Diagnostic>> {
    let props = property_ids(target);
    for binding in bindings {
        binding.property = map_external(
            &binding.property,
            map,
            cross,
            props.contains(&binding.property),
            "control Property",
        )?;
    }
    Ok(())
}
fn endpoint(
    endpoint: &mut Endpoint,
    map: &BTreeMap<String, String>,
) -> Result<(), Vec<Diagnostic>> {
    endpoint.equipment = remap_required(map, &endpoint.equipment, "Connection endpoint")?;
    Ok(())
}
fn append<T: Clone>(target: &mut Vec<T>, source: &[T]) {
    target.extend_from_slice(source)
}

pub(super) fn paste(
    target: &ProjectDocument,
    clipboard: &EditorClipboard,
    anchor: &Point,
    snap: bool,
) -> Result<(ProjectDocument, Vec<EditorTarget>), Vec<Diagnostic>> {
    if !anchor.x.is_finite() || !anchor.y.is_finite() {
        return Err(fail(
            "EditorClipboardPosition",
            "Paste position must be finite",
            vec![],
        ));
    }
    let cross = clipboard.document.project.id != target.project.id;
    let ids = allocate_ids(&clipboard.document, target)?;
    let references = resource_key_map(&clipboard.document, &ids);
    let fragment = &clipboard.document;
    let property_set = property_ids(fragment);
    if cross {
        for block in &fragment.function_blocks {
            if !ids.contains_key(&block.equipment) {
                return Err(fail(
                    "EditorClipboardCrossProjectHost",
                    "Cross-project control paste requires its host inside the copied fragment",
                    vec![block.id.clone(), block.equipment.clone()],
                ));
            }
            for binding in &block.bindings {
                if !property_set.contains(&binding.property) {
                    return Err(fail("EditorClipboardCrossProjectProperty","Cross-project control paste requires every bound Property inside the copied fragment",vec![block.id.clone(),binding.property.clone()]));
                }
            }
        }
        for sensor in &fragment.sensors {
            if !property_set.contains(&sensor.observes) || !property_set.contains(&sensor.property)
            {
                return Err(fail("EditorClipboardCrossProjectSensor","Cross-project paste requires the Sensor observation and output Properties inside the copied fragment",vec![sensor.id.clone()]));
            }
            for location in sensor
                .observation_location
                .iter()
                .chain(sensor.reference_location.iter())
            {
                if !references.contains_key(location) {
                    return Err(fail("EditorClipboardCrossProjectObservation","Cross-project paste requires the exact observation location inside the copied fragment",vec![sensor.id.clone(),location.clone()]));
                }
            }
        }
    }
    let mut out = target.clone();
    let mut equipment = fragment.equipment.clone();
    for item in &mut equipment {
        item.id = remap_required(&ids, &item.id, "equipment id")?;
        if let Some(parent) = &item.contained_in {
            item.contained_in = Some(remap_required(&ids, parent, "containment parent")?);
        }
        if let Some(actuates) = &item.actuates {
            item.actuates = Some(map_external(
                actuates,
                &ids,
                cross,
                target.equipment.iter().any(|x| x.id == *actuates),
                "actuated equipment",
            )?);
        }
        if let Some(container) = &item.brick_container {
            item.brick_container = ids.get(container).cloned();
        }
        for port in &mut item.ports {
            if let Some(mapping) = &mut port.maps_to {
                endpoint(mapping, &ids)?;
            }
        }
    }
    let copied_equipment_ids = equipment
        .iter()
        .map(|item| item.id.clone())
        .collect::<Vec<_>>();
    append(&mut out.equipment, &equipment);
    let mut connections = fragment.connections.clone();
    for item in &mut connections {
        item.id = remap_required(&ids, &item.id, "Connection id")?;
        endpoint(&mut item.from, &ids)?;
        endpoint(&mut item.to, &ids)?;
    }
    append(&mut out.connections, &connections);
    let mut zones = fragment.zones.clone();
    for item in &mut zones {
        item.id = remap_required(&ids, &item.id, "Space id")?;
        if let Some(parent) = &item.contained_in {
            item.contained_in = Some(remap_required(&ids, parent, "Space parent")?);
        }
        if let Some(space) = &item.air_space {
            item.air_space = Some(remap_required(&ids, space, "DomainSpace")?);
        }
    }
    append(&mut out.zones, &zones);
    let mut properties = fragment.properties.clone();
    for item in &mut properties {
        item.id = remap_required(&ids, &item.id, "Property id")?;
        item.owner = remap_required(&references, &item.owner, "Property owner")?;
        if let Some(id) = &item.setpoint {
            item.setpoint = Some(map_external(
                id,
                &ids,
                cross,
                target.properties.iter().any(|property| property.id == *id),
                "setpoint Property",
            )?);
        }
        if let Some(id) = &item.deadband {
            item.deadband = Some(map_external(
                id,
                &ids,
                cross,
                target.properties.iter().any(|property| property.id == *id),
                "deadband Property",
            )?);
        }
    }
    append(&mut out.properties, &properties);
    let mut sensors = fragment.sensors.clone();
    for item in &mut sensors {
        item.id = remap_required(&ids, &item.id, "Sensor id")?;
        item.equipment = remap_required(&ids, &item.equipment, "Sensor equipment")?;
        item.observes = map_external(
            &item.observes,
            &ids,
            cross,
            target.properties.iter().any(|p| p.id == item.observes),
            "observed Property",
        )?;
        item.property = map_external(
            &item.property,
            &ids,
            cross,
            target.properties.iter().any(|p| p.id == item.property),
            "Sensor output Property",
        )?;
        if let Some(location) = &item.observation_location {
            item.observation_location = Some(map_external(
                location,
                &references,
                cross,
                location_exists(target, location),
                "observation location",
            )?);
        }
        if let Some(location) = &item.reference_location {
            item.reference_location = Some(map_external(
                location,
                &references,
                cross,
                location_exists(target, location),
                "reference location",
            )?);
        }
    }
    append(&mut out.sensors, &sensors);
    let mut systems = fragment.systems.clone().unwrap_or_default();
    for item in &mut systems {
        item.id = remap_required(&ids, &item.id, "System id")?;
        item.members = item
            .members
            .iter()
            .map(|id| remap_required(&ids, id, "System member"))
            .collect::<Result<_, _>>()?;
        item.boundary_connection_points
            .retain(|endpoint| ids.contains_key(&endpoint.equipment));
        for boundary in &mut item.boundary_connection_points {
            endpoint(boundary, &ids)?;
        }
        if let Some(equipment) = &item.assembly_equipment_id {
            item.assembly_equipment_id = ids.get(equipment).cloned();
        }
    }
    if fragment.systems.is_some() {
        out.systems.get_or_insert_with(Vec::new).extend(systems);
    }
    let mut semantic_zones = fragment.semantic_zones.clone().unwrap_or_default();
    for item in &mut semantic_zones {
        item.id = remap_required(&ids, &item.id, "semantic Zone id")?;
        item.domain_spaces = item
            .domain_spaces
            .iter()
            .map(|id| remap_required(&ids, id, "semantic Zone member"))
            .collect::<Result<_, _>>()?;
    }
    if fragment.semantic_zones.is_some() {
        out.semantic_zones
            .get_or_insert_with(Vec::new)
            .extend(semantic_zones);
    }
    let mut brick = fragment.brick_containers.clone();
    for item in &mut brick {
        item.id = remap_required(&ids, &item.id, "Brick container id")?;
        item.members = item
            .members
            .iter()
            .map(|id| remap_required(&ids, id, "Brick container member"))
            .collect::<Result<_, _>>()?;
    }
    append(&mut out.brick_containers, &brick);
    let mut legacy = fragment.legacy_brick_groups.clone().unwrap_or_default();
    for item in &mut legacy {
        item.id = remap_required(&ids, &item.id, "legacy Brick group id")?;
        item.members = item
            .members
            .iter()
            .map(|id| remap_required(&ids, id, "legacy group member"))
            .collect::<Result<_, _>>()?;
    }
    if fragment.legacy_brick_groups.is_some() {
        out.legacy_brick_groups
            .get_or_insert_with(Vec::new)
            .extend(legacy);
    }
    let mut controls = fragment.function_blocks.clone();
    for item in &mut controls {
        item.id = remap_required(&ids, &item.id, "Function id")?;
        item.equipment = map_external(
            &item.equipment,
            &ids,
            cross,
            host_exists(target, &item.equipment),
            "control host",
        )?;
        rewrite_binding(&mut item.bindings, &ids, target, cross)?;
    }
    append(&mut out.function_blocks, &controls);
    for block in &controls {
        for binding in &block.bindings {
            let endpoint = crate::ControlEndpoint {
                function_id: block.id.clone(),
                port: binding.port.clone(),
            };
            if !super::super::control_edit::binding_candidates(&out, &endpoint)
                .iter()
                .any(|candidate| candidate.id == binding.property)
            {
                return Err(fail("EditorClipboardControlBinding","A copied control binding is incompatible or conflicts with an existing producer",vec![block.id.clone(),binding.port.clone(),binding.property.clone()]));
            }
        }
    }
    let mut roots = Vec::new();
    for root in &clipboard.roots {
        let mut root = root.clone();
        root.id = remap_required(&ids, &root.id, "clipboard root")?;
        if let Some(owner) = &root.owner {
            root.owner = Some(map_external(
                owner,
                &ids,
                cross,
                host_exists(target, owner),
                "selection owner",
            )?);
        }
        roots.push(root);
    }
    if let Some(wires) = &fragment.function_wires {
        for source in wires {
            let from = crate::ControlEndpoint {
                function_id: remap_required(&ids, &source.from.function_id, "wire source")?,
                port: source.from.port.clone(),
            };
            let to = crate::ControlEndpoint {
                function_id: remap_required(&ids, &source.to.function_id, "wire destination")?,
                port: source.to.port.clone(),
            };
            let property = source
                .property
                .as_deref()
                .map(|id| {
                    map_external(
                        id,
                        &ids,
                        cross,
                        target.properties.iter().any(|p| p.id == id),
                        "wire Property",
                    )
                })
                .transpose()?;
            let (next, generated_id) =
                super::super::control_edit::wire(&out, &from, &to, property.as_deref())
                    .map_err(|d| vec![d])?;
            out = next;
            let desired = remap_required(&ids, &source.id, "FunctionWire id")?;
            let wire = out
                .function_wires
                .as_mut()
                .and_then(|items| items.iter_mut().find(|item| item.id == generated_id))
                .ok_or_else(|| {
                    fail(
                        "EditorClipboardWire",
                        "Native wire creation did not produce its edge",
                        vec![source.id.clone()],
                    )
                })?;
            wire.id = desired;
        }
    }
    let mut move_roots = copied_equipment_ids.clone();
    move_roots.extend(
        out.systems
            .iter()
            .flatten()
            .filter(|x| x.layout.is_some() && ids.values().any(|id| id == &x.id))
            .map(|x| x.id.clone()),
    );
    move_roots.extend(
        out.semantic_zones
            .iter()
            .flatten()
            .filter(|x| x.layout.is_some() && ids.values().any(|id| id == &x.id))
            .map(|x| x.id.clone()),
    );
    let origin = geometry::fragment_origin(fragment, &clipboard.roots);
    let mut delta = Point {
        x: anchor.x - origin.x,
        y: anchor.y - origin.y,
    };
    if snap {
        delta.x = (anchor.x / 10.0).round() * 10.0 - origin.x;
        delta.y = (anchor.y / 10.0).round() * 10.0 - origin.y;
    }
    if !move_roots.is_empty() {
        let mut value = serde_json::to_value(&out).map_err(|_| {
            fail(
                "EditorClipboardSerialize",
                "Could not prepare the typed document for native geometry translation.",
                vec![],
            )
        })?;
        super::super::movement::translate(&mut value, &move_roots, &delta, false)
            .map_err(|d| vec![d])?;
        out = serde_json::from_value(value).map_err(|_| {
            fail(
                "EditorClipboardSerialize",
                "Native geometry translation produced an invalid document.",
                vec![],
            )
        })?;
    }
    for block in &mut out.function_blocks {
        if ids.values().any(|id| id == &block.id) {
            if let Some(layout) = &mut block.layout {
                layout.x += delta.x;
                layout.y += delta.y;
            }
        }
    }
    super::super::fragment::author_exposed(
        &mut out,
        &copied_equipment_ids.iter().cloned().collect(),
    );
    Ok((out, roots))
}
