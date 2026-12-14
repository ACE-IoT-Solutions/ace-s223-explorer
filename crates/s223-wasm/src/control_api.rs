use pid_model::{Diagnostic, Severity};
use serde::Serialize;
use ts_rs::TS;
use wasm_bindgen::prelude::*;
/// Typed standalone controller execution and its independently reported S223 semantic result.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ControlSimulationEnvelope {
    /// Result of executing the exported/read CXF graph; no physical plant is implied.
    pub result: Option<s223_cdl::ControlRunResult>,
    /// Semantic, request, type, shape and execution diagnostics.
    pub diagnostics: Vec<Diagnostic>,
    /// Complete official S223 validation/inference report, when available.
    pub semantic: Option<s223_shacl::SemanticReport>,
    /// Reported conformance status.
    pub semantic_conformance: String,
}
fn empty(code: &str, message: String) -> ControlSimulationEnvelope {
    ControlSimulationEnvelope {
        result: None,
        diagnostics: vec![Diagnostic {
            layer: None,
            code: code.into(),
            severity: Severity::Error,
            message,
            targets: vec![],
        }],
        semantic: None,
        semantic_conformance: "incomplete".into(),
    }
}
fn run(input: &str, request: &str) -> ControlSimulationEnvelope {
    let request = match serde_json::from_str::<s223_cdl::ControlRunRequest>(request) {
        Ok(value) => value,
        Err(error) => return empty("InvalidControlRunRequest", error.to_string()),
    };
    let (graph, report) = match crate::graph_api::prepare(input) {
        Ok(value) => value,
        Err(error) => {
            return ControlSimulationEnvelope {
                result: None,
                diagnostics: vec![error],
                semantic: None,
                semantic_conformance: "incomplete".into(),
            }
        }
    };
    let mut diagnostics = report
        .issues
        .iter()
        .map(|issue| Diagnostic {
            layer: None,
            code: issue.code.clone(),
            severity: if issue.severity.ends_with("#Violation") {
                Severity::Error
            } else if issue.severity.ends_with("#Info") {
                Severity::Info
            } else {
                Severity::Warning
            },
            message: issue.message.clone(),
            targets: vec![issue.focus.clone()],
        })
        .collect::<Vec<_>>();
    let result = if crate::semantic_report_usable(&report) {
        match s223_cdl::run_controls_graph(&graph, &request) {
            Ok(result) => Some(result),
            Err(mut errors) => {
                diagnostics.append(&mut errors);
                None
            }
        }
    } else {
        None
    };
    let status = if !report.complete || !report.applicable {
        "incomplete"
    } else if report.conforms {
        "conforms"
    } else {
        "violates"
    };
    ControlSimulationEnvelope {
        result,
        diagnostics,
        semantic: Some(report),
        semantic_conformance: status.into(),
    }
}
/// Execute the typed controller graph from Turtle/TriG using explicit per-step input frames.
#[wasm_bindgen]
pub fn simulate_controls_from_graph(input: &str, request_json: &str) -> String {
    serde_json::to_string(&run(input, request_json)).expect("Control simulation serializes")
}
/// Compile an authored project and execute the same exported/read CXF controller graph.
#[wasm_bindgen]
pub fn simulate_controls_project(project_json: &str, request_json: &str) -> String {
    let output = match pid_model::parse(project_json) {
        Err(error) => empty("InvalidProject", error),
        Ok(project) => match pid_model::compile(&project) {
            Err(diagnostics) => ControlSimulationEnvelope {
                result: None,
                diagnostics,
                semantic: None,
                semantic_conformance: "incomplete".into(),
            },
            Ok(graph) => match graph.to_trig() {
                Ok(input) => run(&input, request_json),
                Err(error) => empty("RdfSerialization", error.to_string()),
            },
        },
    };
    serde_json::to_string(&output).expect("Control simulation serializes")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_requests_and_projects_return_diagnostics_without_panics() {
        let bad: serde_json::Value =
            serde_json::from_str(&simulate_controls_project("{}", "{}")).unwrap();
        assert!(bad["result"].is_null());
        assert_eq!(bad["diagnostics"][0]["code"], "InvalidProject");
        let bad: serde_json::Value =
            serde_json::from_str(&simulate_controls_from_graph("", "{}")).unwrap();
        assert!(bad["result"].is_null());
        assert_eq!(bad["diagnostics"][0]["code"], "InvalidControlRunRequest");
    }
    #[test]
    fn project_wrapper_runs_the_same_typed_controller_graph_after_official_validation() {
        let input = include_str!("../../../examples/single-duct-vav.json");
        let request = serde_json::json!({"timestepSeconds":1,"steps":1,"inputs":{"supply-temp-setpoint":[{"type":"real","value":21.}],"supply-temp":[{"type":"real","value":25.}]}});
        let output: serde_json::Value =
            serde_json::from_str(&simulate_controls_project(input, &request.to_string())).unwrap();
        assert_eq!(output["semanticConformance"], "conforms", "{output}");
        assert_eq!(
            output["result"]["samples"][0]["values"]
                ["urn:pid:reference-vav:entity:cooling-valve-command"]["type"],
            "real",
            "{output}"
        );
    }
}
