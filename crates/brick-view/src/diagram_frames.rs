//! Geometry for expanded actual Brick/REC containers.
use crate::{BrickDiagramFrame, BrickDiagramNode, Container};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn frames_for(
    containers: &BTreeMap<&str, &Container>,
    expanded: &BTreeSet<String>,
    membership: &BTreeMap<String, BTreeSet<String>>,
    nodes: &[BrickDiagramNode],
) -> Vec<BrickDiagramFrame> {
    let mut frames = Vec::new();
    for id in expanded {
        let Some(container) = containers.get(id.as_str()) else {
            continue;
        };
        let own = nodes.iter().find(|node| node.source_id == *id);
        let point_rows = own.map(|node| node.point_rows.clone()).unwrap_or_default();
        let descendants = crate::diagram_layout::descendants(id, membership);
        let members = nodes
            .iter()
            .filter(|node| descendants.contains(&node.source_id) && node.source_id != *id)
            .collect::<Vec<_>>();
        if members.is_empty() {
            continue;
        }
        let x = members
            .iter()
            .map(|node| node.x)
            .fold(f64::INFINITY, f64::min)
            - 24.0;
        let y = members
            .iter()
            .map(|node| node.y)
            .fold(f64::INFINITY, f64::min)
            - 40.0
            - point_rows.len() as f64 * 20.0;
        let right = members
            .iter()
            .map(|node| node.x + node.width)
            .fold(f64::NEG_INFINITY, f64::max)
            + 24.0;
        let bottom = members
            .iter()
            .map(|node| node.y + node.height)
            .fold(f64::NEG_INFINITY, f64::max)
            + 24.0;
        let header_width = crate::diagram_layout::text_width(&format!(
            "{} · {}",
            container.label,
            crate::diagram_layout::class_label(&container.class_iri)
        ));
        frames.push(BrickDiagramFrame {
            source_id: container.source_id.clone(),
            original_iri: container.source_id.clone(),
            class_iri: container.class_iri.clone(),
            class_label: crate::diagram_layout::class_label(&container.class_iri),
            label: container.label.clone(),
            member_ids: container.members.clone(),
            point_rows,
            x,
            y,
            width: (right - x)
                .max(header_width + 24.0)
                .max(own.map(|node| node.width + 28.0).unwrap_or(0.0)),
            height: bottom - y,
        });
    }
    frames.sort_by(|a, b| a.source_id.cmp(&b.source_id));
    frames
}

/// Replace each expanded body with its frame while retaining terminal geometry.
pub(super) fn prepare(
    containers: &BTreeMap<&str, &Container>,
    expanded: &BTreeSet<String>,
    membership: &BTreeMap<String, BTreeSet<String>>,
    nodes: &mut Vec<BrickDiagramNode>,
    positions: &mut BTreeMap<String, (f64, f64, f64, f64)>,
) -> Vec<BrickDiagramFrame> {
    let padding = nodes
        .iter()
        .filter(|node| expanded.contains(&node.source_id))
        .map(|node| node.point_rows.len() * 20)
        .max()
        .unwrap_or(0) as f64;
    for node in nodes.iter_mut() {
        node.y += padding;
    }
    for position in positions.values_mut() {
        position.1 += padding;
    }
    let frames = frames_for(containers, expanded, membership, nodes);
    for frame in &frames {
        positions.insert(
            frame.source_id.clone(),
            (frame.x, frame.y, frame.width, frame.height),
        );
    }
    nodes.retain(|node| !frames.iter().any(|frame| frame.source_id == node.source_id));
    frames
}
