use super::*;
fn reference() -> ProjectDocument {
    pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap()
}
#[test]
fn generated_layout_ignores_editor_positions_routes_and_embedded_source_json() {
    let original = reference();
    let graph = pid_model::compile(&original).unwrap();
    let expected = generate_graph(&graph, None).unwrap();
    let mut moved = original.clone();
    for node in &mut moved.equipment {
        node.layout.x += 10000.0;
        node.layout.y -= 5000.0;
    }
    for edge in &mut moved.connections {
        edge.route = vec![pid_model::Point {
            x: -10000.0,
            y: 10000.0,
        }];
    }
    assert_eq!(generate_graph(&graph, Some(&moved)).unwrap(), expected);
    let moved_graph = pid_model::compile(&moved).unwrap();
    assert_eq!(
        generate_graph(&moved_graph, Some(&moved)).unwrap(),
        expected
    );
    assert!(expected.width < 10000.0);
    assert!(expected
        .symbols
        .iter()
        .any(|symbol| symbol.id.ends_with(":fan")
            && original
                .equipment
                .iter()
                .find(|e| e.id == "fan")
                .unwrap()
                .layout
                .x
                != symbol.x));
}
#[test]
fn flow_order_and_physical_frames_come_from_rdf_for_default_and_third_party_ids() {
    let project = reference();
    let graph = pid_model::compile(&project).unwrap();
    let scene = generate_graph(&graph, None).unwrap();
    let x = |id: &str| {
        scene
            .symbols
            .iter()
            .find(|s| s.id.ends_with(&format!(":{id}")))
            .unwrap()
            .x
    };
    assert!(x("outdoor-air-damper") < x("filter"));
    assert!(x("filter") < x("coil"));
    assert!(x("coil") < x("fan"));
    assert!(x("fan") < x("vav-damper"));
    let ahu = scene
        .groups
        .iter()
        .find(|g| g.id.ends_with(":ahu"))
        .unwrap();
    let pump = scene
        .symbols
        .iter()
        .find(|s| s.id.ends_with(":chw-pump"))
        .unwrap();
    assert!(
        pump.x + 48. <= ahu.x
            || pump.x >= ahu.x + ahu.width
            || pump.y + 56. <= ahu.y
            || pump.y >= ahu.y + ahu.height
    );
    let third_party = Graph::new().unwrap();
    third_party.load_turtle("@prefix s:<http://data.ashrae.org/standard223#>. <https://example.test/supply-fan> a s:Fan; s:hasConnectionPoint <https://example.test/out>. <https://example.test/out> a s:OutletConnectionPoint; s:hasMedium s:Fluid-Air. <https://example.test/room> a s:DomainSpace; s:hasDomain s:Domain-HVAC; s:hasConnectionPoint <https://example.test/in>. <https://example.test/in> a s:InletConnectionPoint; s:hasMedium s:Fluid-Air. <https://example.test/duct> a s:Connection; s:hasMedium s:Fluid-Air; s:connectsAt <https://example.test/out>, <https://example.test/in>.").unwrap();
    let imported = generate_graph(&third_party, None).unwrap();
    assert_eq!(imported.symbols.len(), 2);
    assert!(imported
        .symbols
        .iter()
        .all(|s| s.id.starts_with("https://example.test/")));
    assert!(imported
        .lines
        .iter()
        .any(|line| line.id == "https://example.test/duct"));
}

#[test]
fn generated_routes_use_shared_hard_clear_router_without_editor_waypoints() {
    let project = reference();
    let graph = pid_model::compile(&project).unwrap();
    let scene = generate_graph(&graph, None).unwrap();
    assert!(
        !scene
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error),
        "{:?}",
        scene.diagnostics
    );
    assert_eq!(scene.lines.len(), project.connections.len());
    for line in &scene.lines {
        assert!(line.path.len() >= 2, "{}", line.id);
        assert!(
            line.path
                .windows(2)
                .all(|p| p[0].x == p[1].x || p[0].y == p[1].y),
            "{}",
            line.id
        );
        assert!(line.from_connection_point_id.is_some() && line.to_connection_point_id.is_some());
    }
    for group in &scene.groups {
        for anchor in &group.boundary_anchors {
            for path in &anchor.member_paths {
                assert!(path.len() >= 2, "{}", anchor.connection_point_id);
                assert!(path
                    .windows(2)
                    .all(|p| p[0].x == p[1].x || p[0].y == p[1].y));
            }
        }
    }
}

