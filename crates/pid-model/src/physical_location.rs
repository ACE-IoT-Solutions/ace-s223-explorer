//! Explicit location relations are separate from equipment composition.
use crate::*;
pub(crate) fn emit(doc: &ProjectDocument, graph: &s223_rdf::Graph) -> Result<(), Vec<Diagnostic>> {
    for equipment in &doc.equipment {
        if let Some(location) = &equipment.physical_location {
            if !doc.zones.iter().any(|space| space.id == *location) {
                return Err(vec![diag(
                    "InvalidPhysicalLocation",
                    Severity::Error,
                    "Choose an existing PhysicalSpace as the equipment location.".into(),
                    vec![equipment.id.clone(), location.clone()],
                )]);
            }
            graph
                .add_iri(
                    &resource_iri(doc, &equipment.id),
                    &format!("{}hasPhysicalLocation", s223_rdf::S223_NS),
                    &resource_iri(doc, location),
                )
                .map_err(|e| {
                    vec![diag(
                        "RdfError",
                        Severity::Error,
                        e.to_string(),
                        vec![equipment.id.clone()],
                    )]
                })?;
        }
    }
    Ok(())
}
