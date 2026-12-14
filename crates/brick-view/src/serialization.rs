//! RDF export uses the same records the view renders, with escaped RDF literals.
use crate::{diag, BrickArtifact, ProjectionResult, BRICK_NS};
use s223_rdf::Graph;

pub(crate) fn turtle(artifact: &BrickArtifact) -> ProjectionResult<String> {
    let graph = Graph::new().map_err(|e| vec![diag("BrickExportFailed", e.to_string(), vec![])])?;
    let add = |s: &str, p: &str, o: &str| {
        graph
            .add_iri(s, p, o)
            .map_err(|e| vec![diag("BrickExportFailed", e.to_string(), vec![s.into()])])
    };
    for entity in &artifact.entities {
        add(
            &entity.source_id,
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
            &entity.class_iri,
        )?;
        graph
            .add_literal(
                &entity.source_id,
                "http://www.w3.org/2000/01/rdf-schema#label",
                &entity.label,
            )
            .map_err(|e| {
                vec![diag(
                    "BrickExportFailed",
                    e.to_string(),
                    vec![entity.source_id.clone()],
                )]
            })?;
    }
    for relation in &artifact.relationships {
        add(
            &relation.source_id,
            &relation.predicate_iri,
            &relation.target_id,
        )?;
    }
    for point in &artifact.points {
        if let Some(unit) = &point.unit {
            add(&point.source_id, &format!("{BRICK_NS}hasUnit"), unit)?;
        }
        if let Some(quantity) = &point.quantity_kind {
            add(
                &point.source_id,
                &format!("{BRICK_NS}hasQuantity"),
                quantity,
            )?;
        }
    }
    graph
        .to_turtle()
        .map_err(|e| vec![diag("BrickExportFailed", e.to_string(), vec![])])
}
