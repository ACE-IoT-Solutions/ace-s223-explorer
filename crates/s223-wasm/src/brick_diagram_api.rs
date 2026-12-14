//! JSON browser boundary for native collapsed and expanded Brick diagrams.
use pid_model::{Diagnostic, Severity};
use wasm_bindgen::prelude::*;

/// Build a Brick diagram from an exported artifact and exact expanded resource IDs.
#[wasm_bindgen]
pub fn brick_diagram(artifact_json: &str, expanded_source_ids_json: &str) -> String {
    let artifact = serde_json::from_str::<brick_view::BrickArtifact>(artifact_json);
    let expanded = serde_json::from_str::<Vec<String>>(expanded_source_ids_json);
    match (artifact, expanded) {
        (Ok(artifact), Ok(expanded)) => {
            let diagram = brick_view::diagram(&artifact, &expanded);
            serde_json::to_string(&diagram).expect("Brick diagram serializes")
        }
        (artifact, expanded) => serde_json::to_string(&serde_json::json!({
            "nodes":[], "frames":[], "feeds":[], "selectionProvenance":[],
            "width":0.0, "height":0.0,
            "diagnostics":[Diagnostic {
                layer: None,
                code:"InvalidBrickDiagramInput".into(), severity:Severity::Error,
                message:format!("artifact: {:?}; expanded source IDs: {:?}", artifact.err(), expanded.err()),
                targets:vec![]
            }]
        })).expect("invalid Brick diagram response serializes"),
    }
}
