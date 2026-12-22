use super::{EngineError, HashSet, NamedNodeRef, S223};
pub(super) fn classes(graph: &oxrdf::Graph) -> HashSet<String> {
    let rdf_type = NamedNodeRef::new_unchecked("http://www.w3.org/1999/02/22-rdf-syntax-ns#type");
    graph
        .triples_for_predicate(rdf_type)
        .filter_map(|triple| match (triple.subject, triple.object) {
            (oxrdf::NamedOrBlankNodeRef::NamedNode(subject), oxrdf::TermRef::NamedNode(kind))
                if subject.as_str().starts_with(S223)
                    && [
                        "http://data.ashrae.org/standard223#Class",
                        "http://data.ashrae.org/standard223#AbstractClass",
                        "http://www.w3.org/2000/01/rdf-schema#Class",
                        "http://www.w3.org/2002/07/owl#Class",
                    ]
                    .contains(&kind.as_str()) =>
            {
                Some(subject.as_str().to_owned())
            }
            _ => None,
        })
        .collect()
}
pub(super) fn check(
    quads: &[oxigraph::model::Quad],
    known: &HashSet<String>,
) -> Result<(), EngineError> {
    for quad in quads {
        if quad.graph_name.is_default_graph()
            && quad.predicate.as_str() == "http://www.w3.org/1999/02/22-rdf-syntax-ns#type"
        {
            if let oxigraph::model::Term::NamedNode(class) = &quad.object {
                if class.as_str().starts_with(S223) && !known.contains(class.as_str()) {
                    return Err(EngineError(format!("UnknownS223Class: {} is absent from the pinned standard namespace class declarations (focus {})",class.as_str(),quad.subject)));
                }
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Engine;
    use s223_rdf::Graph;
    #[test]
    fn nonexistent_standard_classes_are_rejected_but_extension_classes_are_allowed() {
        let engine = Engine::official().unwrap();
        let graph = Graph::new().unwrap();
        graph
            .load_turtle("<urn:asset> a <http://data.ashrae.org/standard223#ChilledWaterCoil>.")
            .unwrap();
        let error = engine.validate_infer(&graph).unwrap_err().to_string();
        assert!(error.contains("UnknownS223Class") && error.contains("ChilledWaterCoil"));
        let graph = Graph::new().unwrap();
        graph
            .load_turtle("<urn:asset> a <urn:custom:UnknownEquipment>.")
            .unwrap();
        assert!(engine.validate_infer(&graph).is_ok());
    }
}
