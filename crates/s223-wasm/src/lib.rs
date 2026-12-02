//! JSON-string browser boundary around the semantic model crates.
#![deny(missing_docs)]
use wasm_bindgen::prelude::*;
mod generated_api;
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
            serde_json::to_string(&pid_model::validate(&document)).expect("diagnostics serialize")
        }
        Err(message) => serde_json::json!([error(message)]).to_string(),
    }
}

/// Compile a structurally valid project into RDF without asserting SHACL conformance.
#[wasm_bindgen]
pub fn compile_project(json: &str) -> String {
    match pid_model::parse(json) {
        Err(message) => serde_json::json!({"diagnostics":[error(message)],"turtle":null,"semanticConformance":"unproven"}).to_string(),
        Ok(document) => match pid_model::compile(&document) {
            Err(diagnostics) => serde_json::json!({"diagnostics":diagnostics,"turtle":null,"semanticConformance":"unproven"}).to_string(),
            Ok(graph) => match graph.to_turtle() {
                Ok(turtle) => serde_json::json!({"diagnostics":pid_model::validate(&document),"turtle":turtle,"semanticConformance":"unproven"}).to_string(),
                Err(message) => serde_json::json!({"diagnostics":[error(message.to_string())],"turtle":null,"semanticConformance":"unproven"}).to_string(),
            }
        }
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
    serde_json::to_string(&pid_model::import_turtle(input)).expect("import result serializes")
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
    serde_json::json!({"schema":"pid-project-v1","validation":"project-structural","semanticConformance":"unproven","shaclSupported":coverage.supported,"shaclUnsupported":coverage.unsupported,"generators":["brick","graphics","fdd","cdl","modelica"],"simulation":true,"simulationScope":"two-stream-ahu-with-lumped-air-water-and-prescribed-zone-boundary"}).to_string()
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
    fn reference_compiles_and_invalid_endpoints_never_return_partial_graph() {
        let input = include_str!("../../../examples/single-duct-vav.json");
        let result: serde_json::Value =
            serde_json::from_str(&super::compile_project(input)).unwrap();
        assert!(result["turtle"].as_str().is_some(), "{result}");
        assert_eq!(result["semanticConformance"], "unproven");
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
