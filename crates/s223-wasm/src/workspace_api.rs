//! Demand-driven native projections; every incomplete consumer remains explicit.
use crate::{GeneratedArtifacts, GenerationStagesResult};
use std::{cell::RefCell, collections::BTreeSet};
use wasm_bindgen::prelude::*;
const ALL: &[&str] = &[
    "hmi",
    "brick",
    "analytics",
    "simulation",
    "control",
    "guideline36",
    "rdf",
];
#[derive(Clone)]
struct Current {
    dataset: String,
    hints: String,
    output: GeneratedArtifacts,
    evaluated: BTreeSet<String>,
    consumers: Vec<(String, crate::LayerUse)>,
    fingerprints: std::collections::BTreeMap<String, String>,
}
thread_local! {
    static CURRENT:RefCell<Option<Current>>=const{RefCell::new(None)};
}
fn error(code: &str, message: impl Into<String>) -> String {
    serde_json::to_string(&crate::graph_api::empty(vec![pid_model::Diagnostic {
        layer: None,
        code: code.into(),
        severity: pid_model::Severity::Error,
        message: message.into(),
        targets: vec![],
    }]))
    .unwrap()
}
fn dependencies(layer: &str) -> Option<BTreeSet<String>> {
    let ids: &[&str] = match layer {
        "all" => ALL,
        // HMI fault status and Simulation fault experiments need the real FDD bindings.
        "hmi" => &["hmi", "analytics", "rdf"],
        "simulation" => &["simulation", "analytics", "rdf"],
        "control" => &["control", "guideline36", "rdf"],
        "brick" => &["brick", "rdf"],
        "analytics" => &["analytics", "rdf"],
        "rdf" => &["rdf"],
        _ => return None,
    };
    Some(ids.iter().map(|id| (*id).into()).collect())
}
fn generate(
    dataset: &str,
    hints_json: &str,
    layer: &str,
    summary: bool,
) -> Result<GeneratedArtifacts, String> {
    let requested = dependencies(layer)
        .ok_or_else(|| error("UnknownLayer", format!("Unknown workspace layer: {layer}")))?;
    let hints = if hints_json.trim().is_empty() {
        None
    } else {
        Some(pid_model::parse(hints_json).map_err(|e| error("InvalidLayoutHints", e))?)
    };
    let (graph, semantic) = crate::graph_api::prepare(dataset)
        .map_err(|e| serde_json::to_string(&crate::graph_api::empty(vec![e])).unwrap())?;
    let cached = CURRENT.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache
            .as_ref()
            .is_some_and(|v| v.dataset == dataset && v.hints == hints_json)
        {
            cache.take()
        } else {
            None
        }
    });
    let mut current = cached.unwrap_or_else(|| {
        let mut output = crate::graph_api::empty(vec![]);
        output.semantic_conformance = crate::generated_api::conformance_label(&semantic).into();
        output.semantic = Some(semantic.clone());
        output.diagnostics = semantic
            .issues
            .iter()
            .map(|i| pid_model::Diagnostic {
                layer: None,
                code: i.code.clone(),
                severity: match i.severity.rsplit('#').next() {
                    Some("Warning") => pid_model::Severity::Warning,
                    Some("Info") => pid_model::Severity::Info,
                    _ => pid_model::Severity::Error,
                },
                message: i.message.clone(),
                targets: vec![i.focus.clone()],
            })
            .collect();
        Current {
            dataset: dataset.into(),
            hints: hints_json.into(),
            output,
            evaluated: BTreeSet::new(),
            consumers: vec![],
            fingerprints: Default::default(),
        }
    });
    let new: BTreeSet<_> = requested.difference(&current.evaluated).cloned().collect();
    if !new.is_empty() {
        let brick = new.contains("brick");
        let scene = new.contains("hmi");
        let fdd = new.contains("analytics");
        if brick || scene || fdd {
            let parts = crate::static_layers::selected_mode(
                &graph,
                hints.as_ref(),
                brick,
                scene,
                fdd,
                !summary,
            );
            current.output.diagnostics.extend(parts.diagnostics);
            if brick {
                current.output.brick = parts.brick;
            }
            if scene {
                current.output.scene = parts.scene;
                current.output.svg = parts.svg;
            }
            if fdd {
                current.output.fdd = parts.fdd;
            }
        }
        if new.contains("control") {
            let (artifact, stamp) = crate::optional_controls::generate_mode(
                &graph,
                &mut current.output.diagnostics,
                !summary,
            );
            current.output.cdl = artifact;
            current
                .fingerprints
                .insert("control".into(), stamp.unwrap_or_default());
        }
        let (layers, consumers) =
            crate::layer_manifest::build_selected(&graph, &current.output, &new);
        current.output.layers = layers
            .into_iter()
            .map(|layer| {
                if !layer.pending {
                    layer
                } else {
                    current
                        .output
                        .layers
                        .iter()
                        .find(|old| old.id == layer.id && !old.pending)
                        .cloned()
                        .unwrap_or(layer)
                }
            })
            .collect();
        let mut layers = std::mem::take(&mut current.output.layers);
        crate::layer_manifest::finish_evaluated(&graph, &current.output, &mut layers);
        current.output.layers = layers;
        current.consumers.extend(consumers);
        current.evaluated.extend(new);
        current.output.lineage = crate::layer_lineage::joined(
            &current.output.layers,
            &current.output,
            &current.consumers,
        );
    }
    if summary {
        use crate::stream_fingerprint::fingerprint;
        current
            .fingerprints
            .insert("hmi".into(), fingerprint(&current.output.scene));
        current
            .fingerprints
            .insert("brick".into(), fingerprint(&current.output.brick));
        current
            .fingerprints
            .insert("analytics".into(), fingerprint(&current.output.fdd));
        if let Ok(projection) = pid_model::project_graph(&graph, None) {
            current
                .fingerprints
                .insert("simulation".into(), fingerprint(&projection.document));
        }
    }
    let output = current.output.clone();
    CURRENT.with(|cache| *cache.borrow_mut() = Some(current));
    Ok(output)
}
/// Generate the requested consumer and its native dependencies. Other manifests
/// remain pending, and subsequent requests accumulate only for this exact dataset/hints.
#[wasm_bindgen]
pub fn generate_workspace_layer(dataset: &str, layer: &str, hints_json: &str) -> String {
    match generate(dataset, hints_json, layer, false) {
        Ok(output) => serde_json::to_string(&output).unwrap(),
        Err(output) => output,
    }
}
/// Complete every consumer, preserving the existing full-workspace export contract.
#[wasm_bindgen]
pub fn generate_workspace_layers(dataset: &str, hints_json: &str) -> String {
    generate_workspace_layer(dataset, "all", hints_json)
}
/// Return complete consumer manifests and lineage without transporting diagrams or code.
/// Callers defer this background work until editing is idle. Native projections are
/// reused through their existing caches; detailed views remain demand-driven.
/// This operation never runs a simulation or marks an unopened view as requested.
#[wasm_bindgen]
pub fn workspace_manifests(dataset: &str) -> String {
    let retained = CURRENT.with(|cache| cache.borrow_mut().take());
    let summary = generate(dataset, "", "all", true);
    let fingerprints = CURRENT.with(|cache| {
        cache
            .borrow()
            .as_ref()
            .map(|value| value.fingerprints.clone())
            .unwrap_or_default()
    });
    CURRENT.with(|cache| *cache.borrow_mut() = retained);
    match summary {
        Ok(mut output) => {
            for layer in &mut output.layers {
                layer.implementation.clear();
            }
            serde_json::json!({"layers":output.layers,"lineage":output.lineage,"diagnostics":output.diagnostics,"fingerprints":fingerprints}).to_string()
        }
        Err(output) => output,
    }
}
/// Full baseline comparisons are an explicit request, even after partial generation.
#[wasm_bindgen]
pub fn generate_workspace_stages(dataset: &str) -> String {
    let (graph, _) = match crate::graph_api::prepare(dataset) {
        Ok(value) => value,
        Err(error) => {
            return serde_json::to_string(&GenerationStagesResult {
                stages: vec![],
                diagnostics: vec![error],
            })
            .unwrap()
        }
    };
    match generate(dataset, "", "all", false) {
        Ok(output) => {
            let output = crate::layer_stages::finish(&graph, output);
            serde_json::to_string(&GenerationStagesResult {
                stages: output.stages,
                diagnostics: output.diagnostics,
            })
            .unwrap()
        }
        Err(output) => {
            let result: serde_json::Value = serde_json::from_str(&output).unwrap();
            serde_json::json!({"stages":[],"diagnostics":result["diagnostics"]}).to_string()
        }
    }
}
