//! Native session, inspector layout and authored-waypoint operations.
use super::{geometry, records::*, types::*};
use crate::{Diagnostic, Point, ProjectDocument};
use serde_json::{json, Value};

pub(super) fn empty() -> ProjectDocument {
    serde_json::from_value(json!({"schema":"pid-project-v1","project":{"id":"untitled","name":"Untitled project"},"equipment":[],"connections":[],"zones":[],"properties":[],"sensors":[],"functionBlocks":[],"brickContainers":[]})).expect("native empty document")
}
fn origin(document: &ProjectDocument, id: &str) -> Result<Point, Diagnostic> {
    let nodes = geometry::nodes(document);
    let frames = super::frames::frames(document, &nodes)?;
    frames
        .iter()
        .find(|frame| frame.target.id == id)
        .map(|frame| Point {
            x: frame.bounds.x,
            y: frame.bounds.y,
        })
        .or_else(|| {
            nodes
                .iter()
                .find(|node| node.target.id == id)
                .map(|node| Point {
                    x: node.bounds.x,
                    y: node.bounds.y,
                })
        })
        .ok_or_else(|| {
            error(
                "EditorMissingTarget",
                "Choose a drawable movement target.",
                vec![id.into()],
            )
        })
}
pub(super) fn layout(
    document: &mut Value,
    target: &EditorTarget,
    field: &EditorField,
    value: &Value,
) -> Result<(), Diagnostic> {
    let coordinate = value.as_f64().filter(|v| v.is_finite()).ok_or_else(|| {
        error(
            "EditorInvalidPosition",
            "Enter a finite layout coordinate.",
            vec![target.id.clone()],
        )
    })?;
    let typed: ProjectDocument =
        serde_json::from_value(document.clone()).expect("current typed document");
    let current = origin(&typed, &target.id)?;
    let delta = if matches!(field, EditorField::LayoutX) {
        Point {
            x: coordinate - current.x,
            y: 0.0,
        }
    } else {
        Point {
            x: 0.0,
            y: coordinate - current.y,
        }
    };
    super::movement::translate(document, &[target.id.clone()], &delta, false)
}
pub(super) fn fields(
    document: &ProjectDocument,
    target: &EditorTarget,
) -> Vec<super::EditorFieldView> {
    let Ok(point) = origin(document, &target.id) else {
        return vec![];
    };
    [
        (EditorField::LayoutX, "Layout X", point.x),
        (EditorField::LayoutY, "Layout Y", point.y),
    ]
    .into_iter()
    .map(|(key, label, value)| {
        super::inspector::field(
            target,
            key,
            label,
            "number",
            json!(value),
            vec![],
            true,
            None,
        )
    })
    .collect()
}
pub(super) fn waypoint(
    document: &mut Value,
    id: &str,
    index: Option<usize>,
    point: Option<&Point>,
) -> Result<(), Diagnostic> {
    let target = target(EditorKind::Connection, id);
    if point.is_some_and(|point| !point.x.is_finite() || !point.y.is_finite()) {
        return Err(error(
            "EditorInvalidPosition",
            "Waypoints require finite world coordinates.",
            vec![id.into()],
        ));
    }
    let default = if index.is_none() && point.is_none() {
        let typed = serde_json::from_value(document.clone()).expect("typed document");
        let nodes = geometry::nodes(&typed);
        let frames = super::frames::frames(&typed, &nodes)?;
        let (lines, _) = super::lines::lines(&typed, &nodes, &frames);
        let line = lines.iter().find(|line| line.id == id).ok_or_else(|| {
            error(
                "EditorMissingTarget",
                "Choose an existing connection.",
                vec![id.into()],
            )
        })?;
        let pair = line.points.windows(2).max_by(|a, b| {
            let length = |p: &[Point]| (p[1].x - p[0].x).abs() + (p[1].y - p[0].y).abs();
            length(a).total_cmp(&length(b))
        });
        pair.map(|pair| Point {
            x: (pair[0].x + pair[1].x) / 2.0,
            y: (pair[0].y + pair[1].y) / 2.0,
        })
    } else {
        None
    };
    let record = record_mut(document, &target)?;
    let route = record["route"].as_array_mut().expect("typed route");
    match (index, point.or(default.as_ref())) {
        (Some(index), Some(point)) if index < route.len() => route[index] = json!(point),
        (Some(index), None) if index < route.len() => {
            route.remove(index);
        }
        (None, Some(point)) => route.push(json!(point)),
        _ => {
            return Err(error(
                "EditorInvalidWaypoint",
                "Choose an existing waypoint or a valid route segment.",
                vec![id.into()],
            ))
        }
    };
    Ok(())
}
