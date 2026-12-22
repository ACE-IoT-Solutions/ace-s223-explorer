use super::*;

#[test]
fn findings_identify_model_subjects_and_labels_without_generated_artifacts() {
    let graph = Graph::new().unwrap();
    graph.load_turtle("@prefix s223:<http://data.ashrae.org/standard223#>. @prefix rdfs:<http://www.w3.org/2000/01/rdf-schema#>. <urn:review:sensor> a s223:TemperatureSensor; rdfs:label \"Z training sensor\", \"A training sensor\"; s223:observes <urn:review:temperature> .").unwrap();
    let report = Engine::official().unwrap().validate_infer(&graph).unwrap();
    assert!(report.complete);
    assert!(!report.conforms);
    let finding = report
        .issues
        .iter()
        .find(|issue| issue.focus == "<urn:review:sensor>")
        .unwrap();
    assert!(finding.focus_exists);
    assert_eq!(finding.focus_label.as_deref(), Some("A training sensor"));
}

#[test]
fn sparql_property_reports_do_not_fabricate_missing_value_nodes() {
    let cases = [
        (
            r#"sh:property [ sh:path ex:p; sh:sparql [ sh:select "SELECT $this WHERE {}" ] ]"#,
            None,
        ),
        (
            r#"sh:sparql [ sh:select "SELECT $this WHERE {}" ]"#,
            Some("urn:report:thing"),
        ),
        (
            r#"sh:property [ sh:path ex:p; sh:sparql [ sh:select "SELECT $this ?value WHERE { $this <urn:report:p> ?value }" ] ]"#,
            Some("urn:report:item"),
        ),
    ];
    for (body, expected_value) in cases {
        let text = format!("@prefix sh: <http://www.w3.org/ns/shacl#> . @prefix ex: <urn:report:> . ex:S a sh:NodeShape; sh:targetNode ex:thing; {body} .");
        let compiled =
            CompiledShapes::compile(shifty_parse::load_turtle(text.as_bytes(), None).unwrap())
                .unwrap();
        let data_text = if expected_value.is_none() {
            "<urn:report:thing> a <urn:report:Kind> ."
        } else {
            "<urn:report:thing> <urn:report:p> <urn:report:item> ."
        };
        let data = shifty_parse::load_turtle(data_text.as_bytes(), None).unwrap();
        let session = compiled
            .session(
                SessionData::Separate(data.graph),
                SessionOptions {
                    graph_mode: ValidationGraphMode::Union,
                    inference: false,
                    engine: EngineOptions {
                        unsupported: UnsupportedPolicy::Error,
                    },
                },
            )
            .unwrap();
        let report = session.report(&FindingOptions::default());
        assert_eq!(report.results.len(), 1);
        assert_eq!(
            report.results[0].value.as_ref().map(|value| match value {
                oxrdf::Term::NamedNode(node) => node.as_str(),
                _ => panic!("expected an IRI"),
            }),
            expected_value
        );
    }
}

#[test]
fn official_shape_closure_compiles_and_no_model_is_not_applicable() {
    let engine = Engine::official().expect("pinned ontology and complete import closure compile");
    let report = engine.validate_infer(&Graph::new().unwrap()).unwrap();
    assert!(report.complete);
    assert!(!report.applicable);
    assert!(report.issues.is_empty());
    assert!(report.model_turtle.is_empty());
}

#[test]
fn implicit_s223_class_shape_is_applicable_and_reports_missing_ports() {
    let engine = Engine::official().unwrap();
    let graph = Graph::new().unwrap();
    graph
        .add_iri(
            "urn:test:missing-ports",
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
            "http://data.ashrae.org/standard223#AirHandlingUnit",
        )
        .unwrap();
    let report = engine.validate_infer(&graph).unwrap();
    assert!(report.applicable);
    assert!(!report.conforms);
    assert!(report.issues.len() >= 2);
}

#[test]
fn named_graph_models_are_rejected_explicitly() {
    let engine = Engine::official().unwrap();
    let graph = Graph::new().unwrap();
    graph
        .load_trig("<urn:g> { <urn:s> <urn:p> <urn:o> . }")
        .unwrap();
    assert!(engine
        .validate_infer(&graph)
        .unwrap_err()
        .to_string()
        .contains("Only the named application metadata graph"));
}

#[test]
fn warning_findings_remain_visible_and_fail_all_severity_conformance() {
    let shapes = shifty_parse::load_turtle(
        br#"
            @prefix sh: <http://www.w3.org/ns/shacl#> .
            @prefix ex: <urn:warning:> .
            ex:S a sh:NodeShape ; sh:targetNode ex:x ;
                sh:property [ sh:path ex:required ; sh:minCount 1 ; sh:severity sh:Warning ] .
        "#
        .as_slice(),
        None,
    )
    .unwrap();
    let compiled = CompiledShapes::compile(shapes).unwrap();
    let data = shifty_parse::load_turtle(b"", None).unwrap();
    let session = compiled
        .session(
            SessionData::Separate(data.graph),
            SessionOptions {
                graph_mode: ValidationGraphMode::Union,
                inference: false,
                engine: EngineOptions {
                    unsupported: UnsupportedPolicy::Error,
                },
            },
        )
        .unwrap();
    let report = session.report(&FindingOptions::default());
    assert!(!report.conforms);
    assert_eq!(report.results.len(), 1);
    assert_eq!(
        report.results[0].severity.as_str(),
        "http://www.w3.org/ns/shacl#Warning"
    );
}

