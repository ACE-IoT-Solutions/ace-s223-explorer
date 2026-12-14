//! Physical contains, logical membership and Zone enclosures share native geometry.
use super::{movement, records::target, routing::Rect, state_types::*, types::EditorKind};
use crate::{Diagnostic, Endpoint, Point, ProjectDocument};
use std::collections::{BTreeMap, BTreeSet};

struct Spec {
    id: String,
    label: String,
    kind: EditorKind,
    style: String,
    class: String,
    members: Vec<String>,
    descendants: Vec<String>,
    assembly: Option<String>,
    fallback: Point,
    endpoints: Vec<Endpoint>,
}
fn endpoint_key(endpoint: &Endpoint) -> String {
    format!("{}:{}", endpoint.equipment, endpoint.port)
}
fn port<'a>(doc: &'a ProjectDocument, endpoint: &Endpoint) -> Option<&'a crate::Port> {
    doc.equipment
        .iter()
        .find(|node| node.id == endpoint.equipment)?
        .ports
        .iter()
        .find(|port| port.id == endpoint.port)
}
fn aliases(doc: &ProjectDocument, root: &Endpoint, allowed: &BTreeSet<String>) -> Vec<Endpoint> {
    let mut result = vec![root.clone()];
    let mut visited = BTreeSet::from([endpoint_key(root)]);
    loop {
        let previous = result.len();
        for node in &doc.equipment {
            if !allowed.contains(&node.id) {
                continue;
            }
            for port in &node.ports {
                if port
                    .maps_to
                    .as_ref()
                    .is_some_and(|mapped| visited.contains(&endpoint_key(mapped)))
                {
                    let endpoint = Endpoint {
                        equipment: node.id.clone(),
                        port: port.id.clone(),
                    };
                    if visited.insert(endpoint_key(&endpoint)) {
                        result.push(endpoint);
                    }
                }
            }
        }
        if previous == result.len() {
            return result;
        }
    }
}
fn specs(doc: &ProjectDocument, nodes: &[EditorNode]) -> Vec<Spec> {
    let value = serde_json::to_value(doc).expect("document serializes");
    let mut specs = Vec::new();
    for node in &doc.equipment {
        let members: Vec<_> = doc
            .equipment
            .iter()
            .filter(|child| child.contained_in.as_deref() == Some(&node.id))
            .map(|child| child.id.clone())
            .collect();
        if members.is_empty() && node.brick_class_iri.is_none() {
            continue;
        }
        let descendants = movement::closure(&value, &[node.id.clone()])
            .into_iter()
            .filter(|id| id != &node.id)
            .collect();
        specs.push(Spec {
            id: node.id.clone(),
            label: node.name.clone(),
            kind: EditorKind::Equipment,
            style: "physicalAssembly".into(),
            class: nodes
                .iter()
                .find(|item| item.target.id == node.id)
                .unwrap()
                .type_label
                .clone(),
            members,
            descendants,
            assembly: Some(node.id.clone()),
            fallback: node.layout.clone(),
            endpoints: node
                .ports
                .iter()
                .map(|port| Endpoint {
                    equipment: node.id.clone(),
                    port: port.id.clone(),
                })
                .collect(),
        });
    }
    for system in doc.systems.iter().flatten() {
        let descendants: Vec<_> = movement::closure(&value, &[system.id.clone()])
            .into_iter()
            .filter(|id| id != &system.id)
            .collect();
        let allowed: BTreeSet<_> = descendants.iter().cloned().collect();
        // A pure logical group has no aggregate physical interface. Preserve only
        // its declared boundary CPs; legacy physical wrappers retain their anchors.
        let mut endpoints = system.boundary_connection_points.clone();
        if system.assembly_equipment_id.is_some() {
            for connection in &doc.connections {
                let from = allowed.contains(&connection.from.equipment);
                let to = allowed.contains(&connection.to.equipment);
                if from != to {
                    let endpoint = if from {
                        &connection.from
                    } else {
                        &connection.to
                    };
                    if !endpoints.contains(endpoint) {
                        endpoints.push(endpoint.clone());
                    }
                }
            }
        }
        specs.push(Spec {
            id: system.id.clone(),
            label: system.name.clone(),
            kind: EditorKind::System,
            style: "logicalSystem".into(),
            class: "System".into(),
            members: system.members.clone(),
            descendants,
            assembly: system.assembly_equipment_id.clone(),
            fallback: system.layout.clone().unwrap_or(Point { x: 80.0, y: 80.0 }),
            endpoints,
        });
    }
    for zone in doc.semantic_zones.iter().flatten() {
        specs.push(Spec {
            id: zone.id.clone(),
            label: zone.name.clone(),
            kind: EditorKind::SemanticZone,
            style: "semanticZone".into(),
            class: "Zone".into(),
            members: zone.domain_spaces.clone(),
            descendants: zone.domain_spaces.clone(),
            assembly: None,
            fallback: zone.layout.clone().unwrap_or(Point { x: 80.0, y: 80.0 }),
            endpoints: vec![],
        });
    }
    for group in doc.brick_groups.iter().flatten() {
        let members = crate::brick_groups::drawable_members(doc, &group.members);
        let descendants = movement::closure(&value, &[group.id.clone()])
            .into_iter()
            .filter(|id| id != &group.id)
            .collect();
        specs.push(Spec {
            id: group.id.clone(),
            label: group.name.clone(),
            kind: EditorKind::BrickGroup,
            style: "brickGroup".into(),
            class: group
                .class_iri
                .rsplit(['#', '/'])
                .next()
                .unwrap_or("Brick container")
                .into(),
            members,
            descendants,
            assembly: None,
            fallback: Point { x: 80.0, y: 80.0 },
            endpoints: vec![],
        });
    }
    specs.sort_by(|a, b| a.id.cmp(&b.id));
    specs
}

