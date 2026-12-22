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
fn generate(dataset: &str, hints_json: &str, layer: &str) -> Result<GeneratedArtifacts, String> {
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
        }
    });
    let new: BTreeSet<_> = requested.difference(&current.evaluated).cloned().collect();
    if !new.is_empty() {
        let brick = new.contains("brick");
        let scene = new.contains("hmi");
        let fdd = new.contains("analytics");
        if brick || scene || fdd {
            let parts =
                crate::static_layers::generate_selected(&graph, hints.as_ref(), brick, scene, fdd);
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
            current.output.cdl =
                crate::optional_controls::generate(&graph, &mut current.output.diagnostics);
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
    let output = current.output.clone();
    CURRENT.with(|cache| *cache.borrow_mut() = Some(current));
    Ok(output)
}
/// Generate the requested consumer and its native dependencies. Other manifests
/// remain pending, and subsequent requests accumulate only for this exact dataset/hints.
#[wasm_bindgen]
pub fn generate_workspace_layer(dataset: &str, layer: &str, hints_json: &str) -> String {
    match generate(dataset, hints_json, layer) {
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
    let retained = CURRENT.with(|cache| cache.borrow().clone());
    let summary = generate(dataset, "", "all");
    CURRENT.with(|cache| *cache.borrow_mut() = retained);
    match summary {
        Ok(mut output) => {
            use std::hash::{Hash, Hasher};
            let fingerprint = |value: serde_json::Value| {
                let mut hash = std::collections::hash_map::DefaultHasher::new();
                value.to_string().hash(&mut hash);
                format!("{:016x}", hash.finish())
            };
            let projection = crate::graph_api::prepare(dataset)
                .ok()
                .and_then(|(graph, _)| pid_model::project_graph(&graph, None).ok());
            let fingerprints = serde_json::json!({
                "hmi": fingerprint(serde_json::json!(output.scene)),
                "brick": fingerprint(serde_json::json!(output.brick)),
                "analytics": fingerprint(serde_json::json!(output.fdd)),
                "simulation": fingerprint(serde_json::json!(projection.map(|p|p.document))),
                "control": fingerprint(serde_json::json!(output.cdl)),
            });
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
    match generate(dataset, "", "all") {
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
