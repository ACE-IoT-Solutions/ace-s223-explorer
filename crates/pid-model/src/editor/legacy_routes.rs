//! One-time cleanup of exact route hints shipped by prior portal demo revisions.
//! Node positions and any differing/custom route coordinates are preserved.
use crate::ProjectDocument;
struct Signature {
    project: &'static str,
    id: &'static str,
    from: (&'static str, &'static str),
    to: (&'static str, &'static str),
    points: &'static [(f64, f64)],
}
// Recorded from examples in fc26676 (logical) and bdd0a6f (physical), plus the
// short-lived compact reference presentation checkpoint. These were portal defaults.
const SIGNATURES: &[Signature] = &[
    Signature {
        project: "reference-vav",
        id: "c6",
        from: ("chw-pump", "water-out"),
        to: ("ahu", "chilled-water-in"),
        points: &[(1400., 1120.), (0., 1120.), (0., 300.)],
    },
    Signature {
        project: "reference-vav",
        id: "c7",
        from: ("valve", "water-out"),
        to: ("coil", "water-in"),
        points: &[(1100., 850.), (0., 850.), (0., 220.)],
    },
    Signature {
        project: "reference-vav",
        id: "c7",
        from: ("valve", "water-out"),
        to: ("coil", "water-in"),
        points: &[(1040., 740.), (1040., 360.), (800., 360.), (800., 310.)],
    },
    Signature {
        project: "reference-vav",
        id: "c7",
        from: ("valve", "water-out"),
        to: ("coil", "water-in"),
        points: &[(1040., 500.), (1040., 360.), (800., 360.), (800., 320.)],
    },
    Signature {
        project: "reference-vav",
        id: "c8",
        from: ("coil", "water-out"),
        to: ("chw-pump", "water-in"),
        points: &[(1370., 255.), (1370., 700.), (1000., 700.)],
    },
    Signature {
        project: "reference-vav",
        id: "c8",
        from: ("ahu", "chilled-water-out"),
        to: ("chw-pump", "water-in"),
        points: &[(1370., 255.), (1370., 1050.), (1000., 1050.)],
    },
    Signature {
        project: "reference-vav",
        id: "c11",
        from: ("zone-air-space", "return-out"),
        to: ("return-air-damper", "air-in"),
        points: &[(1950., 90.), (0., 90.), (0., 430.)],
    },
    Signature {
        project: "reference-vav",
        id: "c11",
        from: ("zone-air-space", "return-out"),
        to: ("ahu", "return-air-in"),
        points: &[(1950., 90.), (0., 90.), (0., 430.)],
    },
    Signature {
        project: "branched-air-water",
        id: "c11",
        from: ("zone-air-space", "return-out"),
        to: ("return-air-damper", "air-in"),
        points: &[(2810., 20.), (0., 20.), (0., 700.)],
    },
    Signature {
        project: "branched-air-water",
        id: "c11",
        from: ("zone-air-space", "return-out"),
        to: ("ahu", "return-air-in"),
        points: &[(2810., 20.), (0., 20.), (0., 700.)],
    },
    Signature {
        project: "branched-air-water",
        id: "pump-to-ahu-water-in",
        from: ("chw-pump", "water-out"),
        to: ("water-split", "in"),
        points: &[(1500., 1750.), (0., 1750.), (0., 1000.)],
    },
    Signature {
        project: "branched-air-water",
        id: "pump-to-ahu-water-in",
        from: ("chw-pump", "water-out"),
        to: ("ahu", "chilled-water-in"),
        points: &[(1500., 1750.), (0., 1750.), (0., 1000.)],
    },
    Signature {
        project: "branched-air-water",
        id: "ahu-water-out-to-pump",
        from: ("water-merge", "out"),
        to: ("chw-pump", "water-in"),
        points: &[(2100., 1000.), (2100., 1600.), (1000., 1600.)],
    },
    Signature {
        project: "branched-air-water",
        id: "ahu-water-out-to-pump",
        from: ("ahu", "chilled-water-out"),
        to: ("chw-pump", "water-in"),
        points: &[(2100., 1000.), (2100., 1600.), (1000., 1600.)],
    },
];

