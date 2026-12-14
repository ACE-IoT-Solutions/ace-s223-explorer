//! Shared orthogonal routing primitives for the S223 editor.
//!
//! Routing behavior is adapted from `ace-cdl-explorer/web/src/lib/graphRouting.ts`
//! (MIT; copyright and permission notice are in `routing/LICENSE-CDL`). The
//! visibility-grid search below replaces its soft-collision fallback with hard
//! obstacle rejection. This module is geometry-only and makes no S223 inferences.

use crate::{Diagnostic, Point, Severity};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

mod dto;
mod marks;
pub use dto::{Rect, RouteMark, RouteRequest, RouteResult, Terminal, Track};
use marks::{marks, rounded_path};

const CLEARANCE: f64 = 12.0;
const COMPACT_CLEARANCE: f64 = 8.0;
const SOURCE_STUB: f64 = 20.0;
const TARGET_STUB: f64 = 32.0;
const EPS: f64 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Key(usize, usize);
impl Key {
    fn of(p: &Point, xs: &[f64], ys: &[f64]) -> Self {
        let xi = xs.iter().position(|x| *x == p.x).unwrap_or(0);
        let yi = ys.iter().position(|y| *y == p.y).unwrap_or(0);
        Self(xi, yi)
    }
}
#[derive(Clone, Copy, Debug)]
struct Open {
    cost: f64,
    priority: f64,
    key: Key,
    axis: u8,
}
impl PartialEq for Open {
    fn eq(&self, o: &Self) -> bool {
        self.priority == o.priority
    }
}
impl Eq for Open {}
impl PartialOrd for Open {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Open {
    fn cmp(&self, o: &Self) -> Ordering {
        o.priority
            .partial_cmp(&self.priority)
            .unwrap_or(Ordering::Equal)
    }
}

fn p(x: f64, y: f64) -> Point {
    Point { x, y }
}
fn same(a: &Point, b: &Point) -> bool {
    a.x == b.x && a.y == b.y
}
fn body_rect_at(t: &Terminal, clearance: f64) -> Rect {
    if t.body.width == 0.0 && t.body.height == 0.0 {
        return t.body.clone();
    }
    Rect {
        x: t.body.x - clearance,
        y: t.body.y - clearance,
        width: t.body.width + 2.0 * clearance,
        height: t.body.height + 2.0 * clearance,
    }
}
fn inflate_at(r: &Rect, clearance: f64) -> Rect {
    Rect {
        x: r.x - clearance,
        y: r.y - clearance,
        width: r.width + 2.0 * clearance,
        height: r.height + 2.0 * clearance,
    }
}
#[cfg(test)]
fn body_rect(t: &Terminal) -> Rect {
    body_rect_at(t, CLEARANCE)
}
#[cfg(test)]
fn inflate(r: &Rect) -> Rect {
    inflate_at(r, CLEARANCE)
}
fn stub(t: &Terminal, len: f64) -> Point {
    if t.normal.x.abs() >= t.normal.y.abs() {
        p(t.point.x + len * t.normal.x.signum(), t.point.y)
    } else {
        p(t.point.x, t.point.y + len * t.normal.y.signum())
    }
}
fn inside(r: &Rect, p: &Point) -> bool {
    p.x > r.x + EPS && p.x < r.x + r.width - EPS && p.y > r.y + EPS && p.y < r.y + r.height - EPS
}
fn in_scope(r: &Rect, p: &Point) -> bool {
    p.x >= r.x - EPS
        && p.x <= r.x + r.width + EPS
        && p.y >= r.y - EPS
        && p.y <= r.y + r.height + EPS
}
fn clear(a: &Point, b: &Point, obs: &[Rect]) -> bool {
    if (a.x - b.x).abs() < EPS {
        obs.iter().all(|r| {
            !(a.x > r.x + EPS
                && a.x < r.x + r.width - EPS
                && b.y.max(a.y) > r.y + EPS
                && b.y.min(a.y) < r.y + r.height - EPS)
        })
    } else if (a.y - b.y).abs() < EPS {
        obs.iter().all(|r| {
            !(a.y > r.y + EPS
                && a.y < r.y + r.height - EPS
                && b.x.max(a.x) > r.x + EPS
                && b.x.min(a.x) < r.x + r.width - EPS)
        })
    } else {
        false
    }
}
fn simplify(input: Vec<Point>) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    for q in input {
        if out.last().is_some_and(|z| same(z, &q)) {
            continue;
        }
        if out.len() >= 2 {
            let n = out.len();
            let a = &out[n - 2];
            let b = &out[n - 1];
            if (a.x == b.x && b.x == q.x) || (a.y == b.y && b.y == q.y) {
                out.pop();
            }
        }
        out.push(q);
    }
    out
}

