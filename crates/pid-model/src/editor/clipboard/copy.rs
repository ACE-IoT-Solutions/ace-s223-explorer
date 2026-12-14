use super::EditorClipboard;
use crate::editor::{EditorKind, EditorTarget};
use crate::{Diagnostic, ProjectDocument};
use std::collections::BTreeSet;

#[derive(Default)]
struct Closure {
    equipment: BTreeSet<String>,
    systems: BTreeSet<String>,
    spaces: BTreeSet<String>,
    semantic_zones: BTreeSet<String>,
    brick_containers: BTreeSet<String>,
    controls: BTreeSet<String>,
}

fn error(code: &str, message: &str, ids: Vec<String>) -> Diagnostic {
    super::super::records::error(code, message, ids)
}
fn allowed_root(document: &ProjectDocument, target: &EditorTarget) -> bool {
    match target.kind {
        EditorKind::Equipment => document.equipment.iter().any(|x| x.id == target.id),
        EditorKind::System => document
            .systems
            .as_ref()
            .is_some_and(|xs| xs.iter().any(|x| x.id == target.id)),
        EditorKind::Space => document.zones.iter().any(|x| x.id == target.id),
        EditorKind::SemanticZone => document
            .semantic_zones
            .as_ref()
            .is_some_and(|xs| xs.iter().any(|x| x.id == target.id)),
        EditorKind::BrickContainer => document.brick_containers.iter().any(|x| x.id == target.id),
        EditorKind::Control => document.function_blocks.iter().any(|x| x.id == target.id),
        _ => false,
    }
}
fn include_equipment(closure: &mut Closure, id: &str, document: &ProjectDocument) -> bool {
    if document.equipment.iter().any(|item| item.id == id) {
        closure.equipment.insert(id.into())
    } else {
        false
    }
}
fn include_system(closure: &mut Closure, id: &str, document: &ProjectDocument) -> bool {
    if document
        .systems
        .as_ref()
        .is_some_and(|items| items.iter().any(|item| item.id == id))
    {
        closure.systems.insert(id.into())
    } else {
        false
    }
}
fn close_membership(document: &ProjectDocument, closure: &mut Closure) {
    loop {
        let old = (
            closure.equipment.len(),
            closure.systems.len(),
            closure.spaces.len(),
            closure.semantic_zones.len(),
            closure.brick_containers.len(),
        );
        let systems = document
            .systems
            .as_ref()
            .into_iter()
            .flatten()
            .filter(|x| closure.systems.contains(&x.id))
            .cloned()
            .collect::<Vec<_>>();
        for system in systems {
            for member in &system.members {
                if !include_system(closure, member, document) {
                    include_equipment(closure, member, document);
                }
            }
        }
        for equipment in &document.equipment {
            if equipment
                .contained_in
                .as_ref()
                .is_some_and(|parent| closure.equipment.contains(parent))
            {
                closure.equipment.insert(equipment.id.clone());
            }
        }
        for space in &document.zones {
            if space
                .contained_in
                .as_ref()
                .is_some_and(|parent| closure.spaces.contains(parent))
            {
                closure.spaces.insert(space.id.clone());
            }
            if closure.spaces.contains(&space.id) {
                if let Some(air_space) = &space.air_space {
                    include_equipment(closure, air_space, document);
                }
            }
        }
        let zones = document
            .semantic_zones
            .as_ref()
            .into_iter()
            .flatten()
            .filter(|z| closure.semantic_zones.contains(&z.id))
            .cloned()
            .collect::<Vec<_>>();
        for zone in zones {
            for member in &zone.domain_spaces {
                include_equipment(closure, member, document);
            }
        }
        for container in &document.brick_containers {
            if closure.brick_containers.contains(&container.id) {
                for member in &container.members {
                    include_equipment(closure, member, document);
                }
            }
        }
        if old
            == (
                closure.equipment.len(),
                closure.systems.len(),
                closure.spaces.len(),
                closure.semantic_zones.len(),
                closure.brick_containers.len(),
            )
        {
            break;
        }
    }
}
fn owner_in_closure(
    owner: &str,
    document: &ProjectDocument,
    closure: &Closure,
    connections: &BTreeSet<String>,
) -> bool {
    if closure.equipment.contains(owner)
        || closure.systems.contains(owner)
        || closure.spaces.contains(owner)
        || closure.semantic_zones.contains(owner)
        || connections.contains(owner)
    {
        return true;
    }
    document.equipment.iter().any(|equipment| {
        closure.equipment.contains(&equipment.id)
            && equipment
                .ports
                .iter()
                .any(|port| owner == format!("{}:{}", equipment.id, port.id))
    })
}

