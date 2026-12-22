//! Whole-drawing geometry costs. Real CP aliases define shared trunks; proximity never does.
use super::{Diagnostic, Point, Scene, Severity};
use std::collections::BTreeSet;

pub(super) fn alias(scene: &Scene, cp: &str) -> String {
    // Choose the outermost alias for the same physical interface consistently.
    scene
        .groups
        .iter()
        .filter(|g| {
            g.boundary_anchors.iter().any(|a| {
                a.connection_point_id == cp
                    || a.member_connection_point_ids.iter().any(|id| id == cp)
            })
        })
        .max_by(|a, b| {
            (a.width * a.height)
                .total_cmp(&(b.width * b.height))
                .then_with(|| b.id.cmp(&a.id))
        })
        .and_then(|g| {
            g.boundary_anchors.iter().find(|a| {
                a.connection_point_id == cp
                    || a.member_connection_point_ids.iter().any(|id| id == cp)
            })
        })
        .map_or_else(|| cp.into(), |a| a.connection_point_id.clone())
}

pub(super) fn paths(scene: &Scene) -> Vec<(String, Vec<Point>)> {
    let mut paths: Vec<_> = scene
        .lines
        .iter()
        .map(|l| {
            (
                alias(
                    scene,
                    l.from_connection_point_id.as_deref().unwrap_or(&l.id),
                ),
                l.path.clone(),
            )
        })
        .collect();
    for frame in &scene.groups {
        for anchor in &frame.boundary_anchors {
            for path in &anchor.member_paths {
                paths.push((alias(scene, &anchor.connection_point_id), path.clone()));
            }
        }
    }
    paths
}

#[derive(Clone, Debug, Default)]
pub(super) struct Metrics {
    pub hard: usize,
    pub crossings: usize,
    pub overlap: f64,
    pub length: f64,
    pub bends: usize,
    pub area: f64,
}
impl Metrics {
    pub(super) fn cost(&self) -> f64 {
        self.length
            + 18. * self.bends as f64
            + 240. * self.crossings as f64
            + 2. * self.overlap
            + 2. * self.area.sqrt()
    }
    pub(super) fn better(&self, other: &Self) -> bool {
        self.hard < other.hard || self.hard == other.hard && self.cost() < other.cost() - 0.01
    }
}

fn overlap(a: &Point, b: &Point, c: &Point, d: &Point) -> f64 {
    if a.x == b.x && c.x == d.x && (a.x - c.x).abs() < 0.01 {
        (a.y.max(b.y).min(c.y.max(d.y)) - a.y.min(b.y).max(c.y.min(d.y))).max(0.)
    } else if a.y == b.y && c.y == d.y && (a.y - c.y).abs() < 0.01 {
        (a.x.max(b.x).min(c.x.max(d.x)) - a.x.min(b.x).max(c.x.min(d.x))).max(0.)
    } else {
        0.
    }
}
fn crossing(a: &Point, b: &Point, c: &Point, d: &Point) -> Option<(i64, i64)> {
    let (v, w, h, j) = if a.x == b.x && c.y == d.y {
        (a, b, c, d)
    } else if a.y == b.y && c.x == d.x {
        (c, d, a, b)
    } else {
        return None;
    };
    (v.x > h.x.min(j.x) + 0.01
        && v.x < h.x.max(j.x) - 0.01
        && h.y > v.y.min(w.y) + 0.01
        && h.y < v.y.max(w.y) - 0.01)
        .then_some(((v.x * 100.).round() as i64, (h.y * 100.).round() as i64))
}

pub(super) fn measure(
    scene: &Scene,
    leaders: &[super::measurement::Leader],
    diagnostics: &[Diagnostic],
) -> Metrics {
    let mut result = Metrics {
        hard: scene
            .diagnostics
            .iter()
            .chain(diagnostics)
            .filter(|d| d.severity == Severity::Error)
            .count(),
        ..Default::default()
    };
    let mut routes = paths(scene);
    for leader in leaders {
        routes.push((
            format!(
                "observation:{}:{}:{}",
                leader.sensor, leader.property, leader.location
            ),
            leader.points.clone(),
        ));
    }
    let mut left: f64 = 0.;
    let mut top: f64 = 0.;
    let mut right: f64 = 0.;
    let mut bottom: f64 = 0.;
    let mut bodies = Vec::new();
    for s in &scene.symbols {
        if scene
            .groups
            .iter()
            .any(|g| g.assembly_symbol_id.as_deref() == Some(&s.id))
        {
            continue;
        }
        let above = s223_model::class_is_a(&s.kind, "Coil");
        let rect = (
            s.x,
            s.y - if above { 28. } else { 0. },
            s.x + (s.label.chars().count() as f64 * 8.).max(48.),
            s.y + if above { 32. } else { 56. },
        );
        bodies.push(rect);
        left = left.min(rect.0);
        top = top.min(rect.1);
        right = right.max(rect.2);
        bottom = bottom.max(rect.3);
    }
    for (i, a) in bodies.iter().enumerate() {
        for b in &bodies[i + 1..] {
            if a.0 < b.2 && a.2 > b.0 && a.1 < b.3 && a.3 > b.1 {
                result.hard += 1;
            }
        }
    }
    for group in &scene.groups {
        left = left.min(group.x);
        top = top.min(group.y);
        right = right.max(group.x + group.width);
        bottom = bottom.max(group.y + group.height);
    }
    for (_, points) in &routes {
        if points.len() < 2 {
            result.hard += 1;
            continue;
        }
        for p in points {
            left = left.min(p.x);
            top = top.min(p.y);
            right = right.max(p.x);
            bottom = bottom.max(p.y);
        }
        for pair in points.windows(2) {
            result.length += (pair[0].x - pair[1].x).abs() + (pair[0].y - pair[1].y).abs();
            if pair[0].x != pair[1].x && pair[0].y != pair[1].y {
                result.hard += 1;
            }
        }
        result.bends += points.len().saturating_sub(2);
    }
    for (i, (source, a)) in routes.iter().enumerate() {
        for (other, b) in &routes[i + 1..] {
            if source == other {
                continue;
            }
            let mut hits = BTreeSet::new();
            for ab in a.windows(2) {
                for cd in b.windows(2) {
                    result.overlap += overlap(&ab[0], &ab[1], &cd[0], &cd[1]);
                    if let Some(hit) = crossing(&ab[0], &ab[1], &cd[0], &cd[1]) {
                        hits.insert(hit);
                    }
                }
            }
            result.crossings += hits.len();
        }
    }
    result.area = (right - left) * (bottom - top);
    result
}