fn segment_cost(a: &Point, b: &Point, tracks: &[Track], source: &str, prev_axis: u8) -> f64 {
    let mut c = (a.x - b.x).abs() + (a.y - b.y).abs();
    let axis = if (a.x - b.x).abs() < EPS { 1 } else { 2 };
    if prev_axis != 0 && prev_axis != axis {
        c += 22.0;
    }
    for t in tracks {
        if t.source == source {
            continue;
        }
        for pair in t.points.windows(2) {
            let (u, v) = (&pair[0], &pair[1]);
            let ta = (u.x - v.x).abs() < EPS;
            if (axis == 1) == ta {
                let d = if axis == 1 {
                    (a.x - u.x).abs()
                } else {
                    (a.y - u.y).abs()
                };
                let overlap = if axis == 1 {
                    a.y.max(b.y).min(u.y.max(v.y)) - a.y.min(b.y).max(u.y.min(v.y))
                } else {
                    a.x.max(b.x).min(u.x.max(v.x)) - a.x.min(b.x).max(u.x.min(v.x))
                };
                if d < 16.0 && overlap > 0.0 {
                    c += overlap * (16.0 - d) * 0.8;
                }
            } else {
                let (vert0, vert1, horiz0, horiz1) = if axis == 1 {
                    (a, b, u, v)
                } else {
                    (u, v, a, b)
                };
                let x = vert0.x;
                let y = horiz0.y;
                if x > horiz0.x.min(horiz1.x) + 6.0
                    && x < horiz0.x.max(horiz1.x) - 6.0
                    && y > vert0.y.min(vert1.y) + 6.0
                    && y < vert0.y.max(vert1.y) - 6.0
                {
                    c += 90.0;
                }
            }
        }
    }
    c
}

