//! JSON-string browser boundary around the semantic model crates.
#![deny(missing_docs)]
use wasm_bindgen::prelude::*;
mod generated_api;
pub use generated_api::semantic_diagnostics_for_cli;
pub use generated_api::semantic_report_usable;
pub use generated_api::{
    evaluate_fdd, generate_artifacts, simulate_project, CdlArtifact, GeneratedArtifacts,
    SimulationEnvelope,
};

fn error(message: String) -> serde_json::Value {
    let code = message
        .split(':')
        .next()
        .filter(|s| ["InvalidJson", "UnsupportedSchema", "MissingSchema"].contains(s))
        .unwrap_or("InvalidProject");
    serde_json::json!({"code": code, "severity":"error", "message":message,"targets":[]})
}

/// Validate a project document and return its focusable diagnostic array as JSON.
#[wasm_bindgen]
pub fn validate_project(json: &str) -> String {
    match pid_model::parse(json) {
        Ok(document) => {
            let mut diagnostics = pid_model::validate(&document);
            if let Ok(graph) = pid_model::compile(&document) {
                match s223_shacl::Engine::official()
                    .and_then(|engine| engine.validate_infer(&graph))
                {
                    Ok(report) => {
                        diagnostics.extend(generated_api::semantic_diagnostics(&document, &report))
                    }
                    Err(message) => diagnostics.push(pid_model::Diagnostic {
                        code: "SemanticEngineFailure".into(),
                        severity: pid_model::Severity::Error,
                        message: message.to_string(),
                        targets: vec![],
                    }),
                }
            }
            serde_json::to_string(&diagnostics).expect("diagnostics serialize")
        }
        Err(message) => serde_json::json!([error(message)]).to_string(),
    }
}

/// Compile a project through the official SHACL validation and inference pipeline.
#[wasm_bindgen]
pub fn compile_project(json: &str) -> String {
    match pid_model::parse(json) {
        Err(message) => serde_json::json!({"diagnostics":[error(message)],"turtle":null,"semanticConformance":"incomplete","semantic":null}).to_string(),
        Ok(document) => match pid_model::compile(&document) {
            Err(diagnostics) => serde_json::json!({"diagnostics":diagnostics,"turtle":null,"semanticConformance":"incomplete","semantic":null}).to_string(),
            Ok(graph) => match s223_shacl::Engine::official().and_then(|engine| engine.validate_infer(&graph)) {
                Ok(report) => {
                    let mut diagnostics = pid_model::validate(&document);
                    diagnostics.extend(generated_api::semantic_diagnostics(&document, &report));
                    let permitted = generated_api::semantic_report_usable(&report) && !diagnostics.iter().any(|item| item.severity == pid_model::Severity::Error);
                    serde_json::json!({"diagnostics":diagnostics,"turtle":if permitted {Some(report.model_turtle.clone())} else {None},"semanticConformance":generated_api::conformance_label(&report),"semantic":report}).to_string()
                }
                Err(message) => serde_json::json!({"diagnostics":[error(format!("SemanticEngineFailure: {message}"))],"turtle":null,"semanticConformance":"incomplete","semantic":null}).to_string(),
            }
        }
    }
}

/// Validate and infer an arbitrary Turtle graph without attempting editor recovery.
#[wasm_bindgen]
pub fn validate_turtle(input: &str) -> String {
    let graph = match s223_rdf::Graph::new().and_then(|graph| graph.load_turtle(input).map(|_| graph)) {
        Ok(graph) => graph,
        Err(error) => return serde_json::json!({"semantic":null,"diagnostics":[{"code":"InvalidTurtle","severity":"error","message":error.to_string(),"targets":[]}],"turtle":null,"semanticConformance":"incomplete"}).to_string(),
    };
    match s223_shacl::Engine::official().and_then(|engine| engine.validate_infer(&graph)) {
        Ok(report) => {
            let diagnostics = generated_api::semantic_diagnostics_for_rdf(&report);
            let turtle = graph.to_turtle().ok();
            let status = generated_api::conformance_label(&report);
            serde_json::json!({"diagnostics":diagnostics,"turtle":turtle,"semanticConformance":status,"semantic":report}).to_string()
        }
        Err(error) => serde_json::json!({"semantic":null,"diagnostics":[{"code":"SemanticEngineFailure","severity":"error","message":error.to_string(),"targets":[]}],"turtle":graph.to_turtle().ok(),"semanticConformance":"incomplete"}).to_string(),
    }
}

