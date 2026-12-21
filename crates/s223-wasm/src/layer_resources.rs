//! Per-generation resource labels and identity sets, never cached across model edits.
use crate::{LayerManifest, LayerResource};
use s223_rdf::{Graph, RdfTerm};
use std::collections::{BTreeMap, BTreeSet};
const LABEL: &str = "http://www.w3.org/2000/01/rdf-schema#label";
#[cfg(test)]
pub(crate) fn label(graph: &Graph, iri: &str) -> String {
    graph
        .store()
        .iter()
        .filter_map(Result::ok)
        .find_map(|q| {
            (q.subject.to_string()
                == if iri.starts_with("_:") {
                    iri.to_owned()
                } else {
                    format!("<{iri}>")
                }
                && q.predicate.as_str() == LABEL)
                .then(|| match q.object {
                    RdfTerm::Literal(v) => Some(v.value().to_owned()),
                    _ => None,
                })
                .flatten()
        })
        .unwrap_or_else(|| {
            iri.rsplit(['#', '/', ':'])
                .next()
                .unwrap_or(iri)
                .replace('-', " ")
        })
}

pub(super) struct ReadIndex {
    labels: BTreeMap<String, String>,
    pub(super) subjects: BTreeSet<String>,
    pub(super) root: String,
    seen: BTreeMap<String, BTreeSet<String>>,
    observed: BTreeSet<String>,
}
impl ReadIndex {
    pub(super) fn name(&self, iri: &str) -> String {
        self.labels.get(iri).cloned().unwrap_or_else(|| {
            iri.rsplit(['#', '/', ':'])
                .next()
                .unwrap_or(iri)
                .replace('-', " ")
        })
    }
    pub(super) fn function_name(&mut self, iri: &str, id: &str, class: &str) {
        if self.labels.get(iri).is_some_and(|label| {
            label != iri
                && label != id
                && !label.starts_with("urn:")
                && !label.starts_with("http://")
                && !label.starts_with("https://")
        }) {
            return;
        }
        if let Some(implementation) = s223_model::control_implementation(class) {
            let title = &implementation.label;
            let title = if title == &implementation.class_iri {
                implementation
                    .modelica_class
                    .rsplit('.')
                    .next()
                    .unwrap_or(title)
            } else {
                title
            };
            self.labels.insert(iri.into(), title.into());
        }
    }
    pub(super) fn is_observed(&self, iri: &str) -> bool {
        self.observed.contains(iri)
    }
    pub(super) fn new(graph: &Graph) -> Self {
        let mut labels = BTreeMap::new();
        let mut subjects = BTreeSet::new();
        let mut default_subjects = BTreeSet::new();
        let mut root = None;
        for quad in graph.store().iter().filter_map(Result::ok) {
            let subject = quad.subject.to_string().trim_matches(['<', '>']).to_owned();
            subjects.insert(subject.clone());
            if quad.graph_name.is_default_graph() {
                default_subjects.insert(subject.clone());
                if root.is_none()
                    && quad.predicate.as_str() == format!("{}projectRoot", pid_model::APP_NS)
                    && matches!(&quad.object, RdfTerm::Literal(value) if value.value() == "true")
                {
                    root = Some(subject.clone());
                }
            }
            if quad.predicate.as_str() == LABEL {
                if let RdfTerm::Literal(value) = quad.object {
                    labels
                        .entry(subject)
                        .or_insert_with(|| value.value().to_owned());
                }
            }
        }
        Self {
            labels,
            subjects,
            root: root
                .or_else(|| default_subjects.into_iter().next())
                .unwrap_or_default(),
            seen: BTreeMap::new(),
            observed: observed_properties(graph),
        }
    }
}
pub(super) fn read(layer: &mut LayerManifest, index: &mut ReadIndex, iri: &str, role: &str) {
    if !iri.is_empty()
        && index
            .seen
            .entry(layer.id.clone())
            .or_default()
            .insert(iri.into())
    {
        layer.consumed.push(LayerResource {
            iri: iri.into(),
            label: index.labels.get(iri).cloned().unwrap_or_else(|| {
                iri.rsplit(['#', '/', ':'])
                    .next()
                    .unwrap_or(iri)
                    .replace('-', " ")
            }),
            role: role.into(),
        });
    }
}

