use super::*;
fn ask(graph: &Graph, query: &str) -> bool {
    matches!(graph.query(query).unwrap(), QueryResults::Boolean(true))
}
#[test]
fn blank_nodes_language_tags_datatypes_and_named_graphs_survive_jsonld() {
    let graph = Graph::new().unwrap();
    graph
        .load_trig(
            r#"@prefix ex: <http://example/> . @prefix xsd: <http://www.w3.org/2001/XMLSchema#> .
      ex:a ex:node [ex:label "ventilateur"@fr; ex:value "1.50"^^xsd:decimal] .
      ex:named { ex:b ex:flag true . }"#,
        )
        .unwrap();
    let copy = Graph::new().unwrap();
    copy.load_jsonld(&graph.to_jsonld().unwrap()).unwrap();
    assert!(ask(&copy,"ASK { <http://example/a> <http://example/node> ?blank. ?blank <http://example/label> ?label; <http://example/value> ?value. FILTER(isBlank(?blank) && lang(?label) = 'fr' && datatype(?value) = <http://www.w3.org/2001/XMLSchema#decimal> && ?value = 1.5) }"));
    assert!(ask(
        &copy,
        "ASK { GRAPH <http://example/named> { <http://example/b> <http://example/flag> true } }"
    ));
    let third = Graph::new().unwrap();
    third.load_trig(&copy.to_trig().unwrap()).unwrap();
    assert!(ask(
        &third,
        "ASK { GRAPH <http://example/named> { ?s ?p ?o } }"
    ));
}
#[test]
fn malformed_input_never_partially_mutates_dataset() {
    let graph = Graph::new().unwrap();
    graph
        .add_literal("urn:test:s", "urn:test:p", "before")
        .unwrap();
    assert!(graph
        .load_turtle("<urn:test:leaked> <urn:test:p> 1 . malformed")
        .is_err());
    assert!(!ask(&graph, "ASK { <urn:test:leaked> ?p ?o }"));
    assert!(ask(&graph, "ASK { <urn:test:s> <urn:test:p> 'before' }"));
}