/// Normalize a supported version and return an envelope with document or diagnostics.
#[wasm_bindgen]
pub fn migrate_project(json: &str) -> String {
    serde_json::to_string(&pid_model::migrate_project(json)).expect("migration result serializes")
}

/// Import Turtle losslessly into an editor project when possible, preserving arbitrary RDF otherwise.
#[wasm_bindgen]
pub fn import_turtle(input: &str) -> String {
    let imported = pid_model::import_turtle(input);
    let graph = match s223_rdf::Graph::new().and_then(|graph| graph.load_turtle(input).map(|_| graph)) {
        Ok(graph) => graph,
        Err(_) => return serde_json::json!({"project":imported.project,"turtle":imported.turtle,"diagnostics":imported.diagnostics,"semantic":null,"semanticConformance":"incomplete"}).to_string(),
    };
    let report = match s223_shacl::Engine::official()
        .and_then(|engine| engine.validate_infer(&graph))
    {
        Ok(report) => report,
        Err(error) => {
            let mut diagnostics = imported.diagnostics;
            diagnostics.push(pid_model::Diagnostic {
                code: "SemanticEngineFailure".into(),
                severity: pid_model::Severity::Error,
                message: error.to_string(),
                targets: vec![],
            });
            return serde_json::json!({"project":imported.project,"turtle":imported.turtle,"diagnostics":diagnostics,"semantic":null,"semanticConformance":"incomplete"}).to_string();
        }
    };
    let mut project = pid_model::project_from_turtle(&report.asserted_turtle);
    if let Some(candidate) = &project {
        let closure_matches = pid_model::compile(candidate)
            .ok()
            .and_then(|compiled| {
                let engine = s223_shacl::Engine::official().ok()?;
                engine.validate_infer(&compiled).ok()
            })
            .is_some_and(|candidate_report| {
                same_rdf_graph(&candidate_report.model_turtle, &report.model_turtle)
            });
        if !closure_matches {
            project = None;
        }
    }
    let mut diagnostics = if project.is_some() {
        vec![]
    } else if imported.diagnostics.is_empty() {
        vec![pid_model::Diagnostic {code:"NonLosslessProjectImport".into(),severity:pid_model::Severity::Warning,message:"The complete asserted and inferred graph does not match the source project projection; all RDF remains available for read-only inspection".into(),targets:vec![]}]
    } else {
        imported.diagnostics
    };
    if let Some(candidate) = &project {
        diagnostics.extend(generated_api::semantic_diagnostics_for_cli(
            candidate, &report,
        ));
    } else if !report.complete {
        diagnostics.push(pid_model::Diagnostic {
            code: "SemanticIncomplete".into(),
            severity: pid_model::Severity::Error,
            message: "Official semantic evaluation did not complete".into(),
            targets: vec![],
        });
    } else if !report.applicable {
        diagnostics.push(pid_model::Diagnostic {code:"NoApplicableShapes".into(),severity:pid_model::Severity::Warning,message:"No supported typed S223 model was identified. Applicable imported constraints still ran; an empty report does not establish a building model.".into(),targets:vec![]});
    }
    serde_json::json!({"project":project,"turtle":graph.to_turtle().ok(),"diagnostics":diagnostics,"semantic":report,"semanticConformance":generated_api::conformance_label(&report)}).to_string()
}

