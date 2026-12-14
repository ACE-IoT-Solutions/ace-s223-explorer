//! Derived Brick presentation over RDF, with source identity and real Point exports.
#![deny(missing_docs)]
mod diagram;
mod diagram_frames;
mod diagram_layout;
mod diagram_types;
mod feeds;
#[cfg(test)]
mod flow_tests;
mod model;
mod point_class;
mod point_specific;
#[cfg(test)]
mod point_tests;
mod points;
mod presentation;
mod projection;
mod serialization;
mod source;
mod substances;
pub use diagram::*;
pub use diagram_types::*;
#[cfg(test)]
mod diagram_tests;
pub use model::*;
use pid_model::{Diagnostic, ProjectDocument, Severity};
use s223_rdf::Graph;
/// Pinned Brick ontology identity.
pub const SOURCE_ONTOLOGY: &str = "https://brickschema.org/schema/Brick";
/// Pinned Brick release.
pub const SOURCE_VERSION: &str = "1.5.0";
/// Brick vocabulary namespace.
pub const BRICK_NS: &str = "https://brickschema.org/schema/Brick#";
/// REC vocabulary bundled and pinned with Brick 1.5.0.
pub const REC_NS: &str = "https://w3id.org/rec#";
pub(crate) type ProjectionResult<T> = Result<T, Vec<Diagnostic>>;
/// Generate only from RDF; labels and authored presets are read from the graph.
pub fn generate_graph(graph: &Graph) -> Result<BrickArtifact, Vec<Diagnostic>> {
    projection::generate(graph)
}
/// Compatibility entry point; the project is no longer a semantic input.
pub fn generate(
    graph: &Graph,
    _project: &ProjectDocument,
) -> Result<BrickArtifact, Vec<Diagnostic>> {
    generate_graph(graph)
}
/// Export the exact resources and relations rendered by a Brick artifact.
pub fn to_turtle(artifact: &BrickArtifact) -> Result<String, Vec<Diagnostic>> {
    serialization::turtle(artifact)
}
pub(crate) fn diag(code: &str, message: String, targets: Vec<String>) -> Diagnostic {
    Diagnostic {
        layer: Some("brick".into()),
        code: code.into(),
        severity: Severity::Warning,
        message,
        targets,
    }
}
#[cfg(test)]
use pid_model::APP_NS;
#[cfg(test)]
use s223_rdf::QueryResults;
#[cfg(test)]
mod projection_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod third_review_tests;

#[cfg(test)]
mod fourth_review_tests;
