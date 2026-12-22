//! JSON-string browser boundary around the semantic model crates.
#![deny(missing_docs)]
use wasm_bindgen::prelude::*;
mod g36_api;
pub use g36_api::{
    detach_guideline36, generate_guideline36, guideline36_from_graph, guideline36_source_diagram,
    inspect_guideline36,
};
mod presentation_api;
pub use presentation_api::{format_rdf, simulation_inputs};
mod editor_api;
pub use editor_api::{
    editor_catalog, editor_copy, editor_operation, editor_sensor_recipes, editor_state,
};
mod apar_api;
mod brick_diagram_api;
pub use brick_diagram_api::brick_diagram;
mod operator_api;
pub use operator_api::{render_operator, WasmOperatorOptions};
mod control_api;
mod generated_api;
mod layer_context;
mod layer_control;
mod layer_lineage;
mod layer_manifest;
mod layer_observation;
mod layer_requirements;
mod layer_resources;
mod layer_simulation;
mod layer_stages;
mod simulation_context;
mod simulation_progress;
mod stream_fingerprint;
mod workspace_api;
pub use workspace_api::{
    generate_workspace_layer, generate_workspace_layers, generate_workspace_stages,
    workspace_manifests,
};
mod context_labels;
mod layer_types;
mod project_refresh;
mod semantic_messages;
pub use layer_context::{default_layer_context, layer_model_values, lineage};
mod prepared_model;
mod static_layers;
pub use apar_api::{apar_catalog, evaluate_apar, evaluate_apar_from_graph};
pub use control_api::{
    simulate_controls_from_graph, simulate_controls_project, ControlSimulationEnvelope,
};
pub use layer_types::*;
mod graph_api;
mod retained_dataset;
pub use retained_dataset::{invoke_retained_dataset, release_dataset, retain_dataset};
mod thermal_api;
pub use generated_api::semantic_diagnostics_for_cli;
pub use generated_api::semantic_report_usable;
pub use generated_api::{
    evaluate_fdd, generate_artifacts, simulate_project, CdlArtifact, GeneratedArtifacts,
    SimulationEnvelope,
};
pub use graph_api::{export_brick, generate_from_graph, simulate_from_graph};
pub use thermal_api::simulate_thermal_from_graph;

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
    let document = match pid_model::parse(json) {
        Ok(value) => value,
        Err(message) => return serde_json::json!([error(message)]).to_string(),
    };
    let (document, mut diagnostics) = project_refresh::refresh(document);
    match pid_model::compile_layers(&document) {
        Err(mut failures) => {
            failures.append(&mut diagnostics);
            diagnostics = failures;
        }
        Ok(graph) => {
            let mut checked = pid_model::validate(&document);
            checked.append(&mut diagnostics);
            match crate::prepared_model::prepare(&graph) {
                Ok((_, report)) => {
                    checked.extend(generated_api::semantic_diagnostics(&document, &report))
                }
                Err(failure) => checked.push(failure),
            }
            diagnostics = checked;
        }
    }
    project_refresh::qualify(&document, &mut diagnostics);
    serde_json::json!(diagnostics).to_string()
}

