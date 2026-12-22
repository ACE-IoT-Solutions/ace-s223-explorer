//! Split alias continuations at the immediate enclosing equipment/System interface.
use super::{Point, Scene};
pub(super) fn apply(scene: &mut Scene) {
    let snapshot = scene.clone();
    let original = &snapshot.groups;
    for frame in &mut scene.groups {
        let parent = original.iter().find(|g| g.id == frame.id).unwrap();
        for anchor in &mut frame.boundary_anchors {
            for path in &mut anchor.member_paths {
                let Some(first) = path.first() else { continue };
                let Some(owner) = snapshot
                    .symbols
                    .iter()
                    .find(|s| super::routes::body_normal(s, first).is_some())
                else {
                    continue;
                };
                let inner = original
                    .iter()
                    .filter(|g| {
                        g.id != frame.id
                            && super::routes::contains(&snapshot, parent, &g.id)
                            && super::routes::contains(&snapshot, g, &owner.id)
                    })
                    .filter_map(|g| {
                        g.boundary_anchors
                            .iter()
                            .find(|a| {
                                a.member_connection_point_ids
                                    .iter()
                                    .any(|id| anchor.member_connection_point_ids.contains(id))
                            })
                            .map(|a| (g, a))
                    })
                    .max_by(|(a, _), (b, _)| (a.width * a.height).total_cmp(&(b.width * b.height)));
                if let Some((_, inner)) = inner {
                    *path = vec![
                        Point {
                            x: inner.x,
                            y: inner.y,
                        },
                        Point {
                            x: anchor.x,
                            y: inner.y,
                        },
                        Point {
                            x: anchor.x,
                            y: anchor.y,
                        },
                    ];
                }
            }
        }
    }
}
