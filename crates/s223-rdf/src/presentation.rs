//! Readable presentation serialization without rewriting RDF terms or graphs.
use super::{op, quad_order, Graph, RdfError, RdfFormat, RdfSerializer, S223_NS};
impl Graph {
    /// Serialize the default graph as Turtle using standard vocabulary prefixes.
    ///
    /// # Errors
    /// Returns an operation error if the snapshot or serializer cannot be prepared.
    pub fn to_prefixed_turtle(&self) -> Result<String, RdfError> {
        self.prefixed(RdfFormat::Turtle)
    }
    /// Serialize every named/default graph as `TriG` using standard prefixes.
    ///
    /// # Errors
    /// Returns an operation error if the snapshot or serializer cannot be prepared.
    pub fn to_prefixed_trig(&self) -> Result<String, RdfError> {
        self.prefixed(RdfFormat::TriG)
    }
    fn prefixed(&self, format: RdfFormat) -> Result<String, RdfError> {
        let mut serializer = RdfSerializer::from_format(format);
        for (name, iri) in [
            ("s223", S223_NS),
            ("rdf", "http://www.w3.org/1999/02/22-rdf-syntax-ns#"),
            ("rdfs", "http://www.w3.org/2000/01/rdf-schema#"),
            ("sh", "http://www.w3.org/ns/shacl#"),
            ("qudt", "http://qudt.org/schema/qudt/"),
            ("qk", "http://qudt.org/vocab/quantitykind/"),
            ("unit", "http://qudt.org/vocab/unit/"),
            ("xsd", "http://www.w3.org/2001/XMLSchema#"),
            ("brick", "https://brickschema.org/schema/Brick#"),
            ("rec", "https://w3id.org/rec#"),
            ("s231", "http://data.ashrae.org/S231#"),
        ] {
            serializer = serializer.with_prefix(name, iri).map_err(op)?;
        }
        let mut output = Vec::new();
        let mut writer = serializer.for_writer(&mut output);
        let data = self.store.data.try_borrow().map_err(op)?;
        let mut quads: Vec<_> = data.iter().collect();
        quads.sort_by(quad_order);
        for quad in quads {
            if format.supports_datasets() || quad.graph_name.is_default_graph() {
                writer.serialize_quad(quad).map_err(op)?;
            }
        }
        writer.finish().map_err(op)?;
        String::from_utf8(output).map_err(op)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn readable_trig_keeps_literal_identity_and_named_graphs() {
        let graph = Graph::new().unwrap();
        graph.load_trig("<urn:g> { <urn:a> <http://data.ashrae.org/standard223#contains> <urn:b> . } <urn:p> <http://www.w3.org/2000/01/rdf-schema#label> \"s223:contains is literal text\" .").unwrap();
        let text = graph.to_prefixed_trig().unwrap();
        assert!(text.contains("s223:contains"));
        assert!(text.contains("s223:contains is literal text"));
        let recovered = Graph::new().unwrap();
        recovered.load_trig(&text).unwrap();
        assert_eq!(graph.to_trig().unwrap(), recovered.to_trig().unwrap());
    }
}
