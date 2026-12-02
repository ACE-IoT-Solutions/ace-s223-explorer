//! Production SHACL validation and SHACL-AF inference for ASHRAE 223.
#![deny(missing_docs)]

use oxigraph::io::{RdfFormat, RdfParser};
use oxrdf::Term;
use s223_rdf::Graph;
use serde::{Deserialize, Serialize};
use shifty_engine::{
    CompiledShapes, EngineOptions, FindingOptions, SessionData, SessionOptions, UnsupportedPolicy,
    ValidationGraphMode,
};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::OnceLock;
use ts_rs::TS;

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
        let mut loaded =
            shifty_parse::load_turtle(include_str!("../../../ontology/223p.ttl").as_bytes(), None)
                .map_err(err)?;
        load_document(
            &mut loaded.graph,
            include_str!("../../../ontology/imports/qudt-all-3.4.0.ttl"),
            RdfFormat::Turtle,
        )?;
        load_document(
            &mut loaded.graph,
            include_str!("../../../ontology/imports/shacl-2017.ttl"),
            RdfFormat::Turtle,
        )?;
        load_document(
            &mut loaded.graph,
            include_str!("../../../ontology/imports/vaem.rdf"),
            RdfFormat::RdfXml,
        )?;
        load_document(
            &mut loaded.graph,
            include_str!("../../../ontology/imports/skos.rdf"),
            RdfFormat::RdfXml,
        )?;
        let compiled = shifty_engine::CompiledShapes::compile(loaded).map_err(err)?;
        let mut target_classes = HashSet::new();
        let mut shape_nodes = HashSet::new();
        let mut types_by_subject: HashMap<String, Vec<String>> = HashMap::new();
        let mut superclasses: HashMap<String, Vec<String>> = HashMap::new();
        for triple in compiled.source().graph.iter() {
            let predicate = triple.predicate.as_str();
            let subject = match triple.subject {
                oxrdf::NamedOrBlankNodeRef::NamedNode(node) => Some(node.as_str().to_owned()),
                _ => None,
            };
            if matches!(
                predicate,
                "http://www.w3.org/ns/shacl#path"
                    | "http://www.w3.org/ns/shacl#sparql"
                    | "http://www.w3.org/ns/shacl#rule"
                    | "http://www.w3.org/ns/shacl#targetNode"
                    | "http://www.w3.org/ns/shacl#targetClass"
                    | "http://www.w3.org/ns/shacl#targetSubjectsOf"
                    | "http://www.w3.org/ns/shacl#targetObjectsOf"
                    | "http://www.w3.org/ns/shacl#target"
            ) {
                if let Some(subject) = &subject {
                    shape_nodes.insert(subject.clone());
                }
            }
            if predicate == "http://www.w3.org/1999/02/22-rdf-syntax-ns#type" {
                if let (Some(subject), oxrdf::TermRef::NamedNode(ty)) = (&subject, triple.object) {
                    if matches!(
                        ty.as_str(),
                        "http://www.w3.org/ns/shacl#NodeShape"
                            | "http://www.w3.org/ns/shacl#PropertyShape"
                    ) {
                        shape_nodes.insert(subject.clone());
                    }
                    types_by_subject
                        .entry(subject.clone())
                        .or_default()
                        .push(ty.as_str().to_owned());
                }
            }
            if predicate == "http://www.w3.org/2000/01/rdf-schema#subClassOf" {
                if let (Some(subject), oxrdf::TermRef::NamedNode(parent)) =
                    (&subject, triple.object)
                {
                    superclasses
                        .entry(subject.clone())
                        .or_default()
                        .push(parent.as_str().to_owned());
                }
            }
            if predicate == "http://www.w3.org/ns/shacl#targetClass" {
                if let oxrdf::TermRef::NamedNode(target) = triple.object {
                    if target.as_str().starts_with(S223) {
                        target_classes.insert(target.as_str().to_owned());
                    }
                }
            }
        }
        for shape in shape_nodes.iter().filter(|shape| shape.starts_with(S223)) {
            let mut pending = types_by_subject.get(shape).cloned().unwrap_or_default();
            let mut seen = HashSet::new();
            while let Some(class) = pending.pop() {
                if class == "http://www.w3.org/2000/01/rdf-schema#Class"
                    || class == "http://www.w3.org/2002/07/owl#Class"
                {
                    target_classes.insert(shape.clone());
                    break;
                }
                if seen.insert(class.clone()) {
                    pending.extend(superclasses.get(&class).into_iter().flatten().cloned());
                }
            }
        }
        Ok(Self {
            compiled: Arc::new(compiled),
            target_classes: Arc::new(target_classes),
        })
    }

    /// Runs strict official inference and validation against the default graph.
    pub fn validate_infer(&self, graph: &Graph) -> Result<SemanticReport, EngineError> {
        let quads = graph
            .store()
            .iter()
            .collect::<Result<Vec<_>, _>>()
            .map_err(err)?;
        if quads.iter().any(|q| !q.graph_name.is_default_graph()) {
            return Err(EngineError(
                "Named-graph validation is unsupported; provide a default-graph Turtle model"
                    .into(),
            ));
        }
        let asserted_turtle = graph.to_turtle().map_err(err)?;
        let asserted = shifty_parse::load_turtle(asserted_turtle.as_bytes(), None).map_err(err)?;
        let session = self
            .compiled
            .session(
                SessionData::Separate(asserted.graph),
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
        let model = Graph::new().map_err(err)?;
        model.load_turtle(&model_turtle).map_err(err)?;
        let report_turtle = report_turtle(&report, &self.compiled);
        let issues = report
            .results
            .iter()
            .map(|result| SemanticIssue {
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
        let model_quads = model
            .store()
            .iter()
            .collect::<Result<Vec<_>, _>>()
            .map_err(err)?;
        let applicable = model_quads.iter().any(|q| {
            q.predicate.as_str() == "http://www.w3.org/1999/02/22-rdf-syntax-ns#type"
                && matches!(&q.object, oxigraph::model::Term::NamedNode(node)
                    if node.as_str().starts_with(S223) && self.target_classes.contains(node.as_str()))
        });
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

fn load_document(
    graph: &mut oxrdf::Graph,
    content: &str,
    format: RdfFormat,
) -> Result<(), EngineError> {
    let quads = RdfParser::from_format(format)
        .rename_blank_nodes()
        .for_reader(content.as_bytes())
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    for quad in quads {
        if !quad.graph_name.is_default_graph() {
            return Err(EngineError(
                "Official ontology imports must be RDF graphs, not datasets".into(),
            ));
        }
        let triple = oxrdf::Triple::new(quad.subject, quad.predicate, quad.object);
        graph.insert(&triple);
    }
    Ok(())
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
pub fn coverage() -> Coverage {
    Coverage {
        supported: vec!["SHACL Core", "SHACL-SPARQL", "SHACL-AF rules"],
        unsupported: vec![],
    }
}