pub(crate) fn normalize_legacy_demo_routes(document: &mut ProjectDocument) -> usize {
    let mut changed = 0;
    for connection in &mut document.connections {
        if SIGNATURES.iter().any(|signature| {
            (signature.project == document.project.id
                // The economizer inherited these exact reference presentation hints.
                // Endpoints and every coordinate still have to match below.
                || (document.project.id == "economizer-dual-path" && signature.project == "reference-vav"))
                && signature.id == connection.id
                && signature.from
                    == (
                        connection.from.equipment.as_str(),
                        connection.from.port.as_str(),
                    )
                && signature.to
                    == (
                        connection.to.equipment.as_str(),
                        connection.to.port.as_str(),
                    )
                && signature.points.len() == connection.route.len()
                && signature
                    .points
                    .iter()
                    .zip(&connection.route)
                    .all(|((x, y), point)| *x == point.x && *y == point.y)
        }) {
            connection.route.clear();
            changed += 1;
        }
    }
    changed
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn economizer_clears_only_exact_inherited_hints_and_keeps_custom_waypoints() {
        let mut doc: ProjectDocument = serde_json::from_str(include_str!(
            "../../../../examples/economizer-dual-path.json"
        ))
        .unwrap();
        // Historical inherited defaults are the migration input, independent of
        // the improved authored routes currently shipped by this example.
        for (id, points) in [
            ("c6", vec![(1400., 1120.), (0., 1120.), (0., 300.)]),
            (
                "c7",
                vec![(1040., 740.), (1040., 360.), (800., 360.), (800., 310.)],
            ),
            ("c8", vec![(1370., 255.), (1370., 1050.), (1000., 1050.)]),
            ("c11", vec![(1950., 90.), (0., 90.), (0., 430.)]),
        ] {
            doc.connections
                .iter_mut()
                .find(|c| c.id == id)
                .unwrap()
                .route = points
                .into_iter()
                .map(|(x, y)| crate::Point { x, y })
                .collect();
        }
        let poses: Vec<_> = doc.equipment.iter().map(|e| e.layout.clone()).collect();
        doc.connections
            .iter_mut()
            .find(|c| c.id == "c6")
            .unwrap()
            .route[0]
            .x += 0.125;
        let custom = doc
            .connections
            .iter()
            .find(|c| c.id == "c6")
            .unwrap()
            .route
            .clone();
        assert_eq!(normalize_legacy_demo_routes(&mut doc), 3);
        assert_eq!(
            doc.connections.iter().find(|c| c.id == "c6").unwrap().route,
            custom
        );
        assert_eq!(
            doc.equipment
                .iter()
                .map(|e| e.layout.clone())
                .collect::<Vec<_>>(),
            poses
        );
        assert_eq!(normalize_legacy_demo_routes(&mut doc), 0);
    }
    #[test]
    fn known_saved_reference_defaults_clear_once_without_moving_user_nodes() {
        let mut doc: ProjectDocument =
            serde_json::from_str(include_str!("../../../../examples/single-duct-vav.json"))
                .unwrap();
        for signature in SIGNATURES.iter().filter(|s| s.project == doc.project.id) {
            if let Some(edge) = doc.connections.iter_mut().find(|edge| {
                edge.id == signature.id
                    && edge.from.equipment == signature.from.0
                    && edge.to.equipment == signature.to.0
            }) {
                edge.route = signature
                    .points
                    .iter()
                    .map(|(x, y)| crate::Point { x: *x, y: *y })
                    .collect();
            }
        }
        doc.equipment
            .iter_mut()
            .find(|node| node.id == "valve")
            .unwrap()
            .layout = crate::Point {
            x: 512.375,
            y: 413.25,
        };
        let poses: Vec<_> = doc
            .equipment
            .iter()
            .map(|node| (node.id.clone(), node.layout.clone()))
            .collect();
        assert_eq!(normalize_legacy_demo_routes(&mut doc), 4);
        assert_eq!(normalize_legacy_demo_routes(&mut doc), 0);
        assert_eq!(
            poses,
            doc.equipment
                .iter()
                .map(|node| (node.id.clone(), node.layout.clone()))
                .collect::<Vec<_>>()
        );
    }
    #[test]
    fn custom_coordinates_endpoints_and_other_project_ids_are_not_matched() {
        let mut doc: ProjectDocument =
            serde_json::from_str(include_str!("../../../../examples/single-duct-vav.json"))
                .unwrap();
        let signature = &SIGNATURES[0];
        let edge = doc
            .connections
            .iter_mut()
            .find(|edge| edge.id == signature.id)
            .unwrap();
        edge.route = signature
            .points
            .iter()
            .map(|(x, y)| crate::Point { x: *x, y: *y })
            .collect();
        edge.route[0].x += 0.125;
        let custom = edge.route.clone();
        assert_eq!(normalize_legacy_demo_routes(&mut doc), 0);
        assert_eq!(
            doc.connections
                .iter()
                .find(|edge| edge.id == "c6")
                .unwrap()
                .route,
            custom
        );
        doc.connections
            .iter_mut()
            .find(|edge| edge.id == "c6")
            .unwrap()
            .route = signature
            .points
            .iter()
            .map(|(x, y)| crate::Point { x: *x, y: *y })
            .collect();
        doc.project.id = "user-project".into();
        assert_eq!(normalize_legacy_demo_routes(&mut doc), 0);
    }
}
