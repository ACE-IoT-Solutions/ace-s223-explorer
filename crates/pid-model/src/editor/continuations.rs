//! Obstacle-clear visual projections of actual mapsTo/member boundary aliases.
use super::{
    routing::{self, Rect, RouteRequest, Terminal},
    state_types::*,
};
use crate::{Diagnostic, Point};

pub(super) fn route(nodes: &[EditorNode], frames: &mut [EditorFrame]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for frame in frames {
        for boundary in &mut frame.boundaries {
            boundary.paths.clear();
            for node in nodes.iter().filter(|node| !node.hidden) {
                for port in node
                    .ports
                    .iter()
                    .filter(|port| boundary.aliases.contains(&port.endpoint))
                {
                    let end = Terminal {
                        point: boundary.point.clone(),
                        normal: Point {
                            x: -boundary.normal.x,
                            y: -boundary.normal.y,
                        },
                        body: Rect {
                            x: boundary.point.x,
                            y: boundary.point.y,
                            width: 0.0,
                            height: 0.0,
                        },
                    };
                    let start = Terminal {
                        point: port.point.clone(),
                        normal: port.normal.clone(),
                        body: node.bounds.clone(),
                    };
                    let obstacles = nodes
                        .iter()
                        .filter(|other| !other.hidden && other.target.id != node.target.id)
                        .map(|other| other.bounds.clone())
                        .collect();
                    let result = routing::route(&RouteRequest {
                        source: boundary.source_id.clone(),
                        start,
                        end,
                        waypoints: vec![],
                        obstacles,
                        tracks: vec![],
                        scope: Some(frame.bounds.clone()),
                    });
                    for mut diagnostic in result.diagnostics {
                        diagnostic.targets = vec![frame.target.id.clone(), node.target.id.clone()];
                        diagnostics.push(diagnostic);
                    }
                    if !result.points.is_empty() {
                        boundary.paths.push(result.points);
                    }
                }
            }
        }
    }
    diagnostics
}
