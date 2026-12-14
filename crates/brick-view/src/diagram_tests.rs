//! Native diagram layout and provenance regressions.
#[cfg(test)]
mod tests {
    use crate::*;
    use std::collections::BTreeSet;
    fn entity(id: &str, kind: EntityKind) -> Entity {
        Entity {
            source_id: id.into(),
            class_iri: format!("https://brickschema.org/schema/Brick#{id}"),
            label: id.into(),
            kind,
        }
    }
    fn flow(a: &str, b: &str) -> Flow {
        Flow {
            source_id: a.into(),
            target_id: b.into(),
            medium_iri: "http://data.ashrae.org/standard223#Fluid-Air".into(),
            source_ids: vec![format!("urn:connection:{a}:{b}")],
        }
    }
    fn artifact() -> BrickArtifact {
        let entities = vec![
            entity("urn:ahu", EntityKind::Equipment),
            entity("urn:vav", EntityKind::Equipment),
            entity("urn:zone", EntityKind::Space),
            entity("urn:fan", EntityKind::Equipment),
            entity("urn:damper", EntityKind::Equipment),
        ];
        let containers = vec![Container {
            presentation_only: false,
            source_members: vec![],
            project_root: false,
            source_id: "urn:ahu".into(),
            class_iri: "urn:BrickAHU".into(),
            label: "AHU".into(),
            members: vec!["urn:fan".into(), "urn:damper".into()],
        }];
        let relationships = vec![
            Relationship {
                source_id: "urn:ahu".into(),
                predicate_iri: "https://brickschema.org/schema/Brick#hasPart".into(),
                target_id: "urn:fan".into(),
                source_ids: vec!["urn:ahu".into(), "urn:fan".into()],
            },
            Relationship {
                source_id: "urn:ahu".into(),
                predicate_iri: "https://brickschema.org/schema/Brick#hasPart".into(),
                target_id: "urn:damper".into(),
                source_ids: vec!["urn:ahu".into(), "urn:damper".into()],
            },
        ];
        BrickArtifact {
            source_ontology: "urn:brick".into(),
            source_version: "1.5".into(),
            entities,
            containers,
            points: vec![Point {
                source_id: "urn:fan-speed".into(),
                class_iri: "https://brickschema.org/schema/Brick#Supply_Fan_Speed_Sensor".into(),
                label: "Fan speed".into(),
                role: "Sensor".into(),
                quantity_kind: Some("urn:qk:ratio".into()),
                unit: Some("urn:unit:percent".into()),
                owner_ids: vec!["urn:fan".into()],
                source_ids: vec!["urn:fan-speed".into(), "urn:fan".into()],
            }],
            relationships,
            leaf_flows: vec![
                flow("urn:fan", "urn:vav"),
                flow("urn:damper", "urn:vav"),
                flow("urn:vav", "urn:zone"),
            ],
            aggregate_flows: vec![flow("urn:ahu", "urn:vav"), flow("urn:vav", "urn:zone")],
            turtle: String::new(),
            diagnostics: vec![],
        }
    }
    #[test]
    fn default_uses_collapsed_aggregate_and_exact_expansion_uses_leaf_flows() {
        let artifact = artifact();
        let collapsed = diagram(&artifact, &[]);
        assert!(collapsed.nodes.iter().any(|n| n.source_id == "urn:ahu"));
        assert!(!collapsed.nodes.iter().any(|n| n.source_id == "urn:fan"));
        let row = &collapsed
            .nodes
            .iter()
            .find(|n| n.source_id == "urn:ahu")
            .unwrap()
            .point_rows[0];
        assert_eq!(row.source_id, "urn:fan-speed");
        assert_eq!(row.class_label, "Supply Fan Speed Sensor");
        assert_eq!(row.owner_id, "urn:fan");
        assert_eq!(row.owner_ids, vec!["urn:fan"]);
        assert!(collapsed
            .feeds
            .iter()
            .any(|f| f.source_id == "urn:ahu" && f.target_id == "urn:vav"));
        let expanded = diagram(&artifact, &["urn:ahu".into()]);
        assert!(expanded.nodes.iter().any(|n| n.source_id == "urn:fan"));
        assert!(expanded
            .nodes
            .iter()
            .find(|n| n.source_id == "urn:fan")
            .unwrap()
            .point_rows
            .iter()
            .any(|row| row.source_id == "urn:fan-speed"));
        assert!(expanded
            .feeds
            .iter()
            .any(|f| f.source_id == "urn:fan" && f.target_id == "urn:vav"));
        assert!(!expanded
            .feeds
            .iter()
            .any(|f| f.source_id == "urn:ahu" && f.target_id == "urn:vav"));
    }
    #[test]
    fn unknown_selection_and_cycle_are_reported_without_fabricated_feed() {
        let mut artifact = artifact();
        artifact.containers[0].members.push("urn:ahu".into());
        artifact.aggregate_flows.push(flow("urn:zone", "urn:ahu"));
        let diagram = diagram(&artifact, &["urn:not-a-container".into()]);
        assert!(diagram
            .diagnostics
            .iter()
            .any(|d| d.code == "UnknownBrickExpansion"));
        assert!(diagram
            .diagnostics
            .iter()
            .any(|d| d.code == "BrickContainerCycle"));
        assert!(diagram
            .diagnostics
            .iter()
            .any(|d| d.code == "BrickFlowLayoutCycle"));
        assert!(diagram
            .feeds
            .iter()
            .any(|feed| feed.source_id == "urn:ahu" && feed.target_id == "urn:vav"));
    }