fn same_rdf_graph(left: &str, right: &str) -> bool {
    fn statements(turtle: &str) -> Option<std::collections::BTreeSet<String>> {
        let graph = s223_rdf::Graph::new().ok()?;
        graph.load_turtle(turtle).ok()?;
        graph
            .store()
            .iter()
            .collect::<Result<Vec<_>, _>>()
            .ok()
            .map(|quads| quads.into_iter().map(|quad| quad.to_string()).collect())
    }
    statements(left)
        .zip(statements(right))
        .is_some_and(|(left, right)| left == right)
}

/// Return the authoritative Rust equipment and supported Connectable template catalog.
#[wasm_bindgen]
pub fn equipment_catalog() -> String {
    serde_json::to_string(&s223_model::equipment_catalog()).expect("catalog serializes")
}

/// Return authoritative control implementations, required ports, directions and physical units.
#[wasm_bindgen]
pub fn control_catalog() -> String {
    serde_json::to_string(&s223_model::control_catalog()).expect("control catalog serializes")
}

/// Return explicit implementation capabilities; conformance is never inferred from a parser.
#[wasm_bindgen]
pub fn capabilities() -> String {
    let coverage = s223_shacl::coverage();
    serde_json::json!({"schema":"pid-project-v1","validation":"official-shacl-core-sparql-shacl-af","semanticConformance":"reported-per-graph","shaclSupported":coverage.supported,"shaclUnsupported":coverage.unsupported,"generators":["brick","graphics","fdd","cdl","modelica"],"simulation":true,"simulationScope":"graph-derived-branched-air-water-networks-with-explicit-flow-and-thermal-boundaries"}).to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn malformed_input_returns_diagnostic() {
        let value: serde_json::Value = serde_json::from_str(&super::validate_project("{")).unwrap();
        assert_eq!(value[0]["severity"], "error");
        assert_eq!(value[0]["targets"], serde_json::json!([]));
    }
    #[test]
    fn malformed_turtle_validation_is_read_only_and_structured() {
        let result: serde_json::Value =
            serde_json::from_str(&super::validate_turtle("not turtle")).unwrap();
        assert!(result["semantic"].is_null());
        assert_eq!(result["diagnostics"][0]["code"], "InvalidTurtle");
        assert!(result["turtle"].is_null());
    }
    #[test]
    fn warning_only_reports_are_usable_without_rewriting_exact_conformance() {
        let warning = s223_shacl::SemanticReport {
            conforms: false,
            complete: true,
            applicable: true,
            issues: vec![s223_shacl::SemanticIssue {
                code: "urn:component".into(),
                focus: "<urn:focus>".into(),
                path: None,
                value: None,
                severity: "http://www.w3.org/ns/shacl#Warning".into(),
                component: "urn:component".into(),
                message: "warning".into(),
            }],
            asserted_turtle: String::new(),
            inferred_turtle: String::new(),
            model_turtle: String::new(),
            report_turtle: String::new(),
            scope: String::new(),
        };
        assert!(!warning.conforms);
        assert!(super::semantic_report_usable(&warning));
        let mut violation = warning.clone();
        violation.issues[0].severity = "http://www.w3.org/ns/shacl#Violation".into();
        assert!(!super::semantic_report_usable(&violation));
    }
    #[test]
    fn reference_compiles_and_invalid_endpoints_never_return_partial_graph() {
        let input = include_str!("../../../examples/single-duct-vav.json");
        let result: serde_json::Value =
            serde_json::from_str(&super::compile_project(input)).unwrap();
        assert!(result["turtle"].as_str().is_some(), "{result}");
        assert!(result["semantic"].is_object());
        let mut project: serde_json::Value = serde_json::from_str(input).unwrap();
        project["connections"][0]["from"]["equipment"] = serde_json::json!("missing");
        let invalid: serde_json::Value =
            serde_json::from_str(&super::compile_project(&project.to_string())).unwrap();
        assert!(invalid["turtle"].is_null());
        assert!(invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "MissingEndpoint"));
    }
}

#[cfg(test)]
mod generated_tests;
