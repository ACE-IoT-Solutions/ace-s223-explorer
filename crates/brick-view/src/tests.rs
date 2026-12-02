use super::*;
#[test]
fn logical_system_projects_as_collection_with_graph_membership() {
    let project = pid_model::parse(include_str!(
        "../../../examples/system-only-air-handler.json"
    ))
    .unwrap();
    let mut graph = pid_model::compile(&project).unwrap();
    let artifact = generate(&graph, &project).unwrap();
    let system = format!("urn:pid:{}:entity:ahu", project.project.id);
    let fan = format!("urn:pid:{}:entity:fan", project.project.id);
    let container = artifact
        .containers
        .iter()
        .find(|container| container.source_id == system)
        .unwrap();
    assert_eq!(container.class_iri, format!("{BRICK_NS}System"));
    assert!(container.members.contains(&fan));
    assert!(!artifact
        .entities
        .iter()
        .any(|entity| entity.class_iri == format!("{BRICK_NS}AHU")));
    assert!(artifact
        .relationships
        .iter()
        .any(|relation| relation.source_id == system
            && relation.target_id == fan
            && relation.predicate_iri == format!("{REC_NS}includes")));
    let membership = graph
        .store()
        .iter()
        .map(Result::unwrap)
        .find(|quad| {
            quad.subject.to_string() == format!("<{system}>")
                && quad.predicate.as_str() == format!("{}hasMember", s223_rdf::S223_NS)
                && quad.object.to_string() == format!("<{fan}>")
        })
        .unwrap();
    graph.store_mut().remove(&membership).unwrap();
    let changed = generate(&graph, &project).unwrap();
    assert!(!changed
        .containers
        .iter()
        .find(|container| container.source_id == system)
        .unwrap()
        .members
        .contains(&fan));
}
#[test]
fn projects_graph_and_reports_unmapped() {
    let p = pid_model::parse(include_str!(
        "../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    let g = pid_model::compile(&p).unwrap();
    let a = generate(&g, &p).unwrap();
    assert!(!a.entities.is_empty());
    assert!(a.entities.iter().all(|e| e.source_id.starts_with("urn:")));
    assert_eq!(a.source_version, "1.5.0");
    let ahu = "urn:pid:reference-vav:entity:ahu";
    let coil = "urn:pid:reference-vav:entity:coil";
    let fan = "urn:pid:reference-vav:entity:fan";
    let room = "urn:pid:reference-vav:entity:zone-1";
    let air_space = "urn:pid:reference-vav:entity:zone-air-space";
    assert!(a
        .containers
        .iter()
        .any(|container| container.source_id == room
            && container.class_iri == format!("{REC_NS}Space")
            && container.members.contains(&air_space.to_string())));
    let terminal = a
        .entities
        .iter()
        .find(|entity| entity.source_id.ends_with(":vav"))
        .unwrap();
    assert_eq!(terminal.class_iri, format!("{BRICK_NS}VAV"));
    assert!(a
        .entities
        .iter()
        .any(|entity| entity.source_id == air_space
            && entity.class_iri == format!("{REC_NS}HVACZone")));
    assert!(a.containers.iter().any(
        |container| container.source_id == ahu && container.members.contains(&coil.to_string())
    ));
    assert!(a
        .relationships
        .iter()
        .any(|relation| relation.source_id == ahu
            && relation.predicate_iri == format!("{BRICK_NS}hasPart")
            && relation.target_id == coil));
    assert!(a
        .relationships
        .iter()
        .any(|relation| relation.source_id == coil
            && relation.predicate_iri == format!("{BRICK_NS}feeds")
            && relation.target_id == fan));
    let vav_damper = "urn:pid:reference-vav:entity:vav-damper";
    let mapped_flow = a
        .relationships
        .iter()
        .find(|relation| {
            relation.source_id == fan
                && relation.predicate_iri == format!("{BRICK_NS}feeds")
                && relation.target_id == vav_damper
        })
        .unwrap();
    assert!(mapped_flow
        .source_ids
        .iter()
        .any(|id| id.ends_with(":supply-air-out")));
    assert!(a
        .relationships
        .iter()
        .any(|relation| relation.source_id == air_space
            && relation.predicate_iri == format!("{BRICK_NS}feeds")
            && relation.target_id.ends_with(":return-air-damper")));
    assert!(a
        .relationships
        .iter()
        .any(|relation| relation.source_id == room
            && relation.target_id == air_space
            && relation.predicate_iri == format!("{REC_NS}includes")));
    let brick = s223_rdf::Graph::new().unwrap();
    brick
        .load_turtle(include_str!("../../../ontology/brick/Brick-only-1.5.0.ttl"))
        .unwrap();
    for (legacy, replacement) in [
        ("Room", "Room"),
        ("Space", "Space"),
        ("HVAC_Zone", "HVACZone"),
    ] {
        assert!(matches!(
            brick
                .query(&format!(
                "ASK {{ <{BRICK_NS}{legacy}> <{BRICK_NS}isReplacedBy> <{REC_NS}{replacement}> }}"
            ))
                .unwrap(),
            QueryResults::Boolean(true)
        ));
    }
    for class in a
        .entities
        .iter()
        .map(|entity| entity.class_iri.as_str())
        .collect::<std::collections::BTreeSet<_>>()
    {
        if !class.starts_with(BRICK_NS) {
            continue;
        }
        let result = brick
            .query(&format!(
                "ASK {{ <{class}> a <http://www.w3.org/2002/07/owl#Class> }}"
            ))
            .unwrap();
        assert!(
            matches!(result, QueryResults::Boolean(true)),
            "{class} must exist in pinned Brick source"
        );
    }
    for predicate in a
        .relationships
        .iter()
        .map(|relation| relation.predicate_iri.as_str())
        .collect::<std::collections::BTreeSet<_>>()
    {
        if predicate == format!("{REC_NS}includes") {
            continue;
        }
        let result = brick
            .query(&format!(
                "ASK {{ <{predicate}> a <http://www.w3.org/2002/07/owl#AsymmetricProperty> }}"
            ))
            .unwrap();
        assert!(
            matches!(result, QueryResults::Boolean(true)),
            "{predicate} must exist in pinned Brick source"
        );
    }
    let equipment = p.equipment.first().unwrap();
    g.add_iri(
        &format!("urn:pid:{}:entity:{}", p.project.id, equipment.id),
        "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
        "http://data.ashrae.org/standard223#UnsupportedEquipment",
    )
    .unwrap();
    let projected = generate(&g, &p).unwrap();
    assert!(projected
        .diagnostics
        .iter()
        .any(|d| d.code == "UnsupportedBrickMapping"));

    let generic = pid_model::compile(&p).unwrap();
    remove_predicate(
        &generic,
        "urn:pid:reference-vav:entity:vav",
        &format!("{APP_NS}equipmentTemplate"),
    );
    let generic_projection = generate(&generic, &p).unwrap();
    assert_eq!(
        generic_projection
            .entities
            .iter()
            .find(|entity| entity.source_id.ends_with(":vav"))
            .unwrap()
            .class_iri,
        format!("{BRICK_NS}Terminal_Unit")
    );

    let unknown_domain = pid_model::compile(&p).unwrap();
    remove_predicate(
        &unknown_domain,
        "urn:pid:reference-vav:entity:zone-air-space",
        &format!("{}hasDomain", s223_rdf::S223_NS),
    );
    let unknown_projection = generate(&unknown_domain, &p).unwrap();
    assert!(!unknown_projection
        .entities
        .iter()
        .any(|entity| entity.source_id.ends_with(":zone-air-space")));
    assert!(unknown_projection
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "UnsupportedBrickMapping"
            && diagnostic
                .targets
                .iter()
                .any(|target| target.ends_with(":zone-air-space"))));
}

#[test]
fn multiple_types_never_choose_arbitrary_presentation_identity() {
    let project = pid_model::parse(include_str!(
        "../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    let graph = pid_model::compile(&project).unwrap();
    let source = "urn:pid:reference-vav:entity:fan";
    let rdf_type = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
    graph
        .add_iri(source, rdf_type, &format!("{}Equipment", s223_rdf::S223_NS))
        .unwrap();
    let projection = generate(&graph, &project).unwrap();
    let matches: Vec<_> = projection
        .entities
        .iter()
        .filter(|e| e.source_id == source)
        .collect();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].class_iri, format!("{BRICK_NS}Fan"));
    graph
        .add_iri(source, rdf_type, &format!("{}Pump", s223_rdf::S223_NS))
        .unwrap();
    let projection = generate(&graph, &project).unwrap();
    assert!(!projection.entities.iter().any(|e| e.source_id == source));
    assert!(projection
        .diagnostics
        .iter()
        .any(|d| d.code == "AmbiguousBrickMapping" && d.targets == vec![source.to_string()]));
    assert!(!projection
        .relationships
        .iter()
        .any(|r| r.source_id == source || r.target_id == source));
}

fn remove_predicate(graph: &Graph, subject: &str, predicate: &str) {
    for quad in graph.store().iter() {
        let quad = quad.unwrap();
        if quad.subject.to_string() == format!("<{subject}>")
            && quad.predicate.as_str() == predicate
        {
            graph.store().remove(&quad).unwrap();
        }
    }
}
