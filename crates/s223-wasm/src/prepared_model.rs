//! Bounded semantic cache keyed only by standards model facts, never layer context.
use pid_model::{Diagnostic, Severity};
use s223_rdf::Graph;
use std::cell::RefCell;
use std::collections::{HashSet, VecDeque};
thread_local! {
    static CACHE: RefCell<VecDeque<([u8; 32], s223_shacl::SemanticReport)>> = const { RefCell::new(VecDeque::new()) };
    static EVALUATIONS: RefCell<u64> = const { RefCell::new(0) };
}
fn error(message: impl ToString) -> Diagnostic {
    Diagnostic {
        layer: None,
        code: "SemanticEngineFailure".into(),
        severity: Severity::Error,
        message: message.to_string(),
        targets: vec![],
    }
}
fn subject(term: &s223_rdf::RdfTerm) -> Option<s223_rdf::NamedOrBlankNode> {
    match term {
        s223_rdf::RdfTerm::NamedNode(node) => Some(node.clone().into()),
        s223_rdf::RdfTerm::BlankNode(node) => Some(node.clone().into()),
        _ => None,
    }
}
/// Extract pure S223 and its QUDT/RDF support, retaining all ontology-readable model assertions.
/// S231 implementation declarations and application metadata are explicit layer context.
pub(crate) fn pure(graph: &Graph) -> Result<Graph, Diagnostic> {
    let output = Graph::new().map_err(error)?;
    let quads = graph
        .store()
        .iter()
        .collect::<Result<Vec<_>, _>>()
        .map_err(error)?;
    let rdf_type = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
    let s231 = "http://data.ashrae.org/S231#";
    let presentation = |iri: &str| {
        iri.starts_with("https://brickschema.org/schema/Brick#")
            || iri.starts_with("https://w3id.org/rec#")
    };
    let mut context_subjects = HashSet::new();
    let mut model_subjects = HashSet::new();
    for quad in &quads {
        if quad.predicate.as_str() == rdf_type {
            if let s223_rdf::RdfTerm::NamedNode(class) = &quad.object {
                if class.as_str().starts_with(s223_rdf::S223_NS) {
                    model_subjects.insert(quad.subject.clone());
                } else if class.as_str().starts_with(s231)
                    || class.as_str().starts_with(pid_model::APP_NS)
                    || presentation(class.as_str())
                {
                    context_subjects.insert(quad.subject.clone());
                }
            }
        }
        if quad.predicate.as_str().starts_with(s231)
            && !quad.predicate.as_str().ends_with("#isConnectedTo")
        {
            if matches!(
                &quad.object,
                s223_rdf::RdfTerm::NamedNode(_) | s223_rdf::RdfTerm::BlankNode(_)
            ) {
                if let Some(subject) = subject(&quad.object) {
                    context_subjects.insert(subject);
                }
            }
        }
    }
    // Parameter arrays can have arbitrarily nested RDF lists. Their numeric
    // support cells are context too, while genuine model resources always win.
    loop {
        let previous = context_subjects.len();
        for quad in &quads {
            if context_subjects.contains(&quad.subject)
                && matches!(
                    quad.predicate.as_str(),
                    "http://www.w3.org/1999/02/22-rdf-syntax-ns#first"
                        | "http://www.w3.org/1999/02/22-rdf-syntax-ns#rest"
                )
                && matches!(
                    &quad.object,
                    s223_rdf::RdfTerm::NamedNode(_) | s223_rdf::RdfTerm::BlankNode(_)
                )
            {
                if let Some(subject) = subject(&quad.object) {
                    context_subjects.insert(subject);
                }
            }
        }
        if previous == context_subjects.len() {
            break;
        }
    }
    for subject in model_subjects {
        context_subjects.remove(&subject);
    }
    for quad in quads {
        if !quad.graph_name.is_default_graph() || context_subjects.contains(&quad.subject) {
            continue;
        }
        let predicate = quad.predicate.as_str();
        let extension = predicate.starts_with(pid_model::APP_NS)
            || predicate.starts_with(s231)
            || presentation(predicate)
            || (predicate == rdf_type
                && matches!(&quad.object, s223_rdf::RdfTerm::NamedNode(class)
                if class.as_str().starts_with(s231) || class.as_str().starts_with(pid_model::APP_NS) || presentation(class.as_str())));
        if !extension {
            output.insert(quad).map_err(error)?;
        }
    }
    Ok(output)
}
fn exact_key(graph: &Graph) -> Result<[u8; 32], Diagnostic> {
    graph.store().fingerprint().map_err(error)
}
pub(crate) fn prepare(graph: &Graph) -> Result<(Graph, s223_shacl::SemanticReport), Diagnostic> {
    let pure = pure(graph)?;
    let key = exact_key(&pure)?;
    let cached = CACHE.with(|cache| {
        cache
            .borrow()
            .iter()
            .find(|(k, _)| k == &key)
            .map(|(_, r)| r.clone())
    });
    let report = match cached {
        Some(report) => report,
        None => {
            let report = s223_shacl::Engine::official()
                .and_then(|e| e.validate_infer(&pure))
                .map_err(error)?;
            EVALUATIONS.with(|n| *n.borrow_mut() += 1);
            // A compiled dataset already contains this exact inferred closure.
            // Reuse its proof on the next layer request without misreporting
            // assertions: for that exact saturated input, inference adds nothing.
            let saturated = pure.clone();
            saturated
                .load_trig_snapshot(&report.inferred_turtle)
                .map_err(error)?;
            let saturated_key = exact_key(&saturated)?;
            let mut saturated_report = report.clone();
            saturated_report.asserted_turtle = saturated.to_turtle().map_err(error)?;
            saturated_report.model_turtle = saturated_report.asserted_turtle.clone();
            saturated_report.inferred_turtle.clear();
            CACHE.with(|cache| {
                let mut cache = cache.borrow_mut();
                cache.push_back((key.clone(), report.clone()));
                if saturated_key != key && report.complete {
                    cache.push_back((saturated_key, saturated_report));
                }
                while cache.len() > 3 {
                    cache.pop_front();
                }
            });
            report
        }
    };
    // Reattach the current context, never a cached prior parameter/binding snapshot.
    let inferred = graph.clone();
    inferred
        .load_trig_snapshot(&report.inferred_turtle)
        .map_err(error)?;
    Ok((inferred, report))
}
#[cfg(test)]
pub(crate) fn evaluations() -> u64 {
    EVALUATIONS.with(|n| *n.borrow())
}

#[cfg(test)]
mod g36_stage_bench;
