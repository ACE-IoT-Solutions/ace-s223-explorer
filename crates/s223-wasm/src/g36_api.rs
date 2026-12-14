//! Graph-inspected and source-generated Guideline36 control boundary.
use pid_model::{Diagnostic, Severity};
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;
fn failure(message: String) -> String {
    serde_json::json!({"document":null,"diagnostics":[Diagnostic{layer: None,code:"Guideline36Generation".into(),severity:Severity::Error,message,targets:vec![]}],"inspection":null,"sequenceIds":[]}).to_string()
}
/// Inspect actual RDF topology, points and source-associated designer values.
#[wasm_bindgen]
pub fn inspect_guideline36(dataset: &str) -> String {
    match crate::graph_api::prepare(dataset)
        .map_err(|d| d.message)
        .and_then(|(graph, _)| s223_g36::recognize_graph(&graph))
    {
        Ok(inspection) => serde_json::to_string(&inspection).expect("inspection serializes"),
        Err(message) => failure(message),
    }
}
/// Materialize source-imported control as protected ordinary S223 Functions.
#[wasm_bindgen]
pub fn generate_guideline36(
    project_json: &str,
    owner_iri: &str,
    designer_values_json: &str,
) -> String {
    let document = match pid_model::parse(project_json) {
        Ok(v) => v,
        Err(e) => return failure(e),
    };
    let values: BTreeMap<String, f64> = if designer_values_json.trim().is_empty() {
        BTreeMap::new()
    } else {
        match serde_json::from_str(designer_values_json) {
            Ok(v) => v,
            Err(e) => return failure(format!("InvalidDesignerValues: {e}")),
        }
    };
    serde_json::to_string(&s223_g36::generate_owner_project(
        &document, owner_iri, &values,
    ))
    .expect("generation serializes")
}
/// Preserve actual generated blocks as editable authored control and stop regeneration.
#[wasm_bindgen]
pub fn detach_guideline36(project_json: &str, owner_iri: &str) -> String {
    let document = match pid_model::parse(project_json) {
        Ok(v) => v,
        Err(e) => return failure(e),
    };
    serde_json::to_string(&s223_g36::detach_owner_project(&document, owner_iri))
        .expect("generation serializes")
}

/// Evaluate source-scoped AHU fault conditions alongside, independently from, NIST APAR.
#[wasm_bindgen]
pub fn guideline36_from_graph(dataset: &str, series_json: &str, parameters_json: &str) -> String {
    let fail = |diagnostics: Vec<Diagnostic>| {
        serde_json::json!({"instances":[],"results":[],"diagnostics":diagnostics}).to_string()
    };
    let (graph, _) = match crate::graph_api::prepare(dataset) {
        Ok(value) => value,
        Err(error) => return fail(vec![error]),
    };
    let series: Vec<s223_fdd::PointSeries> = match serde_json::from_str(series_json) {
        Ok(value) => value,
        Err(error) => {
            return fail(vec![Diagnostic {
                layer: None,
                code: "InvalidGuideline36Series".into(),
                severity: Severity::Error,
                message: error.to_string(),
                targets: vec![],
            }])
        }
    };
    let parameters: s223_fdd::guideline36::Parameters = if parameters_json.trim().is_empty() {
        Default::default()
    } else {
        match serde_json::from_str(parameters_json) {
            Ok(value) => value,
            Err(error) => {
                return fail(vec![Diagnostic {
                    layer: None,
                    code: "InvalidGuideline36Context".into(),
                    severity: Severity::Error,
                    message: error.to_string(),
                    targets: vec![],
                }])
            }
        }
    };
    let instances = match s223_fdd::guideline36::generate(&graph) {
        Ok(value) => value,
        Err(errors) => return fail(errors),
    };
    serde_json::to_string(&s223_fdd::guideline36::evaluate(
        &instances,
        &series,
        &parameters,
    ))
    .expect("G36 analytics serializes")
}

/// Render one exact imported source composite or elementary interface as a native read-only canvas.
#[wasm_bindgen]
pub fn guideline36_source_diagram(
    sequence_id: &str,
    class_iri: &str,
    project_json: Option<String>,
    owner_iri: Option<String>,
    source_path: Option<String>,
) -> String {
    let canvas = match (project_json, owner_iri) {
        (Some(project), Some(owner)) => match pid_model::parse(&project) {
            Ok(document) => s223_g36::source_instance_canvas_at_path(
                &document,
                &owner,
                sequence_id,
                class_iri,
                source_path.as_deref(),
            ),
            Err(message) => {
                return serde_json::to_string(&s223_g36::G36SourceCanvas {
                    cxf_json: None,
                    scope_path: vec![],
                    bindings: vec![],
                    function_ids: BTreeMap::new(),
                    mode: "unavailable".into(),
                    instance_path: None,
                    parameters: BTreeMap::new(),
                    designer_values: vec![],
                    diagnostics: vec![Diagnostic {
                        layer: None,
                        code: "Guideline36SourceDiagram".into(),
                        severity: Severity::Error,
                        message,
                        targets: vec![owner],
                    }],
                })
                .expect("source error serializes")
            }
        },
        _ => s223_g36::source_canvas(sequence_id, class_iri),
    };
    serde_json::to_string(&canvas).expect("source canvas serializes")
}
