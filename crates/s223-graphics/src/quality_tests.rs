use super::*;
use serde_json::json;

fn two_paths(first: &[(f64, f64)], second: &[(f64, f64)]) -> Scene {
    let points = |p: &[(f64, f64)]| {
        p.iter()
            .map(|p| json!({"x":p.0,"y":p.1}))
            .collect::<Vec<_>>()
    };
    serde_json::from_value(json!({"width":100,"height":100,"groups":[],"symbols":[],"bindings":[],"diagnostics":[],"lines":[
        {"id":"a","from":"s1","to":"t1","fromConnectionPointId":"urn:cp:a","path":points(first)},
        {"id":"b","from":"s2","to":"t2","fromConnectionPointId":"urn:cp:b","path":points(second)}
    ]})).unwrap()
}

#[test]
fn crossings_and_ambiguous_overlaps_are_distinct_from_true_source_branches() {
    let mut scene = two_paths(&[(0., 10.), (20., 10.)], &[(10., 0.), (10., 20.)]);
    assert_eq!(quality::measure(&scene, &[], &[]).crossings, 1);
    scene.lines[1].from_connection_point_id = scene.lines[0].from_connection_point_id.clone();
    assert_eq!(quality::measure(&scene, &[], &[]).crossings, 0);
    let mut scene = two_paths(&[(0., 10.), (20., 10.)], &[(5., 10.), (15., 10.)]);
    assert_eq!(quality::measure(&scene, &[], &[]).overlap, 10.);
    scene.lines[1].from_connection_point_id = scene.lines[0].from_connection_point_id.clone();
    assert_eq!(quality::measure(&scene, &[], &[]).overlap, 0.);
}

#[test]
fn missing_routes_cannot_win_by_having_less_geometry() {
    let full = two_paths(&[(0., 0.), (100., 0.)], &[(0., 50.), (100., 50.)]);
    let mut missing = full.clone();
    missing.lines[0].path.clear();
    let good = quality::measure(&full, &[], &[]);
    let bad = quality::measure(&missing, &[], &[]);
    assert!(bad.length < good.length);
    assert!(good.better(&bad));
}

#[test]
fn observation_leaders_affect_scoring_and_bounds() {
    let scene = two_paths(&[(0., 0.), (10., 0.)], &[(0., 50.), (10., 50.)]);
    let before = quality::measure(&scene, &[], &[]);
    let leader = measurement::Leader {
        sensor: "sensor".into(),
        property: "p".into(),
        location: "cp".into(),
        target: Point { x: 1000., y: 1000. },
        points: vec![
            Point { x: 0., y: 0. },
            Point { x: 0., y: 1000. },
            Point { x: 1000., y: 1000. },
        ],
    };
    let after = quality::measure(&scene, &[leader], &[]);
    assert!(after.length > before.length + 1000.);
    assert!(after.area > before.area);
}
