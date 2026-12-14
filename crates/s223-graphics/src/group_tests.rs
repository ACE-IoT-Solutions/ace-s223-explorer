use super::*;

#[test]
fn nested_system_frames_include_child_frame_with_separate_boundaries() {
    let mut project = pid_model::parse(include_str!(
        "../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    project.systems.as_mut().unwrap().push(pid_model::System {
        id: "a-outer-system".into(),
        name: "Outer system".into(),
        members: vec!["ahu-system".into()],
        boundary_connection_points: vec![],
        assembly_equipment_id: None,
        brick_class_iri: None,
        layout: None,
    });
    let scene = generate(&pid_model::compile(&project).unwrap(), &project).unwrap();
    let outer = scene
        .groups
        .iter()
        .find(|group| group.id.ends_with(":a-outer-system"))
        .unwrap();
    let inner = scene
        .groups
        .iter()
        .find(|group| group.id.ends_with(":ahu-system"))
        .unwrap();
    assert!(outer.x < inner.x && outer.y < inner.y);
    assert!(outer.x + outer.width > inner.x + inner.width);
    assert!(outer.y + outer.height > inner.y + inner.height);
    let anchor = outer
        .boundary_anchors
        .iter()
        .find(|anchor| anchor.connection_point_id.ends_with(":ahu:supply-air-out"))
        .unwrap();
    let external = scene
        .lines
        .iter()
        .find(|line| line.id.ends_with(":c5"))
        .unwrap();
    assert_eq!(
        external.path.first(),
        Some(&Point {
            x: anchor.x,
            y: anchor.y
        })
    );
}

#[test]
fn system_owned_points_and_boundary_continuations_keep_physical_members_connected() {
    let project = pid_model::parse(include_str!(
        "../../../examples/system-only-air-handler.json"
    ))
    .unwrap();
    let scene = generate(&pid_model::compile(&project).unwrap(), &project).unwrap();
    let frame = scene
        .groups
        .iter()
        .find(|group| group.id.ends_with(":ahu"))
        .unwrap();
    let point = project
        .properties
        .iter()
        .find(|property| property.owner == "ahu")
        .unwrap();
    assert!(scene
        .bindings
        .iter()
        .any(|binding| binding.symbol_id == frame.id
            && binding.property_id.ends_with(&format!(":{}", point.id))));
    for anchor in &frame.boundary_anchors {
        assert!(!anchor.member_paths.is_empty());
        for path in &anchor.member_paths {
            assert_eq!(
                path.last(),
                Some(&Point {
                    x: anchor.x,
                    y: anchor.y
                })
            );
        }
    }
    let fan = scene
        .symbols
        .iter()
        .find(|symbol| symbol.id.ends_with(":fan"))
        .unwrap();
    let internal = scene
        .lines
        .iter()
        .find(|line| line.from.ends_with(":coil") && line.to.ends_with(":fan"))
        .unwrap();
    assert_eq!(
        internal.path.last(),
        Some(&Point {
            x: fan.x,
            y: fan.y + 16.0
        })
    );
    let svg = to_svg(&scene);
    assert!(svg.contains("class=\"boundary-continuation duct-air\""));
    assert!(svg.contains("class=\"boundary-continuation pipe-chilled-water\""));
}

#[test]
fn a_logical_system_frame_does_not_require_an_aggregate_equipment() {
    let mut project = pid_model::parse(include_str!(
        "../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    project.systems = Some(vec![pid_model::System {
        id: "component-system".into(),
        name: "Logical component system".into(),
        members: vec!["coil".into(), "fan".into()],
        boundary_connection_points: vec![],
        assembly_equipment_id: None,
        brick_class_iri: None,
        layout: None,
    }]);
    let graph = pid_model::compile(&project).unwrap();
    let scene = generate(&graph, &project).unwrap();
    assert_eq!(
        scene
            .groups
            .iter()
            .filter(|frame| frame.kind == FrameKind::LogicalSystem)
            .count(),
        1
    );
    let frame = scene
        .groups
        .iter()
        .find(|frame| frame.kind == FrameKind::LogicalSystem)
        .unwrap();
    assert!(frame.id.ends_with(":component-system"));
    assert!(frame.assembly_symbol_id.is_none());
    assert_eq!(frame.members.len(), 2);
    assert_eq!(frame.boundary_anchors.len(), 4);
    assert!(frame
        .boundary_anchors
        .iter()
        .any(|anchor| anchor.connection_point_id.ends_with(":fan:air-out")));
    let svg = to_svg(&scene);
    for kind in ["CoolingCoil", "Fan"] {
        assert!(svg.contains(&format!("class=\"{kind}\"")));
    }
}

