//! Default palette placement keeps new standalone records outside current nodes and frames.
use super::{geometry, routing::Rect};
use crate::Point;
use serde_json::Value;
pub(super) fn point(document: &Value) -> Point {
    point_for_size(document, geometry::NODE_WIDTH, geometry::NODE_HEIGHT)
}
/// Choose a free top-left for the actual new drawable footprint, not an assumed card.
pub(super) fn point_for_size(document: &Value, width: f64, height: f64) -> Point {
    let mut clean = document.clone();
    clean
        .as_object_mut()
        .expect("document object")
        .remove("_editorReservations");
    let typed = serde_json::from_value(clean).expect("current typed document");
    let nodes = geometry::nodes(&typed);
    let mut obstacles: Vec<Rect> = nodes
        .iter()
        .filter(|node| !node.hidden)
        .map(|node| node.bounds.clone())
        .collect();
    if let Ok(frames) = super::frames::frames(&typed, &nodes) {
        obstacles.extend(frames.into_iter().map(|frame| frame.bounds));
    }
    let clear = |x: f64, y: f64| {
        obstacles.iter().all(|body| {
            x + width + 24.0 <= body.x
                || x >= body.x + body.width + 24.0
                || y + height + 24.0 <= body.y
                || y >= body.y + body.height + 24.0
        })
    };
    for row in 0..24 {
        for column in 0..12 {
            let (x, y) = (40.0 + column as f64 * 220.0, 80.0 + row as f64 * 150.0);
            if clear(x, y) {
                return Point { x, y };
            }
        }
    }
    Point {
        x: obstacles
            .iter()
            .map(|body| body.x + body.width)
            .fold(0.0, f64::max)
            + 80.0,
        y: 80.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn large_empty_frame_does_not_overlap_existing_physical_frames() {
        let doc: crate::ProjectDocument =
            crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap();
        let value = serde_json::to_value(&doc).unwrap();
        let point = point_for_size(&value, 640.0, 300.0);
        let nodes = geometry::nodes(&doc);
        let frames = super::super::frames::frames(&doc, &nodes).unwrap();
        for bounds in nodes
            .iter()
            .filter(|node| !node.hidden)
            .map(|node| &node.bounds)
            .chain(frames.iter().map(|frame| &frame.bounds))
        {
            assert!(
                point.x + 640.0 + 24.0 <= bounds.x
                    || point.x >= bounds.x + bounds.width + 24.0
                    || point.y + 300.0 + 24.0 <= bounds.y
                    || point.y >= bounds.y + bounds.height + 24.0
            );
        }
    }
}

#[cfg(test)]
mod zone_placement_tests {
    use crate::editor::*;
    #[test]
    fn repeated_new_zones_use_the_completed_frame_footprint_in_occupied_projects() {
        let mut doc =
            crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap();
        for _ in 0..3 {
            let before = state(&doc, None);
            let change = apply_operation(&EditorRequest {
                document: doc.clone(),
                operation: EditorOperation::Create {
                    kind: EditorKind::SemanticZone,
                    options: CreateOptions::default(),
                },
            });
            assert!(change.applied, "{:?}", change.diagnostics);
            let after = state(&change.document, None);
            let id = change.created.unwrap().id;
            let frame = after.frames.iter().find(|f| f.target.id == id).unwrap();
            for bounds in before
                .nodes
                .iter()
                .filter(|n| !n.hidden)
                .map(|n| &n.bounds)
                .chain(before.frames.iter().map(|f| &f.bounds))
            {
                assert!(
                    frame.bounds.x + frame.bounds.width + 24.0 <= bounds.x
                        || frame.bounds.x >= bounds.x + bounds.width + 24.0
                        || frame.bounds.y + frame.bounds.height + 24.0 <= bounds.y
                        || frame.bounds.y >= bounds.y + bounds.height + 24.0,
                    "new Zone {id} overlaps previous footprint"
                );
            }
            doc = change.document;
        }
    }
}
