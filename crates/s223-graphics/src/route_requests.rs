//! Terminals shared by initial and improvement routing, including nested frame portals.
use super::routes::{body_normal, frame_rect, obstacles, point, terminal};
use super::{Point, Scene};
use pid_model::editor::routing::{Rect, RouteRequest, Terminal, Track};

pub(super) fn continuation(
    scene: &Scene,
    group: usize,
    anchor: usize,
    path: usize,
    tracks: Vec<Track>,
) -> Option<RouteRequest> {
    let frame = &scene.groups[group];
    let anchor = &frame.boundary_anchors[anchor];
    let first = anchor.member_paths[path].first()?;
    let owner = scene
        .groups
        .iter()
        .find(|g| {
            g.id != frame.id
                && g.boundary_anchors
                    .iter()
                    .any(|a| a.x == first.x && a.y == first.y)
        })
        .map(|g| g.id.as_str())
        .or_else(|| {
            scene
                .symbols
                .iter()
                .find(|s| body_normal(s, first).is_some())
                .map(|s| s.id.as_str())
        })?;
    let start = terminal(scene, owner, first, true, None)?;
    let normal = if anchor.x == frame.x {
        Point { x: 1., y: 0. }
    } else if anchor.x == frame.x + frame.width {
        Point { x: -1., y: 0. }
    } else if anchor.y == frame.y {
        Point { x: 0., y: 1. }
    } else {
        Point { x: 0., y: -1. }
    };
    Some(RouteRequest {
        source: super::quality::alias(scene, &anchor.connection_point_id),
        start,
        end: Terminal {
            point: pid_model::Point {
                x: anchor.x,
                y: anchor.y,
            },
            normal: point(&normal),
            body: Rect {
                x: anchor.x,
                y: anchor.y,
                width: 0.,
                height: 0.,
            },
        },
        waypoints: vec![],
        obstacles: obstacles(scene, owner, &frame.id),
        tracks,
        scope: Some(frame_rect(frame)),
    })
}