#[test]
fn assembly_boundary_connections_use_frame_anchors_instead_of_hidden_card() {
    let project = pid_model::parse(include_str!(
        "../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    let graph = pid_model::compile(&project).unwrap();
    let scene = generate(&graph, &project).unwrap();
    let frame = scene
        .groups
        .iter()
        .find(|group| group.id.ends_with(":ahu-system"))
        .unwrap();
    assert_eq!(frame.boundary_anchors.len(), 5);
    for anchor in &frame.boundary_anchors {
        assert!(
            anchor.x == frame.x
                || anchor.x == frame.x + frame.width
                || anchor.y == frame.y + frame.height
        );
        assert!(anchor.owner_id.ends_with(":ahu"));
    }
    let supply = frame
        .boundary_anchors
        .iter()
        .find(|anchor| anchor.connection_point_id.ends_with(":ahu:supply-air-out"))
        .unwrap();
    let connection = scene
        .lines
        .iter()
        .find(|line| line.id.ends_with(":c5"))
        .unwrap();
    assert_eq!(
        connection.path.first(),
        Some(&Point {
            x: supply.x,
            y: supply.y
        })
    );
    let hidden = scene
        .symbols
        .iter()
        .find(|symbol| symbol.id.ends_with(":ahu"))
        .unwrap();
    assert_ne!(
        connection.path[0],
        Point {
            x: hidden.x + 24.0,
            y: hidden.y + 16.0
        }
    );
    // Frame extent comes from children rather than the hidden assembly's old position.
    let mut moved = project.clone();
    moved
        .equipment
        .iter_mut()
        .find(|equipment| equipment.id == "ahu")
        .unwrap()
        .layout
        .x = -9000.0;
    let moved_scene = generate(&pid_model::compile(&moved).unwrap(), &moved).unwrap();
    let moved_frame = moved_scene
        .groups
        .iter()
        .find(|group| group.id == frame.id)
        .unwrap();
    assert_eq!(moved_frame, frame);
    assert_eq!(moved_scene.width, scene.width);
    assert_eq!(moved_scene.height, scene.height);
}

#[test]
fn system_frame_uses_graph_members_and_replaces_only_the_assembly_glyph() {
    let mut project = pid_model::parse(include_str!(
        "../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    project
        .equipment
        .iter_mut()
        .find(|equipment| equipment.id == "chw-pump")
        .unwrap()
        .layout
        .x = 10000.0;
    let graph = pid_model::compile(&project).unwrap();
    let system = "urn:test:visual-system";
    let entity = |id: &str| format!("urn:pid:{}:entity:{id}", project.project.id);
    graph
        .add_iri(
            system,
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
            &format!("{}System", s223_rdf::S223_NS),
        )
        .unwrap();
    for member in ["ahu", "coil", "fan"] {
        graph
            .add_iri(
                system,
                &format!("{}hasMember", s223_rdf::S223_NS),
                &entity(member),
            )
            .unwrap();
    }
    graph
        .add_iri(
            system,
            &format!("{}assemblyEquipment", pid_model::APP_NS),
            &entity("ahu"),
        )
        .unwrap();
    graph
        .add_literal(
            system,
            "http://www.w3.org/2000/01/rdf-schema#label",
            "AHU <System>",
        )
        .unwrap();
    let scene = generate(&graph, &project).unwrap();
    let frame = scene
        .groups
        .iter()
        .find(|group| group.id == system)
        .unwrap();
    assert_eq!(frame.members.len(), 3);
    let (width, height) = (frame.width, frame.height);
    let svg = to_svg(&scene);
    assert!(svg.contains("AHU &lt;System&gt;"));
    assert!(!svg.contains(&format!(
        "<g id=\"{}\" class=\"AirHandlingUnit\"",
        entity("ahu")
    )));
    assert!(svg.contains(&format!(
        "<g id=\"{}\" class=\"CoolingCoil\"",
        entity("coil")
    )));
    // RDF membership changes affect frame geometry without changing the project.
    graph
        .add_iri(
            system,
            &format!("{}hasMember", s223_rdf::S223_NS),
            &entity("chw-pump"),
        )
        .unwrap();
    let changed = generate(&graph, &project).unwrap();
    let expanded = changed
        .groups
        .iter()
        .find(|group| group.id == system)
        .unwrap();
    assert!(expanded.width > width || expanded.height > height);
    assert!(expanded.members.iter().any(|id| id == &entity("chw-pump")));
    assert_eq!(changed.lines.len(), scene.lines.len());
}
