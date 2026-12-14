//! One pass over RDF metadata for all rendered bindings, including imported resource identities.
use s223_rdf::{Graph, RdfTerm};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Default)]
pub(super) struct Index {
    pub implementation: BTreeSet<String>,
    pub observed: BTreeSet<String>,
    pub owners: BTreeMap<String, String>,
    pub labels: BTreeMap<String, String>,
    pub values: BTreeMap<String, f64>,
    pub observable: BTreeSet<String>,
    pub operating_status: BTreeSet<String>,
}
impl Index {
    pub fn new(graph: &Graph) -> Self {
        let mut result = Self::default();
        let ns = s223_rdf::S223_NS;
        for quad in graph
            .store()
            .iter()
            .filter_map(Result::ok)
            .filter(|q| q.graph_name.is_default_graph())
        {
            let subject = super::iri(&quad.subject.to_string());
            let predicate = quad.predicate.as_str();
            if predicate == format!("{}generatedProperty", pid_model::APP_NS) {
                result
                    .implementation
                    .insert(super::iri(&quad.object.to_string()));
            } else if predicate == format!("{ns}observes") {
                result.observed.insert(super::iri(&quad.object.to_string()));
            } else if predicate == format!("{}generatedControlSignal", pid_model::APP_NS)
                && matches!(&quad.object,RdfTerm::Literal(value) if value.value()=="true")
            {
                result.implementation.insert(subject);
            } else if predicate == format!("{ns}hasConnectionPoint") {
                let cp = super::iri(&quad.object.to_string());
                result
                    .owners
                    .entry(cp)
                    .and_modify(|owner| {
                        if subject < *owner {
                            *owner = subject.clone();
                        }
                    })
                    .or_insert(subject);
            } else if predicate == "http://www.w3.org/2000/01/rdf-schema#label" {
                if let RdfTerm::Literal(label) = quad.object {
                    result
                        .labels
                        .entry(subject)
                        .or_insert_with(|| label.value().into());
                }
            } else if predicate == format!("{ns}hasValue") {
                if let RdfTerm::Literal(value) = quad.object {
                    if let Ok(value) = value.value().parse::<f64>() {
                        if value.is_finite() {
                            result.values.entry(subject).or_insert(value);
                        }
                    }
                }
            } else if predicate == "http://www.w3.org/1999/02/22-rdf-syntax-ns#type" {
                if [
                    "ObservableProperty",
                    "QuantifiableObservableProperty",
                    "EnumerableObservableProperty",
                ]
                .iter()
                .any(|kind| quad.object.to_string() == format!("<{ns}{kind}>"))
                {
                    result.observable.insert(subject);
                }
            } else if predicate == format!("{ns}hasAspect")
                && quad.object.to_string() == format!("<{ns}Aspect-OperatingStatus>")
            {
                result.operating_status.insert(subject);
            }
        }
        result
    }
}
