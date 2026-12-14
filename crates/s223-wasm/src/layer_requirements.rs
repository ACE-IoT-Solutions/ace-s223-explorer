//! Coverage counts distinct model prerequisites rather than emitted implementation objects.
use crate::{LayerManifest, LayerResource};
use s223_rdf::{Graph, RdfTerm};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn require(layer: &mut LayerManifest, iri: &str, label: String, role: &str) {
    if !layer.coverage.required.iter().any(|r| r.iri == iri) {
        layer.coverage.required.push(LayerResource {
            iri: iri.into(),
            label,
            role: role.into(),
        });
    }
}
pub(super) fn root(graph: &Graph) -> String {
    let mut subjects = BTreeSet::new();
    for q in graph
        .store()
        .iter()
        .filter_map(Result::ok)
        .filter(|q| q.graph_name.is_default_graph())
    {
        let subject = q.subject.to_string().trim_matches(['<', '>']).to_owned();
        if q.predicate.as_str() == format!("{}projectRoot", pid_model::APP_NS)
            && matches!(q.object, RdfTerm::Literal(ref value) if value.value() == "true")
        {
            return subject;
        }
        subjects.insert(subject);
    }
    // Empty graphs have no model target. The missing list is empty there; UI needs
    // are expressed by diagnostics without inventing a resource identity.
    subjects.into_iter().next().unwrap_or_default()
}
pub(super) fn finish(graph: &Graph, layer: &mut LayerManifest) {
    let subjects: BTreeSet<_> = graph
        .store()
        .iter()
        .filter_map(Result::ok)
        .map(|q| q.subject.to_string().trim_matches(['<', '>']).to_owned())
        .collect();
    let root = root(graph);
    for diagnostic in &mut layer.diagnostics {
        diagnostic.targets = diagnostic
            .targets
            .iter()
            .filter(|target| subjects.contains(*target))
            .cloned()
            .collect();
        if diagnostic.targets.is_empty() && !root.is_empty() {
            diagnostic.targets.push(root.clone());
        }
    }
    for missing in &mut layer.coverage.missing {
        if !subjects.contains(&missing.iri) {
            missing.iri = root.clone();
        }
    }
    layer.coverage.missing.retain(|entry| !entry.iri.is_empty());
    layer
        .coverage
        .missing
        .sort_by(|a, b| (&a.iri, &a.reason).cmp(&(&b.iri, &b.reason)));
    layer
        .coverage
        .missing
        .dedup_by(|a, b| a.iri == b.iri && a.reason == b.reason);
    if layer.coverage.required.is_empty()
        && !matches!(layer.id.as_str(), "control" | "guideline36" | "simulation")
    {
        layer.coverage.required = layer.consumed.clone();
    }
    for entry in layer.coverage.missing.clone() {
        require(
            layer,
            &entry.iri,
            crate::layer_resources::label(graph, &entry.iri),
            "unavailable prerequisite",
        );
    }
    let mut required = BTreeMap::new();
    for entry in std::mem::take(&mut layer.coverage.required) {
        if subjects.contains(&entry.iri) {
            required.entry(entry.iri.clone()).or_insert(entry);
        }
    }
    layer.coverage.required = required.into_values().collect();
    let unavailable: BTreeSet<_> = layer
        .coverage
        .missing
        .iter()
        .map(|m| m.iri.as_str())
        .collect();
    layer.coverage.total = layer.coverage.required.len();
    layer.coverage.supported = layer
        .coverage
        .required
        .iter()
        .filter(|r| !unavailable.contains(r.iri.as_str()))
        .count();
}