fn search(
    start: &Point,
    end: &Point,
    obstacles: &[Rect],
    scope: Option<&Rect>,
    tracks: &[Track],
    source: &str,
) -> Option<Vec<Point>> {
    let mut xs = vec![start.x, end.x];
    let mut ys = vec![start.y, end.y];
    for r in obstacles {
        xs.extend([
            r.x - CLEARANCE,
            r.x - EPS,
            r.x + r.width + EPS,
            r.x + r.width + CLEARANCE,
        ]);
        ys.extend([
            r.y - CLEARANCE,
            r.y - EPS,
            r.y + r.height + EPS,
            r.y + r.height + CLEARANCE,
        ]);
    }
    for t in tracks {
        for pair in t.points.windows(2) {
            for q in pair {
                xs.extend([q.x - 16.0, q.x + 16.0]);
                ys.extend([q.y - 16.0, q.y + 16.0]);
            }
        }
    }
    if let Some(r) = scope {
        xs.extend([r.x + EPS, r.x + r.width - EPS]);
        ys.extend([r.y + EPS, r.y + r.height - EPS]);
    }
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|a, b| *a == *b);
    ys.sort_by(f64::total_cmp);
    ys.dedup_by(|a, b| *a == *b);
    let point = |k: Key| p(xs[k.0], ys[k.1]);
    let sk = Key::of(start, &xs, &ys);
    let ek = Key::of(end, &xs, &ys);
    let mut heap = BinaryHeap::new();
    let mut dist: HashMap<(Key, u8), f64> = HashMap::new();
    let mut back: HashMap<(Key, u8), (Key, u8)> = HashMap::new();
    heap.push(Open {
        cost: 0.0,
        priority: (start.x - end.x).abs() + (start.y - end.y).abs(),
        key: sk,
        axis: 0,
    });
    dist.insert((sk, 0), 0.0);
    while let Some(cur) = heap.pop() {
        let known = *dist.get(&(cur.key, cur.axis)).unwrap_or(&f64::INFINITY);
        if cur.cost > known + EPS {
            continue;
        }
        if cur.key == ek {
            let mut states = vec![(cur.key, cur.axis)];
            while let Some(prev) = back.get(states.last().unwrap()) {
                states.push(*prev)
            }
            states.reverse();
            let mut result = simplify(states.into_iter().map(|(k, _)| point(k)).collect());
            if let Some(first) = result.first_mut() {
                *first = start.clone()
            }
            if let Some(last) = result.last_mut() {
                *last = end.clone()
            }
            return Some(result);
        }
        let cp = point(cur.key);
        for (axis, range) in [
            (
                1,
                cur.key.1.saturating_sub(1)..=(cur.key.1 + 1).min(ys.len() - 1),
            ),
            (
                2,
                cur.key.0.saturating_sub(1)..=(cur.key.0 + 1).min(xs.len() - 1),
            ),
        ] {
            for i in range {
                let q = if axis == 1 {
                    p(cp.x, ys[i])
                } else {
                    p(xs[i], cp.y)
                };
                let k = if axis == 1 {
                    Key(cur.key.0, i)
                } else {
                    Key(i, cur.key.1)
                };
                if k == cur.key {
                    continue;
                }
                if scope.is_some_and(|r| !in_scope(r, &cp) || !in_scope(r, &q)) {
                    continue;
                }
                if !clear(&cp, &q, obstacles) {
                    continue;
                }
                let nd = known + segment_cost(&cp, &q, tracks, source, cur.axis);
                let state = (k, axis);
                if nd + EPS < *dist.get(&state).unwrap_or(&f64::INFINITY) {
                    dist.insert(state, nd);
                    back.insert(state, (cur.key, cur.axis));
                    heap.push(Open {
                        cost: nd,
                        priority: nd + (q.x - end.x).abs() + (q.y - end.y).abs(),
                        key: k,
                        axis,
                    });
                }
            }
        }
    }
    None
}

