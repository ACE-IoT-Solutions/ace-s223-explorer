//! Shared orthogonal paths and exact measurement-location leaders.
use super::{
    routing::{self, Rect, RouteRequest, Terminal, Track},
    state_types::*,
};
use crate::{Diagnostic, Endpoint, Point, ProjectDocument};
fn key(endpoint: &Endpoint) -> String {
    format!("{}:{}", endpoint.equipment, endpoint.port)
}
fn inside(frame: &EditorFrame, owner: &str) -> bool {
    frame.descendants.iter().any(|id| id == owner) || frame.target.id == owner
}
fn terminal(
    endpoint: &Endpoint,
    other: &Endpoint,
    nodes: &[EditorNode],
    frames: &[EditorFrame],
) -> Option<Terminal> {
    let node = nodes
        .iter()
        .find(|node| node.target.id == endpoint.equipment)?;
    let port = node.ports.iter().find(|port| port.endpoint == *endpoint)?;
    let mut terminal = Terminal {
        point: port.point.clone(),
        normal: port.normal.clone(),
        body: node.bounds.clone(),
    };
    // Frames are area-sorted. The outermost actual crossed boundary wins.
    for frame in frames {
        if frame.kind == "logicalSystem" && frame.assembly.is_none() {
            continue;
        }
        let crossing = inside(frame, &endpoint.equipment) != inside(frame, &other.equipment);
        let direct = frame.assembly.as_deref() == Some(endpoint.equipment.as_str());
        if crossing || direct {
            if let Some(anchor) = frame
                .boundaries
                .iter()
                .find(|anchor| anchor.endpoint == *endpoint || anchor.aliases.contains(endpoint))
            {
                let internal = direct && inside(frame, &other.equipment);
                terminal = Terminal {
                    point: anchor.point.clone(),
                    normal: if internal {
                        Point {
                            x: -anchor.normal.x,
                            y: -anchor.normal.y,
                        }
                    } else {
                        anchor.normal.clone()
                    },
                    body: if internal || frame.kind != "physicalAssembly" {
                        Rect {
                            x: anchor.point.x,
                            y: anchor.point.y,
                            width: 0.0,
                            height: 0.0,
                        }
                    } else {
                        frame.bounds.clone()
                    },
                };
            }
        }
    }
    Some(terminal)
}
pub(super) fn scope(from: &Endpoint, to: &Endpoint, frames: &[EditorFrame]) -> Option<Rect> {
    frames
        .iter()
        .find(|frame| {
            (frame.kind == "physicalAssembly" || frame.assembly.is_some())
                && inside(frame, &from.equipment)
                && inside(frame, &to.equipment)
        })
        .map(|frame| frame.bounds.clone())
}

pub(super) fn lines(
    doc: &ProjectDocument,
    nodes: &[EditorNode],
    frames: &[EditorFrame],
) -> (Vec<EditorLine>, Vec<Diagnostic>) {
    let mut tracks = Vec::new();
    let mut result = Vec::new();
    let mut diagnostics = Vec::new();
    let mut connections = Vec::new();
    for connection in &doc.connections {
        connections.push((connection.clone(), connection.id.clone()));
        for (index, endpoint) in connection.branches.iter().flatten().enumerate() {
            let mut branch = connection.clone();
            branch.to = endpoint.clone();
            branch.id = format!("{}-branch-{}", connection.id, index + 1);
            connections.push((branch, connection.id.clone()));
        }
    }
    connections.sort_by(|a, b| a.0.id.cmp(&b.0.id));
    for (connection, connection_id) in &connections {
        let Some(start) = terminal(&connection.from, &connection.to, nodes, frames) else {
            continue;
        };
        let Some(end) = terminal(&connection.to, &connection.from, nodes, frames) else {
            continue;
        };
        let obstacles = nodes
            .iter()
            .filter(|node| {
                !node.hidden
                    && node.target.id != connection.from.equipment
                    && node.target.id != connection.to.equipment
            })
            .map(|node| node.bounds.clone())
            .chain(
                frames
                    .iter()
                    .filter(|frame| {
                        frame.kind == "physicalAssembly"
                            && !inside(frame, &connection.from.equipment)
                            && !inside(frame, &connection.to.equipment)
                    })
                    .map(|frame| frame.bounds.clone()),
            )
            .collect();
        let source = key(&connection.from);
        let request = RouteRequest {
            source: source.clone(),
            start,
            end,
            waypoints: connection.route.clone(),
            obstacles,
            tracks: tracks.clone(),
            scope: scope(&connection.from, &connection.to, frames),
        };
        let route = routing::route(&request);
        for mut diagnostic in route.diagnostics {
            diagnostic.targets = vec![crate::resource_iri(doc, connection_id)];
            diagnostics.push(diagnostic);
        }
        let medium = crate::connection_medium(doc, connection)
            .unwrap_or_default()
            .to_owned();
        let roles: Vec<&str> = [&connection.from, &connection.to]
            .into_iter()
            .flat_map(|endpoint| {
                let owner = doc.equipment.iter().find(|e| e.id == endpoint.equipment);
                let port = owner.and_then(|e| e.ports.iter().find(|p| p.id == endpoint.port));
                owner
                    .into_iter()
                    .flat_map(|e| e.roles.iter().flatten().map(String::as_str))
                    .chain(port.and_then(|p| p.semantic_role_name()))
                    .collect::<Vec<_>>()
            })
            .collect();
        let line_class = super::line_conventions::line_class_with_roles(Some(&medium), &roles);
        let direction = |endpoint: &crate::Endpoint| {
            doc.equipment
                .iter()
                .find(|e| e.id == endpoint.equipment)
                .and_then(|e| e.ports.iter().find(|p| p.id == endpoint.port))
                .map(|p| p.role.as_str())
                .unwrap_or("")
        };
        let flow_direction = super::line_conventions::flow_direction(
            direction(&connection.from),
            direction(&connection.to),
        );
        tracks.push(Track {
            source,
            points: route.points.clone(),
        });
        result.push(EditorLine {
            connection_id: Some(connection_id.clone()),
            flow_direction: flow_direction.into(),
            id: connection.id.clone(),
            source_id: crate::resource_iri(doc, connection_id),
            from: connection.from.clone(),
            to: connection.to.clone(),
            medium,
            line_class: line_class.into(),
            authored_points: connection.route.clone(),
            points: route.points,
            path: route.path,
            marks: route.marks,
        });
    }
    (result, diagnostics)
}
