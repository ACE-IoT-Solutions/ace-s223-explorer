//! Graph-derived measurement leaders from physical sensors to observations.
use super::{
    routes, BoundaryAnchor, Diagnostic, Line, Point, Scene, Severity, Symbol, SystemFrame,
};
use pid_model::editor::routing::{self, Rect, RouteRequest, Terminal, Track};

pub(super) struct Leader {
    pub sensor: String,
    pub property: String,
    pub location: String,
    pub target: Point,
    pub points: Vec<Point>,
}

pub(super) struct Target {
    pub(super) point: Point,
    pub(super) normal: Point,
    pub(super) body: Rect,
    pub(super) owner: String,
    pub(super) scope: Option<Rect>,
}

pub(super) fn rect_symbol(symbol: &Symbol) -> Rect {
    Rect {
        x: symbol.x,
        y: symbol.y,
        width: 48.0,
        height: 32.0,
    }
}
pub(super) fn rect_frame(frame: &SystemFrame) -> Rect {
    Rect {
        x: frame.x,
        y: frame.y,
        width: frame.width,
        height: frame.height,
    }
}
fn point(p: &Point) -> pid_model::Point {
    pid_model::Point { x: p.x, y: p.y }
}
fn diagnostic(code: &str, message: impl Into<String>, ids: &[&str]) -> Diagnostic {
    Diagnostic {
        layer: Some("hmi".into()),
        code: code.into(),
        severity: Severity::Error,
        message: message.into(),
        targets: ids.iter().map(|s| (*s).into()).collect(),
    }
}
fn side_normal(frame: &SystemFrame, anchor: &BoundaryAnchor, inside: bool) -> Point {
    let outward = if anchor.x == frame.x {
        (-1.0, 0.0)
    } else if anchor.x == frame.x + frame.width {
        (1.0, 0.0)
    } else if anchor.y == frame.y {
        (0.0, -1.0)
    } else {
        (0.0, 1.0)
    };
    let sign = if inside { -1.0 } else { 1.0 };
    Point {
        x: outward.0 * sign,
        y: outward.1 * sign,
    }
}
fn vector_normal(a: &Point, b: &Point) -> Point {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    if dx.abs() >= dy.abs() {
        Point {
            x: dx.signum(),
            y: 0.0,
        }
    } else {
        Point {
            x: 0.0,
            y: dy.signum(),
        }
    }
}
pub(super) fn scope_for(scene: &Scene, source: &str, target: &str) -> Option<Rect> {
    scene
        .groups
        .iter()
        .filter(|g| routes::contains(scene, g, source) && routes::contains(scene, g, target))
        .min_by(|a, b| (a.width * a.height).total_cmp(&(b.width * b.height)))
        .map(rect_frame)
}
fn frame_target(
    scene: &Scene,
    frame: &SystemFrame,
    anchor: &BoundaryAnchor,
    source: &str,
) -> Target {
    let inside = routes::contains(scene, frame, source);
    let body = if inside {
        Rect {
            x: anchor.x,
            y: anchor.y,
            width: 0.0,
            height: 0.0,
        }
    } else {
        rect_frame(frame)
    };
    Target {
        point: Point {
            x: anchor.x,
            y: anchor.y,
        },
        normal: side_normal(frame, anchor, inside),
        body,
        owner: frame.id.clone(),
        scope: inside.then(|| rect_frame(frame)),
    }
}
fn endpoint_target(scene: &Scene, line: &Line, from: bool, source: &str) -> Option<Target> {
    let (owner, path) = if from {
        (&line.from, &line.path)
    } else {
        (&line.to, &line.path)
    };
    let end = if from { path.first()? } else { path.last()? };
    let adjacent = if from {
        path.get(1)?
    } else {
        path.get(path.len().checked_sub(2)?)?
    };
    // If this line terminal is an assembly boundary, use its frame's actual CP anchor.
    if let Some((frame, anchor)) = scene.groups.iter().find_map(|frame| {
        frame
            .boundary_anchors
            .iter()
            .find(|a| {
                a.connection_point_id
                    == if from {
                        line.from_connection_point_id.as_deref().unwrap_or("")
                    } else {
                        line.to_connection_point_id.as_deref().unwrap_or("")
                    }
            })
            .map(|anchor| (frame, anchor))
    }) {
        return Some(frame_target(scene, frame, anchor, source));
    }
    let symbol = scene.symbols.iter().find(|s| s.id == *owner)?;
    Some(Target {
        point: end.clone(),
        normal: vector_normal(end, adjacent),
        body: rect_symbol(symbol),
        owner: owner.clone(),
        scope: scope_for(scene, source, owner),
    })
}
fn route_cp_target(scene: &Scene, location: &str, source: &str) -> Option<Target> {
    // A sensor inside an assembly approaches an exposed CP from the frame interior.
    if let Some((frame, anchor)) = scene.groups.iter().find_map(|frame| {
        frame
            .boundary_anchors
            .iter()
            .find(|a| a.connection_point_id == location)
            .map(|a| (frame, a))
    }) {
        if routes::contains(scene, frame, source) {
            return Some(frame_target(scene, frame, anchor, source));
        }
    }
    let mut candidates = Vec::new();
    for line in &scene.lines {
        if line.from_connection_point_id.as_deref() == Some(location) {
            if let Some(target) = endpoint_target(scene, line, true, source) {
                candidates.push((line.id.as_str(), target));
            }
        }
        if line.to_connection_point_id.as_deref() == Some(location) {
            if let Some(target) = endpoint_target(scene, line, false, source) {
                candidates.push((line.id.as_str(), target));
            }
        }
    }
    candidates.sort_by(|a, b| a.0.cmp(b.0));
    if !candidates.is_empty() {
        let same = candidates.iter().all(|(_, t)| {
            t.owner == candidates[0].1.owner
                && t.point.x == candidates[0].1.point.x
                && t.point.y == candidates[0].1.point.y
        });
        return same.then(|| candidates.remove(0).1);
    }
    {
        scene.groups.iter().find_map(|frame| {
            frame
                .boundary_anchors
                .iter()
                .find(|a| a.connection_point_id == location)
                .map(|a| frame_target(scene, frame, a, source))
        })
    }
}
fn aliased_leaf_target(scene: &Scene, location: &str, owner: &str, source: &str) -> Option<Target> {
    let mut candidates = Vec::new();
    for frame in &scene.groups {
        for anchor in &frame.boundary_anchors {
            if !anchor
                .member_connection_point_ids
                .iter()
                .any(|id| id == location)
            {
                continue;
            }
            let symbol = scene.symbols.iter().find(|s| s.id == owner)?;
            let paths: Vec<_> = anchor
                .member_paths
                .iter()
                .filter(|path| {
                    path.first()
                        .is_some_and(|p| routes::body_normal(symbol, p).is_some())
                })
                .collect();
            if paths.len() != 1 {
                continue;
            }
            let path = paths[0];
            let p = path.first()?.clone();
            let next = path.get(1)?;
            candidates.push(Target {
                point: p.clone(),
                normal: vector_normal(&p, next),
                body: rect_symbol(symbol),
                owner: owner.into(),
                scope: scope_for(scene, source, owner).or_else(|| Some(rect_frame(frame))),
            });
        }
    }
    if candidates.is_empty() {
        return None;
    }
    let first = &candidates[0];
    candidates
        .iter()
        .all(|t| t.point.x == first.point.x && t.point.y == first.point.y && t.owner == first.owner)
        .then(|| candidates.remove(0))
}
fn connection_target(scene: &Scene, connection: &str, source: &str) -> Option<Target> {
    let line = scene.lines.iter().find(|line| line.id == connection)?;
    if line.path.len() < 2 {
        return None;
    }
    let index = line.path.len() / 2;
    let (p, a, b) = if line.path.len() % 2 == 1 {
        let next = (index + 1).min(line.path.len() - 1);
        (
            line.path[index].clone(),
            &line.path[index],
            &line.path[next],
        )
    } else {
        let a = &line.path[index - 1];
        let b = &line.path[index];
        (
            Point {
                x: (a.x + b.x) / 2.0,
                y: (a.y + b.y) / 2.0,
            },
            a,
            b,
        )
    };
    let normal = if (a.x - b.x).abs() >= (a.y - b.y).abs() {
        Point { x: 0.0, y: -1.0 }
    } else {
        Point { x: -1.0, y: 0.0 }
    };
    Some(Target {
        point: p.clone(),
        normal,
        body: Rect {
            x: p.x,
            y: p.y,
            width: 0.0,
            height: 0.0,
        },
        owner: line.id.clone(),
        scope: scope_for(scene, source, &line.from),
    })
}
fn resolve_target(scene: &Scene, location: &str, owner: &str, source: &str) -> Option<Target> {
    route_cp_target(scene, location, source)
        .or_else(|| aliased_leaf_target(scene, location, owner, source))
        .or_else(|| connection_target(scene, location, source))
        .or_else(|| super::measurement_equipment::target(scene, location, source))
}

