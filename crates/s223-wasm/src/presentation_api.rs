//! Readable graph presentation and native physical-input choices.
use wasm_bindgen::prelude::*;
/// Format RDF for reading, preserving exact terms and named graphs.
#[wasm_bindgen]
pub fn format_rdf(input: &str, format: &str) -> Result<String, String> {
    let graph = s223_rdf::Graph::new().map_err(|e| e.to_string())?;
    let text = match format {
        "turtle" => {
            graph.load_turtle(input).map_err(|e| e.to_string())?;
            graph.to_prefixed_turtle()
        }
        "trig" => {
            graph.load_trig(input).map_err(|e| e.to_string())?;
            graph.to_prefixed_trig()
        }
        _ => return Err("Choose turtle or trig presentation format.".into()),
    }
    .map_err(|e| e.to_string())?;
    serde_json::to_string(&text).map_err(|e| e.to_string())
}
/// List actual model targets eligible for physical fault/operating inputs.
#[wasm_bindgen]
pub fn simulation_inputs(document: &str) -> Result<String, String> {
    let document = pid_model::parse(document)?;
    let output = s223_plant_sim::simulation_inputs(&document)
        .map_err(|d| serde_json::to_string(&d).unwrap())?;
    serde_json::to_string(&output).map_err(|e| e.to_string())
}
