use super::*;

#[test]
fn nested_aggregate_port_alias_uses_the_outer_physical_boundary() {
    let mut project =
        pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let mut casing = project
        .equipment
        .iter()
        .find(|item| item.id == "fan")
        .unwrap()
        .clone();
    casing.id = "fan-casing".into();
    casing.name = "Fan assembly".into();
    for port in &mut project
        .equipment
        .iter_mut()
        .find(|item| item.id == "fan")
        .unwrap()
        .ports
    {
        port.maps_to = Some(pid_model::Endpoint {
            equipment: casing.id.clone(),
            port: port.id.clone(),
        });
    }
    project
        .equipment
        .iter_mut()
        .find(|item| item.id == "fan")
        .unwrap()
        .contained_in = Some(casing.id.clone());
    for connection in &mut project.connections {
        if connection.id == "c4" {
            connection.to.equipment = casing.id.clone();
        }
        if connection.id == "c5" {
            connection.from = pid_model::Endpoint {
                equipment: casing.id.clone(),
                port: "air-out".into(),
            };
        }
    }
    project.equipment.push(casing);
    let graph = pid_model::compile(&project).unwrap();
    let scene = generate(&graph, &project).unwrap();
    let outer = scene
        .groups
        .iter()
        .find(|frame| frame.id.ends_with(":ahu"))
        .unwrap();
    let supply = outer
        .boundary_anchors
        .iter()
        .find(|anchor| anchor.connection_point_id.ends_with(":ahu:supply-air-out"))
        .unwrap();
    for suffix in [":fan-casing:air-out", ":fan:air-out"] {
        assert!(supply
            .member_connection_point_ids
            .iter()
            .any(|id| id.ends_with(suffix)));
    }
    let line = scene
        .lines
        .iter()
        .find(|line| line.id.ends_with(":c5"))
        .unwrap();
    assert_eq!(
        line.path.first(),
        Some(&Point {
            x: supply.x,
            y: supply.y
        })
    );
}

#[test]
fn physical_ahu_and_terminal_frames_follow_contains_without_a_display_system() {
    let project = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    assert!(project.systems.as_ref().is_none_or(Vec::is_empty));
    let mut graph = pid_model::compile(&project).unwrap();
    let scene = generate(&graph, &project).unwrap();
    assert!(scene
        .groups
        .iter()
        .all(|frame| frame.kind == FrameKind::PhysicalAssembly));
    let ahu = scene
        .groups
        .iter()
        .find(|frame| frame.id.ends_with(":ahu"))
        .unwrap();
    assert_eq!(
        ahu.class_iri,
        format!("{}AirHandlingUnit", s223_rdf::S223_NS)
    );
    let expected = project
        .equipment
        .iter()
        .filter(|node| node.contained_in.as_deref() == Some("ahu"))
        .map(|node| pid_model::resource_iri(&project, &node.id))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        ahu.members
            .iter()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>(),
        expected
    );
    assert!(ahu.members.iter().any(|id| id.ends_with(":ahu-controller")));
    assert!(ahu.members.iter().any(|id| id.ends_with(":valve")));
    let vav = scene
        .groups
        .iter()
        .find(|frame| frame.id.ends_with(":vav"))
        .unwrap();
    assert!(vav.members.iter().any(|id| id.ends_with(":vav-damper")));
    let supply = ahu
        .boundary_anchors
        .iter()
        .find(|anchor| anchor.connection_point_id.ends_with(":ahu:supply-air-out"))
        .unwrap();
    assert!(supply
        .member_connection_point_ids
        .iter()
        .any(|id| id.ends_with(":fan:air-out")));
    assert!(!supply.member_paths.is_empty());
    let inlet = vav
        .boundary_anchors
        .iter()
        .find(|anchor| anchor.connection_point_id.ends_with(":vav:air-in"))
        .unwrap();
    let external = scene
        .lines
        .iter()
        .find(|line| line.id.ends_with(":c5"))
        .unwrap();
    assert_eq!(
        external.path.first(),
        Some(&Point {
            x: supply.x,
            y: supply.y
        })
    );
    assert_eq!(
        external.path.last(),
        Some(&Point {
            x: inlet.x,
            y: inlet.y
        })
    );
    let svg = to_svg(&scene);
    assert!(svg.contains("class=\"PhysicalAssembly\""));
    assert!(!svg.contains(&format!("<g id=\"{}\" class=\"AirHandlingUnit\"", ahu.id)));
    let pump = scene
        .symbols
        .iter()
        .find(|symbol| symbol.id.ends_with(":chw-pump"))
        .unwrap();
    assert!(
        pump.x + 48. <= ahu.x
            || pump.x >= ahu.x + ahu.width
            || pump.y + 56. <= ahu.y
            || pump.y >= ahu.y + ahu.height
    );
    // Containment is read from RDF, not copied from the still-unchanged project.
    let contains = graph
        .store()
        .iter()
        .map(Result::unwrap)
        .find(|quad| {
            quad.subject.to_string() == format!("<{}>", ahu.id)
                && quad.predicate.as_str() == format!("{}contains", s223_rdf::S223_NS)
                && quad.object.to_string().ends_with(":valve>")
        })
        .unwrap();
    graph.store_mut().remove(&contains).unwrap();
    let changed = generate(&graph, &project).unwrap();
    let frame = changed
        .groups
        .iter()
        .find(|frame| frame.id == ahu.id)
        .unwrap();
    let detached_members = expected
        .into_iter()
        .filter(|id| id != &pid_model::resource_iri(&project, "valve"))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        frame
            .members
            .iter()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>(),
        detached_members
    );
    let detached = changed
        .symbols
        .iter()
        .find(|symbol| symbol.id.ends_with(":valve"))
        .unwrap();
    assert!(
        detached.x + 48. <= frame.x
            || detached.x >= frame.x + frame.width
            || detached.y + 56. <= frame.y
            || detached.y >= frame.y + frame.height,
        "Detached component remains spatially inside AHU"
    );
}