/// Render measurement leaders and collect diagnostics for unresolved physical observations.
pub(super) fn leaders(scene: &Scene) -> (Vec<Leader>, Vec<Diagnostic>) {
    let mut output = Vec::new();
    let mut diagnostics = Vec::new();
    let sensor_bindings: Vec<_> = scene
        .bindings
        .iter()
        .filter(|binding| {
            binding.observation
                && scene
                    .symbols
                    .iter()
                    .find(|symbol| symbol.id == binding.symbol_id)
                    .is_some_and(|symbol| s223_model::class_is_a(&symbol.kind, "Sensor"))
        })
        .collect();
    let mut tracks: Vec<_> = super::quality::paths(scene)
        .into_iter()
        .filter(|(_, p)| p.len() > 1)
        .map(|(source, points)| Track {
            source,
            points: points.iter().map(point).collect(),
        })
        .collect();
    let mut sensors = sensor_bindings;
    sensors.sort_by(|a, b| {
        a.symbol_id
            .cmp(&b.symbol_id)
            .then(a.property_id.cmp(&b.property_id))
    });
    for sensor_binding in sensors {
        let sensor_id = &sensor_binding.symbol_id;
        let property_id = &sensor_binding.property_id;
        let Some(location) = sensor_binding.location_id.as_deref() else {
            diagnostics.push(diagnostic(
                "MeasurementLocationMissing",
                "Observed Sensor has no observation-location resource",
                &[sensor_id, property_id],
            ));
            continue;
        };
        let owners: Vec<_> = scene
            .bindings
            .iter()
            .filter(|b| {
                b.property_id == *property_id
                    && b.symbol_id != *sensor_id
                    && (b.location_id.as_deref() == Some(location) || b.location_id.is_none())
            })
            .collect();
        let owner = match owners.as_slice() {
            [binding] => binding.symbol_id.as_str(),
            [] => {
                diagnostics.push(diagnostic(
                    "MeasurementOwnerMissing",
                    "Observed property has no matching physical owner binding",
                    &[sensor_id, property_id, location],
                ));
                continue;
            }
            _ => {
                diagnostics.push(diagnostic(
                    "MeasurementOwnerAmbiguous",
                    "Observed property has multiple matching owner bindings",
                    &[sensor_id, property_id, location],
                ));
                continue;
            }
        };
        let Some(sensor) = scene.symbols.iter().find(|s| s.id == *sensor_id) else {
            continue;
        };
        let Some(target) = resolve_target(scene, location, owner, sensor_id) else {
            diagnostics.push(diagnostic("MeasurementLocationUnresolved", "No graph-derived route endpoint, frame path, connection route, or equipment body matches the exact observation location", &[sensor_id, property_id, location]));
            continue;
        };
        let start = Terminal {
            point: pid_model::Point {
                x: sensor.x + 24.0,
                y: sensor.y,
            },
            normal: pid_model::Point { x: 0.0, y: -1.0 },
            body: rect_symbol(sensor),
        };
        let end = Terminal {
            point: point(&target.point),
            normal: point(&target.normal),
            body: target.body,
        };
        let result = routing::route(&RouteRequest {
            source: format!("measurement:{sensor_id}:{property_id}:{location}"),
            start,
            end,
            waypoints: vec![],
            obstacles: routes::obstacles(scene, sensor_id, &target.owner),
            tracks: tracks.clone(),
            scope: target.scope,
        });
        if result.points.is_empty() || !result.diagnostics.is_empty() {
            if let Some(route_diagnostic) = result.diagnostics.first() {
                diagnostics.push(diagnostic(
                    &route_diagnostic.code,
                    route_diagnostic.message.clone(),
                    &[sensor_id, property_id, location],
                ));
            }
            if result.points.is_empty() && result.diagnostics.is_empty() {
                diagnostics.push(diagnostic(
                    "MeasurementRouteMissing",
                    "Router returned no measurement leader geometry",
                    &[sensor_id, property_id, location],
                ));
            }
            continue;
        }
        output.push(Leader {
            sensor: sensor_id.clone(),
            property: property_id.clone(),
            location: location.into(),
            target: target.point,
            points: result
                .points
                .iter()
                .map(|p| Point { x: p.x, y: p.y })
                .collect(),
        });
        tracks.push(Track {
            source: format!("measurement:{sensor_id}:{property_id}"),
            points: result.points,
        });
    }
    (output, diagnostics)
}

#[cfg(test)]
#[path = "measurement_tests.rs"]
mod tests;

#[cfg(test)]
fn render(scene: &Scene) -> (String, Vec<Diagnostic>) {
    let (leaders, diagnostics) = leaders(scene);
    (super::measurement_svg::render(&leaders), diagnostics)
}
