//! Independent regression for portable, named Brick System presentation wrappers.
use pid_model::editor::{
    apply_operation, EditorKind, EditorOperation, EditorRequest, EditorTarget,
};
use s223_rdf::{Graph, QueryResults, RdfTerm};

fn ask(graph: &Graph, query: &str) -> bool {
    matches!(graph.query(query), Ok(QueryResults::Boolean(true)))
}

#[test]
fn named_system_wrapper_survives_plain_turtle_without_application_metadata() {
    let original =
        pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let name = "West \"A\" air system";
    let wrapped = apply_operation(&EditorRequest {
        document: original.clone(),
        operation: EditorOperation::WrapBrick {
            class: format!("{}System", brick_view::BRICK_NS),
            members: ["ahu", "chw-pump"]
                .into_iter()
                .map(|id| EditorTarget {
                    kind: EditorKind::Equipment,
                    id: id.into(),
                    owner: None,
                })
                .collect(),
            name: Some(name.into()),
        },
    });
    assert!(wrapped.applied, "{:?}", wrapped.diagnostics);
    assert_eq!(wrapped.document.equipment, original.equipment);
    assert_eq!(wrapped.document.systems, original.systems);
    let group = wrapped.created.unwrap();
    let iri = pid_model::brick_groups::brick_group_iri(&wrapped.document, &group.id);
    let compiled = pid_model::compile(&wrapped.document).unwrap();
    // Keep only the ordinary, portable default RDF graph. Drop both private
    // predicates and private class markers, not merely the embedded project JSON.
    let plain = Graph::new().unwrap();
    plain.load_turtle(&compiled.to_turtle().unwrap()).unwrap();
    for quad in plain.store().iter().map(Result::unwrap).collect::<Vec<_>>() {
        let private_type = matches!(&quad.object, RdfTerm::NamedNode(node) if node.as_str().starts_with(pid_model::APP_NS));
        if quad.predicate.as_str().starts_with(pid_model::APP_NS) || private_type {
            plain.store().remove(&quad).unwrap();
        }
    }
    assert!(!ask(
        &plain,
        &format!(
            "ASK {{ ?s ?p ?o FILTER(STRSTARTS(STR(?p),\"{}\")) }}",
            pid_model::APP_NS
        )
    ));
    let name_literal = serde_json::to_string(name).unwrap();
    let expected = format!("ASK {{ <{iri}> a <{}System>; <http://www.w3.org/2000/01/rdf-schema#label> {name_literal}; <{}includes> <{}>, <{}> }}", brick_view::BRICK_NS, brick_view::REC_NS, pid_model::resource_iri(&original,"ahu"),pid_model::resource_iri(&original,"chw-pump"));
    assert!(ask(&plain, &expected));
    let artifact = brick_view::generate_graph(&plain).unwrap();
    let wrapper = artifact
        .entities
        .iter()
        .find(|entity| entity.source_id == iri)
        .unwrap();
    assert_eq!(wrapper.label, name);
    assert_eq!(wrapper.class_iri, format!("{}System", brick_view::BRICK_NS));
    let exported = Graph::new().unwrap();
    exported.load_turtle(&artifact.turtle).unwrap();
    assert!(ask(&exported, &expected), "{}", artifact.turtle);
    // The pinned System shape explicitly requires rec:includes rather than
    // brick:hasPart. Require the standard relation without inventing physical parts.
    assert!(!ask(
        &exported,
        &format!("ASK {{ <{iri}> <{}hasPart> ?part }}", brick_view::BRICK_NS)
    ));
    let imported = pid_model::import_turtle(&plain.to_turtle().unwrap());
    let recovered = imported
        .project
        .unwrap_or_else(|| panic!("{:?}", imported.diagnostics));
    let recovered_group = recovered
        .brick_groups
        .as_ref()
        .unwrap()
        .iter()
        .find(|group| group.name == name)
        .unwrap();
    assert_eq!(
        recovered_group.class_iri,
        format!("{}System", brick_view::BRICK_NS)
    );
    assert_eq!(
        pid_model::brick_groups::brick_group_iri(&recovered, &recovered_group.id),
        iri
    );
    let recompiled = pid_model::compile(&recovered).unwrap();
    assert!(ask(&recompiled, &expected));
    if let Ok(path) = std::env::var("S223_FIFTH_BRICK_OUTPUT") {
        let path = std::path::Path::new(&path);
        std::fs::create_dir_all(path).unwrap();
        std::fs::write(
            path.join("system-source-no-metadata.ttl"),
            plain.to_turtle().unwrap(),
        )
        .unwrap();
        std::fs::write(path.join("system-wrapper.ttl"), &artifact.turtle).unwrap();
        std::fs::write(
            path.join("system-recovered.ttl"),
            recompiled.to_turtle().unwrap(),
        )
        .unwrap();
    }
}
