use super::*;

#[cfg(test)]
mod logical_route_regression {
    use super::*;
    #[test]
    fn shipped_logical_system_keeps_all_connections_and_exact_endpoints() {
        let doc = crate::parse(include_str!(
            "../../../../examples/system-only-air-handler.json"
        ))
        .unwrap();
        let snapshot = state(&doc, None);
        let blocked: Vec<_> = snapshot
            .diagnostics
            .iter()
            .filter(|d| d.code.starts_with("Route"))
            .collect();
        assert!(blocked.is_empty(), "{blocked:#?}");
        assert_eq!(snapshot.lines.len(), doc.connections.len());
        for connection in &doc.connections {
            let line = snapshot
                .lines
                .iter()
                .find(|line| line.id == connection.id)
                .unwrap();
            assert_eq!(line.from, connection.from);
            assert_eq!(line.to, connection.to);
            assert!(line.points.len() >= 2, "{}", line.id);
            assert!(line
                .points
                .windows(2)
                .all(|pair| pair[0].x == pair[1].x || pair[0].y == pair[1].y));
        }
    }
}

#[cfg(test)]
mod logical_pose_regression {
    use super::*;
    #[test]
    fn logical_group_drag_and_contraction_keep_actual_member_routes() {
        let original = crate::parse(include_str!(
            "../../../../examples/system-only-air-handler.json"
        ))
        .unwrap();
        for (dx, dy) in [(0.0, 0.0), (-40.375, -20.125)] {
            for sensor_x in [1010.0, -200.25, 1300.25] {
                let mut doc = original.clone();
                doc.equipment
                    .iter_mut()
                    .find(|n| n.id == "sensor")
                    .unwrap()
                    .layout
                    .x = sensor_x;
                for node in &mut doc.equipment {
                    if original.systems.as_ref().unwrap()[0]
                        .members
                        .contains(&node.id)
                    {
                        node.layout.x += dx;
                        node.layout.y += dy;
                    }
                }
                let snapshot = state(&doc, None);
                let blocked: Vec<_> = snapshot
                    .diagnostics
                    .iter()
                    .filter(|d| d.code.starts_with("Route"))
                    .collect();
                assert!(blocked.is_empty(), "sensor x={sensor_x}: {blocked:#?}");
                assert_eq!(snapshot.lines.len(), doc.connections.len());
                assert!(snapshot.lines.iter().all(|line| line.points.len() >= 2));
            }
        }
    }
}
