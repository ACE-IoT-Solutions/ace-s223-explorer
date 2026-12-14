//! Shared native node geometry. The browser applies only camera/screen transforms.
use super::{records::target, routing::Rect, state_types::*, types::EditorKind};
use crate::{Endpoint, Point, ProjectDocument};

/// Shared symbol footprint, used by the authoring and generated renderers.
pub const NODE_WIDTH: f64 = 154.0;
/// Shared symbol footprint height; all physical ports remain inside this body.
pub const NODE_HEIGHT: f64 = 94.0;

pub(super) fn nodes(document: &ProjectDocument) -> Vec<EditorNode> {
    let catalog = s223_model::equipment_catalog();
    let instrument_labels = crate::instrument_labels(document);
    let mut result: Vec<_> = document
        .equipment
        .iter()
        .map(|node| {
            let bounds = Rect {
                x: node.layout.x,
                y: node.layout.y,
                width: NODE_WIDTH,
                height: NODE_HEIGHT,
            };
            let ports = node
                .ports
                .iter()
                .enumerate()
                .map(|(index, port)| {
                    let endpoint = Endpoint {
                        equipment: node.id.clone(),
                        port: port.id.clone(),
                    };
                    let local = Point {
                        x: if port.role == "outlet" {
                            NODE_WIDTH
                        } else {
                            0.0
                        },
                        y: 40.0 + (index + 1) as f64 * 48.0 / (node.ports.len().max(1) + 1) as f64,
                    };
                    EditorPort {
                        source_id: crate::resource_iri(
                            document,
                            &format!("{}:{}", node.id, port.id),
                        ),
                        endpoint,
                        label: port.id.clone(),
                        direction: port.role.clone(),
                        medium: port.medium.clone(),
                        semantic_role: port.semantic_role.clone(),
                        properties: document
                            .properties
                            .iter()
                            .filter(|p| p.owner == format!("{}:{}", node.id, port.id))
                            .map(|p| {
                                format!(
                                    "{} · {}",
                                    p.name,
                                    p.unit.rsplit('/').next().unwrap_or(&p.unit)
                                )
                            })
                            .collect(),
                        point: Point {
                            x: bounds.x + local.x,
                            y: bounds.y + local.y,
                        },
                        local,
                        normal: Point {
                            x: if port.role == "outlet" { 1.0 } else { -1.0 },
                            y: 0.0,
                        },
                    }
                })
                .collect();
            let label = catalog
                .iter()
                .find(|entry| entry.id == node.template)
                .map(|entry| entry.s223_class.clone())
                .unwrap_or_else(|| node.template.clone());
            let hidden = node.brick_class_iri.is_some()
                || document
                    .equipment
                    .iter()
                    .any(|child| child.contained_in.as_deref() == Some(&node.id));
            EditorNode {
                target: target(EditorKind::Equipment, &node.id),
                source_id: crate::resource_iri(document, &node.id),
                label: node.name.clone(),
                annotations: node
                    .roles
                    .iter()
                    .flatten()
                    .cloned()
                    .chain(
                        document
                            .properties
                            .iter()
                            .filter(|p| {
                                p.owner == node.id || p.owner.starts_with(&format!("{}:", node.id))
                            })
                            .map(|p| {
                                format!(
                                    "{} · {} · {}",
                                    p.name,
                                    p.quantity_kind
                                        .rsplit('/')
                                        .next()
                                        .unwrap_or(&p.quantity_kind),
                                    p.unit.rsplit('/').next().unwrap_or(&p.unit)
                                )
                            }),
                    )
                    .collect(),
                svg: super::symbols::symbol_svg_with_annotations(
                    &label,
                    &node.name,
                    instrument_labels.sensors.get(&node.id),
                    instrument_labels
                        .controllers
                        .get(&node.id)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]),
                ),
                type_label: label,
                bounds,
                hidden,
                ports,
            }
        })
        .collect();
    for system in document.systems.iter().flatten() {
        if let Some(assembly) = &system.assembly_equipment_id {
            if let Some(node) = result.iter_mut().find(|node| &node.target.id == assembly) {
                node.hidden = true;
            }
        }
    }
    result
}

pub(super) fn bounds(
    rectangles: impl Iterator<Item = Rect>,
    padding: f64,
    header: f64,
    fallback: &Point,
    label: &str,
) -> Rect {
    let rectangles: Vec<_> = rectangles.collect();
    if rectangles.is_empty() {
        return Rect {
            x: fallback.x,
            y: fallback.y,
            width: (label.chars().count() as f64 * 10.0 + 100.0).max(240.0),
            height: 180.0,
        };
    }
    let x = rectangles.iter().map(|r| r.x).fold(f64::INFINITY, f64::min) - padding;
    let y = rectangles.iter().map(|r| r.y).fold(f64::INFINITY, f64::min) - header;
    let right = rectangles
        .iter()
        .map(|r| r.x + r.width)
        .fold(f64::NEG_INFINITY, f64::max)
        + padding;
    let bottom = rectangles
        .iter()
        .map(|r| r.y + r.height)
        .fold(f64::NEG_INFINITY, f64::max)
        + padding;
    Rect {
        x,
        y,
        width: (right - x).max(label.chars().count() as f64 * 10.0 + 100.0),
        height: bottom - y,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_coil_port_is_inside_the_shared_body() {
        let document: ProjectDocument =
            serde_json::from_str(include_str!("../../../../examples/single-duct-vav.json"))
                .unwrap();
        let coil = nodes(&document)
            .into_iter()
            .find(|node| node.target.id == "coil")
            .unwrap();
        assert!(coil.ports.len() >= 4);
        for port in coil.ports {
            assert!((40.0..NODE_HEIGHT).contains(&port.local.y));
            assert!(
                port.point.x >= coil.bounds.x && port.point.x <= coil.bounds.x + coil.bounds.width
            );
        }
    }
}
