use super::*;
use std::collections::{BTreeMap, BTreeSet};

fn draw(source: &str) -> Scene {
    let doc = pid_model::parse(source).unwrap();
    generate_graph(&pid_model::compile(&doc).unwrap(), None).unwrap()
}
fn length(scene: &Scene, medium: &str) -> f64 {
    scene
        .lines
        .iter()
        .filter(|l| {
            l.medium_iri.as_deref().is_some_and(|m| {
                s223_model::class_is_a(m.strip_prefix(s223_rdf::S223_NS).unwrap_or(m), medium)
            })
        })
        .flat_map(|l| l.path.windows(2))
        .map(|p| (p[0].x - p[1].x).abs() + (p[0].y - p[1].y).abs())
        .sum()
}
fn complete(scene: &Scene) {
    assert!(scene
        .symbols
        .iter()
        .all(|s| s.x.is_finite() && s.y.is_finite()));
    assert!(
        scene.lines.iter().all(|l| l.path.len() > 1
            && l.path
                .windows(2)
                .all(|p| p[0].x == p[1].x || p[0].y == p[1].y)),
        "{:?}",
        scene.diagnostics
    );
    assert!(
        !scene
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error),
        "{:?}",
        scene.diagnostics
    );
}

#[test]
fn complete_secondary_circuit_is_compact_and_external_equipment_stays_external() {
    let scene = draw(include_str!("../../../examples/branched-air-water.json"));
    complete(&scene);
    assert_eq!(
        scene
            .lines
            .iter()
            .filter(|l| l
                .medium_iri
                .as_deref()
                .is_some_and(|m| s223_model::class_is_a(
                    m.strip_prefix(s223_rdf::S223_NS).unwrap_or(m),
                    "Fluid-Water"
                )))
            .count(),
        8,
        "{:?}",
        scene
            .lines
            .iter()
            .map(|l| &l.medium_iri)
            .collect::<Vec<_>>()
    );
    assert!(
        length(&scene, "Fluid-Water") < 4000.,
        "{}",
        length(&scene, "Fluid-Water")
    );
    assert!(scene.height < 1000., "{}", scene.height);
    let parent = scene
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
        pump.x + 48. <= parent.x
            || pump.x >= parent.x + parent.width
            || pump.y + 56. <= parent.y
            || pump.y >= parent.y + parent.height
    );
    let external: f64 = scene
        .lines
        .iter()
        .filter(|l| l.from == pump.id || l.to == pump.id)
        .flat_map(|l| l.path.windows(2))
        .map(|p| (p[0].x - p[1].x).abs() + (p[0].y - p[1].y).abs())
        .sum();
    assert!(
        external < 1000.,
        "external pipes {external}; pump {},{}",
        pump.x,
        pump.y
    );
    assert!(!parent.members.contains(&pump.id));
}

#[test]
fn input_quad_order_and_editor_geometry_do_not_choose_layout() {
    let doc = pid_model::parse(include_str!("../../../examples/branched-air-water.json")).unwrap();
    let graph = pid_model::compile(&doc).unwrap();
    let expected = generate_graph(&graph, None).unwrap();
    let mut statements: Vec<_> = graph
        .store()
        .iter()
        .flatten()
        .filter(|q| q.graph_name.is_default_graph())
        .map(|q| format!("{q} ."))
        .collect();
    statements.sort();
    statements.reverse();
    let reordered = Graph::new().unwrap();
    reordered.load_turtle(&statements.join("\n")).unwrap();
    let actual = generate_graph(&reordered, None).unwrap();
    let positions = |s: Scene| {
        s.symbols
            .into_iter()
            .map(|s| (s.id, (s.x, s.y)))
            .collect::<BTreeMap<_, _>>()
    };
    assert_eq!(positions(expected), positions(actual));
}

