use super::*;
fn reference() -> ProjectDocument {
    parse(include_str!("../../../examples/single-duct-vav.json")).unwrap()
}
fn ask(graph: &s223_rdf::Graph, body: &str) -> bool {
    matches!(graph.query(body), Ok(s223_rdf::QueryResults::Boolean(true)))
}
#[test]
fn own_plain_turtle_recovers_editable_without_source_json_and_retains_foreign_rdf() {
    let original = compile(&reference()).unwrap().to_turtle().unwrap();
    let input=format!("{original}\nGRAPH <urn:foreign:graph> {{ <urn:foreign:s> <urn:foreign:p> [ <urn:foreign:q> \"untouched\" ] }}");
    let result = import_turtle(&input);
    let mut doc = result
        .project
        .unwrap_or_else(|| panic!("{:?}", result.diagnostics));
    assert!(doc.rdf_source.is_some());
    let unchanged = compile(&doc).unwrap();
    let default = s223_rdf::Graph::new().unwrap();
    default
        .load_turtle(&unchanged.to_turtle().unwrap())
        .unwrap();
    let source = s223_rdf::Graph::new().unwrap();
    source.load_turtle(&original).unwrap();
    assert!(default.isomorphic(&source));
    doc.properties
        .iter_mut()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap()
        .value = Some("22".into());
    let edited = compile(&doc).unwrap();
    assert!(ask(&edited,"ASK { <urn:pid:reference-vav:entity:supply-temp-setpoint> <http://data.ashrae.org/standard223#hasValue> ?v . FILTER(?v=22) }"));
    assert!(ask(&edited,"ASK { GRAPH <urn:foreign:graph> { <urn:foreign:s> <urn:foreign:p> ?b . ?b <urn:foreign:q> \"untouched\" . FILTER(isBlank(?b)) }}"));
    let again = import_turtle(&edited.to_trig().unwrap());
    assert!(again.project.is_some(), "{:?}", again.diagnostics);
    assert!(compile(&again.project.unwrap())
        .unwrap()
        .isomorphic(&edited));
}
#[test]
fn conflicting_scalar_retains_readonly_dataset_instead_of_hiding_a_value() {
    let original = compile(&reference()).unwrap().to_turtle().unwrap();
    let result=import_turtle(&format!("{original}\n<urn:pid:reference-vav:port:fan:air-in> <http://data.ashrae.org/standard223#hasMedium> <http://data.ashrae.org/standard223#Fluid-Water> ."));
    assert!(result.project.is_none());
    assert!(result.dataset.is_some());
    assert!(result
        .diagnostics
        .iter()
        .any(|d| d.message.contains("Multiple hasMedium")));
}
#[test]
fn published_open223_graphs_recover_supported_editable_content() {
    for source in [
        include_str!("../../../verification/corpus/open223-g36-A-1.ttl"),
        include_str!("../../../verification/corpus/open223-g36-A-2.ttl"),
        include_str!("../../../verification/corpus/open223-g36-A-11.ttl"),
    ] {
        let result = import_turtle(source);
        let doc = result
            .project
            .unwrap_or_else(|| panic!("{:?}", result.diagnostics));
        assert!(!doc.equipment.is_empty());
        assert!(doc.rdf_source.is_some());
        let output = compile(&doc).unwrap();
        let expected = s223_rdf::Graph::new().unwrap();
        expected.load_turtle(source).unwrap();
        let actual = s223_rdf::Graph::new().unwrap();
        actual.load_turtle(&output.to_turtle().unwrap()).unwrap();
        assert!(expected.isomorphic(&actual));
    }
}

#[test]
fn foreign_source_identifiers_survive_new_presentation_groups() {
    let result = import_turtle(include_str!(
        "../../../verification/corpus/open223-g36-A-1.ttl"
    ));
    let doc = result.project.unwrap();
    let id = doc
        .equipment
        .iter()
        .find(|e| e.template == "vav-terminal")
        .unwrap()
        .id
        .clone();
    let source = resource_iri(&doc, &id);
    let change = crate::editor::apply_operation(&crate::editor::EditorRequest {
        document: doc,
        operation: crate::editor::EditorOperation::WrapBrick {
            class: "https://brickschema.org/schema/Brick#VAV".into(),
            members: vec![crate::editor::EditorTarget {
                kind: crate::editor::EditorKind::Equipment,
                id,
                owner: None,
            }],
            name: None,
        },
    });
    assert!(change.applied, "{:?}", change.diagnostics);
    let graph = compile(&change.document).unwrap();
    assert!(matches!(
        graph.application_union().unwrap().query(&format!(
            "ASK {{ ?g <{APP_NS}hasPresentationMember> <{source}> }}"
        )),
        Ok(s223_rdf::QueryResults::Boolean(true))
    ));
}
