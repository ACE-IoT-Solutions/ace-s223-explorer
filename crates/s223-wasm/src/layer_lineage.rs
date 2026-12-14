//! Join actual artifact bindings to their consumers, preserving original RDF identities.
use crate::{GeneratedArtifacts, LayerManifest, LayerUse, LineageEntry};
use std::collections::{BTreeMap, BTreeSet};
fn local(iri: &str) -> String {
    iri.rsplit(['#', '/', ':'])
        .next()
        .unwrap_or(iri)
        .replace('-', " ")
}
fn name(entries: &BTreeMap<String, LineageEntry>, iri: &str) -> String {
    entries
        .get(iri)
        .map(|e| e.label.clone())
        .unwrap_or_else(|| local(iri))
}
fn binding(
    entries: &mut BTreeMap<String, LineageEntry>,
    detailed: &mut BTreeSet<(String, String)>,
    iri: &str,
    layer: &str,
    role: String,
    target: &str,
) {
    if iri.is_empty() {
        return;
    }
    let entry = entries.entry(iri.into()).or_insert_with(|| LineageEntry {
        iri: iri.into(),
        label: local(iri),
        uses: vec![],
    });
    if detailed.insert((iri.into(), layer.into())) {
        entry.uses.retain(|u| u.layer != layer);
    }
    if !entry
        .uses
        .iter()
        .any(|u| u.layer == layer && u.role == role && u.target == target)
    {
        entry.uses.push(LayerUse {
            layer: layer.into(),
            role,
            target: target.into(),
        });
    }
}
pub(super) fn joined(
    layers: &[LayerManifest],
    artifacts: &GeneratedArtifacts,
    consumers: &[(String, LayerUse)],
) -> Vec<LineageEntry> {
    let mut entries = BTreeMap::<String, LineageEntry>::new();
    for layer in layers {
        for resource in layer.consumed.iter().chain(&layer.implementation) {
            entries
                .entry(resource.iri.clone())
                .or_insert_with(|| LineageEntry {
                    iri: resource.iri.clone(),
                    label: resource.label.clone(),
                    uses: vec![],
                })
                .uses
                .push(LayerUse {
                    layer: layer.id.clone(),
                    role: resource.role.clone(),
                    target: resource.iri.clone(),
                });
        }
    }
    let mut detailed = BTreeSet::new();
    for (iri, consumer) in consumers {
        binding(
            &mut entries,
            &mut detailed,
            iri,
            &consumer.layer,
            consumer.role.clone(),
            &consumer.target,
        );
    }
    if let Some(scene) = &artifacts.scene {
        for point in &scene.bindings {
            let role = format!("Readout on {}", name(&entries, &point.symbol_id));
            binding(
                &mut entries,
                &mut detailed,
                &point.property_id,
                "hmi",
                role,
                &point.symbol_id,
            );
        }
    }
    if let Some(control) = &artifacts.cdl {
        for point in &control.bindings {
            let direction = match point.direction.as_str() {
                "input" => "Input",
                "output" => "Output",
                "internal-input" => "Internal input",
                "internal-output" => "Internal output",
                other => other,
            };
            let role = format!("{direction} · {}", point.port_name);
            binding(
                &mut entries,
                &mut detailed,
                &point.property_id,
                "control",
                role,
                &point.function_id,
            );
        }
    }
    if let Some(fdd) = &artifacts.fdd {
        for instance in &fdd.apar_instances {
            for (parameter, property) in &instance.parameter_bindings {
                let role = format!(
                    "APAR source-produced {parameter:?} at {}",
                    name(&entries, &instance.handler_id)
                );
                binding(
                    &mut entries,
                    &mut detailed,
                    property,
                    "analytics",
                    role,
                    &instance.handler_id,
                );
            }
            for (signal, property) in &instance.bindings {
                let role = format!(
                    "APAR {signal:?} at {}",
                    name(&entries, &instance.handler_id)
                );
                binding(
                    &mut entries,
                    &mut detailed,
                    property,
                    "analytics",
                    role,
                    &instance.handler_id,
                );
            }
        }
        for instance in &fdd.guideline36_instances {
            for (signal, property) in &instance.bindings {
                let role = format!(
                    "Guideline36 {signal} at {}",
                    name(&entries, &instance.handler_id)
                );
                binding(
                    &mut entries,
                    &mut detailed,
                    property,
                    "analytics",
                    role,
                    &instance.handler_id,
                );
            }
        }
    }
    if let Some(brick) = &artifacts.brick {
        for point in &brick.points {
            for source in &point.source_ids {
                binding(
                    &mut entries,
                    &mut detailed,
                    source,
                    "brick",
                    format!("{} · {}", point.role, point.label),
                    &point.source_id,
                );
            }
        }
    }
    entries.into_values().collect()
}
