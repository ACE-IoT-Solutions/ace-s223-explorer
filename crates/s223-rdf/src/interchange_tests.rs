use super::*;
fn ask(graph: &Graph, query: &str) -> bool {
    matches!(graph.query(query).unwrap(), QueryResults::Boolean(true))
}
#[test]
fn numeric_value_equality_does_not_collapse_distinct_rdf_terms() {
    let graph = Graph::new().unwrap();
    graph
        .load_turtle(
            r#"
        @prefix xsd: <http://www.w3.org/2001/XMLSchema#> .
        <urn:s> <urn:p> "01"^^xsd:integer, "1"^^xsd:integer .
        <urn:d> <urn:p> "001.50"^^xsd:decimal, "1.50"^^xsd:decimal .
        <urn:invalid> <urn:p> "not-an-integer"^^xsd:integer .
    "#,
        )
        .unwrap();
    for (format, text) in [
        (RdfFormat::Turtle, graph.to_turtle().unwrap()),
        (RdfFormat::TriG, graph.to_trig().unwrap()),
        (
            RdfFormat::JsonLd {
                profile: oxigraph::io::JsonLdProfileSet::default(),
            },
            graph.to_jsonld().unwrap(),
        ),
    ] {
        let copy = Graph::new().unwrap();
        copy.load(&text, format).unwrap();
        assert_eq!(copy.store().iter().count(), 5, "{text}");
        assert!(
            ask(
                &copy,
                r#"PREFIX xsd: <http://www.w3.org/2001/XMLSchema#>
            ASK { <urn:s> <urn:p> ?a, ?b .
                FILTER(!sameTerm(?a, ?b) && ?a = ?b && sameTerm(?a, "01"^^xsd:integer)) }
        "#
            ),
            "{text}"
        );
        assert!(
            ask(
                &copy,
                r#"PREFIX xsd: <http://www.w3.org/2001/XMLSchema#>
            ASK { <urn:d> <urn:p> ?a, ?b .
                FILTER(!sameTerm(?a, ?b) && ?a = ?b && sameTerm(?a, "001.50"^^xsd:decimal)) }
        "#
            ),
            "{text}"
        );
        assert!(ask(
            &copy,
            r#"ASK { <urn:invalid> <urn:p> "not-an-integer"^^<http://www.w3.org/2001/XMLSchema#integer> }"#
        ));
        let QueryResults::Graph(rows) = copy
            .query("CONSTRUCT { ?s ?p ?o } WHERE { ?s ?p ?o }")
            .unwrap()
        else {
            panic!("expected CONSTRUCT")
        };
        assert_eq!(rows.collect::<Result<Vec<_>, _>>().unwrap().len(), 5);
    }
}

#[test]
fn owned_query_results_and_clones_are_independent_snapshots() {
    let graph = Graph::new().unwrap();
    graph.add_literal("urn:s", "urn:p", "before").unwrap();
    let copy = graph.clone();
    let QueryResults::Solutions(rows) = graph
        .query("SELECT ?o WHERE { <urn:s> <urn:p> ?o }")
        .unwrap()
    else {
        panic!("expected SELECT")
    };
    graph.add_literal("urn:s", "urn:p", "after").unwrap();
    assert_eq!(rows.collect::<Result<Vec<_>, _>>().unwrap().len(), 1);
    assert!(!ask(&copy, "ASK { <urn:s> <urn:p> 'after' }"));
    assert!(ask(&graph, "ASK { <urn:s> <urn:p> 'after' }"));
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
