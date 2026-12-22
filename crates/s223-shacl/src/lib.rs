//! Production SHACL validation and SHACL-AF inference for ASHRAE 223.
#![deny(missing_docs)]

use oxrdf::{NamedNodeRef, Term};
use s223_rdf::Graph;
use serde::{Deserialize, Serialize};
use shifty_engine::{
    CompiledShapes, EngineOptions, FindingOptions, SessionData, SessionOptions, UnsupportedPolicy,
    ValidationGraphMode,
};
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::OnceLock;
use ts_rs::TS;

mod official_source;

const S223: &str = "http://data.ashrae.org/standard223#";

/// Failure while preparing official shapes or evaluating a model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineError(pub String);
impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for EngineError {}

/// One stable, source-oriented SHACL finding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
pub struct SemanticIssue {
    /// Label from the submitted or inferred model, independent of generated views.
    #[serde(default)]
    pub focus_label: Option<String>,
    /// The focus is a subject in the model, rather than only in the ontology.
    #[serde(default)]
    pub focus_exists: bool,
    /// SHACL constraint component IRI.
    pub code: String,
    /// Focus node RDF term rendered in N-Triples form.
    pub focus: String,
    /// Original `sh:resultPath` term when present.
    pub path: Option<String>,
    /// Failing value node when present.
    pub value: Option<String>,
    /// Result severity IRI.
    pub severity: String,
    /// Constraint component IRI.
    pub component: String,
    /// First declared SHACL result message, if present.
    pub message: String,
}

/// Semantic result for one asserted model snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
pub struct SemanticReport {
    /// SHACL conformance under the engine's all-severity policy.
    pub conforms: bool,
    /// False only when evaluation completed with an explicit incomplete condition.
    pub complete: bool,
    /// Whether any S223-targeted focus nodes were selected.
    pub applicable: bool,
    /// Constraint findings, including warning and info results.
    pub issues: Vec<SemanticIssue>,
    /// Caller supplied asserted graph.
    pub asserted_turtle: String,
    /// Rule-produced graph delta.
    pub inferred_turtle: String,
    /// Asserted plus inferred model graph; ontology metadata is excluded.
    pub model_turtle: String,
    /// W3C validation report, including referenced complex path closure.
    pub report_turtle: String,
    /// Declared graph focus and evaluation scope.
    pub scope: String,
}

/// Reusable compiled official SHACL document.
#[derive(Clone)]
pub struct Engine {
    compiled: Arc<CompiledShapes>,
    target_classes: Arc<HashSet<String>>,
    known_classes: Arc<HashSet<String>>,
}

/// Exports the complete pinned source graph for independent verification.
/// This contains ontology and shape data, never a caller's model graph.
pub fn official_shapes_turtle() -> Result<String, EngineError> {
    let engine = Engine::official()?;
    let mut triples: Vec<_> = engine
        .compiled
        .source()
        .graph
        .iter()
        .map(|triple| format!("{triple} .\n"))
        .collect();
    triples.sort_unstable();
    Ok(triples.concat())
}

impl Engine {
    /// Loads the pinned 223P ontology, shapes and complete offline import closure once.
    pub fn official() -> Result<Self, EngineError> {
        static OFFICIAL: OnceLock<Result<Engine, EngineError>> = OnceLock::new();
        OFFICIAL.get_or_init(Self::load_official).clone()
    }

    fn load_official() -> Result<Self, EngineError> {
        let loaded = official_source::load().map_err(EngineError)?;
        let compiled = shifty_engine::CompiledShapes::compile(loaded).map_err(err)?;
        let target_classes = applicability_classes(&compiled.source().graph);
        let known_classes = vocabulary::classes(&compiled.source().graph);
        Ok(Self {
            compiled: Arc::new(compiled),
            target_classes: Arc::new(target_classes),
            known_classes: Arc::new(known_classes),
        })
    }