pub(super) fn frames(
    doc: &ProjectDocument,
    nodes: &[EditorNode],
) -> Result<Vec<EditorFrame>, Diagnostic> {
    let specs = specs(doc, nodes);
    let index: BTreeMap<_, _> = specs
        .iter()
        .enumerate()
        .map(|(i, spec)| (spec.id.clone(), i))
        .collect();
    let mut finished: BTreeMap<String, Rect> = BTreeMap::new();
    let mut active = BTreeSet::new();
    fn enclosure(
        id: &str,
        specs: &[Spec],
        index: &BTreeMap<String, usize>,
        nodes: &[EditorNode],
        finished: &mut BTreeMap<String, Rect>,
        active: &mut BTreeSet<String>,
    ) -> Result<Rect, Diagnostic> {
        if let Some(rect) = finished.get(id) {
            return Ok(rect.clone());
        }
        if !active.insert(id.into()) {
            return Err(super::records::error(
                "EditorContainmentCycle",
                "Break the containment or membership cycle before laying out this group.",
                vec![id.into()],
            ));
        }
        let spec = &specs[index[id]];
        let mut child_bounds = Vec::new();
        for member in &spec.members {
            if index.contains_key(member) {
                child_bounds.push(enclosure(member, specs, index, nodes, finished, active)?);
            } else if let Some(node) = nodes
                .iter()
                .find(|node| node.target.id == *member && !node.hidden)
            {
                child_bounds.push(node.bounds.clone());
            }
        }
        // A legacy logical wrapper may name a hidden aggregate directly.
        if child_bounds.is_empty() {
            for node in nodes
                .iter()
                .filter(|node| spec.descendants.contains(&node.target.id) && !node.hidden)
            {
                child_bounds.push(node.bounds.clone());
            }
        }
        let (rect, _) = super::frame_padding::enclosure(
            child_bounds,
            &format!("{} · {}", spec.label, spec.class),
            &spec.fallback,
            nodes,
            &spec.descendants,
            &spec.id,
        );
        active.remove(id);
        finished.insert(id.into(), rect.clone());
        Ok(rect)
    }
    for spec in &specs {
        enclosure(&spec.id, &specs, &index, nodes, &mut finished, &mut active)?;
    }
    let mut result = Vec::new();
    for spec in specs {
        let bounds = finished[&spec.id].clone();
        let header_lines = super::frame_padding::header_lines(
            &format!("{} · {}", spec.label, spec.class),
            bounds.width,
        );
        let mut allowed: BTreeSet<_> = spec.descendants.iter().cloned().collect();
        if spec.kind == EditorKind::Equipment {
            allowed.insert(spec.id.clone());
        }
        let mut boundaries = Vec::new();
        for (endpoint_index, endpoint) in spec.endpoints.iter().enumerate() {
            let Some(port) = port(doc, endpoint) else {
                continue;
            };
            let aliases = aliases(doc, endpoint, &allowed);
            let leaves: Vec<_> = aliases
                .iter()
                .filter_map(|alias| {
                    nodes
                        .iter()
                        .find(|node| node.target.id == alias.equipment && !node.hidden)
                        .and_then(|node| node.ports.iter().find(|port| port.endpoint == *alias))
                })
                .collect();
            let outlet = port.role == "outlet";
            let bottom = spec.kind == EditorKind::Equipment
                && s223_model::medium_family(&port.medium) == "water";
            let normal = if bottom {
                Point { x: 0.0, y: 1.0 }
            } else {
                Point {
                    x: if outlet { 1.0 } else { -1.0 },
                    y: 0.0,
                }
            };
            let average = if leaves.is_empty() {
                let same_side = |point: &&Endpoint| {
                    self::port(doc, point).is_some_and(|candidate| {
                        if bottom {
                            s223_model::medium_family(&candidate.medium) == "water"
                        } else {
                            candidate.role == port.role
                                && s223_model::medium_family(&candidate.medium) != "water"
                        }
                    })
                };
                let count = spec.endpoints.iter().filter(same_side).count();
                let index = spec.endpoints[..endpoint_index]
                    .iter()
                    .filter(same_side)
                    .count();
                if bottom {
                    bounds.x
                        + 24.0
                        + (index + 1) as f64 * (bounds.width - 48.0).max(1.0) / (count + 1) as f64
                } else {
                    bounds.y
                        + 70.0
                        + (index + 1) as f64 * (bounds.height - 88.0).max(1.0) / (count + 1) as f64
                }
            } else {
                leaves
                    .iter()
                    .map(|port| if bottom { port.point.x } else { port.point.y })
                    .sum::<f64>()
                    / leaves.len() as f64
            };
            let point = if bottom {
                Point {
                    x: average.clamp(bounds.x + 24.0, bounds.x + bounds.width - 24.0),
                    y: bounds.y + bounds.height,
                }
            } else {
                Point {
                    x: if outlet {
                        bounds.x + bounds.width
                    } else {
                        bounds.x
                    },
                    y: average.clamp(bounds.y + 70.0, bounds.y + bounds.height - 18.0),
                }
            };
            let paths = leaves
                .iter()
                .map(|leaf| {
                    vec![
                        leaf.point.clone(),
                        Point {
                            x: point.x - leaf.normal.x * 20.0,
                            y: leaf.point.y,
                        },
                        Point {
                            x: point.x - leaf.normal.x * 20.0,
                            y: point.y,
                        },
                        point.clone(),
                    ]
                })
                .collect();
            boundaries.push(EditorBoundary {
                endpoint: endpoint.clone(),
                source_id: crate::resource_iri(doc, &endpoint_key(endpoint)),
                direction: port.role.clone(),
                point,
                normal,
                aliases,
                paths,
            });
        }
        result.push(EditorFrame {
            target: target(spec.kind.clone(), &spec.id),
            source_id: if spec.kind == EditorKind::BrickGroup {
                crate::brick_groups::brick_group_iri(doc, &spec.id)
            } else {
                crate::resource_iri(doc, &spec.id)
            },
            header_lines,
            kind: spec.style,
            label: spec.label,
            type_label: spec.class,
            members: spec.members,
            descendants: spec.descendants,
            assembly: spec.assembly,
            bounds,
            boundaries,
        });
    }
    result.sort_by(|a, b| {
        (a.bounds.width * a.bounds.height).total_cmp(&(b.bounds.width * b.bounds.height))
    });
    Ok(result)
}