#[test]
fn independent_physical_assemblies_never_overlap_and_nested_frames_stay_inside() {
    for source in [
        include_str!("../../../examples/single-duct-vav.json"),
        include_str!("../../../examples/branched-air-water.json"),
    ] {
        let doc = pid_model::parse(source).unwrap();
        let graph = pid_model::compile(&doc).unwrap();
        let scene = generate_graph(&graph, None).unwrap();
        for a in scene
            .groups
            .iter()
            .filter(|g| g.kind == FrameKind::PhysicalAssembly)
        {
            for b in scene
                .groups
                .iter()
                .filter(|g| g.kind == FrameKind::PhysicalAssembly && g.id > a.id)
            {
                let descends = |parent: &SystemFrame, target: &str| {
                    let mut pending = parent.members.clone();
                    let mut seen = std::collections::BTreeSet::new();
                    while let Some(id) = pending.pop() {
                        if id == target {
                            return true;
                        }
                        if seen.insert(id.clone()) {
                            if let Some(frame) = scene.groups.iter().find(|g| g.id == id) {
                                pending.extend(frame.members.clone());
                            }
                        }
                    }
                    false
                };
                if descends(a, &b.id) || descends(b, &a.id) {
                    let (outer, inner) = if descends(a, &b.id) { (a, b) } else { (b, a) };
                    assert!(
                        inner.x >= outer.x
                            && inner.y >= outer.y
                            && inner.x + inner.width <= outer.x + outer.width
                            && inner.y + inner.height <= outer.y + outer.height
                    );
                    continue;
                }
                let separated = a.x + a.width + 24.0 <= b.x
                    || b.x + b.width + 24.0 <= a.x
                    || a.y + a.height + 24.0 <= b.y
                    || b.y + b.height + 24.0 <= a.y;
                assert!(
                    separated,
                    "Sibling physical assemblies overlap: {} ({},{},{},{}) and {} ({},{},{},{})",
                    a.id, a.x, a.y, a.width, a.height, b.id, b.x, b.y, b.width, b.height
                );
            }
        }
    }
}

#[test]
fn a_nested_assembly_is_laid_out_inside_its_actual_physical_parent() {
    let mut doc = reference();
    doc.equipment
        .iter_mut()
        .find(|e| e.id == "vav")
        .unwrap()
        .contained_in = Some("ahu".into());
    let graph = pid_model::compile(&doc).unwrap();
    let scene = generate_graph(&graph, None).unwrap();
    let outer = scene
        .groups
        .iter()
        .find(|g| g.id.ends_with(":ahu"))
        .unwrap();
    let inner = scene
        .groups
        .iter()
        .find(|g| g.id.ends_with(":vav"))
        .unwrap();
    assert!(
        inner.x >= outer.x
            && inner.y >= outer.y
            && inner.x + inner.width <= outer.x + outer.width
            && inner.y + inner.height <= outer.y + outer.height
    );
    let x = |id: &str| {
        scene
            .symbols
            .iter()
            .find(|s| s.id.ends_with(&format!(":{id}")))
            .unwrap()
            .x
    };
    assert!(x("fan") < x("vav-damper"));
}

#[test]
fn generated_symbols_are_engineering_marks_not_editor_cards() {
    let doc = reference();
    let scene = generate_graph(&pid_model::compile(&doc).unwrap(), None).unwrap();
    let svg = to_svg(&scene);
    assert!(svg.contains("pid-equipment-mark"));
    assert!(!svg.contains("s223-symbol") && !svg.contains("symbol-divider"));
    let coil = scene
        .symbols
        .iter()
        .find(|s| s.kind == "CoolingCoil")
        .unwrap();
    let mut heating = coil.clone();
    heating.kind = "HeatingCoil".into();
    assert_ne!(glyphs::glyph(coil), glyphs::glyph(&heating));
}
