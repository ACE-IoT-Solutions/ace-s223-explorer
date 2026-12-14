use super::*;
use pid_model::editor::*;
fn fixture() -> pid_model::ProjectDocument {
    pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap()
}
fn wrap(document: pid_model::ProjectDocument, class: &str, id: &str) -> EditorChange {
    apply_operation(&EditorRequest {
        document,
        operation: EditorOperation::WrapBrick {
            class: format!("{BRICK_NS}{class}"),
            members: vec![EditorTarget {
                kind: EditorKind::Equipment,
                id: id.into(),
                owner: None,
            }],
            name: None,
        },
    })
}
#[test]
fn wrapping_refines_standard_parts_and_group_movement_preserves_semantics() {
    let doc = fixture();
    let old = doc
        .equipment
        .iter()
        .find(|e| e.id == "fan")
        .unwrap()
        .clone();
    assert!(!wrap(doc.clone(), "Chiller", "outdoor-air-damper").applied);
    assert!(!wrap(doc.clone(), "Elevator", "vav").applied);
    let response = wrap(doc, "RTU", "fan");
    assert!(response.applied, "{:?}", response.diagnostics);
    let id = response.created.unwrap().id;
    let source = pid_model::brick_groups::brick_group_iri(&response.document, &id);
    assert!(state(&response.document, None)
        .frames
        .iter()
        .any(|frame| frame.target.id == id && frame.kind == "brickGroup"));
    let graph = pid_model::compile(&response.document).unwrap();
    let artifact = generate_graph(&graph).unwrap();
    assert!(!artifact.turtle.contains("hasPresentationMember"));
    assert!(artifact.relationships.iter().any(|r| r.source_id == source
        && r.target_id.ends_with(":fan")
        && r.predicate_iri == format!("{BRICK_NS}hasPart")));
    assert!(artifact.relationships.iter().any(|r| r.source_id == source
        && r.predicate_iri == format!("{BRICK_NS}feeds")
        && r.target_id.ends_with(":vav")));
    assert!(!diagram(&artifact, &[source.clone()])
        .diagnostics
        .iter()
        .any(|d| d.code == "AmbiguousBrickContainerOwner"
            && d.targets.iter().any(|id| id.ends_with(":fan"))));
    let moved = apply_operation(&EditorRequest {
        document: response.document,
        operation: EditorOperation::Translate {
            ids: vec![id],
            delta: pid_model::Point { x: 30., y: 20. },
            snap: false,
        },
    });
    assert!(moved.applied, "{:?}", moved.diagnostics);
    let fan = moved
        .document
        .equipment
        .iter()
        .find(|e| e.id == "fan")
        .unwrap();
    assert_eq!(fan.layout.x, old.layout.x + 30.);
    assert_eq!(fan.contained_in, old.contained_in);
    let mut empty = moved.document;
    empty.brick_groups.as_mut().unwrap()[0].members.clear();
    assert!(pid_model::validate(&empty)
        .iter()
        .any(|d| d.code == "InvalidBrickPresentationGroup"));
}
#[test]
fn aspect_roles_classify_static_pressure_and_discharge_without_identifier_guesses() {
    let g = Graph::new().unwrap();
    g.load_turtle("@prefix s:<http://data.ashrae.org/standard223#>. @prefix q:<http://qudt.org/schema/qudt/>. <urn:a> a s:Fan;s:hasProperty <urn:p>,<urn:q>,<urn:t>. <urn:p> a s:QuantifiableObservableProperty; s:ofMedium s:Fluid-Air;s:hasAspect s:Role-Supply; q:hasQuantityKind <http://qudt.org/vocab/quantitykind/Pressure>. <urn:q> a s:QuantifiableProperty;s:ofMedium s:Fluid-Air;s:hasAspect s:Aspect-Setpoint;q:hasQuantityKind <http://qudt.org/vocab/quantitykind/Pressure>. <urn:t> a s:QuantifiableObservableProperty;s:ofMedium s:Fluid-Air;s:hasAspect s:Role-Discharge;q:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>.").unwrap();
    let a = generate_graph(&g).unwrap();
    for (id, class) in [
        ("urn:p", "Supply_Air_Static_Pressure_Sensor"),
        ("urn:q", "Static_Pressure_Setpoint"),
        ("urn:t", "Discharge_Air_Temperature_Sensor"),
    ] {
        assert_eq!(
            a.points
                .iter()
                .find(|p| p.source_id == id)
                .unwrap()
                .class_iri,
            format!("{BRICK_NS}{class}")
        );
    }
}
#[test]
fn native_location_authoring_and_plain_turtle_wrapper_retention() {
    let doc = fixture();
    let room = doc.zones[0].id.clone();
    let changed = apply_operation(&EditorRequest {
        document: doc,
        operation: EditorOperation::Set {
            target: EditorTarget {
                kind: EditorKind::Equipment,
                id: "fan".into(),
                owner: None,
            },
            field: EditorField::PhysicalLocation,
            value: serde_json::json!(room),
        },
    });
    assert!(changed.applied, "{:?}", changed.diagnostics);
    let wrapped = wrap(changed.document, "RTU", "fan");
    assert!(wrapped.applied);
    let graph = pid_model::compile(&wrapped.document).unwrap();
    let artifact = generate_graph(&graph).unwrap();
    assert!(artifact
        .relationships
        .iter()
        .any(|r| r.source_id.ends_with(":fan")
            && r.predicate_iri == format!("{BRICK_NS}hasLocation")));
    // Original semantic Turtle without embedded application JSON still recovers
    // the standard Brick wrapper and the authored physical location.
    let plain = Graph::new().unwrap();
    plain.load_turtle(&graph.to_turtle().unwrap()).unwrap();
    let triples = plain
        .store()
        .iter()
        .map(Result::unwrap)
        .filter(|q| q.predicate.as_str().starts_with(APP_NS))
        .collect::<Vec<_>>();
    for q in triples {
        plain.store().remove(&q).unwrap();
    }
    let recovered = pid_model::project_graph(&plain, None).unwrap();
    assert_eq!(recovered.document.brick_groups.as_ref().unwrap().len(), 1);
    assert!(recovered
        .document
        .equipment
        .iter()
        .any(|e| e.physical_location.is_some()));
    assert!(generate_graph(&plain)
        .unwrap()
        .relationships
        .iter()
        .any(|r| r.source_id.contains("brick-group")
            && r.predicate_iri == format!("{BRICK_NS}hasPart")));
}
#[test]
fn expanded_container_replaces_own_node_and_preserves_header_points_and_terminals() {
    let doc = fixture();
    let artifact = generate_graph(&pid_model::compile(&doc).unwrap()).unwrap();
    let id = pid_model::resource_iri(&doc, "ahu");
    let drawn = diagram(&artifact, &[id.clone()]);
    assert!(!drawn.nodes.iter().any(|node| node.source_id == id));
    assert!(drawn
        .nodes
        .iter()
        .any(|node| node.source_id.ends_with(":fan")));
    let frame = drawn
        .frames
        .iter()
        .find(|frame| frame.source_id == id)
        .unwrap();
    let expected = artifact
        .points
        .iter()
        .filter(|point| point.owner_ids.contains(&id))
        .map(|point| point.source_id.clone())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        frame
            .point_rows
            .iter()
            .map(|row| row.source_id.clone())
            .collect::<std::collections::BTreeSet<_>>(),
        expected
    );
    assert!(!frame.point_rows.is_empty());
    let fan = drawn
        .nodes
        .iter()
        .find(|node| node.source_id.ends_with(":fan"))
        .unwrap();
    let feed = drawn
        .feeds
        .iter()
        .find(|feed| feed.source_id == fan.source_id && feed.target_id.ends_with(":vav"))
        .expect("expanded external flow uses the actual leaf terminal");
    assert_eq!(feed.points[0].x, fan.x + fan.width);
    assert_eq!(feed.points[0].y, fan.y + fan.height / 2.);
}
#[test]
fn equipment_cnx_owns_ports_without_becoming_a_conveying_connection() {
    let graph = Graph::new().unwrap();
    graph.load_turtle("@prefix s:<http://data.ashrae.org/standard223#>. <urn:ahu> a s:AirHandlingUnit;s:cnx <urn:a>,<urn:b>,<urn:c>. <urn:a> a s:InletConnectionPoint;s:hasMedium s:Fluid-Air. <urn:b> a s:InletConnectionPoint;s:hasMedium s:Fluid-Air. <urn:c> a s:OutletConnectionPoint;s:hasMedium s:Fluid-Air.").unwrap();
    let artifact = generate_graph(&graph).unwrap();
    assert!(artifact.leaf_flows.is_empty());
    assert!(artifact.aggregate_flows.is_empty());
    assert!(!artifact
        .relationships
        .iter()
        .any(|r| r.predicate_iri == format!("{BRICK_NS}feeds")));
    assert!(
        !artifact
            .diagnostics
            .iter()
            .any(|d| d.code == "UnsupportedBrickConnection"),
        "{:?}",
        artifact.diagnostics
    );
}
#[test]
fn cnx_paths_require_connection_ancestry_and_preserve_declared_subclasses() {
    for class in ["s:Duct", "s:Pipe", "<urn:CustomDuct>"] {
        let (source_class, target_class, medium) = if class == "s:Pipe" {
            ("Pump", "Valve", "Fluid-Water")
        } else {
            ("Fan", "Damper", "Fluid-Air")
        };
        let graph = Graph::new().unwrap();
        graph.load_turtle(&format!("@prefix s:<http://data.ashrae.org/standard223#>. @prefix rdfs:<http://www.w3.org/2000/01/rdf-schema#>. <urn:CustomDuct> rdfs:subClassOf <urn:IntermediateDuct>. <urn:IntermediateDuct> rdfs:subClassOf s:Duct. <urn:source> a s:{source_class};s:cnx <urn:out>. <urn:target> a s:{target_class};s:cnx <urn:in>. <urn:out> a s:OutletConnectionPoint;s:hasMedium s:{medium};s:cnx <urn:path>. <urn:in> a s:InletConnectionPoint;s:hasMedium s:{medium};s:cnx <urn:path>. <urn:path> a {class}.")).unwrap();
        let artifact = generate_graph(&graph).unwrap();
        assert_eq!(
            artifact.leaf_flows.len(),
            1,
            "{class}: {:?}",
            artifact.diagnostics
        );
        assert_eq!(artifact.leaf_flows[0].source_id, "urn:source");
        assert_eq!(artifact.leaf_flows[0].target_id, "urn:target");
        assert!(artifact.leaf_flows[0]
            .source_ids
            .contains(&"urn:path".into()));
    }
}
#[test]
fn strict_connection_scan_retains_all_four_published_vav_leaf_paths() {
    let graph = Graph::new().unwrap();
    graph
        .load_turtle(include_str!(
            "../../../web/public/models/published-open223-vav.ttl"
        ))
        .unwrap();
    let artifact = generate_graph(&graph).unwrap();
    assert_eq!(artifact.leaf_flows.len(), 4);
    assert!(
        !artifact
            .diagnostics
            .iter()
            .any(|d| d.code == "UnsupportedBrickConnection"),
        "{:?}",
        artifact.diagnostics
    );
}