/// Route with hard obstacle clearance, ordered waypoints, and endpoint stubs.
/// An impossible segment returns `RouteImpossible` and no unsafe route.
pub fn route(req: &RouteRequest) -> RouteResult {
    let preferred = route_at(req, CLEARANCE);
    if !preferred
        .diagnostics
        .iter()
        .any(|d| d.code == "RouteImpossible")
    {
        return preferred;
    }
    // Compact, nonoverlapping cards still need a real port exit. Keep a hard
    // eight-unit body margin; never return a soft collision or move a node.
    let compact = route_at(req, COMPACT_CLEARANCE);
    if compact.diagnostics.is_empty() {
        compact
    } else {
        preferred
    }
}
fn route_at(req: &RouteRequest, clearance: f64) -> RouteResult {
    let invalid_rect = |r: &Rect| {
        ![r.x, r.y, r.width, r.height].iter().all(|v| v.is_finite())
            || r.width < 0.0
            || r.height < 0.0
    };
    let valid_terminal = |t: &Terminal| {
        [t.point.x, t.point.y, t.normal.x, t.normal.y]
            .iter()
            .all(|v| v.is_finite())
            && (t.normal.x.abs() + t.normal.y.abs() > 0.0)
            && !invalid_rect(&t.body)
    };
    let bad = !valid_terminal(&req.start)
        || !valid_terminal(&req.end)
        || req.obstacles.iter().any(invalid_rect)
        || req
            .waypoints
            .iter()
            .any(|p| !p.x.is_finite() || !p.y.is_finite())
        || req
            .tracks
            .iter()
            .flat_map(|t| &t.points)
            .any(|p| !p.x.is_finite() || !p.y.is_finite())
        || req.tracks.iter().any(|t| {
            t.points
                .windows(2)
                .any(|w| (w[0].x - w[1].x).abs() >= EPS && (w[0].y - w[1].y).abs() >= EPS)
        })
        || req.scope.as_ref().is_some_and(invalid_rect);
    if bad {
        return failure(
            &req.source,
            "RouteInvalidInput",
            "Route geometry must be finite, rectangles nonnegative, and terminal normals nonzero.",
        );
    }
    let mut obstacles: Vec<Rect> = req
        .obstacles
        .iter()
        .map(|r| inflate_at(r, clearance))
        .collect();
    let start_body = body_rect_at(&req.start, clearance);
    let end_body = body_rect_at(&req.end, clearance);
    obstacles.push(start_body.clone());
    obstacles.push(end_body.clone());
    let mut start_others: Vec<_> = req
        .obstacles
        .iter()
        .map(|r| inflate_at(r, clearance))
        .collect();
    let mut end_others = start_others.clone();
    if start_body != end_body {
        start_others.push(end_body.clone());
        end_others.push(start_body.clone());
    }
    let safe_stub = |terminal: &Terminal, desired: f64, own: &Rect, others: &[Rect]| {
        let minimum = if terminal.body.width == 0.0 && terminal.body.height == 0.0 {
            1.0
        } else {
            clearance
        };
        [desired, minimum]
            .into_iter()
            .map(|length| stub(terminal, length))
            .find(|point| !inside(own, point) && clear(&terminal.point, point, others))
    };
    let (Some(s), Some(e)) = (
        safe_stub(&req.start, SOURCE_STUB, &start_body, &start_others),
        safe_stub(&req.end, TARGET_STUB, &end_body, &end_others),
    ) else {
        return failure(
            &req.source,
            "RouteImpossible",
            "No obstacle-clear terminal exit is available; move the overlapping bodies or ports.",
        );
    };
    let mut anchors = vec![s.clone()];
    anchors.extend(req.waypoints.iter().cloned());
    anchors.push(e.clone());
    let mut out = vec![req.start.point.clone(), s.clone()];
    let mut failed = false;
    for pair in anchors.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if obstacles.iter().any(|r| inside(r, a) || inside(r, b)) {
            failed = true;
            break;
        }
        let path = search(
            a,
            b,
            &obstacles,
            req.scope.as_ref(),
            &req.tracks,
            &req.source,
        );
        if let Some(mut path) = path {
            if !path.is_empty() {
                path.remove(0);
            }
            out.extend(path);
        } else {
            failed = true;
            break;
        }
    }
    if !failed {
        out.push(req.end.point.clone());
    }
    let diagnostics = if failed {
        vec![Diagnostic{layer: None,code:"RouteImpossible".into(),severity:Severity::Error,message:"No collision-free orthogonal route exists; check obstacles, scope, and authored waypoints.".into(),targets:vec![req.source.clone()]}]
    } else {
        Vec::new()
    };
    if !failed && req.waypoints.is_empty() {
        out = simplify(out);
    }
    let marks = if failed {
        Vec::new()
    } else {
        marks(&out, &req.tracks, &req.source)
    };
    let path = if failed {
        String::new()
    } else {
        rounded_path(&out, 10.0, &req.waypoints)
    };
    RouteResult {
        points: if failed { Vec::new() } else { out },
        path,
        marks,
        diagnostics,
    }
}

fn failure(source: &str, code: &str, message: &str) -> RouteResult {
    RouteResult {
        points: Vec::new(),
        path: String::new(),
        marks: Vec::new(),
        diagnostics: vec![Diagnostic {
            layer: None,
            code: code.into(),
            severity: Severity::Error,
            message: message.into(),
            targets: vec![source.into()],
        }],
    }
}

#[cfg(test)]
#[path = "routing/tests.rs"]
mod tests;

/// Classify crossings and fanout joins against complete tracks after a bounded routing search.
pub fn track_marks(points: &[Point], tracks: &[Track], source: &str) -> Vec<RouteMark> {
    marks(points, tracks, source)
}