pub(super) fn copy(
    document: &ProjectDocument,
    targets: &[EditorTarget],
) -> Result<EditorClipboard, Vec<Diagnostic>> {
    if targets.is_empty() {
        return Err(vec![error(
            "EditorClipboardEmpty",
            "Select at least one native editor resource to copy.",
            vec![],
        )]);
    }
    let mut closure = Closure::default();
    for target in targets {
        if !allowed_root(document, target) {
            return Err(vec![error(
                "EditorClipboardTarget",
                "This exact selection is missing or is not a supported clipboard root.",
                vec![target.id.clone()],
            )]);
        }
        match target.kind {
            EditorKind::Equipment => {
                closure.equipment.insert(target.id.clone());
            }
            EditorKind::System => {
                closure.systems.insert(target.id.clone());
            }
            EditorKind::Space => {
                closure.spaces.insert(target.id.clone());
            }
            EditorKind::SemanticZone => {
                closure.semantic_zones.insert(target.id.clone());
            }
            EditorKind::BrickContainer => {
                closure.brick_containers.insert(target.id.clone());
            }
            EditorKind::Control => {
                closure.controls.insert(target.id.clone());
            }
            _ => unreachable!(),
        }
    }
    close_membership(document, &mut closure);
    for block in &document.function_blocks {
        if closure.equipment.contains(&block.equipment)
            || closure.systems.contains(&block.equipment)
        {
            closure.controls.insert(block.id.clone());
        }
    }
    let connections = document
        .connections
        .iter()
        .filter(|c| {
            closure.equipment.contains(&c.from.equipment)
                && closure.equipment.contains(&c.to.equipment)
        })
        .map(|c| c.id.clone())
        .collect::<BTreeSet<_>>();
    let properties = document
        .properties
        .iter()
        .filter(|p| owner_in_closure(&p.owner, document, &closure, &connections))
        .map(|p| p.id.clone())
        .collect::<BTreeSet<_>>();
    let mut fragment = super::super::session::empty();
    fragment.project = document.project.clone();
    fragment.equipment = document
        .equipment
        .iter()
        .filter(|x| closure.equipment.contains(&x.id))
        .cloned()
        .collect();
    fragment.connections = document
        .connections
        .iter()
        .filter(|x| connections.contains(&x.id))
        .cloned()
        .collect();
    fragment.zones = document
        .zones
        .iter()
        .filter(|x| closure.spaces.contains(&x.id))
        .cloned()
        .collect();
    fragment.properties = document
        .properties
        .iter()
        .filter(|x| properties.contains(&x.id))
        .cloned()
        .collect();
    fragment.sensors = document
        .sensors
        .iter()
        .filter(|x| closure.equipment.contains(&x.equipment))
        .cloned()
        .collect();
    fragment.function_blocks = document
        .function_blocks
        .iter()
        .filter(|x| closure.controls.contains(&x.id))
        .cloned()
        .collect();
    fragment.function_wires = document.function_wires.as_ref().map(|wires| {
        wires
            .iter()
            .filter(|w| {
                closure.controls.contains(&w.from.function_id)
                    && closure.controls.contains(&w.to.function_id)
            })
            .cloned()
            .collect()
    });
    fragment.brick_containers = document
        .brick_containers
        .iter()
        .filter(|x| closure.brick_containers.contains(&x.id))
        .cloned()
        .collect();
    fragment.systems = document.systems.as_ref().map(|items| {
        items
            .iter()
            .filter(|x| closure.systems.contains(&x.id))
            .cloned()
            .collect()
    });
    fragment.semantic_zones = document.semantic_zones.as_ref().map(|items| {
        items
            .iter()
            .filter(|x| closure.semantic_zones.contains(&x.id))
            .cloned()
            .collect()
    });
    fragment.legacy_brick_groups = document.legacy_brick_groups.as_ref().map(|items| {
        items
            .iter()
            .filter(|x| x.members.iter().all(|id| closure.equipment.contains(id)))
            .cloned()
            .collect()
    });
    for equipment in &mut fragment.equipment {
        if equipment
            .contained_in
            .as_ref()
            .is_some_and(|parent| !closure.equipment.contains(parent))
        {
            equipment.contained_in = None;
        }
        if equipment
            .brick_container
            .as_ref()
            .is_some_and(|id| !closure.brick_containers.contains(id))
        {
            equipment.brick_container = None;
        }
        let available_ports = equipment
            .ports
            .iter()
            .map(|port| port.id.clone())
            .collect::<BTreeSet<_>>();
        for port in &mut equipment.ports {
            if port
                .maps_to
                .as_ref()
                .is_some_and(|endpoint| !closure.equipment.contains(&endpoint.equipment))
            {
                port.maps_to = None;
            }
            if port
                .paired_with
                .as_ref()
                .is_some_and(|paired| !available_ports.contains(paired))
            {
                port.paired_with = None;
            }
        }
    }
    for space in &mut fragment.zones {
        if space
            .contained_in
            .as_ref()
            .is_some_and(|id| !closure.spaces.contains(id))
        {
            space.contained_in = None;
        }
        if space
            .air_space
            .as_ref()
            .is_some_and(|id| !closure.equipment.contains(id))
        {
            space.air_space = None;
        }
    }
    for system in fragment.systems.iter_mut().flatten() {
        system
            .members
            .retain(|id| closure.systems.contains(id) || closure.equipment.contains(id));
        system
            .boundary_connection_points
            .retain(|endpoint| closure.equipment.contains(&endpoint.equipment));
        if system
            .assembly_equipment_id
            .as_ref()
            .is_some_and(|id| !closure.equipment.contains(id))
        {
            system.assembly_equipment_id = None;
        }
    }
    for zone in fragment.semantic_zones.iter_mut().flatten() {
        zone.domain_spaces
            .retain(|id| closure.equipment.contains(id));
    }
    for container in &mut fragment.brick_containers {
        container
            .members
            .retain(|id| closure.equipment.contains(id));
    }
    for group in fragment.legacy_brick_groups.iter_mut().flatten() {
        group.members.retain(|id| closure.equipment.contains(id));
    }
    super::super::fragment::author_exposed(&mut fragment, &closure.equipment);
    Ok(EditorClipboard {
        document: fragment,
        roots: targets.to_vec(),
    })
}
