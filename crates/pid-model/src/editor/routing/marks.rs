use super::{p, same, Point, RouteMark, Track, EPS};

fn point_on_segment(q: &Point, a: &Point, b: &Point) -> bool {
    if (a.x - b.x).abs() < EPS {
        (q.x - a.x).abs() < EPS && q.y >= a.y.min(b.y) - EPS && q.y <= a.y.max(b.y) + EPS
    } else if (a.y - b.y).abs() < EPS {
        (q.y - a.y).abs() < EPS && q.x >= a.x.min(b.x) - EPS && q.x <= a.x.max(b.x) + EPS
    } else {
        false
    }
}
pub(super) fn marks(points: &[Point], tracks: &[Track], source: &str) -> Vec<RouteMark> {
    let mut out = Vec::new();
    for t in tracks {
        if t.source == source {
            for i in 1..points.len().saturating_sub(1) {
                let before = overlaps_any(&points[i - 1], &points[i], &t.points);
                let after = overlaps_any(&points[i], &points[i + 1], &t.points);
                if before != after && point_on_any_segment(&points[i], &t.points) {
                    let shared = if before {
                        &points[i - 1]
                    } else {
                        &points[i + 1]
                    };
                    out.push(RouteMark {
                        point: points[i].clone(),
                        kind: "join".into(),
                        vertical: (shared.x - points[i].x).abs() < EPS,
                    });
                }
            }
            for a in points.windows(2) {
                for b in t.points.windows(2) {
                    if let Some(q) = crossing(a, b) {
                        if !out.iter().any(|m| same(&m.point, &q)) {
                            out.push(RouteMark {
                                point: q,
                                kind: "join".into(),
                                vertical: (a[0].x - a[1].x).abs() < EPS,
                            });
                        }
                    }
                }
            }
            continue;
        }
        for a in points.windows(2) {
            for b in t.points.windows(2) {
                let av = (a[0].x - a[1].x).abs() < EPS;
                let bv = (b[0].x - b[1].x).abs() < EPS;
                if av == bv {
                    continue;
                }
                let (v, h) = if av { (a, b) } else { (b, a) };
                let x = v[0].x;
                let y = h[0].y;
                if x > h[0].x.min(h[1].x) + 10.0
                    && x < h[0].x.max(h[1].x) - 10.0
                    && y > v[0].y.min(v[1].y) + 10.0
                    && y < v[0].y.max(v[1].y) - 10.0
                {
                    if !out.iter().any(|m| same(&m.point, &p(x, y))) {
                        out.push(RouteMark {
                            point: p(x, y),
                            kind: "bridge".into(),
                            vertical: av,
                        });
                    }
                }
            }
        }
    }
    out
}
fn point_on_any_segment(q: &Point, points: &[Point]) -> bool {
    points.windows(2).any(|s| point_on_segment(q, &s[0], &s[1]))
}
fn crossing(a: &[Point], b: &[Point]) -> Option<Point> {
    let av = (a[0].x - a[1].x).abs() < EPS;
    let bv = (b[0].x - b[1].x).abs() < EPS;
    if av == bv {
        return None;
    }
    let (v, h) = if av { (a, b) } else { (b, a) };
    let q = p(v[0].x, h[0].y);
    (point_on_segment(&q, &v[0], &v[1]) && point_on_segment(&q, &h[0], &h[1])).then_some(q)
}
fn overlaps_any(a: &Point, b: &Point, segments: &[Point]) -> bool {
    segments
        .windows(2)
        .any(|s| collinear_overlap(a, b, &s[0], &s[1]))
}
fn collinear_overlap(a: &Point, b: &Point, c: &Point, d: &Point) -> bool {
    if (a.x - b.x).abs() < EPS && (c.x - d.x).abs() < EPS && (a.x - c.x).abs() < EPS {
        a.y.max(b.y).min(c.y.max(d.y)) - a.y.min(b.y).max(c.y.min(d.y)) > EPS
    } else if (a.y - b.y).abs() < EPS && (c.y - d.y).abs() < EPS && (a.y - c.y).abs() < EPS {
        a.x.max(b.x).min(c.x.max(d.x)) - a.x.min(b.x).max(c.x.min(d.x)) > EPS
    } else {
        false
    }
}

pub(super) fn rounded_path(points: &[Point], radius: f64, authored: &[Point]) -> String {
    if points.len() < 2 {
        return String::new();
    }
    let sign = |value: f64| if value == 0.0 { 0.0 } else { value.signum() };
    let mut s = format!("M{} {}", points[0].x, points[0].y);
    for i in 1..points.len() - 1 {
        let (a, b, c) = (&points[i - 1], &points[i], &points[i + 1]);
        if authored.iter().any(|q| same(q, b)) {
            s += &format!(" L{} {}", b.x, b.y);
            continue;
        }
        let before = (a.x - b.x).abs() + (a.y - b.y).abs();
        let after = (c.x - b.x).abs() + (c.y - b.y).abs();
        let bend = radius.min(before / 2.0).min(after / 2.0);
        let ix = sign(b.x - a.x);
        let iy = sign(b.y - a.y);
        let ox = sign(c.x - b.x);
        let oy = sign(c.y - b.y);
        if bend < EPS {
            s += &format!(" L{} {}", b.x, b.y)
        } else {
            s += &format!(
                " L{} {} Q{} {} {} {}",
                b.x - ix * bend,
                b.y - iy * bend,
                b.x,
                b.y,
                b.x + ox * bend,
                b.y + oy * bend
            )
        }
    }
    let z = points.last().unwrap();
    s + &format!(" L{} {}", z.x, z.y)
}
