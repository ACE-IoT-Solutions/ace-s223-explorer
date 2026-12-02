use super::*;
#[test]
fn inferred_facts_and_superclasses_keep_one_symbol_per_resource() {
    let project = pid_model::parse(include_str!(
        "../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    let graph = pid_model::compile(&project).unwrap();
    graph
        .load_turtle(include_str!(
            "../../../verification/shifty-msrv185-data-42ade8164d9d-published-vav-inferred.ttl"
        ))
        .unwrap();
    graph
        .add_iri(
            "urn:pid:reference-vav:entity:fan",
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
            &format!("{}Equipment", s223_rdf::S223_NS),
        )
        .unwrap();
    let scene = generate(&graph, &project).unwrap();
    assert_eq!(scene.symbols.len(), project.equipment.len());
    assert_eq!(
        scene
            .symbols
            .iter()
            .find(|symbol| symbol.id.ends_with(":fan"))
            .unwrap()
            .kind,
        "Fan"
    );
    graph
        .add_iri(
            "urn:pid:reference-vav:entity:fan",
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
            &format!("{}Pump", s223_rdf::S223_NS),
        )
        .unwrap();
    assert!(generate(&graph, &project)
        .unwrap_err()
        .iter()
        .any(|error| error.code == "GraphicsSymbolClass"));
}

#[test]
fn a_single_waypoint_keeps_endpoints_and_all_geometry_fits() {
    let mut project = pid_model::parse(include_str!(
        "../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    project.connections[0].route = vec![pid_model::Point {
        x: 2400.0,
        y: 1500.0,
    }];
    let equipment = project.equipment.last_mut().unwrap();
    equipment.layout.x = 2800.0;
    equipment.name = "Wide boundary label ".repeat(5);
    let graph = pid_model::compile(&project).unwrap();
    let scene = generate(&graph, &project).unwrap();
    let id = format!(
        "urn:pid:{}:entity:{}",
        project.project.id, project.connections[0].id
    );
    let line = scene.lines.iter().find(|line| line.id == id).unwrap();
    assert!(line.from.ends_with(":outdoor-air-damper"));
    assert!(line.to.ends_with(":mixing-box"));
    let source = scene
        .symbols
        .iter()
        .find(|symbol| symbol.id == line.from)
        .unwrap();
    let target = scene
        .symbols
        .iter()
        .find(|symbol| symbol.id == line.to)
        .unwrap();
    assert_eq!(line.path.len(), 3);
    assert_eq!(
        line.path[0],
        Point {
            x: source.x + 24.0,
            y: source.y + 16.0
        }
    );
    assert_eq!(
        line.path[1],
        Point {
            x: 2400.0,
            y: 1500.0
        }
    );
    assert_eq!(
        line.path[2],
        Point {
            x: target.x + 24.0,
            y: target.y + 16.0
        }
    );
    assert!(
        scene.width > 2800.0 + 14.0 * project.equipment.last().unwrap().name.chars().count() as f64
    );
    assert!(scene.height > 1500.0);
    for other in scene.lines.iter().filter(|other| other.id != id) {
        assert!(other
            .path
            .windows(2)
            .all(|pair| pair[0].x == pair[1].x || pair[0].y == pair[1].y));
    }
    project.connections[0].route[0].x = -2400.0;
    project
        .equipment
        .iter_mut()
        .find(|equipment| equipment.id == "fan")
        .unwrap()
        .layout
        .y = -200.0;
    let graph = pid_model::compile(&project).unwrap();
    let negative = generate(&graph, &project).unwrap();
    let svg = to_svg(&negative);
    let view_box = svg
        .split("viewBox=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let extent: Vec<f64> = view_box
        .split_whitespace()
        .map(|value| value.parse().unwrap())
        .collect();
    assert!(extent[0] <= -2424.0 && extent[1] <= -224.0);
    assert!(negative.width > scene.width + 2400.0);
}
#[test]
fn topology_changes_scene_and_svg_escapes() {
    let p = pid_model::parse(include_str!(
        "../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    let g = pid_model::compile(&p).unwrap();
    let s = generate(&g, &p).unwrap();
    assert!(!s.symbols.is_empty());
    assert_eq!(s.lines.len(), p.connections.len());
    assert!(s.symbols.iter().any(|symbol| symbol.kind == "Junction"));
    assert!(s.symbols.iter().any(|symbol| symbol.kind == "DomainSpace"));
    let sensor_id = "urn:pid:reference-vav:entity:sensor";
    let observed_id = "urn:pid:reference-vav:entity:supply-temp";
    assert!(s
        .bindings
        .iter()
        .any(|binding| binding.symbol_id == sensor_id && binding.property_id == observed_id));
    assert!(
        matches!(
            g.query(&format!(
                "ASK {{ <{sensor_id}> <{}hasProperty> <{observed_id}> }}",
                s223_rdf::S223_NS
            )),
            Ok(QueryResults::Boolean(false))
        ),
        "sensor observation is an observes binding, not hasProperty"
    );
    let line_c5 = s
        .lines
        .iter()
        .find(|line| line.id.ends_with(":c5"))
        .unwrap();
    assert!(line_c5.from.ends_with(":fan") || line_c5.to.ends_with(":fan"));
    assert!(line_c5.from.ends_with(":vav-damper") || line_c5.to.ends_with(":vav-damper"));
    let line_c11 = s
        .lines
        .iter()
        .find(|line| line.id.ends_with(":c11"))
        .unwrap();
    assert!(
        line_c11.from.ends_with(":return-air-damper")
            || line_c11.to.ends_with(":return-air-damper")
    );
    assert!(to_svg(&s).contains("class=\"Junction\""));
    assert!(to_svg(&s).contains("class=\"DomainSpace\""));
    assert!(to_svg(&s).contains("polyline"));
    assert_eq!(escape_svg("<&\"'"), "&lt;&amp;&quot;&#39;");
}
#[test]
fn graph_mutations_change_edges_and_binding_units_without_project_edits() {
    use oxigraph::model::{GraphName, NamedNode, Quad, Subject, Term};
    let p = pid_model::parse(include_str!(
        "../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    let mut graph = pid_model::compile(&p).unwrap();
    let before = generate(&graph, &p).unwrap();
    let connection = format!("urn:pid:{}:entity:{}", p.project.id, p.connections[0].id);
    graph
        .store_mut()
        .remove(&Quad::new(
            Subject::NamedNode(NamedNode::new(&connection).unwrap()),
            NamedNode::new("http://www.w3.org/1999/02/22-rdf-syntax-ns#type").unwrap(),
            Term::NamedNode(NamedNode::new(format!("{}Connection", s223_rdf::S223_NS)).unwrap()),
            GraphName::DefaultGraph,
        ))
        .unwrap();
    let property = "urn:pid:reference-vav:entity:supply-temp";
    graph
        .store_mut()
        .remove(&Quad::new(
            Subject::NamedNode(NamedNode::new(property).unwrap()),
            NamedNode::new("http://qudt.org/schema/qudt/hasUnit").unwrap(),
            Term::NamedNode(NamedNode::new("http://qudt.org/vocab/unit/DEG_C").unwrap()),
            GraphName::DefaultGraph,
        ))
        .unwrap();
    graph
        .add_iri(
            property,
            "http://qudt.org/schema/qudt/hasUnit",
            "http://qudt.org/vocab/unit/DEG_F",
        )
        .unwrap();
    let after = generate(&graph, &p).unwrap();
    assert!(after.lines.len() < before.lines.len());
    assert_eq!(
        after
            .bindings
            .iter()
            .find(|b| b.property_id == property)
            .unwrap()
            .unit_iri,
        "http://qudt.org/vocab/unit/DEG_F"
    );
}
