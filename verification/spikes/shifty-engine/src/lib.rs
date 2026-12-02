//! Isolated SHACL engine feasibility probe; not the portal production engine.
use shifty_engine::{
    CompiledShapes, EngineOptions, FindingOptions, SessionData, SessionOptions,
    UnsupportedPolicy, ValidationGraphMode,
};
use wasm_bindgen::prelude::*;
use oxrdf::Term;
use std::collections::HashSet;

trait CheckedReport {
    fn checked(self) -> Result<shifty_engine::ValidationReport, String>;
}
impl CheckedReport for shifty_engine::ValidationReport {
    fn checked(self) -> Result<shifty_engine::ValidationReport, String> { Ok(self) }
}
impl<E: std::fmt::Display> CheckedReport for Result<shifty_engine::ValidationReport, E> {
    fn checked(self) -> Result<shifty_engine::ValidationReport, String> {
        self.map_err(|error| error.to_string())
    }
}

fn report_turtle(report: &shifty_engine::ValidationReport, compiled: &CompiledShapes) -> String {
    let mut graph = shifty_engine::report_to_graph(report);
    let mut pending: Vec<Term> = report.results.iter().filter_map(|result| result.path.clone()).collect();
    let mut visited = HashSet::new();
    while let Some(node) = pending.pop() {
        if !visited.insert(node.clone()) { continue; }
        if let Term::BlankNode(blank) = node {
            for triple in compiled.source().graph.triples_for_subject(blank.as_ref()) {
                let predicate = triple.predicate.as_str();
                if matches!(predicate,
                    "http://www.w3.org/1999/02/22-rdf-syntax-ns#first" |
                    "http://www.w3.org/1999/02/22-rdf-syntax-ns#rest" |
                    "http://www.w3.org/ns/shacl#inversePath" |
                    "http://www.w3.org/ns/shacl#alternativePath" |
                    "http://www.w3.org/ns/shacl#zeroOrMorePath" |
                    "http://www.w3.org/ns/shacl#oneOrMorePath" |
                    "http://www.w3.org/ns/shacl#zeroOrOnePath") {
                    graph.insert(triple);
                    if triple.object.is_blank_node() { pending.push(triple.object.into_owned()); }
                }
            }
        }
    }
    graph.iter().map(|triple| format!("{triple} .\n")).collect()
}

fn evaluate(data: &str, shapes: &str) -> Result<serde_json::Value, String> {
    let shapes = shifty_parse::load_turtle(shapes.as_bytes(), None).map_err(|e| e.to_string())?;
    let compiled = CompiledShapes::compile(shapes).map_err(|e| e.to_string())?;
    evaluate_compiled(data, &compiled, ValidationGraphMode::UnionAll)
}

fn evaluate_compiled(data: &str, compiled: &CompiledShapes, graph_mode: ValidationGraphMode) -> Result<serde_json::Value, String> {
    let data = shifty_parse::load_turtle(data.as_bytes(), None).map_err(|e| e.to_string())?;
    let session = compiled.session(SessionData::Separate(data.graph), SessionOptions {
        graph_mode,
        inference: true,
        engine: EngineOptions { unsupported: UnsupportedPolicy::Error },
    }).map_err(|e| e.to_string())?;
    let report = session.report(&FindingOptions::default()).checked()?;
    if !session.diagnostics().is_empty() {
        return Err(format!("Incomplete inference: {:?}", session.diagnostics()));
    }
    Ok(serde_json::json!({
        "conforms": report.conforms,
        "reportResults": report.results.len(),
        "inferredTriples": session.inferred().len(),
        "inferredTurtle": session.inferred().iter().map(|triple| format!("{triple} .\n")).collect::<String>(),
        "reportTurtle": report_turtle(&report, compiled),
    }))
}

/// Prepared candidate schema, reusable across independent model sessions.
#[wasm_bindgen]
pub struct PreparedProbe {
    compiled: CompiledShapes,
    graph_mode: ValidationGraphMode,
}

/// Parse and compile once, without weakening the unsupported-feature policy.
#[wasm_bindgen]
pub fn prepare(shapes: &str) -> Result<PreparedProbe, String> {
    let loaded = shifty_parse::load_turtle(shapes.as_bytes(), None).map_err(|e| e.to_string())?;
    Ok(PreparedProbe { compiled: CompiledShapes::compile(loaded).map_err(|e| e.to_string())?, graph_mode: ValidationGraphMode::UnionAll })
}

/// Keep imported ontology readable but select focus nodes from asserted model data.
#[wasm_bindgen]
pub fn prepare_data_focus(shapes: &str) -> Result<PreparedProbe, String> {
    let mut prepared = prepare(shapes)?;
    prepared.graph_mode = ValidationGraphMode::Union;
    Ok(prepared)
}

#[wasm_bindgen]
impl PreparedProbe {
    /// Validate a fresh data graph using retained shapes and cached shape plans.
    pub fn validate(&self, data: &str) -> String {
        match evaluate_compiled(data, &self.compiled, self.graph_mode) {
            Ok(result) => result.to_string(),
            Err(error) => serde_json::json!({"error": error}).to_string(),
        }
    }
}

/// Return strict SHACL validation plus inference summary, or an explicit error.
#[wasm_bindgen]
pub fn probe(data: &str, shapes: &str) -> String {
    match evaluate(data, shapes) {
        Ok(result) => result.to_string(),
        Err(error) => serde_json::json!({"error": error}).to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independently_authored_reference_cases() {
        let shapes = include_str!("../../../corpus/oracle-smoke-shapes.ttl");
        let good = evaluate(include_str!("../../../corpus/oracle-smoke-good.ttl"), shapes).unwrap();
        let bad = evaluate(include_str!("../../../corpus/oracle-smoke-bad.ttl"), shapes).unwrap();
        assert_eq!(good["conforms"], true);
        assert_eq!(bad["conforms"], false);
        assert_eq!(bad["reportResults"], 1);
        assert!(good["inferredTriples"].as_u64().unwrap() > 0);
        let prepared = prepare(shapes).unwrap();
        assert_eq!(serde_json::from_str::<serde_json::Value>(&prepared.validate(include_str!("../../../corpus/oracle-smoke-good.ttl"))).unwrap()["conforms"], true);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&prepared.validate(include_str!("../../../corpus/oracle-smoke-bad.ttl"))).unwrap()["conforms"], false);
    }
    #[test]
    fn complex_report_paths_keep_their_original_rdf_structure() {
        let result = evaluate("<urn:test:reading> a <urn:test:Property> .", r#"
            @prefix sh: <http://www.w3.org/ns/shacl#> .
            @prefix ex: <urn:test:> .
            ex:Shape a sh:NodeShape; sh:targetClass ex:Property;
              sh:property [sh:path [sh:inversePath ex:observes]; sh:minCount 1] .
        "#).unwrap();
        assert_eq!(result["reportResults"], 1);
        let report = shifty_parse::load_turtle(result["reportTurtle"].as_str().unwrap().as_bytes(), None).unwrap();
        assert!(report.graph.iter().any(|triple| triple.predicate.as_str() == "http://www.w3.org/ns/shacl#inversePath"));
    }
}
