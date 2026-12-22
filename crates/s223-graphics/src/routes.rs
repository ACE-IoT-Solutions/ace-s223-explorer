//! Generated-diagram routing, independent of editor state and card dimensions.
use super::{origin, Point, Scene, Symbol, SystemFrame};
use pid_model::editor::routing::{self, Rect, RouteRequest, Terminal, Track};
use std::collections::BTreeSet;
pub(super) fn point(p: &Point) -> pid_model::Point {
    pid_model::Point { x: p.x, y: p.y }
}
pub(super) fn contains(scene: &Scene, frame: &SystemFrame, id: &str) -> bool {
    let mut pending = vec![frame.id.as_str()];
    let mut seen = BTreeSet::new();
    while let Some(current) = pending.pop() {
        if !seen.insert(current) {
            continue;
        }
        if current == id {
            return true;
        }
        if let Some(group) = scene.groups.iter().find(|g| g.id == current) {
            for member in &group.members {
                if member == id {
                    return true;
                }
                pending.push(member);
            }
        }
    }
    false
}
pub(super) fn frame_rect(frame: &SystemFrame) -> Rect {
    Rect {
        x: frame.x,
        y: frame.y,
        width: frame.width,
        height: frame.height,
    }
}
pub(super) fn symbol_rect(symbol: &Symbol) -> Rect {
    Rect {
        x: symbol.x,
        y: symbol.y,
        width: 48.0,
        height: 32.0,
    }
}
pub(super) fn terminal(
    scene: &Scene,
    id: &str,
    old: &Point,
    source: bool,
    _medium: Option<&str>,
) -> Option<Terminal> {
    if let Some(frame) = scene
        .groups
        .iter()
        .filter(|g| contains(scene, g, id))
        .find(|g| {
            g.boundary_anchors
                .iter()
                .any(|a| a.x == old.x && a.y == old.y)
        })
    {
        let normal = if old.x == frame.x {
            (-1.0, 0.0)
        } else if old.x == frame.x + frame.width {
            (1.0, 0.0)
        } else if old.y == frame.y {
            (0.0, -1.0)
        } else {
            (0.0, 1.0)
        };
        return Some(Terminal {
            point: point(old),
            normal: pid_model::Point {
                x: normal.0,
                y: normal.1,
            },
            body: frame_rect(frame),
        });
    }
    let symbol = scene.symbols.iter().find(|s| s.id == id)?;
    if let Some(normal) = body_normal(symbol, old) {
        return Some(Terminal {
            point: point(old),
            normal: point(&normal),
            body: symbol_rect(symbol),
        });
    }
    Some(Terminal {
        point: pid_model::Point {
            x: symbol.x + if source { 48.0 } else { 0.0 },
            y: symbol.y + 16.0,
        },
        normal: pid_model::Point {
            x: if source { 1.0 } else { -1.0 },
            y: 0.0,
        },
        body: symbol_rect(symbol),
    })
}
pub(super) fn body_normal(symbol: &Symbol, p: &Point) -> Option<Point> {
    let epsilon = 0.001;
    if p.x < symbol.x - epsilon
        || p.x > symbol.x + 48. + epsilon
        || p.y < symbol.y - epsilon
        || p.y > symbol.y + 32. + epsilon
    {
        return None;
    }
    if (p.x - symbol.x).abs() < epsilon {
        Some(Point { x: -1., y: 0. })
    } else if (p.x - symbol.x - 48.).abs() < epsilon {
        Some(Point { x: 1., y: 0. })
    } else if (p.y - symbol.y).abs() < epsilon {
        Some(Point { x: 0., y: -1. })
    } else if (p.y - symbol.y - 32.).abs() < epsilon {
        Some(Point { x: 0., y: 1. })
    } else {
        None
    }
}
pub(super) fn obstacles(scene: &Scene, from: &str, to: &str) -> Vec<Rect> {
    let mut result: Vec<_> = scene
        .symbols
        .iter()
        .filter(|s| {
            s.id != from
                && s.id != to
                && !scene
                    .groups
                    .iter()
                    .any(|g| g.assembly_symbol_id.as_deref() == Some(&s.id))
        })
        .map(|s| Rect {
            x: s.x,
            y: s.y
                - if s223_model::class_is_a(&s.kind, "Coil") {
                    24.0
                } else {
                    0.0
                },
            width: (s.label.chars().count() as f64 * 8.0).max(48.0),
            height: if s223_model::class_is_a(&s.kind, "Coil") {
                56.0
            } else {
                64.0
            },
        })
        .collect();
    result.extend(
        scene
            .symbols
            .iter()
            .filter(|s| {
                !scene
                    .groups
                    .iter()
                    .any(|g| g.assembly_symbol_id.as_deref() == Some(&s.id))
            })
            .map(super::glyphs::caption)
            .filter(|r| r.width > 0.),
    );
    result.extend(scene.groups.iter().map(|g| {
        Rect {
            x: g.x + 8.,
            y: g.y + 4.,
            width: (g.label.chars().count() as f64 * 16.)
                .min(g.width - 16.)
                .max(0.),
            height: 24.,
        }
    }));
    result.extend(
        scene
            .groups
            .iter()
            .filter(|g| !contains(scene, g, from) && !contains(scene, g, to))
            .map(frame_rect),
    );
    result
}
pub(super) fn apply(scene: &mut Scene) {
    let mut tracks = Vec::new();
    for index in 0..scene.lines.len() {
        let line = &scene.lines[index];
        let (Some(first), Some(last)) = (line.path.first(), line.path.last()) else {
            continue;
        };
        let (Some(start), Some(end)) = (
            terminal(scene, &line.from, first, true, line.medium_iri.as_deref()),
            terminal(scene, &line.to, last, false, line.medium_iri.as_deref()),
        ) else {
            continue;
        };
        let scope = scene
            .groups
            .iter()
            .filter(|g| contains(scene, g, &line.from) && contains(scene, g, &line.to))
            .min_by(|a, b| (a.width * a.height).total_cmp(&(b.width * b.height)))
            .map(frame_rect);
        let source = line
            .from_connection_point_id
            .clone()
            .unwrap_or_else(|| line.from.clone());
        let result = routing::route(&RouteRequest {
            source: source.clone(),
            start,
            end,
            waypoints: vec![],
            obstacles: obstacles(scene, &line.from, &line.to),
            tracks: tracks.clone(),
            scope,
        });
        scene.diagnostics.extend(result.diagnostics);
        tracks.push(Track {
            source,
            points: result.points.clone(),
        });
        scene.lines[index].path = result
            .points
            .into_iter()
            .map(|p| Point { x: p.x, y: p.y })
            .collect();
    }
    // Map continuations are presentation only; preserve their actual CP identity.
    // They use the same hard-clear router inside the owning physical frame.
    for group in 0..scene.groups.len() {
        for anchor in 0..scene.groups[group].boundary_anchors.len() {
            for path in 0..scene.groups[group].boundary_anchors[anchor]
                .member_paths
                .len()
            {
                let Some(request) =
                    super::route_requests::continuation(scene, group, anchor, path, tracks.clone())
                else {
                    continue;
                };
                let source = request.source.clone();
                let result = routing::route(&request);
                scene.diagnostics.extend(result.diagnostics);
                tracks.push(Track {
                    source,
                    points: result.points.clone(),
                });
                scene.groups[group].boundary_anchors[anchor].member_paths[path] = result
                    .points
                    .into_iter()
                    .map(|p| Point { x: p.x, y: p.y })
                    .collect();
            }
        }
    }
    super::routes_optimization::apply(scene);
    bounds(scene);
}

fn bounds(scene: &mut Scene) {
    let (left, top) = origin(&scene.symbols, &scene.lines, &scene.groups);
    let right = scene
        .symbols
        .iter()
        .map(|s| s.x + 14.0 * s.label.chars().count() as f64 + 64.0)
        .chain(scene.groups.iter().map(|g| g.x + g.width + 32.0))
        .chain(
            scene
                .lines
                .iter()
                .flat_map(|l| l.path.iter().map(|p| p.x + 32.0)),
        )
        .fold(640.0, f64::max);
    let bottom = scene
        .symbols
        .iter()
        .map(|s| s.y + 100.0)
        .chain(scene.groups.iter().map(|g| g.y + g.height + 32.0))
        .chain(
            scene
                .lines
                .iter()
                .flat_map(|l| l.path.iter().map(|p| p.y + 32.0)),
        )
        .fold(400.0, f64::max);
    scene.width = right - left;
    scene.height = bottom - top;
}
