//! Instrument leaders retain exact observation/reference identity, independent of aliases.
use super::{
    routing::{self, Rect, RouteRequest, Terminal},
    state_types::*,
};
use crate::{Diagnostic, Endpoint, Point, ProjectDocument};
fn location(
    observer: &str,
    key: &str,
    nodes: &[EditorNode],
    frames: &[EditorFrame],
    lines: &[EditorLine],
) -> Option<Terminal> {
    if let Some((owner, port)) = key.split_once(':') {
        let endpoint = Endpoint {
            equipment: owner.into(),
            port: port.into(),
        };
        if let Some(frame) = frames
            .iter()
            .find(|frame| frame.assembly.as_deref() == Some(owner))
        {
            let anchor = frame
                .boundaries
                .iter()
                .find(|anchor| anchor.endpoint == endpoint)?;
            return Some(Terminal {
                point: anchor.point.clone(),
                normal: Point {
                    x: anchor.normal.x
                        * if frame.descendants.iter().any(|member| member == observer) {
                            -1.0
                        } else {
                            1.0
                        },
                    y: anchor.normal.y
                        * if frame.descendants.iter().any(|member| member == observer) {
                            -1.0
                        } else {
                            1.0
                        },
                },
                body: Rect {
                    x: anchor.point.x,
                    y: anchor.point.y,
                    width: 0.0,
                    height: 0.0,
                },
            });
        }
        let node = nodes.iter().find(|node| node.target.id == owner)?;
        let port = node.ports.iter().find(|port| port.endpoint == endpoint)?;
        return Some(Terminal {
            point: port.point.clone(),
            normal: port.normal.clone(),
            body: node.bounds.clone(),
        });
    }
    if let Some(frame) = frames.iter().find(|frame| frame.target.id == key) {
        let point = Point {
            x: frame.bounds.x + frame.bounds.width / 2.0,
            y: frame.bounds.y,
        };
        return Some(Terminal {
            point: point.clone(),
            normal: Point { x: 0.0, y: 1.0 },
            body: Rect {
                x: point.x,
                y: point.y,
                width: 0.0,
                height: 0.0,
            },
        });
    }
    if let Some(node) = nodes.iter().find(|node| node.target.id == key) {
        return Some(Terminal {
            point: Point {
                x: node.bounds.x + node.bounds.width / 2.0,
                y: node.bounds.y,
            },
            normal: Point { x: 0.0, y: -1.0 },
            body: node.bounds.clone(),
        });
    }
    let points = &lines.iter().find(|line| line.id == key)?.points;
    let point = points.get(points.len() / 2)?.clone();
    Some(Terminal {
        point: point.clone(),
        normal: Point { x: 0.0, y: -1.0 },
        body: Rect {
            x: point.x,
            y: point.y,
            width: 0.0,
            height: 0.0,
        },
    })
}

pub(super) fn leaders(
    doc: &ProjectDocument,
    nodes: &[EditorNode],
    frames: &[EditorFrame],
    lines: &[EditorLine],
) -> (Vec<EditorLeader>, Vec<Diagnostic>) {
    let mut result = Vec::new();
    let mut diagnostics = Vec::new();
    for sensor in &doc.sensors {
        let Some(node) = nodes
            .iter()
            .find(|node| node.target.id == sensor.equipment && !node.hidden)
        else {
            continue;
        };
        let observed = doc
            .properties
            .iter()
            .find(|property| property.id == sensor.observes);
        for (kind, location_key) in [
            (
                "observation",
                sensor
                    .observation_location
                    .as_ref()
                    .or(observed.map(|property| &property.owner)),
            ),
            ("reference", sensor.reference_location.as_ref()),
        ] {
            let Some(location_key) = location_key else {
                continue;
            };
            let Some(end) = location(&sensor.equipment, location_key, nodes, frames, lines) else {
                continue;
            };
            let owner = location_key.split(':').next().unwrap_or(location_key);
            let from = Endpoint {
                equipment: sensor.equipment.clone(),
                port: String::new(),
            };
            let to = Endpoint {
                equipment: owner.into(),
                port: String::new(),
            };
            let start = Terminal {
                point: Point {
                    x: node.bounds.x + node.bounds.width / 2.0,
                    y: node.bounds.y + node.bounds.height,
                },
                normal: Point { x: 0.0, y: 1.0 },
                body: node.bounds.clone(),
            };
            let obstacles = nodes
                .iter()
                .filter(|node| {
                    !node.hidden && node.target.id != sensor.equipment && node.target.id != owner
                })
                .map(|node| node.bounds.clone())
                .collect();
            let route = routing::route(&RouteRequest {
                source: format!("instrument:{}:{kind}", sensor.id),
                start,
                end,
                waypoints: vec![],
                obstacles,
                tracks: vec![],
                scope: super::lines::scope(&from, &to, frames),
            });
            for mut diagnostic in route.diagnostics {
                diagnostic.targets = vec![sensor.id.clone()];
                diagnostics.push(diagnostic);
            }
            result.push(EditorLeader {
                sensor: sensor.id.clone(),
                location: location_key.clone(),
                source_id: crate::resource_iri(doc, location_key),
                kind: kind.into(),
                points: route.points,
                path: route.path,
            });
        }
    }
    (result, diagnostics)
}
