use super::*;

fn terminal(x: f64, y: f64, nx: f64, ny: f64, body_x: f64, body_y: f64) -> Terminal {
    Terminal {
        point: p(x, y),
        normal: p(nx, ny),
        body: Rect {
            x: body_x,
            y: body_y,
            width: 20.0,
            height: 20.0,
        },
    }
}
fn request() -> RouteRequest {
    RouteRequest {
        source: "signal".into(),
        start: terminal(20.0, 50.0, 1.0, 0.0, 0.0, 40.0),
        end: terminal(180.0, 50.0, -1.0, 0.0, 180.0, 40.0),
        waypoints: vec![],
        obstacles: vec![],
        tracks: vec![],
        scope: None,
    }
}
fn orthogonal(points: &[Point]) -> bool {
    points
        .windows(2)
        .all(|w| (w[0].x - w[1].x).abs() < EPS || (w[0].y - w[1].y).abs() < EPS)
}

#[test]
fn routes_around_blocker_without_collision() {
    let mut r = request();
    r.obstacles.push(Rect {
        x: 75.0,
        y: 25.0,
        width: 50.0,
        height: 50.0,
    });
    let out = route(&r);
    assert!(out.diagnostics.is_empty());
    assert!(orthogonal(&out.points));
    assert!(out
        .points
        .windows(2)
        .all(|w| clear(&w[0], &w[1], &[inflate(&r.obstacles[0])])));
}

#[test]
fn enforces_clearance_and_rejects_blocked_terminal_stub() {
    let mut r = request();
    r.obstacles.push(Rect {
        x: 35.0,
        y: 45.0,
        width: 10.0,
        height: 10.0,
    });
    let blocked = route(&r);
    assert_eq!(blocked.diagnostics[0].code, "RouteImpossible");
    r.obstacles.clear();
    r.obstacles.push(Rect {
        x: 70.0,
        y: 30.0,
        width: 40.0,
        height: 40.0,
    });
    let out = route(&r);
    assert!(out.diagnostics.is_empty());
    let inflated = inflate(&r.obstacles[0]);
    assert!(out
        .points
        .windows(2)
        .all(|w| clear(&w[0], &w[1], &[inflated.clone()])));
}

#[test]
fn protects_both_terminal_bodies_when_target_is_behind_source() {
    let mut r = request();
    r.start = terminal(120.0, 50.0, -1.0, 0.0, 120.0, 40.0);
    r.end = terminal(20.0, 50.0, 1.0, 0.0, 0.0, 40.0);
    let out = route(&r);
    assert!(out.diagnostics.is_empty());
    assert!(orthogonal(&out.points));
    let bodies = [body_rect(&r.start), body_rect(&r.end)];
    assert!(out
        .points
        .windows(2)
        .skip(1)
        .take(out.points.len().saturating_sub(3))
        .all(|w| clear(&w[0], &w[1], &bodies)));
}

#[test]
fn retains_authored_waypoints_and_reports_impossible_waypoint() {
    let mut r = request();
    let waypoint = p(90.333, 100.777);
    r.waypoints.push(waypoint.clone());
    let out = route(&r);
    assert!(out.diagnostics.is_empty());
    assert!(out.points.contains(&waypoint));
    assert!(orthogonal(&out.points));
    assert!(out.path.contains("90.333 100.777"));
    r.obstacles.push(Rect {
        x: 70.0,
        y: 80.0,
        width: 40.0,
        height: 40.0,
    });
    let failed = route(&r);
    assert!(failed.points.is_empty());
    assert_eq!(failed.diagnostics[0].code, "RouteImpossible");
}

#[test]
fn scope_can_make_route_impossible() {
    let mut r = request();
    r.scope = Some(Rect {
        x: 40.0,
        y: 40.0,
        width: 120.0,
        height: 20.0,
    });
    let out = route(&r);
    assert!(out.diagnostics.is_empty());
    r.scope = Some(Rect {
        x: 80.0,
        y: 45.0,
        width: 20.0,
        height: 10.0,
    });
    assert_eq!(route(&r).diagnostics[0].code, "RouteImpossible");
}