    #[test]
    fn reference_collapsed_ahu_shows_each_of_its_three_points_once() {
        let project =
            pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
        let graph = pid_model::compile(&project).unwrap();
        let artifact = crate::generate_graph(&graph).unwrap();
        let ahu = artifact
            .entities
            .iter()
            .find(|entity| entity.label == "AHU")
            .unwrap();
        let collapsed = diagram(&artifact, &[]);
        let node = collapsed
            .nodes
            .iter()
            .find(|node| node.source_id == ahu.source_id)
            .unwrap();
        let sources = node
            .point_rows
            .iter()
            .map(|row| row.source_id.as_str())
            .collect::<BTreeSet<_>>();
        assert_eq!(
            node.point_rows.len(),
            3,
            "collapsed AHU Points: {:?}",
            node.point_rows
        );
        assert_eq!(
            sources.len(),
            3,
            "collapsed AHU repeated Point IDs: {:?}",
            node.point_rows
        );
    }

    #[test]
    fn graph_generated_branched_air_handler_uses_actual_container_and_feed_sources() {
        let project =
            pid_model::parse(include_str!("../../../examples/branched-air-water.json")).unwrap();
        let graph = pid_model::compile(&project).unwrap();
        let artifact = crate::generate_graph(&graph).unwrap();
        let ahu = artifact
            .entities
            .iter()
            .find(|entity| entity.label == "AHU")
            .unwrap();
        let vav = artifact
            .entities
            .iter()
            .find(|entity| entity.label == "VAV box")
            .unwrap();
        let zone = artifact
            .entities
            .iter()
            .find(|entity| entity.class_iri == format!("{REC_NS}Zone"))
            .unwrap();
        assert!(artifact
            .aggregate_flows
            .iter()
            .any(|flow| flow.source_id == ahu.source_id && flow.target_id == vav.source_id));
        assert!(artifact
            .aggregate_flows
            .iter()
            .any(|flow| flow.source_id == vav.source_id && flow.target_id == zone.source_id));
        let collapsed = diagram(&artifact, &[]);
        assert!(!artifact
            .containers
            .iter()
            .any(|container| container.project_root));
        assert!(
            collapsed
                .nodes
                .iter()
                .any(|node| node.source_id == ahu.source_id),
            "AHU was collapsed under {:?}; containers: {:?}",
            collapsed
                .nodes
                .iter()
                .map(|node| &node.source_id)
                .collect::<Vec<_>>(),
            artifact
                .containers
                .iter()
                .map(|container| (&container.source_id, &container.members))
                .collect::<Vec<_>>(),
        );
        assert!(!collapsed
            .nodes
            .iter()
            .any(|node| node.source_id.ends_with(":entity:fan")));
        let collapsed_ahu = collapsed
            .nodes
            .iter()
            .find(|node| node.source_id == ahu.source_id)
            .unwrap();
        let collapsed_point_ids = collapsed_ahu
            .point_rows
            .iter()
            .map(|row| row.source_id.as_str())
            .collect::<BTreeSet<_>>();
        assert_eq!(collapsed_point_ids.len(), collapsed_ahu.point_rows.len());
        assert!(
            collapsed
                .feeds
                .iter()
                .any(|feed| feed.source_id == ahu.source_id
                    && feed.target_id == vav.source_id
                    && feed.medium_iri.ends_with("Fluid-Air")),
            "diagram feeds: {:?}; diagnostics: {:?}",
            collapsed
                .feeds
                .iter()
                .map(|feed| (&feed.source_id, &feed.target_id, &feed.medium_iri))
                .collect::<Vec<_>>(),
            collapsed
                .diagnostics
                .iter()
                .map(|item| (&item.code, &item.targets, &item.message))
                .collect::<Vec<_>>(),
        );
        assert!(collapsed
            .nodes
            .iter()
            .any(|node| node.source_id == zone.source_id
                && node.class_iri == format!("{REC_NS}Zone")));
        assert!(collapsed
            .feeds
            .iter()
            .any(|feed| feed.source_id == vav.source_id && feed.target_id == zone.source_id));
        let expanded = diagram(&artifact, &[ahu.source_id.clone()]);
        assert!(expanded
            .selection_provenance
            .iter()
            .any(|selection| selection.requested_id == ahu.source_id && selection.accepted));
        assert!(expanded
            .frames
            .iter()
            .any(|frame| frame.source_id == ahu.source_id));
        let ahu_frame = expanded
            .frames
            .iter()
            .find(|frame| frame.source_id == ahu.source_id)
            .unwrap();
        for external in [
            &vav.source_id,
            &artifact
                .entities
                .iter()
                .find(|entity| entity.label == "CHW pump")
                .unwrap()
                .source_id,
        ] {
            let node = expanded
                .nodes
                .iter()
                .find(|node| &node.source_id == external)
                .unwrap();
            let intersects = node.x < ahu_frame.x + ahu_frame.width
                && node.x + node.width > ahu_frame.x
                && node.y < ahu_frame.y + ahu_frame.height
                && node.y + node.height > ahu_frame.y;
            assert!(
                !intersects,
                "nonmember {} overlaps expanded AHU frame {:?}",
                node.source_id, ahu_frame
            );
        }
        assert!(expanded
            .nodes
            .iter()
            .any(|node| node.source_id.ends_with(":entity:fan")));
        assert!(!expanded
            .nodes
            .iter()
            .any(|node| node.source_id == ahu.source_id));
        assert!(expanded
            .frames
            .iter()
            .any(|frame| frame.source_id == ahu.source_id));
        assert!(
            !expanded
                .nodes
                .iter()
                .find(|node| node.source_id.ends_with(":entity:fan"))
                .unwrap()
                .can_expand
        );
        assert!(!expanded
            .nodes
            .iter()
            .any(|node| node.source_id.ends_with(":entity:vav-damper")));
        assert_eq!(
            expanded
                .frames
                .iter()
                .find(|node| node.source_id == ahu.source_id)
                .unwrap()
                .class_label,
            "AHU"
        );
        assert!(
            expanded
                .feeds
                .iter()
                .any(|feed| feed.source_id.ends_with(":entity:fan")
                    && feed.target_id == vav.source_id)
        );
        assert!(expanded
            .feeds
            .iter()
            .any(|feed| feed.source_id == vav.source_id && feed.target_id == zone.source_id));
        let root_id = "urn:pid:suppressed-project-root".to_string();
        let root_selection = diagram(&artifact, &[root_id.clone()]);
        assert!(root_selection
            .selection_provenance
            .iter()
            .any(|selection| !selection.accepted && selection.requested_id == root_id));
        assert!(root_selection
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "UnknownBrickExpansion"));
    }

    #[test]
    fn native_bounds_fit_long_unbroken_resource_labels() {
        let mut artifact = artifact();
        artifact
            .entities
            .iter_mut()
            .find(|entity| entity.source_id == "urn:fan")
            .unwrap()
            .label = "x".repeat(80);
        let diagram = diagram(&artifact, &["urn:ahu".into()]);
        let fan = diagram
            .nodes
            .iter()
            .find(|node| node.source_id == "urn:fan")
            .unwrap();
        let vav = diagram
            .nodes
            .iter()
            .find(|node| node.source_id == "urn:vav")
            .unwrap();
        assert!(fan.width >= crate::diagram_layout::text_width(&"x".repeat(80)));
        assert!(vav.x >= fan.x + fan.width + 104.0);
    }

    #[test]
    fn native_bounds_allow_forty_wide_montserrat_glyphs_at_fourteen_pixels() {
        let mut artifact = artifact();
        let label = "W".repeat(40);
        artifact
            .entities
            .iter_mut()
            .find(|entity| entity.source_id == "urn:fan")
            .unwrap()
            .label = label.clone();
        let diagram = diagram(&artifact, &["urn:ahu".into()]);
        let fan = diagram
            .nodes
            .iter()
            .find(|node| node.source_id == "urn:fan")
            .unwrap();
        assert!(fan.width >= crate::diagram_layout::text_width(&label));
        assert!(fan.width - 14.0 >= label.chars().count() as f64 * 14.0);
    }
}