#[test]
fn unsupported_custom_targets_are_rejected_under_strict_policy() {
    let shapes = shifty_parse::load_turtle(
        br#"
            @prefix sh: <http://www.w3.org/ns/shacl#> .
            @prefix ex: <urn:unsupported:> .
            ex:S a sh:NodeShape ; sh:target [ a ex:CustomTarget ] .
        "#
        .as_slice(),
        None,
    )
    .unwrap();
    let compiled = CompiledShapes::compile(shapes).unwrap();
    let data = shifty_parse::load_turtle(
        b"<urn:unsupported:x> <urn:unsupported:p> <urn:unsupported:o> .",
        None,
    )
    .unwrap();
    let result = compiled.session(
        SessionData::Separate(data.graph),
        SessionOptions {
            graph_mode: ValidationGraphMode::Union,
            inference: false,
            engine: EngineOptions {
                unsupported: UnsupportedPolicy::Error,
            },
        },
    );
    assert!(result.is_err());
}

#[test]
fn iri_generating_rules_fail_instead_of_returning_a_partial_fixpoint() {
    let shapes = shifty_parse::load_turtle(
        br#"
            @prefix sh: <http://www.w3.org/ns/shacl#> .
            @prefix ex: <urn:loop:> .
            ex:S a sh:NodeShape ; sh:targetSubjectsOf ex:next ;
                sh:rule [ a sh:SPARQLRule ; sh:construct """
                    CONSTRUCT { ?next ex:next $this }
                    WHERE { BIND(IRI(CONCAT(STR($this), "n")) AS ?next) }
                """ ] .
        "#
        .as_slice(),
        None,
    )
    .unwrap();
    let compiled = CompiledShapes::compile(shapes).unwrap();
    let data =
        shifty_parse::load_turtle(b"<urn:loop:start> <urn:loop:next> <urn:loop:seed> .", None)
            .unwrap();
    let result = compiled.session(
        SessionData::Separate(data.graph),
        SessionOptions {
            graph_mode: ValidationGraphMode::Union,
            inference: true,
            engine: EngineOptions {
                unsupported: UnsupportedPolicy::Error,
            },
        },
    );
    let error = match result {
        Err(error) => error,
        Ok(_) => panic!("unbounded rule unexpectedly converged"),
    };
    assert!(error.to_string().contains("Inference exceeded"));
}

#[test]
fn finite_inference_above_256_triples_reaches_its_fixpoint() {
    let shapes = shifty_parse::load_turtle(
        br#"
            @prefix sh: <http://www.w3.org/ns/shacl#> .
            @prefix ex: <urn:finite:> .
            ex:S a sh:NodeShape ; sh:targetSubjectsOf ex:seed ;
                sh:rule [ a sh:TripleRule ; sh:subject sh:this ;
                    sh:predicate ex:done ; sh:object true ] .
        "#
        .as_slice(),
        None,
    )
    .unwrap();
    let compiled = CompiledShapes::compile(shapes).unwrap();
    let data_turtle: String = (0..300)
        .map(|index| format!("<urn:finite:n{index}> <urn:finite:seed> true .\n"))
        .collect();
    let data = shifty_parse::load_turtle(data_turtle.as_bytes(), None).unwrap();
    let session = compiled
        .session(
            SessionData::Separate(data.graph),
            SessionOptions {
                graph_mode: ValidationGraphMode::Union,
                inference: true,
                engine: EngineOptions {
                    unsupported: UnsupportedPolicy::Error,
                },
            },
        )
        .unwrap();
    assert!(session.diagnostics().is_empty());
    assert_eq!(session.inferred().len(), 300);
}

#[test]
fn applicability_follows_custom_subclass_chain_for_implicit_s223_shape() {
    let source = shifty_parse::load_turtle(
        br#"@prefix rdf: <http://www.w3.org/1999/02/22-rdf-syntax-ns#> .
           @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .
           @prefix owl: <http://www.w3.org/2002/07/owl#> .
           @prefix sh: <http://www.w3.org/ns/shacl#> .
           @prefix s223: <http://data.ashrae.org/standard223#> .
           @prefix ex: <urn:custom:> .
           s223:Implicit a sh:NodeShape, ex:Mid .
           ex:Mid rdfs:subClassOf ex:Parent .
           ex:Parent rdfs:subClassOf owl:Class .
        "#,
        None,
    )
    .unwrap();
    let classes = applicability_classes(&source.graph);
    assert!(classes.contains("http://data.ashrae.org/standard223#Implicit"));
}
