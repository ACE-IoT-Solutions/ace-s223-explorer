//! Explicit opt-in profiling of the real, complete semantic pipeline.
use super::*;
use std::time::Instant;

fn phase<T>(name: &str, run: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = run();
    eprintln!("SEMANTIC_PHASE {name} {}us", start.elapsed().as_micros());
    result
}

#[test]
#[ignore = "manual isolated performance review with a frozen asserted graph"]
fn official_stage_profile() {
    let path = std::env::var("S223_PROFILE_TURTLE").unwrap();
    let text = std::fs::read_to_string(path).unwrap();
    shifty_engine::profile::enable();
    let engine = phase("official_shapes", || Engine::official().unwrap());
    let asserted = phase("parse_model", || {
        shifty_parse::load_turtle(text.as_bytes(), None).unwrap()
    });
    let session = phase("session_inference", || {
        engine
            .compiled
            .session(
                SessionData::Separate(asserted.graph),
                SessionOptions {
                    graph_mode: ValidationGraphMode::Union,
                    inference: true,
                    engine: EngineOptions {
                        unsupported: UnsupportedPolicy::Error,
                    },
                },
            )
            .unwrap()
    });
    assert!(session.diagnostics().is_empty());
    let report = phase("validation_report", || {
        session.report(&FindingOptions::default())
    });
    assert!(session.diagnostics().is_empty());
    eprintln!(
        "SEMANTIC_RESULT conforms={} findings={}",
        report.conforms,
        report.results.len()
    );
    phase("drop_session", || drop(session));
    if let Some(profile) = shifty_engine::profile::take() {
        profile.print_summary();
    }
}

#[test]
fn repeated_sparql_declarations_keep_focus_path_and_session_scope() {
    let shapes = shifty_parse::load_turtle(
        br#"
        @prefix sh: <http://www.w3.org/ns/shacl#> .
        @prefix ex: <urn:perf:> .
        ex:P a sh:PropertyShape; sh:targetNode ex:a, ex:b; sh:path ex:p; sh:sparql ex:C .
        ex:Q a sh:PropertyShape; sh:targetNode ex:a, ex:b; sh:path ex:q; sh:sparql ex:C .
        ex:C sh:select "SELECT $this ?value WHERE { $this $PATH ?value . FILTER(?value < 0) }" .
    "#,
        None,
    )
    .unwrap();
    let compiled = CompiledShapes::compile(shapes).unwrap();
    for (data, expected) in [
        ("<urn:perf:a> <urn:perf:p> -1; <urn:perf:q> 2 . <urn:perf:b> <urn:perf:p> 2; <urn:perf:q> -1 .", [("urn:perf:P", "urn:perf:a"), ("urn:perf:Q", "urn:perf:b")]),
        ("<urn:perf:a> <urn:perf:p> 2; <urn:perf:q> -1 . <urn:perf:b> <urn:perf:p> -1; <urn:perf:q> 2 .", [("urn:perf:P", "urn:perf:b"), ("urn:perf:Q", "urn:perf:a")]),
    ] {
        let data = shifty_parse::load_turtle(data.as_bytes(), None).unwrap();
        let session = compiled.session(SessionData::Separate(data.graph), SessionOptions::default()).unwrap();
        let report = session.report(&FindingOptions::default());
        assert!(!report.conforms);
        assert_eq!(report.results.len(), 2);
        for (shape, focus) in expected {
            assert!(report.results.iter().any(|r| r.source_shape.to_string() == format!("<{shape}>") && r.focus.to_string() == format!("<{focus}>")));
        }
    }
}

#[test]
fn blank_patterns_do_not_create_a_new_query_plan_for_every_focus() {
    let shapes = shifty_parse::load_turtle(br#"
        @prefix sh: <http://www.w3.org/ns/shacl#> .
        @prefix ex: <urn:perf:> .
        ex:S a sh:NodeShape; sh:targetClass ex:Thing; sh:sparql [
          sh:select "PREFIX ex: <urn:perf:> SELECT $this ?value WHERE { $this ex:reading [ ex:value ?value ] . FILTER(?value < 0) }"
        ] .
    "#, None).unwrap();
    let compiled = CompiledShapes::compile(shapes).unwrap();
    let data = shifty_parse::load_turtle(
        br#"
        @prefix ex: <urn:perf:> .
        ex:a a ex:Thing; ex:reading [ ex:value -1 ] .
        ex:b a ex:Thing; ex:reading [ ex:value 2 ] .
        ex:c a ex:Thing; ex:reading [ ex:value -3 ] .
    "#,
        None,
    )
    .unwrap();
    shifty_engine::profile::enable();
    let session = compiled
        .session(SessionData::Separate(data.graph), SessionOptions::default())
        .unwrap();
    let report = session.report(&FindingOptions::default());
    let profile = shifty_engine::profile::take().unwrap();
    assert_eq!(report.results.len(), 2, "{:#?}", report.results);
    assert!(report
        .results
        .iter()
        .any(|r| r.focus.to_string() == "<urn:perf:c>"));
    assert!(report
        .results
        .iter()
        .all(|r| r.focus.to_string() != "<urn:perf:b>"));
    assert_eq!(
        profile.records().len(),
        1,
        "one canonical declaration must serve every focus"
    );
}
