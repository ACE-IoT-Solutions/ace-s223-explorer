//! Explicit, atomic route recovery. Geometry changes never rewrite topology.
use super::{geometry, lines, routing::Rect, EditorNode};
use crate::{Diagnostic, Point, ProjectDocument};
use std::collections::BTreeSet;

const GAP: f64 = 24.0;
fn overlaps(a: &Rect, b: &Rect, gap: f64) -> bool {
    a.x < b.x + b.width + gap
        && a.x + a.width + gap > b.x
        && a.y < b.y + b.height + gap
        && a.y + a.height + gap > b.y
}
fn paths(document: &ProjectDocument) -> Result<BTreeSet<String>, Diagnostic> {
    let nodes = geometry::nodes(document);
    let frames = super::frames::frames(document, &nodes)?;
    let (lines, _) = lines::lines(document, &nodes, &frames);
    Ok(lines
        .into_iter()
        .filter(|l| l.points.len() >= 2)
        .map(|l| l.id)
        .collect())
}
/// Clear stale hints first. If geometry is still obstructed, try the shortest
/// axis separation of nearby bodies, keeping every previously valid connection.
/// No accepted candidate introduces another body overlap or silently drops a wire.
pub(super) fn repair(document: &ProjectDocument, id: &str) -> Result<ProjectDocument, Diagnostic> {
    let mut cleared = document.clone();
    let connection = cleared
        .connections
        .iter_mut()
        .find(|c| c.id == id)
        .ok_or_else(|| {
            super::records::error(
                "EditorMissingTarget",
                "Choose an existing connection.",
                vec![id.into()],
            )
        })?;
    connection.route.clear();
    let before = paths(document)?;
    let baseline = paths(&cleared)?;
    if baseline.contains(id) && before.is_subset(&baseline) {
        return Ok(cleared);
    }
    let nodes: Vec<EditorNode> = geometry::nodes(&cleared)
        .into_iter()
        .filter(|n| !n.hidden)
        .collect();
    let mut candidates = Vec::new();
    for node in &nodes {
        for other in nodes.iter().filter(|n| n.target.id != node.target.id) {
            if !overlaps(&node.bounds, &other.bounds, GAP) {
                continue;
            }
            let a = &node.bounds;
            let b = &other.bounds;
            for (dx, dy) in [
                (b.x - GAP - a.width - a.x, 0.0),
                (b.x + b.width + GAP - a.x, 0.0),
                (0.0, b.y - GAP - a.height - a.y),
                (0.0, b.y + b.height + GAP - a.y),
            ] {
                let moved = Rect {
                    x: a.x + dx,
                    y: a.y + dy,
                    ..a.clone()
                };
                if nodes.iter().any(|n| {
                    n.target.id != node.target.id && overlaps(&moved, &n.bounds, GAP - 0.01)
                }) {
                    continue;
                }
                candidates.push((
                    dx.abs() + dy.abs(),
                    node.target.id.clone(),
                    Point { x: dx, y: dy },
                ));
            }
        }
    }
    candidates.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.x.total_cmp(&b.2.x))
            .then_with(|| a.2.y.total_cmp(&b.2.y))
    });
    candidates.dedup_by(|a, b| a.1 == b.1 && a.2 == b.2);
    let protected: BTreeSet<_> = before.union(&baseline).cloned().collect();
    for (_, owner, delta) in candidates {
        let mut candidate = cleared.clone();
        let node = candidate
            .equipment
            .iter_mut()
            .find(|e| e.id == owner)
            .expect("visible equipment");
        node.layout.x += delta.x;
        node.layout.y += delta.y;
        let valid = paths(&candidate)?;
        if valid.contains(id) && protected.is_subset(&valid) {
            // Equipment/Connectable leaves are the only candidate targets. Hidden
            // container cards, System membership and physical parents stay intact.
            return Ok(candidate);
        }
    }
    Err(super::records::error(
        "EditorRouteRepairUnavailable",
        "No local spacing change can clear this connection without blocking another. Move the overlapping equipment farther apart or edit its waypoints; the model was left unchanged.",
        vec![id.into()],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reference() -> ProjectDocument {
        serde_json::from_str(include_str!("../../../../examples/single-duct-vav.json")).unwrap()
    }
    fn semantic(document: &ProjectDocument) -> serde_json::Value {
        let mut value = serde_json::to_value(document).unwrap();
        for node in value["equipment"].as_array_mut().unwrap() {
            node.as_object_mut().unwrap().remove("layout");
        }
        for line in value["connections"].as_array_mut().unwrap() {
            line.as_object_mut().unwrap().remove("route");
        }
        value
    }
    #[test]
    fn clears_obstructed_waypoint_without_moving_equipment() {
        let mut doc = reference();
        doc.connections
            .iter_mut()
            .find(|c| c.id == "c4")
            .unwrap()
            .route = vec![Point { x: 900.0, y: 280.0 }];
        assert!(!paths(&doc).unwrap().contains("c4"));
        let fixed = repair(&doc, "c4").unwrap();
        assert!(paths(&fixed).unwrap().contains("c4"));
        assert_eq!(doc.equipment, fixed.equipment);
        assert_eq!(semantic(&doc), semantic(&fixed));
    }
    #[test]
    fn clears_real_overlap_without_waypoints_and_preserves_all_other_routes() {
        let mut doc = reference();
        let valve = doc.equipment.iter_mut().find(|e| e.id == "valve").unwrap();
        valve.layout = Point {
            x: 1100.0,
            y: 360.0,
        };
        assert!(doc.connections.iter().all(|c| c.route.is_empty()));
        let before = paths(&doc).unwrap();
        assert!(!before.contains("c7"));
        let fixed = repair(&doc, "c7").unwrap();
        let after = paths(&fixed).unwrap();
        assert!(before.is_subset(&after));
        assert_eq!(after.len(), doc.connections.len());
        assert_eq!(semantic(&doc), semantic(&fixed));
        assert_eq!(
            doc.equipment
                .iter()
                .zip(&fixed.equipment)
                .filter(|(a, b)| a.layout != b.layout)
                .count(),
            1
        );
    }
    #[test]
    fn missing_connection_is_rejected() {
        assert!(repair(&reference(), "missing").is_err());
    }
}