    /// Runs strict official inference and validation against the default graph.
    pub fn validate_infer(&self, graph: &Graph) -> Result<SemanticReport, EngineError> {
        let quads = graph
            .store()
            .iter()
            .collect::<Result<Vec<_>, _>>()
            .map_err(err)?;
        if quads.iter().any(|q| {
            !q.graph_name.is_default_graph()
                && q.graph_name.to_string() != "<urn:ace:s223-portal:application>"
        }) {
            return Err(EngineError(
                "Only the named application metadata graph may accompany the default S223 model"
                    .into(),
            ));
        }
        vocabulary::check(&quads, &self.known_classes)?;
        let asserted_turtle = graph.to_turtle().map_err(err)?;
        let mut asserted = oxrdf::Graph::new();
        graph
            .store()
            .visit_quads(|quad| {
                if quad.graph_name.is_default_graph() {
                    asserted.insert(oxrdf::TripleRef::from(quad));
                }
            })
            .map_err(err)?;
        let session = self
            .compiled
            .session(
                SessionData::Separate(asserted),
                SessionOptions {
                    graph_mode: ValidationGraphMode::Union,
                    inference: true,
                    engine: EngineOptions {
                        unsupported: UnsupportedPolicy::Error,
                    },
                },
            )
            .map_err(err)?;
        if !session.diagnostics().is_empty() {
            return Err(EngineError(format!(
                "Incomplete inference: {:?}",
                session.diagnostics()
            )));
        }
        let report = session.report(&FindingOptions::default());
        if !session.diagnostics().is_empty() {
            return Err(EngineError(format!(
                "Incomplete validation: {:?}",
                session.diagnostics()
            )));
        }
        let inferred_turtle: String = session
            .inferred()
            .iter()
            .map(|triple| format!("{triple} .\n"))
            .collect();
        let model_turtle = format!("{asserted_turtle}{inferred_turtle}");

        let report_turtle = report_turtle(&report, &self.compiled);
        let mut focus_subjects = HashSet::new();
        let mut focus_labels = std::collections::HashMap::new();
        let mut index_focus = |triple: oxrdf::TripleRef<'_>| {
            let subject = triple.subject.into_owned();
            focus_subjects.insert(subject.clone());
            if triple.predicate.as_str() == "http://www.w3.org/2000/01/rdf-schema#label" {
                if let oxrdf::TermRef::Literal(value) = triple.object {
                    focus_labels
                        .entry(subject)
                        .and_modify(|current: &mut String| {
                            if value.value() < current.as_str() {
                                *current = value.value().to_owned();
                            }
                        })
                        .or_insert_with(|| value.value().to_owned());
                }
            }
        };
        for quad in quads.iter().filter(|q| q.graph_name.is_default_graph()) {
            index_focus(oxrdf::TripleRef::from(quad.as_ref()));
        }
        for triple in session.inferred() {
            index_focus(triple.as_ref());
        }
        let subject = |term: &oxrdf::Term| match term {
            oxrdf::Term::NamedNode(n) => Some(oxrdf::NamedOrBlankNode::NamedNode(n.clone())),
            oxrdf::Term::BlankNode(n) => Some(oxrdf::NamedOrBlankNode::BlankNode(n.clone())),
            _ => None,
        };
        let issues = report
            .results
            .iter()
            .map(|result| SemanticIssue {
                focus_label: subject(&result.focus).and_then(|s| focus_labels.get(&s).cloned()),
                focus_exists: subject(&result.focus).is_some_and(|s| focus_subjects.contains(&s)),
                code: result.component.as_str().to_owned(),
                focus: result.focus.to_string(),
                path: result.path.as_ref().map(ToString::to_string),
                value: result.value.as_ref().map(ToString::to_string),
                severity: result.severity.as_str().to_owned(),
                component: result.component.as_str().to_owned(),
                message: result
                    .messages
                    .first()
                    .map(ToString::to_string)
                    .unwrap_or_default(),
            })
            .collect();
        let relevant = |triple: oxrdf::TripleRef<'_>| {
            triple.predicate.as_str() == "http://www.w3.org/1999/02/22-rdf-syntax-ns#type"
                && matches!(triple.object, oxrdf::TermRef::NamedNode(node)
                    if node.as_str().starts_with(S223) && self.target_classes.contains(node.as_str()))
        };
        let mut applicable = session
            .inferred()
            .iter()
            .any(|triple| relevant(triple.as_ref()));
        graph
            .store()
            .visit_quads(|quad| {
                if quad.graph_name.is_default_graph() && relevant(oxrdf::TripleRef::from(quad)) {
                    applicable = true;
                }
            })
            .map_err(err)?;
        Ok(SemanticReport {
            conforms: report.conforms,
            complete: true,
            applicable,
            issues,
            asserted_turtle,
            inferred_turtle,
            model_turtle,
            report_turtle,
            scope: "Default graph; model focus nodes with ontology-readable Union evaluation"
                .into(),
        })
    }
}