/// Compile a project through the official SHACL validation and inference pipeline.
#[wasm_bindgen]
pub fn compile_project(json: &str) -> String {
    match pid_model::parse(json) {
        Err(message) => serde_json::json!({"diagnostics":[error(message)],"turtle":null,"semanticConformance":"incomplete","semantic":null}).to_string(),
        Ok(document) => {
            let (document, refresh_diagnostics) = project_refresh::refresh(document);
            match pid_model::compile_layers(&document) {
            Err(mut diagnostics) => {
                diagnostics.extend(refresh_diagnostics);
                project_refresh::qualify(&document,&mut diagnostics);
                serde_json::json!({"document":document,"diagnostics":diagnostics,"turtle":null,"semanticConformance":"incomplete","semantic":null}).to_string()
            },
            Ok(graph) => match crate::prepared_model::prepare(&graph) {
                Ok((graph, report)) => {
                    let mut diagnostics = pid_model::validate(&document);
                    diagnostics.extend(refresh_diagnostics.clone());
                    diagnostics.extend(generated_api::semantic_diagnostics(&document, &report));
                    project_refresh::qualify(&document, &mut diagnostics);
                    let permitted = generated_api::semantic_report_usable(&report) && !diagnostics.iter().any(|item| item.severity == pid_model::Severity::Error);
                    let dataset = graph.to_trig().ok();
                    serde_json::json!({"document":document,"diagnostics":diagnostics,"turtle":if permitted {graph.to_turtle().ok()} else {None},"dataset":dataset,"semanticConformance":generated_api::conformance_label(&report),"semantic":report}).to_string()
                }
                Err(diagnostic) => project_refresh::semantic_failure(document, &graph, refresh_diagnostics, diagnostic),
            }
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
    let mut imported = pid_model::import_turtle(input);
    let graph = match s223_rdf::Graph::new().and_then(|graph| graph.load_trig(input).map(|_| graph)) {
        Ok(graph) => graph,
        Err(_) => return serde_json::json!({"project":imported.project,"turtle":imported.turtle,"dataset":imported.dataset,"diagnostics":imported.diagnostics,"semantic":null,"semanticConformance":"incomplete"}).to_string(),
    };
    // Check asserted preservation even when semantic evaluation cannot run (for
    // example, a foreign named graph outside the evaluator's supported scope).
    if imported.project.as_ref().is_some_and(|candidate| {
        !pid_model::compile(candidate)
            .ok()
            .is_some_and(|compiled| same_import_dataset(&compiled, &graph))
    }) {
        imported.project = None;
        imported
            .diagnostics
            .retain(|d| d.code != "RdfEditableProjection");
        imported.diagnostics.push(pid_model::Diagnostic {layer: None,code:"NonLosslessProjectImport".into(),severity:pid_model::Severity::Warning,message:"The complete asserted dataset differs from its editable projection; all RDF remains available for read-only inspection".into(),targets:vec![]});
    }
    let report = match s223_shacl::Engine::official()
        .and_then(|engine| engine.validate_infer(&graph))
    {
        Ok(report) => report,
        Err(error) => {
            let mut diagnostics = imported.diagnostics;
            diagnostics.push(pid_model::Diagnostic {
                layer: None,
                code: "SemanticEngineFailure".into(),
                severity: pid_model::Severity::Error,
                message: error.to_string(),
                targets: vec![],
            });
            return serde_json::json!({"project":imported.project,"turtle":imported.turtle,"dataset":imported.dataset,"diagnostics":diagnostics,"semantic":null,"semanticConformance":"incomplete"}).to_string();
        }
    };
    // Compiled editable exports may include the inferred default closure. Preserve
    // their original authoring document when named metadata and the full closure
    // match; exact asserted equality would unnecessarily reconstruct its layout.
    let embedded = pid_model::project_from_turtle(input)
        .filter(|candidate| import_candidate_matches(candidate, &graph, &report, true));
    let from_embedded = embedded.is_some();
    let project = embedded.or_else(|| {
        imported
            .project
            .filter(|candidate| import_candidate_matches(candidate, &graph, &report, false))
    });
    let mut diagnostics = if from_embedded {
        vec![]
    } else {
        imported.diagnostics
    };
    if project.is_none()
        && !diagnostics
            .iter()
            .any(|d| d.severity == pid_model::Severity::Error)
    {
        diagnostics.retain(|d| d.code != "RdfEditableProjection");
        diagnostics.push(pid_model::Diagnostic {layer: None,code:"NonLosslessProjectImport".into(),severity:pid_model::Severity::Warning,message:"The complete asserted dataset and inferred graph do not match the editable projection; all RDF remains available for read-only inspection".into(),targets:vec![]});
    }
    if let Some(candidate) = &project {
        diagnostics.extend(generated_api::semantic_diagnostics_for_cli(
            candidate, &report,
        ));
    } else if !report.complete {
        diagnostics.push(pid_model::Diagnostic {
            layer: None,
            code: "SemanticIncomplete".into(),
            severity: pid_model::Severity::Error,
            message: "Official semantic evaluation did not complete".into(),
            targets: vec![],
        });
    } else if !report.applicable {
        diagnostics.push(pid_model::Diagnostic {layer: None,code:"NoApplicableShapes".into(),severity:pid_model::Severity::Warning,message:"No supported typed S223 model was identified. Applicable imported constraints still ran; an empty report does not establish a building model.".into(),targets:vec![]});
    }
    serde_json::json!({"project":project,"turtle":graph.to_turtle().ok(),"dataset":graph.to_trig().ok(),"diagnostics":diagnostics,"semantic":report,"semanticConformance":generated_api::conformance_label(&report)}).to_string()
}

fn import_candidate_matches(
    candidate: &pid_model::ProjectDocument,
    graph: &s223_rdf::Graph,
    report: &s223_shacl::SemanticReport,
    inferred_export: bool,
) -> bool {
    pid_model::compile(candidate).ok().is_some_and(|compiled| {
        let asserted_match = if inferred_export {
            let named = |source: &s223_rdf::Graph| {
                let named = s223_rdf::Graph::new().ok()?;
                named.copy_named_from(source).ok()?;
                Some(named)
            };
            named(&compiled)
                .zip(named(graph))
                .is_some_and(|(expected, actual)| same_import_dataset(&expected, &actual))
        } else {
            same_import_dataset(&compiled, graph)
        };
        asserted_match
            && s223_shacl::Engine::official()
                .and_then(|engine| engine.validate_infer(&compiled))
                .is_ok_and(|candidate_report| {
                    same_rdf_graph(&candidate_report.model_turtle, &report.model_turtle)
                })
    })
}

// Retained imports refresh precisely this application provenance statement. Every
// other asserted statement, including foreign named graphs, must remain identical.
fn same_import_dataset(left: &s223_rdf::Graph, right: &s223_rdf::Graph) -> bool {
    fn without_source(graph: &s223_rdf::Graph) -> Option<s223_rdf::Graph> {
        let copy = s223_rdf::Graph::new().ok()?;
        copy.load_trig(&graph.to_trig().ok()?).ok()?;
        for quad in copy.store().iter() {
            let quad = quad.ok()?;
            if quad.predicate.as_str() == format!("{}sourceProject", pid_model::APP_NS) {
                copy.store().remove(&quad).ok()?;
            }
        }
        Some(copy)
    }
    without_source(left)
        .zip(without_source(right))
        .is_some_and(|(left, right)| left.isomorphic(&right))
}
fn same_rdf_graph(left: &str, right: &str) -> bool {
    fn graph(turtle: &str) -> Option<s223_rdf::Graph> {
        let graph = s223_rdf::Graph::new().ok()?;
        graph.load_turtle(turtle).ok()?;
        Some(graph)
    }
    graph(left)
        .zip(graph(right))
        .is_some_and(|(left, right)| left.isomorphic(&right))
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
    serde_json::json!({"schema":pid_model::SCHEMA,"workerProtocolRevision":pid_model::editor::WORKER_PROTOCOL_REVISION,"projectContractFingerprint":pid_model::editor::contract_fingerprint(),"validation":"official-shacl-core-sparql-shacl-af","semanticConformance":"reported-per-graph","shaclSupported":coverage.supported,"shaclUnsupported":coverage.unsupported,"generators":["brick","graphics","fdd","cdl","modelica"],"simulation":true,"simulationScope":"graph-derived-branched-air-water-networks-with-explicit-flow-and-thermal-boundaries"}).to_string()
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
                focus_label: None,
                focus_exists: true,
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

#[cfg(test)]
mod graph_api_tests;

#[cfg(test)]
mod apar_tests;

mod optional_controls;

mod trace_series;

#[cfg(test)]
mod apar_ready_tests;

#[cfg(test)]
mod apar_sensor_fault_tests;

#[cfg(test)]
mod operator_physical_tests;

#[cfg(test)]
mod apar_physical_matrix_tests;

#[cfg(test)]
mod apar_instability_tests;

#[cfg(test)]
mod default_profile_tests;
#[cfg(test)]
mod fifth_layer_tests;
#[cfg(test)]
mod shared_values_tests;
#[cfg(test)]
mod workspace_tests;

#[cfg(test)]
mod manifest_review_tests;

#[cfg(test)]
mod g36_physical_tests;

#[cfg(test)]
mod observation_repair_tests;

#[cfg(test)]
mod dynamic_apar_cache_tests;

#[cfg(test)]
mod generation_profile_tests;
