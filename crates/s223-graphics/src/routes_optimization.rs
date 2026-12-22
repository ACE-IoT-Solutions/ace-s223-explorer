use super::routes::{contains, frame_rect, obstacles, point, terminal};
use super::{Point, Scene};
use pid_model::editor::routing::{self, RouteRequest, Track};

pub(super) fn apply(scene: &mut Scene) {
    // Whole-drawing passes are bounded; large graphs retain the complete initial route set.
    let continuation_count = scene
        .groups
        .iter()
        .flat_map(|g| &g.boundary_anchors)
        .map(|a| a.member_paths.len())
        .sum::<usize>();
    if scene.lines.len() + continuation_count > 96 {
        return;
    }
    let mut previous = super::quality::measure(scene, &[], &[]);
    for _ in 0..2 {
        let mut improved = false;
        let mut order: Vec<_> = (0..scene.lines.len()).collect();
        order.sort_by(|a, b| {
            let length = |i: usize| {
                scene.lines[i]
                    .path
                    .windows(2)
                    .map(|p| (p[0].x - p[1].x).abs() + (p[0].y - p[1].y).abs())
                    .sum::<f64>()
            };
            length(*b).total_cmp(&length(*a)).then(a.cmp(b))
        });
        for index in order {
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
            let source = super::quality::alias(
                scene,
                line.from_connection_point_id.as_deref().unwrap_or(&line.id),
            );
            let tracks = scene
                .lines
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != index)
                .map(|(_, l)| Track {
                    source: super::quality::alias(
                        scene,
                        l.from_connection_point_id.as_deref().unwrap_or(&l.id),
                    ),
                    points: l.path.iter().map(point).collect(),
                })
                .chain(
                    scene
                        .groups
                        .iter()
                        .flat_map(|g| &g.boundary_anchors)
                        .flat_map(|a| {
                            a.member_paths.iter().map(|p| Track {
                                source: super::quality::alias(scene, &a.connection_point_id),
                                points: p.iter().map(point).collect(),
                            })
                        }),
                )
                .collect();
            let scope = scene
                .groups
                .iter()
                .filter(|g| contains(scene, g, &line.from) && contains(scene, g, &line.to))
                .min_by(|a, b| (a.width * a.height).total_cmp(&(b.width * b.height)))
                .map(frame_rect);
            let result = routing::route(&RouteRequest {
                source,
                start,
                end,
                waypoints: vec![],
                obstacles: obstacles(scene, &line.from, &line.to),
                tracks,
                scope,
            });
            if !result.diagnostics.is_empty() || result.points.len() < 2 {
                continue;
            }
            let next = result
                .points
                .into_iter()
                .map(|p| Point { x: p.x, y: p.y })
                .collect();
            let old = std::mem::replace(&mut scene.lines[index].path, next);
            let score = super::quality::measure(scene, &[], &[]);
            if score.better(&previous) {
                previous = score;
                improved = true;
            } else {
                scene.lines[index].path = old;
            }
        }
        let continuations: Vec<_> = scene
            .groups
            .iter()
            .enumerate()
            .flat_map(|(g, frame)| {
                frame
                    .boundary_anchors
                    .iter()
                    .enumerate()
                    .flat_map(move |(a, anchor)| {
                        (0..anchor.member_paths.len()).map(move |p| (g, a, p))
                    })
            })
            .collect();
        for (group, anchor, path) in continuations {
            let tracks = super::quality::paths(scene)
                .into_iter()
                .map(|(source, points)| Track {
                    source,
                    points: points.iter().map(point).collect(),
                })
                .collect();
            let Some(request) =
                super::route_requests::continuation(scene, group, anchor, path, tracks)
            else {
                continue;
            };
            let result = routing::route(&request);
            if !result.diagnostics.is_empty() || result.points.len() < 2 {
                continue;
            }
            let next = result
                .points
                .into_iter()
                .map(|p| Point { x: p.x, y: p.y })
                .collect();
            let old = std::mem::replace(
                &mut scene.groups[group].boundary_anchors[anchor].member_paths[path],
                next,
            );
            let score = super::quality::measure(scene, &[], &[]);
            if score.better(&previous) {
                previous = score;
                improved = true;
            } else {
                scene.groups[group].boundary_anchors[anchor].member_paths[path] = old;
            }
        }
        if !improved {
            break;
        }
    }
}
