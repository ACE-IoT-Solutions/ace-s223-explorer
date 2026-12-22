//! Independent hierarchical flow layout over records derived exclusively from RDF.
//! No authored editor coordinates, route vertices or sourceProject JSON are read.
use pid_model::{Endpoint, Point, ProjectDocument};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone)]
pub(super) struct Block {
    pub(super) media: BTreeMap<String, usize>,
    pub(super) width: f64,
    pub(super) height: f64,
    pub(super) positions: BTreeMap<String, Point>,
}
impl Block {
    pub(super) fn translate(&mut self, x: f64, y: f64) {
        for point in self.positions.values_mut() {
            point.x += x;
            point.y += y;
        }
    }
}
fn port<'a>(doc: &'a ProjectDocument, endpoint: &Endpoint) -> Option<&'a pid_model::Port> {
    doc.equipment
        .iter()
        .find(|e| e.id == endpoint.equipment)?
        .ports
        .iter()
        .find(|p| p.id == endpoint.port)
}
fn returning(doc: &ProjectDocument, endpoint: &Endpoint) -> bool {
    let mut next = Some(endpoint.clone());
    let mut seen = BTreeSet::new();
    while let Some(endpoint) = next {
        if !seen.insert(format!("{}:{}", endpoint.equipment, endpoint.port)) {
            break;
        }
        let Some(port) = port(doc, &endpoint) else {
            break;
        };
        if port
            .semantic_role_name()
            .is_some_and(|role| matches!(role, "Role-Return" | "Role-Exhaust" | "Role-Relief"))
        {
            return true;
        }
        next = port.maps_to.clone();
    }
    false
}
fn child(doc: &ProjectDocument, id: &str, parent: Option<&str>) -> Option<String> {
    let mut current = id;
    let mut seen = BTreeSet::new();
    loop {
        if !seen.insert(current.to_owned()) {
            return None;
        }
        let equipment = doc.equipment.iter().find(|e| e.id == current)?;
        if equipment.contained_in.as_deref() == parent {
            return Some(current.into());
        }
        current = equipment.contained_in.as_deref()?;
    }
}
fn leaves(doc: &ProjectDocument, endpoint: &Endpoint) -> Vec<Endpoint> {
    let mut pending = vec![endpoint.clone()];
    let mut seen = BTreeSet::new();
    let mut result = Vec::new();
    while let Some(current) = pending.pop() {
        if !seen.insert((current.equipment.clone(), current.port.clone())) {
            continue;
        }
        let inner: Vec<_> = doc
            .equipment
            .iter()
            .flat_map(|e| {
                e.ports
                    .iter()
                    .filter(|&p| (p.maps_to.as_ref() == Some(&current)))
                    .map(|p| Endpoint {
                        equipment: e.id.clone(),
                        port: p.id.clone(),
                    })
            })
            .collect();
        if inner.is_empty() {
            result.push(current);
        } else {
            pending.extend(inner);
        }
    }
    result.sort_by(|a, b| (&a.equipment, &a.port).cmp(&(&b.equipment, &b.port)));
    result
}

fn scope(
    doc: &ProjectDocument,
    parent: Option<&str>,
    visiting: &mut BTreeSet<String>,
    variant: usize,
) -> Block {
    let mut children: Vec<_> = doc
        .equipment
        .iter()
        .filter(|e| e.contained_in.as_deref() == parent)
        .collect();
    children.sort_by(|a, b| a.id.cmp(&b.id));
    let mut blocks = BTreeMap::new();
    for equipment in &children {
        let mut block = if visiting.insert(equipment.id.clone()) {
            let result = if doc
                .equipment
                .iter()
                .any(|e| e.contained_in.as_deref() == Some(&equipment.id))
            {
                scope(doc, Some(&equipment.id), visiting, variant)
            } else {
                Block {
                    media: equipment
                        .ports
                        .iter()
                        .map(|p| p.medium.clone())
                        .collect::<BTreeSet<_>>()
                        .into_iter()
                        .map(|m| (m, 1))
                        .collect(),
                    width: (equipment.name.chars().count() as f64 * 8.0).max(100.0),
                    height: 76.0,
                    positions: BTreeMap::new(),
                }
            };
            visiting.remove(&equipment.id);
            let mut result = result;
            if !result.positions.is_empty() {
                result.width = result
                    .width
                    .max(128. + equipment.name.chars().count() as f64 * 16.);
            }
            result
        } else {
            Block {
                media: BTreeMap::new(),
                width: 140.,
                height: 90.,
                positions: BTreeMap::new(),
            }
        };
        block
            .positions
            .insert(equipment.id.clone(), Point { x: 0., y: 0. });
        blocks.insert(equipment.id.clone(), block);
    }
    let mut edges = Vec::new();
    for edge in &doc.connections {
        for endpoint in std::iter::once(&edge.to).chain(edge.branches.iter().flatten()) {
            for from in leaves(doc, &edge.from) {
                for to in leaves(doc, endpoint) {
                    let (Some(a), Some(b)) = (
                        child(doc, &from.equipment, parent),
                        child(doc, &to.equipment, parent),
                    ) else {
                        continue;
                    };
                    if a == b {
                        continue;
                    }
                    edges.push(super::layout_graph::Edge {
                        from: a,
                        to: b,
                        from_leaf: from.equipment.clone(),
                        to_leaf: to.equipment,
                        medium: port(doc, &edge.from)
                            .map(|p| p.medium.clone())
                            .unwrap_or_default(),
                        feedback: returning(doc, &edge.from) || returning(doc, &edge.to),
                    });
                }
            }
        }
    }
    let mut links = Vec::new();
    for sensor in &doc.sensors {
        if let Some(location) = sensor.observation_location.as_deref() {
            let endpoint = location.split_once(':').map(|(equipment, port)| Endpoint {
                equipment: equipment.into(),
                port: port.into(),
            });
            let owners = endpoint
                .as_ref()
                .map(|p| leaves(doc, p))
                .unwrap_or_else(|| {
                    vec![Endpoint {
                        equipment: location.into(),
                        port: String::new(),
                    }]
                });
            for owner in owners {
                if let (Some(a), Some(b)) = (
                    child(doc, &sensor.equipment, parent),
                    child(doc, &owner.equipment, parent),
                ) {
                    if a != b {
                        links.push((a, b, owner.equipment));
                    }
                }
            }
        }
    }
    for equipment in &doc.equipment {
        if let Some(target) = equipment.actuates.as_deref() {
            if let (Some(a), Some(b)) = (
                child(doc, &equipment.id, parent),
                child(doc, target, parent),
            ) {
                if a != b {
                    links.push((a, b, target.into()));
                }
            }
        }
    }
    super::layout_place::place(blocks, &edges, &links, parent.is_some(), variant)
}

pub(super) fn arrange(graph: &s223_rdf::Graph, doc: &mut ProjectDocument, variant: usize) {
    let presentation = super::layout_systems::scopes(graph, doc);
    let block = scope(&presentation, None, &mut BTreeSet::new(), variant);
    for equipment in &mut doc.equipment {
        equipment.layout = block
            .positions
            .get(&equipment.id)
            .cloned()
            .unwrap_or(Point { x: 70., y: 80. });
    }
    for connection in &mut doc.connections {
        connection.route.clear();
    }
    for block in &mut doc.function_blocks {
        block.layout = None;
    }
}
