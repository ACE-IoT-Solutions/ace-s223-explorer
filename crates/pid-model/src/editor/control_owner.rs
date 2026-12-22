//! Exact semantic owner anchors for native control-property bindings.
use super::{
    routing::{Rect, Terminal},
    state_types::{EditorFrame, EditorLine, EditorNode},
    types::{EditorKind, EditorTarget},
};
use crate::{Point, ProjectDocument};

pub(super) struct OwnerAnchor {
    pub target: EditorTarget,
    pub canvas_id: Option<String>,
    pub terminal: Terminal,
}

/// Return the real drawable owner id without inventing a location or CP.
pub(super) fn canvas_id(doc: &ProjectDocument, key: &str) -> Option<String> {
    if let Some((equipment, port)) = key.split_once(':') {
        return doc
            .equipment
            .iter()
            .any(|item| item.id == equipment && item.ports.iter().any(|p| p.id == port))
            .then(|| equipment.to_owned());
    }
    doc.equipment
        .iter()
        .any(|item| item.id == key)
        .then(|| key.to_owned())
        .or_else(|| {
            doc.connections
                .iter()
                .any(|item| item.id == key)
                .then(|| key.to_owned())
        })
        .or_else(|| {
            doc.zones
                .iter()
                .any(|item| item.id == key)
                .then(|| key.to_owned())
        })
        .or_else(|| {
            doc.systems
                .iter()
                .flatten()
                .any(|item| item.id == key)
                .then(|| key.to_owned())
        })
        .or_else(|| {
            doc.semantic_zones
                .iter()
                .flatten()
                .any(|item| item.id == key)
                .then(|| key.to_owned())
        })
}

fn port_target(equipment: &str, port: &str) -> EditorTarget {
    EditorTarget {
        kind: EditorKind::Port,
        id: port.into(),
        owner: Some(equipment.into()),
    }
}

fn body_terminal(bounds: &Rect) -> Terminal {
    Terminal {
        point: Point {
            x: bounds.x + bounds.width / 2.0,
            y: bounds.y + bounds.height,
        },
        normal: Point { x: 0.0, y: 1.0 },
        body: bounds.clone(),
    }
}

pub(super) fn polyline_midpoint(points: &[Point]) -> Option<(Point, Point)> {
    let length = points
        .windows(2)
        .map(|segment| (segment[1].x - segment[0].x).abs() + (segment[1].y - segment[0].y).abs())
        .sum::<f64>();
    if points.len() < 2 || !length.is_finite() || length <= 0.0 {
        return None;
    }
    let mut remaining = length / 2.0;
    for segment in points.windows(2) {
        let (a, b) = (&segment[0], &segment[1]);
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let span = dx.abs() + dy.abs();
        if span == 0.0 {
            continue;
        }
        if remaining <= span {
            let fraction = remaining / span;
            let point = Point {
                x: a.x + fraction * dx,
                y: a.y + fraction * dy,
            };
            let normal = if dx.abs() >= dy.abs() {
                Point { x: 0.0, y: 1.0 }
            } else {
                Point { x: 1.0, y: 0.0 }
            };
            return Some((point, normal));
        }
        remaining -= span;
    }
    None
}

fn crosses_rect(start: &Point, end: &Point, bounds: &Rect) -> bool {
    let rect = Rect {
        x: bounds.x - 12.0,
        y: bounds.y - 12.0,
        width: bounds.width + 24.0,
        height: bounds.height + 24.0,
    };
    if start.x == end.x {
        start.x > rect.x
            && start.x < rect.x + rect.width
            && start.y.max(end.y) > rect.y
            && start.y.min(end.y) < rect.y + rect.height
    } else {
        start.y > rect.y
            && start.y < rect.y + rect.height
            && start.x.max(end.x) > rect.x
            && start.x.min(end.x) < rect.x + rect.width
    }
}

