use super::*;
fn fixture() -> ProjectDocument {
    parse(include_str!("../../../examples/single-duct-vav.json")).unwrap()
}
#[test]
fn graph_projection_ignores_embedded_source_document_and_domain_hints() {
    let source = fixture();
    let graph = compile(&source).unwrap();
    let before = project_graph(&graph, Some(&source)).unwrap();
    for quad in graph.store().iter().collect::<Result<Vec<_>, _>>().unwrap() {
        if quad.predicate.as_str() == format!("{APP_NS}sourceProject") {
            graph.store().remove(&quad).unwrap();
        }
    }
    let mut misleading = source.clone();
    misleading.connections.clear();
    misleading.properties.clear();
    misleading.function_blocks.clear();
    misleading.equipment.retain(|e| e.id == "fan");
    misleading.equipment[0].layout.x += 500.0;
    let after = project_graph(&graph, Some(&misleading)).unwrap();
    assert_eq!(after.document.equipment.len(), source.equipment.len());
    assert_eq!(after.document.connections.len(), source.connections.len());
    assert_eq!(after.document.properties.len(), source.properties.len());
    assert_eq!(
        after.document.function_blocks.len(),
        source.function_blocks.len()
    );
    assert_eq!(
        after
            .document
            .equipment
            .iter()
            .find(|e| e.id == "fan")
            .unwrap()
            .layout
            .x,
        before
            .document
            .equipment
            .iter()
            .find(|e| e.id == "fan")
            .unwrap()
            .layout
            .x
            + 500.0
    );
    assert_eq!(
        after
            .document
            .properties
            .iter()
            .find(|p| p.id == "supply-temp")
            .unwrap()
            .owner,
        "ahu:supply-air-out"
    );
    assert_eq!(
        after.document.sensors[0].observation_location.as_deref(),
        Some("ahu:supply-air-out")
    );
}
#[test]
fn third_party_identifiers_are_bijective_and_restored_without_a_project_document() {
    let graph = s223_rdf::Graph::new().unwrap();
    graph.load_turtle("@prefix s:<http://data.ashrae.org/standard223#>. <https://example.test/fan> a s:Fan; s:hasConnectionPoint <https://example.test/in>,<https://example.test/out>. <https://example.test/in> a s:InletConnectionPoint; s:hasMedium s:Fluid-Air. <https://example.test/out> a s:OutletConnectionPoint; s:hasMedium s:Fluid-Air.").unwrap();
    let projection = project_graph(&graph, None).unwrap();
    assert_eq!(projection.document.equipment.len(), 1);
    assert_eq!(projection.document.equipment[0].ports.len(), 2);
    let local = &projection.document.equipment[0].id;
    let internal = resource_iri(&projection.document, local);
    assert_eq!(
        projection.restore_text(&internal),
        "https://example.test/fan"
    );
    assert_eq!(projection.original_id(local), "https://example.test/fan");
    let restored = projection.graph.renamed(&projection.resources).unwrap();
    let original_quads = graph.store().iter().collect::<Result<Vec<_>, _>>().unwrap();
    let restored_quads = restored
        .store()
        .iter()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    for quad in original_quads {
        assert!(restored_quads.contains(&quad), "{quad}");
    }
    assert!(restored
        .to_turtle()
        .unwrap()
        .contains("https://example.test/fan"));
}