fn applicability_classes(graph: &oxrdf::Graph) -> HashSet<String> {
    const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
    const RDFS_SUBCLASS: &str = "http://www.w3.org/2000/01/rdf-schema#subClassOf";
    const SH_TARGET_CLASS: &str = "http://www.w3.org/ns/shacl#targetClass";
    const RDFS_CLASS: &str = "http://www.w3.org/2000/01/rdf-schema#Class";
    const OWL_CLASS: &str = "http://www.w3.org/2002/07/owl#Class";
    const SHAPE_PREDICATES: &[&str] = &[
        "http://www.w3.org/ns/shacl#path",
        "http://www.w3.org/ns/shacl#sparql",
        "http://www.w3.org/ns/shacl#rule",
        "http://www.w3.org/ns/shacl#targetNode",
        SH_TARGET_CLASS,
        "http://www.w3.org/ns/shacl#targetSubjectsOf",
        "http://www.w3.org/ns/shacl#targetObjectsOf",
        "http://www.w3.org/ns/shacl#target",
    ];
    let mut shapes = HashSet::new();
    let mut classes = HashSet::new();
    for predicate in SHAPE_PREDICATES {
        for triple in graph.triples_for_predicate(NamedNodeRef::new_unchecked(predicate)) {
            if let oxrdf::NamedOrBlankNodeRef::NamedNode(subject) = triple.subject {
                shapes.insert(subject.as_str().to_owned());
            }
            if *predicate == SH_TARGET_CLASS {
                if let oxrdf::TermRef::NamedNode(target) = triple.object {
                    if target.as_str().starts_with(S223) {
                        classes.insert(target.as_str().to_owned());
                    }
                }
            }
        }
    }
    for triple in graph.triples_for_predicate(NamedNodeRef::new_unchecked(RDF_TYPE)) {
        if let (oxrdf::NamedOrBlankNodeRef::NamedNode(subject), oxrdf::TermRef::NamedNode(ty)) =
            (triple.subject, triple.object)
        {
            if matches!(
                ty.as_str(),
                "http://www.w3.org/ns/shacl#NodeShape" | "http://www.w3.org/ns/shacl#PropertyShape"
            ) {
                shapes.insert(subject.as_str().to_owned());
            }
        }
    }
    for shape in shapes.iter().filter(|shape| shape.starts_with(S223)) {
        let subject = oxrdf::NamedNodeRef::new_unchecked(shape);
        let mut pending = graph
            .triples_for_subject(subject)
            .filter(|triple| triple.predicate.as_str() == RDF_TYPE)
            .filter_map(|triple| match triple.object {
                oxrdf::TermRef::NamedNode(ty) => Some(ty.as_str().to_owned()),
                _ => None,
            })
            .collect::<Vec<_>>();
        let mut seen = HashSet::new();
        while let Some(class) = pending.pop() {
            if class == RDFS_CLASS || class == OWL_CLASS {
                classes.insert(shape.clone());
                break;
            }
            if seen.insert(class.clone()) {
                for triple in graph.triples_for_subject(NamedNodeRef::new_unchecked(&class)) {
                    if triple.predicate.as_str() == RDFS_SUBCLASS {
                        if let oxrdf::TermRef::NamedNode(parent) = triple.object {
                            pending.push(parent.as_str().to_owned());
                        }
                    }
                }
            }
        }
    }
    classes
}

fn report_turtle(report: &shifty_engine::ValidationReport, compiled: &CompiledShapes) -> String {
    let mut out = shifty_engine::report_to_graph(report);
    let mut pending: Vec<Term> = report
        .results
        .iter()
        .filter_map(|r| r.path.clone())
        .collect();
    let mut visited = HashSet::new();
    while let Some(node) = pending.pop() {
        if !visited.insert(node.clone()) {
            continue;
        }
        if let Term::BlankNode(blank) = node {
            for triple in compiled.source().graph.triples_for_subject(blank.as_ref()) {
                if matches!(
                    triple.predicate.as_str(),
                    "http://www.w3.org/1999/02/22-rdf-syntax-ns#first"
                        | "http://www.w3.org/1999/02/22-rdf-syntax-ns#rest"
                        | "http://www.w3.org/ns/shacl#inversePath"
                        | "http://www.w3.org/ns/shacl#alternativePath"
                        | "http://www.w3.org/ns/shacl#zeroOrMorePath"
                        | "http://www.w3.org/ns/shacl#oneOrMorePath"
                        | "http://www.w3.org/ns/shacl#zeroOrOnePath"
                ) {
                    out.insert(triple);
                    if triple.object.is_blank_node() {
                        pending.push(triple.object.into_owned());
                    }
                }
            }
        }
    }
    out.iter().map(|triple| format!("{triple} .\n")).collect()
}

fn err(error: impl std::fmt::Display) -> EngineError {
    EngineError(error.to_string())
}

#[cfg(test)]
mod tests;

/// SHACL coverage for the pinned production engine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Coverage {
    /// Feature identifiers interpreted by the engine.
    pub supported: Vec<&'static str>,
    /// Feature identifiers refused by the strict engine.
    pub unsupported: Vec<&'static str>,
}

/// Returns runtime coverage labels; actual encountered unsupported features fail validation.
#[must_use]
pub fn coverage() -> Coverage {
    Coverage {
        supported: vec!["SHACL Core", "SHACL-SPARQL", "SHACL-AF rules"],
        unsupported: vec![],
    }
}

#[cfg(test)]
mod performance_tests;
mod vocabulary;
