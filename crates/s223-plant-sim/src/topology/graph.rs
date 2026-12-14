use pid_model::{Diagnostic, ProjectDocument, Severity};
use s223_rdf::{Graph, QueryResults};

pub(super) const S223: &str = "http://data.ashrae.org/standard223#";
pub(super) const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";

pub(super) fn diag(code: &str, message: impl Into<String>, targets: Vec<String>) -> Diagnostic {
    Diagnostic {
        layer: Some("simulation".into()),
        code: code.into(),
        severity: Severity::Error,
        message: message.into(),
        targets,
    }
}

pub(super) fn asks(graph: &Graph, pattern: &str) -> bool {
    matches!(
        graph.query(&format!("ASK {{ {pattern} }}")),
        Ok(QueryResults::Boolean(true))
    )
}

pub(super) fn base(project: &ProjectDocument) -> String {
    format!("urn:pid:{}:entity:", project.project.id)
}

pub(super) fn port_iri(project: &ProjectDocument, equipment: &str, port: &str) -> String {
    format!("urn:pid:{}:port:{equipment}:{port}", project.project.id)
}

pub(super) fn entity_port<'a>(
    project: &'a ProjectDocument,
    equipment: &str,
    port: &str,
) -> Option<&'a pid_model::Port> {
    project
        .equipment
        .iter()
        .find(|e| e.id == equipment)?
        .ports
        .iter()
        .find(|p| p.id == port)
}
