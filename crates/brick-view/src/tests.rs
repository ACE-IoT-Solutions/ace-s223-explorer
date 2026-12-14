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
    assert_eq!(container.class_iri, format!("{BRICK_NS}Collection"));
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
    let ahu_owned = format!("urn:pid:{}:entity:ahu", p.project.id);
    let ahu = ahu_owned.as_str();
    let coil_owned = format!("urn:pid:{}:entity:coil", p.project.id);
    let coil = coil_owned.as_str();
    let fan_owned = format!("urn:pid:{}:entity:fan", p.project.id);
    let fan = fan_owned.as_str();
    let room_owned = format!("urn:pid:{}:entity:zone-1", p.project.id);
    let room = room_owned.as_str();
    let air_space_owned = format!("urn:pid:{}:entity:zone-air-space", p.project.id);
    let air_space = air_space_owned.as_str();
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
    assert!(
        a.entities
            .iter()
            .any(|entity| entity.source_id == air_space
                && entity.class_iri == format!("{REC_NS}Zone"))
    );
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
        .leaf_flows
        .iter()
        .any(|flow| flow.source_id == coil && flow.target_id == fan));
    let vav_damper_owned = format!("urn:pid:{}:entity:vav-damper", p.project.id);
    let vav_damper = vav_damper_owned.as_str();
    let mapped_flow = a
        .leaf_flows
        .iter()
        .find(|relation| relation.source_id == fan && relation.target_id == vav_damper)
        .unwrap();
    assert!(mapped_flow
        .source_ids
        .iter()
        .any(|id| id.ends_with(":supply-air-out")));
    assert!(a
        .leaf_flows
        .iter()
        .any(|flow| flow.source_id == air_space && flow.target_id.ends_with(":return-air-damper")));
    assert!(a
        .relationships
        .iter()
        .any(|relation| relation.source_id == room
            && relation.target_id == air_space
            && relation.predicate_iri == format!("{REC_NS}hasPart")));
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
        if predicate == format!("{REC_NS}includes")
            || predicate == format!("{BRICK_NS}hasSubstance")
        {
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
        &format!("urn:pid:{}:entity:vav", p.project.id),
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
        format!("{BRICK_NS}VAV")
    );

    let unknown_domain = pid_model::compile(&p).unwrap();
    remove_predicate(
        &unknown_domain,
        &format!("urn:pid:{}:entity:zone-air-space", p.project.id),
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
    let source_owned = format!("urn:pid:{}:entity:fan", project.project.id);
    let source = source_owned.as_str();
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