// The observed physical Property and its sensor-owned reading aliases are all
// valid measurement inputs. Follow actual references once per manifest build.
fn observed_properties(graph: &Graph) -> BTreeSet<String> {
    let mut observed = BTreeSet::new();
    let mut references = Vec::new();
    for quad in graph
        .store()
        .iter()
        .filter_map(Result::ok)
        .filter(|q| q.graph_name.is_default_graph())
    {
        let object = match quad.object {
            RdfTerm::NamedNode(node) => node.as_str().to_owned(),
            RdfTerm::BlankNode(node) => node.to_string(),
            _ => continue,
        };
        if quad.predicate.as_str() == format!("{}observes", s223_rdf::S223_NS) {
            observed.insert(object);
        } else if quad.predicate.as_str() == format!("{}hasInternalReference", s223_rdf::S223_NS) {
            references.push((
                quad.subject.to_string().trim_matches(['<', '>']).to_owned(),
                object,
            ));
        }
    }
    loop {
        let before = observed.len();
        for (alias, source) in &references {
            if observed.contains(source) {
                observed.insert(alias.clone());
            }
        }
        if observed.len() == before {
            return observed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshot_names_and_resource_targets_match_the_original_scans() {
        let graph = Graph::new().unwrap();
        graph.load_trig(r#"
            @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .
            <urn:root> <urn:ace:s223-portal:projectRoot> true .
            <urn:a> rdfs:label "First"@en, "Deuxieme"@fr .
            _:point rdfs:label "Blank point" .
            <urn:metadata> { <urn:a> rdfs:label "Named graph" . <urn:only-named> rdfs:label "Metadata" . }
        "#).unwrap();
        let index = ReadIndex::new(&graph);
        for iri in index
            .subjects
            .iter()
            .chain(std::iter::once(&"urn:absent-name".to_owned()))
        {
            assert_eq!(index.name(iri), label(&graph, iri));
        }
        assert_eq!(index.root, crate::layer_requirements::root(&graph));
        graph
            .load_turtle("<urn:new> <http://www.w3.org/2000/01/rdf-schema#label> \"New label\" .")
            .unwrap();
        assert!(!index.subjects.contains("urn:new"));
        assert_eq!(ReadIndex::new(&graph).name("urn:new"), "New label");
        let named_only = Graph::new().unwrap();
        named_only
            .load_trig("<urn:g> { <urn:only> <urn:p> 1 . }")
            .unwrap();
        assert_eq!(
            ReadIndex::new(&named_only).root,
            crate::layer_requirements::root(&named_only)
        );
    }
    #[test]
    fn function_display_uses_catalog_title_without_overriding_authored_rdf_labels() {
        let graph = Graph::new().unwrap();
        graph
            .load_turtle(
                r#"
            @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .
            <urn:function> rdfs:label "urn:function" .
            <urn:authored> rdfs:label "Ventilation design fraction" .
        "#,
            )
            .unwrap();
        let class = "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.Sources.Constant";
        let mut index = ReadIndex::new(&graph);
        index.function_name("urn:function", "function", class);
        index.function_name("urn:authored", "authored", class);
        assert_eq!(
            index.labels["urn:function"],
            s223_model::control_implementation(class).unwrap().label
        );
        assert_eq!(index.labels["urn:authored"], "Ventilation design fraction");
        index.function_name(
            "urn:threshold",
            "threshold",
            "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.GreaterThreshold",
        );
        assert_eq!(index.labels["urn:threshold"], "GreaterThreshold");
    }
    #[test]
    fn observed_reference_closure_handles_chains_and_cycles_without_inventing_measurements() {
        let graph = Graph::new().unwrap();
        graph
            .load_turtle(&format!(
                r#"
            @prefix s: <{}> .
            <urn:sensor> s:observes <urn:physical> .
            <urn:reading> s:hasInternalReference <urn:physical> .
            <urn:derived> s:hasInternalReference <urn:reading> .
            _:reading s:hasInternalReference <urn:physical> .
            <urn:reading> s:hasInternalReference <urn:derived> .
            <urn:unobserved> s:hasInternalReference <urn:other> .
            <urn:other> s:hasInternalReference <urn:unobserved> .
        "#,
                s223_rdf::S223_NS
            ))
            .unwrap();
        let index = ReadIndex::new(&graph);
        for iri in ["urn:physical", "urn:reading", "urn:derived"] {
            assert!(index.is_observed(iri));
        }
        assert_eq!(index.observed.len(), 4);
        assert!(index.observed.iter().any(|iri| iri.starts_with("_:")));
        for iri in ["urn:unobserved", "urn:other"] {
            assert!(!index.is_observed(iri));
        }
    }
}

// Provenance comes from the same native admission and pair builder used by simulation.
pub(super) fn simulation_reads(
    inputs: &s223_plant_sim::SimulationInputs,
    projection: &pid_model::GraphProjection,
    layer: &mut LayerManifest,
    index: &mut ReadIndex,
    consumers: &mut Vec<(String, crate::LayerUse)>,
) {
    let mut consume = |property: &str, role: &str, target: &str| {
        let iri = projection.source_iri(property);
        read(layer, index, &iri, role);
        consumers.push((
            iri,
            crate::LayerUse {
                layer: layer.id.clone(),
                role: role.into(),
                target: projection.source_iri(target),
            },
        ));
    };
    for (property, owner) in &inputs.model_properties {
        consume(property, "prescribed physical boundary temperature", owner);
    }
    for (measured, setpoint) in &inputs.paired_properties {
        consume(measured, "measured trend Property", measured);
        consume(setpoint, "linked setpoint trend Property", measured);
    }
}

// Generated intent remains part of coverage when its unavailable program has
// correctly been removed. Other owners' valid Functions must remain usable.
pub(super) fn suspended_controls(
    projection: &pid_model::GraphProjection,
    layer: &mut LayerManifest,
    index: &mut ReadIndex,
) {
    for source in projection
        .document
        .generated_controls
        .iter()
        .flatten()
        .filter(|source| !source.detached && source.suspended == Some(true))
    {
        let owner = projection.source_iri(&source.owner);
        read(layer, index, &owner, "suspended generated sequence intent");
        let mut diagnostics = source.suspension_diagnostics.clone().unwrap_or_default();
        if diagnostics.is_empty() {
            diagnostics.push(pid_model::Diagnostic {
                layer: None,
                code: "GeneratedControlSuspended".into(),
                severity: pid_model::Severity::Error,
                message: "Generated control needs model changes before it can resume".into(),
                targets: vec![owner.clone()],
            });
        }
        crate::project_refresh::qualify(&projection.document, &mut diagnostics);
        crate::layer_manifest::diagnostics(layer, &diagnostics);
        if !layer
            .coverage
            .missing
            .iter()
            .any(|entry| entry.iri == owner)
        {
            crate::layer_manifest::missing(
                layer,
                &owner,
                "Generated control is suspended; repair the named model prerequisites",
            );
        }
    }
}