#[test]
fn marks_crossings_as_bridges_and_same_signal_as_joins() {
    let mut r = request();
    r.tracks.push(Track {
        source: "other".into(),
        points: vec![p(100.0, 20.0), p(100.0, 80.0)],
    });
    let out = route(&r);
    assert!(out.marks.iter().any(|m| m.kind == "bridge"));
    r.tracks[0].source = "signal".into();
    let out = route(&r);
    assert!(!out.marks.iter().any(|m| m.kind == "bridge"));
}

#[test]
fn sequential_same_signal_routes_mark_shared_trunk_divergence() {
    let mut first = request();
    first.waypoints.push(p(80.0, 50.0));
    let one = route(&first);
    assert!(one.diagnostics.is_empty());
    let mut second = first.clone();
    second.end = terminal(180.0, 130.0, -1.0, 0.0, 180.0, 120.0);
    second.waypoints.clear();
    second.tracks.push(Track {
        source: "signal".into(),
        points: one.points,
    });
    let two = route(&second);
    assert!(two.diagnostics.is_empty());
    assert!(two.marks.iter().any(|m| m.kind == "join"));
}

#[test]
fn nearby_parallel_track_uses_a_spacing_lane() {
    let mut r = request();
    r.tracks.push(Track {
        source: "other".into(),
        points: vec![p(40.0, 50.0), p(148.0, 50.0)],
    });
    let out = route(&r);
    assert!(out.diagnostics.is_empty());
    assert!(out
        .points
        .iter()
        .any(|q| (q.y - 34.0).abs() < EPS || (q.y - 66.0).abs() < EPS));
}

#[test]
fn rejects_nonfinite_geometry_and_zero_terminal_normal() {
    let mut r = request();
    r.start.normal = p(0.0, 0.0);
    assert_eq!(route(&r).diagnostics[0].code, "RouteInvalidInput");
    r = request();
    r.waypoints.push(p(f64::NAN, 0.0));
    assert_eq!(route(&r).diagnostics[0].code, "RouteInvalidInput");
}

#[test]
fn rounded_svg_preserves_zero_axes_and_close_terminals_have_safe_short_exits() {
    let points = vec![
        p(254.0, 232.0),
        p(274.0, 232.0),
        p(318.0, 232.0),
        p(318.0, 292.0),
        p(350.0, 292.0),
    ];
    let path = super::rounded_path(&points, 10.0, &[]);
    assert!(path.starts_with("M254 232 L264 232"), "{path}");
    assert!(!path.contains("L264 222"));
    let req = RouteRequest {
        source: "tight".into(),
        start: Terminal {
            point: p(100.0, 50.0),
            normal: p(1.0, 0.0),
            body: Rect {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
        },
        end: Terminal {
            point: p(140.0, 50.0),
            normal: p(-1.0, 0.0),
            body: Rect {
                x: 140.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
        },
        waypoints: vec![],
        obstacles: vec![],
        tracks: vec![],
        scope: None,
    };
    let result = route(&req);
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    assert_eq!(result.points.first(), Some(&req.start.point));
    assert_eq!(result.points.last(), Some(&req.end.point));
    assert!(result
        .points
        .windows(2)
        .all(|pair| pair[0].x == pair[1].x || pair[0].y == pair[1].y));
}

#[test]
fn compact_facing_ports_route_across_sixteen_unit_gap_without_body_collision() {
    let mut r = request();
    r.end = terminal(36.0, 50.0, -1.0, 0.0, 36.0, 40.0);
    let out = route(&r);
    assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
    assert_eq!(out.points.first(), Some(&r.start.point));
    assert_eq!(out.points.last(), Some(&r.end.point));
    assert!(orthogonal(&out.points));
    assert!(out
        .points
        .iter()
        .all(|point| point.x >= 20.0 && point.x <= 36.0));
}

#[test]
fn compact_exit_keeps_eight_unit_clearance_from_actual_third_body() {
    let mut r = request();
    r.obstacles.push(Rect {
        x: 36.0,
        y: 45.0,
        width: 10.0,
        height: 10.0,
    });
    let out = route(&r);
    assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
    assert!(orthogonal(&out.points));
    let hard_margin = inflate_at(&r.obstacles[0], COMPACT_CLEARANCE);
    assert!(out
        .points
        .windows(2)
        .all(|pair| clear(&pair[0], &pair[1], &[hard_margin.clone()])));
    r.obstacles[0].x = 35.0;
    assert_eq!(route(&r).diagnostics[0].code, "RouteImpossible");
}