#[test]
fn opaque_iris_and_labels_do_not_select_special_equipment_rules() {
    let doc = pid_model::parse(include_str!("../../../examples/branched-air-water.json")).unwrap();
    let graph = pid_model::compile(&doc).unwrap();
    let mut source = graph.to_trig().unwrap();
    let prefix = format!("urn:pid:{}:", doc.project.id);
    let resources: BTreeSet<_> = graph
        .store()
        .iter()
        .flatten()
        .flat_map(|q| [q.subject.to_string(), q.object.to_string()])
        .filter(|s| s.starts_with(&format!("<{prefix}")))
        .collect();
    let renamed: BTreeMap<_, _> = resources
        .into_iter()
        .enumerate()
        .map(|(i, s)| (s, format!("<https://layout.test/r/{}>", 10000 - i)))
        .collect();
    for (from, to) in &renamed {
        source = source.replace(from, to);
    }
    let changed = Graph::new().unwrap();
    changed.load_trig(&source).unwrap();
    let scene = generate_graph(&changed, None).unwrap();
    complete(&scene);
    assert_eq!(scene.lines.len(), doc.connections.len());
    assert!(scene
        .symbols
        .iter()
        .all(|s| s.id.starts_with("https://layout.test/r/")));
    assert!(
        length(&scene, "Fluid-Water") < 4300.,
        "length {} height {} positions {:?}",
        length(&scene, "Fluid-Water"),
        scene.height,
        scene
            .symbols
            .iter()
            .map(|s| (&s.label, s.x, s.y))
            .collect::<Vec<_>>()
    );
}

#[test]
fn native_layout_covers_cycles_disconnected_media_and_nested_assemblies() {
    for source in [
        include_str!("../../../examples/chilled-water-plant.json"),
        include_str!("../../../examples/hot-water-plant.json"),
        include_str!("../../../examples/system-only-air-handler.json"),
        include_str!("../../../examples/guideline36-two-zone.json"),
    ] {
        let scene = draw(source);
        complete(&scene);
        let second = draw(source);
        assert_eq!(scene, second);
    }
}

#[test]
fn every_supported_catalog_class_uses_the_same_isolated_layout_path() {
    // Projection/layout coverage, not a claim that these intentionally partial
    // isolated resources satisfy every class's SHACL authoring prerequisites.
    let classes: BTreeSet<_> = s223_model::equipment_catalog()
        .iter()
        .map(|t| t.s223_class.clone())
        .collect();
    assert!(classes.len() > 50);
    for class in classes {
        let graph = Graph::new().unwrap();
        graph.load_turtle(&format!("@prefix s:<{}>. <https://layout.test/item> a s:{class}; <http://www.w3.org/2000/01/rdf-schema#label> \"An equipment resource\" .",s223_rdf::S223_NS)).unwrap();
        let scene = generate_graph(&graph, None).unwrap_or_else(|d| panic!("{class}: {d:?}"));
        assert_eq!(scene.symbols.len(), 1, "{class}");
        assert!(scene.symbols[0].x.is_finite());
    }
}

#[test]
fn multiple_same_medium_ports_have_distinct_geometry_and_original_ids() {
    let graph = Graph::new().unwrap();
    graph
        .load_turtle(&format!(
            r#"@prefix s:<{}>.
        <urn:a> a s:Pump; s:hasConnectionPoint <urn:a:out>.
        <urn:b> a s:Pump; s:hasConnectionPoint <urn:b:out>.
        <urn:m> a s:Junction; s:hasConnectionPoint <urn:m:in1>,<urn:m:in2>.
        <urn:a:out> a s:OutletConnectionPoint; s:hasMedium s:Fluid-Water.
        <urn:b:out> a s:OutletConnectionPoint; s:hasMedium s:Fluid-Water.
        <urn:m:in1> a s:InletConnectionPoint; s:hasMedium s:Fluid-Water.
        <urn:m:in2> a s:InletConnectionPoint; s:hasMedium s:Fluid-Water.
        <urn:e1> a s:Connection; s:hasMedium s:Fluid-Water; s:connectsAt <urn:a:out>,<urn:m:in1>.
        <urn:e2> a s:Connection; s:hasMedium s:Fluid-Water; s:connectsAt <urn:b:out>,<urn:m:in2>.
    "#,
            s223_rdf::S223_NS
        ))
        .unwrap();
    let scene = generate_graph(&graph, None).unwrap();
    complete(&scene);
    let ends: Vec<_> = scene
        .lines
        .iter()
        .filter(|l| l.to == "urn:m")
        .map(|l| (l.to_connection_point_id.clone(), l.path.last().unwrap()))
        .collect();
    assert_eq!(ends.len(), 2);
    assert_ne!(ends[0].0, ends[1].0);
    assert_ne!(ends[0].1, ends[1].1);
}
