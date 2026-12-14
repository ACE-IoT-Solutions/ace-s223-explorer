//! Staged native projection deltas and joined RDF-resource lineage.
use crate::layer_lineage::joined;
use crate::layer_manifest::manifests;
use crate::{GeneratedArtifacts, GenerationStage, LayerDelta, LayerManifest};
use s223_rdf::Graph;
use std::collections::BTreeSet;
/// Attach full manifests and real model-only/context deltas without rerunning semantic inference.
pub(crate) fn current(graph: &Graph, mut output: GeneratedArtifacts) -> GeneratedArtifacts {
    let (layers, consumers) = crate::layer_manifest::build(graph, &output);
    output.layers = layers;
    output.lineage = joined(&output.layers, &output, &consumers);
    output
}
pub(crate) fn complete(graph: &Graph, output: GeneratedArtifacts) -> GeneratedArtifacts {
    finish(graph, current(graph, output))
}
pub(crate) fn finish(graph: &Graph, mut output: GeneratedArtifacts) -> GeneratedArtifacts {
    let pure = crate::prepared_model::pure(graph).ok();
    let mut baseline_artifacts = std::collections::BTreeMap::new();
    let baseline = pure
        .map(|pure| {
            let generated = crate::static_layers::generate(&pure, None);
            let baseline = GeneratedArtifacts {
                diagnostics: generated.diagnostics,
                semantic: None,
                semantic_conformance: output.semantic_conformance.clone(),
                brick: generated.brick,
                scene: generated.scene,
                svg: generated.svg,
                fdd: generated.fdd,
                cdl: None,
                layers: vec![],
                lineage: vec![],
                stages: vec![],
            };
            baseline_artifacts = stage_artifacts(&baseline, &pure);
            let mut layers = manifests(&pure, &baseline);
            // Declared run defaults are context, even if the manifest builder can
            // enumerate them before an actual execution. They are never model facts.
            for layer in &mut layers {
                layer.added_context.clear();
            }
            layers
        })
        .unwrap_or_default();
    let deltas = |current: &[LayerManifest], previous: &[LayerManifest]| -> Vec<LayerDelta> {
        current
            .iter()
            .map(|layer| {
                let prior: BTreeSet<_> = previous
                    .iter()
                    .find(|p| p.id == layer.id)
                    .map(|p| p.consumed.iter().map(|r| r.iri.clone()).collect())
                    .unwrap_or_default();
                let now: BTreeSet<_> = layer.consumed.iter().map(|r| r.iri.clone()).collect();
                LayerDelta {
                    layer: layer.id.clone(),
                    coverage: layer.coverage.clone(),
                    added: now.difference(&prior).cloned().collect(),
                    removed: prior.difference(&now).cloned().collect(),
                }
            })
            .collect()
    };
    let mut progressive = baseline;
    let mut stages = vec![GenerationStage {
        id: "s223".into(),
        label: "Shared S223 model".into(),
        added_context: vec![],
        artifacts: baseline_artifacts,
        layers: deltas(&progressive, &[]),
    }];
    for (id, label) in [
        ("brick", "Brick presentation settings"),
        ("analytics", "Analytics evaluation settings"),
        ("simulation", "Simulation inputs and assumptions"),
        ("control", "Control implementation and design settings"),
        (
            "guideline36",
            "Guideline 36 implementation and design settings",
        ),
        ("hmi", "Model-derived HMI presentation"),
        ("rdf", "Include implementation and presentation RDF"),
    ] {
        let Some(full) = output.layers.iter().find(|layer| layer.id == id) else {
            continue;
        };
        let previous = progressive.clone();
        let changed = previous
            .iter()
            .find(|layer| layer.id == id)
            .is_none_or(|old| serde_json::to_value(old).ok() != serde_json::to_value(full).ok());
        if full.added_context.is_empty() && !changed {
            continue;
        }
        if let Some(current) = progressive.iter_mut().find(|layer| layer.id == id) {
            *current = full.clone();
        } else {
            progressive.push(full.clone());
        }
        stages.push(GenerationStage {
            id: format!("context-{id}"),
            label: label.into(),
            added_context: full.added_context.clone(),
            artifacts: stage_artifact(&output, graph, id)
                .map(|value| std::collections::BTreeMap::from([(id.into(), value)]))
                .unwrap_or_default(),
            layers: deltas(&progressive, &previous),
        });
    }
    output.stages = stages;
    output
}

fn stage_artifact(
    output: &GeneratedArtifacts,
    graph: &Graph,
    layer: &str,
) -> Option<serde_json::Value> {
    let value = match layer {
        "hmi" => serde_json::json!({"scene":output.scene,"svg":output.svg}),
        "brick" => serde_json::to_value(&output.brick).unwrap(),
        "analytics" => serde_json::to_value(&output.fdd).unwrap(),
        "control" => serde_json::to_value(&output.cdl).unwrap(),
        "rdf" => serde_json::json!({"dataset":graph.to_trig().ok()}),
        "simulation" | "guideline36" => {
            serde_json::to_value(output.layers.iter().find(|manifest| manifest.id == layer))
                .unwrap()
        }
        _ => return None,
    };
    (!value.is_null()).then_some(value)
}
fn stage_artifacts(
    output: &GeneratedArtifacts,
    graph: &Graph,
) -> std::collections::BTreeMap<String, serde_json::Value> {
    ["hmi", "brick", "analytics", "control", "rdf"]
        .into_iter()
        .filter_map(|layer| stage_artifact(output, graph, layer).map(|value| (layer.into(), value)))
        .collect()
}