fn connection_exit_normal(
    point: &Point,
    normal: &Point,
    line: &EditorLine,
    nodes: &[EditorNode],
    frames: &[EditorFrame],
) -> Point {
    let connection_frame = |frame: &EditorFrame| {
        let contains = |id: &str| {
            frame.target.id == id
                || frame.assembly.as_deref() == Some(id)
                || frame.descendants.iter().any(|member| member == id)
        };
        contains(&line.from.equipment) && contains(&line.to.equipment)
    };
    let obstacles = nodes
        .iter()
        .filter(|node| !node.hidden)
        .map(|node| node.bounds.clone())
        .chain(
            frames
                .iter()
                .filter(|frame| frame.kind == "physicalAssembly" && !connection_frame(frame))
                .map(|frame| frame.bounds.clone()),
        )
        .collect::<Vec<_>>();
    for step in [20.0, 1.0] {
        for candidate in [
            normal.clone(),
            Point {
                x: -normal.x,
                y: -normal.y,
            },
        ] {
            let end = Point {
                x: point.x + candidate.x * step,
                y: point.y + candidate.y * step,
            };
            if obstacles
                .iter()
                .all(|obstacle| !crosses_rect(point, &end, obstacle))
            {
                return candidate;
            }
        }
    }
    normal.clone()
}

/// Resolve an authored owner key to its own body edge or exact CP/alias boundary.
pub(super) fn resolve(
    _doc: &ProjectDocument,
    key: &str,
    nodes: &[EditorNode],
    frames: &[EditorFrame],
    lines: &[EditorLine],
) -> Option<OwnerAnchor> {
    if let Some((equipment, port)) = key.split_once(':') {
        let endpoint = crate::Endpoint {
            equipment: equipment.into(),
            port: port.into(),
        };
        if let Some((frame, boundary)) = frames
            .iter()
            .filter(|frame| frame.kind == "physicalAssembly" || frame.assembly.is_some())
            .filter_map(|frame| {
                frame
                    .boundaries
                    .iter()
                    .find(|boundary| {
                        boundary.endpoint == endpoint || boundary.aliases.contains(&endpoint)
                    })
                    .map(|boundary| (frame, boundary))
            })
            .last()
        {
            return Some(OwnerAnchor {
                target: port_target(equipment, port),
                canvas_id: Some(frame.target.id.clone()),
                terminal: Terminal {
                    point: boundary.point.clone(),
                    normal: boundary.normal.clone(),
                    body: frame.bounds.clone(),
                },
            });
        }
        let node = nodes
            .iter()
            .find(|node| node.target.id == equipment && !node.hidden)?;
        let port = node.ports.iter().find(|item| item.endpoint == endpoint)?;
        return Some(OwnerAnchor {
            target: port_target(equipment, &endpoint.port),
            canvas_id: Some(equipment.into()),
            terminal: Terminal {
                point: port.point.clone(),
                normal: port.normal.clone(),
                body: node.bounds.clone(),
            },
        });
    }

    if let Some(node) = nodes
        .iter()
        .find(|node| node.target.id == key && !node.hidden)
    {
        return Some(OwnerAnchor {
            target: node.target.clone(),
            canvas_id: Some(node.target.id.clone()),
            terminal: body_terminal(&node.bounds),
        });
    }
    if let Some(frame) = frames.iter().find(|frame| frame.target.id == key) {
        return Some(OwnerAnchor {
            target: frame.target.clone(),
            canvas_id: Some(frame.target.id.clone()),
            terminal: if frame.kind == "logicalSystem" && frame.assembly.is_none() {
                // A logical Property belongs to the group annotation, not an
                // invented physical body edge that can cover unrelated cards.
                let point = Point {
                    x: frame.bounds.x + frame.bounds.width / 2.0,
                    y: frame.bounds.y,
                };
                Terminal {
                    body: Rect {
                        x: point.x,
                        y: point.y,
                        width: 0.0,
                        height: 0.0,
                    },
                    point,
                    normal: Point { x: 0.0, y: -1.0 },
                }
            } else {
                body_terminal(&frame.bounds)
            },
        });
    }
    if let Some(line) = lines.iter().find(|line| line.id == key) {
        let (point, normal) = polyline_midpoint(&line.points)?;
        let normal = connection_exit_normal(&point, &normal, line, nodes, frames);
        return Some(OwnerAnchor {
            target: EditorTarget {
                kind: EditorKind::Connection,
                id: key.into(),
                owner: None,
            },
            canvas_id: Some(key.into()),
            terminal: Terminal {
                point: point.clone(),
                normal,
                body: Rect {
                    x: point.x,
                    y: point.y,
                    width: 0.0,
                    height: 0.0,
                },
            },
        });
    }
    // A hidden member without an exact aliased CP has no honest body anchor.
    // Keep the semantic owner unresolved instead of routing to its container.
    None
}
