//! RDF graph and serialization utilities for ASHRAE Standard 223 models.
#![deny(missing_docs)]

use oxigraph::io::{RdfFormat, RdfParser, RdfSerializer};
/// Owned RDF value returned by typed graph queries.
pub use oxigraph::model::Term as RdfTerm;
use oxigraph::model::{Dataset, GraphName, Literal, NamedNode, NamedOrBlankNode, Quad, Term};
/// SPARQL query result variants exposed by the RDF boundary.
pub use oxigraph::sparql::QueryResults;
use oxigraph::sparql::{QuerySolutionIter, QueryTripleIter, SparqlEvaluator};
use std::cell::RefCell;
use std::io::Cursor;
mod application;
mod presentation;

/// Namespace used by the published ASHRAE Standard 223 ontology.
pub const S223_NS: &str = "http://data.ashrae.org/standard223#";

/// RDF graph operation errors.
#[derive(Debug)]
pub enum RdfError {
    /// RDF parsing, loading, or serialization failed.
    Operation(String),
}

impl std::fmt::Display for RdfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Operation(e) => f.write_str(e),
        }
    }
}
impl std::error::Error for RdfError {}

/// Exact RDF dataset storage. Numeric lexical forms remain distinct RDF terms.
#[derive(Clone, Default)]
pub struct DatasetStore {
    data: RefCell<Dataset>,
}
impl DatasetStore {
    /// Inserts an exact quad, returning whether the dataset changed.
    pub fn insert(&self, quad: &Quad) -> Result<bool, RdfError> {
        Ok(self.data.borrow_mut().insert(quad))
    }
    /// Removes an exact quad, returning whether the dataset changed.
    pub fn remove(&self, quad: &Quad) -> Result<bool, RdfError> {
        Ok(self.data.borrow_mut().remove(quad))
    }
    /// Iterates an owned snapshot without holding a dataset borrow.
    pub fn iter(&self) -> std::vec::IntoIter<Result<Quad, RdfError>> {
        self.data
            .borrow()
            .iter()
            .map(|quad| Ok(quad.into_owned()))
            .collect::<Vec<_>>()
            .into_iter()
    }
}

/// In-memory RDF dataset with Turtle, JSON-LD, and SPARQL support.
#[derive(Clone)]
pub struct Graph {
    store: DatasetStore,
}

impl Graph {
    /// Creates an empty in-memory graph.
    pub fn new() -> Result<Self, RdfError> {
        Ok(Self {
            store: DatasetStore::default(),
        })
    }
    /// Returns the exact RDF dataset facade.
    pub fn store(&self) -> &DatasetStore {
        &self.store
    }
    /// Returns the exact RDF dataset facade mutably.
    pub fn store_mut(&mut self) -> &mut DatasetStore {
        &mut self.store
    }
    /// Inserts a quad into the default graph.
    pub fn insert(&self, quad: Quad) -> Result<(), RdfError> {
        self.store.insert(&quad).map(|_| ()).map_err(op)
    }
    /// Adds an IRI object triple to the default graph.
    pub fn add_iri(&self, subject: &str, predicate: &str, object: &str) -> Result<(), RdfError> {
        self.insert(Quad::new(
            NamedOrBlankNode::NamedNode(nn(subject)?),
            nn(predicate)?,
            Term::NamedNode(nn(object)?),
            GraphName::DefaultGraph,
        ))
    }
    /// Adds a plain string literal triple to the default graph.
    pub fn add_literal(&self, subject: &str, predicate: &str, value: &str) -> Result<(), RdfError> {
        self.insert(Quad::new(
            NamedOrBlankNode::NamedNode(nn(subject)?),
            nn(predicate)?,
            Literal::new_simple_literal(value),
            GraphName::DefaultGraph,
        ))
    }
    /// Adds a datatype-qualified literal to the default graph.
    pub fn add_typed_literal(
        &self,
        subject: &str,
        predicate: &str,
        value: &str,
        datatype: &str,
    ) -> Result<(), RdfError> {
        self.insert(Quad::new(
            NamedOrBlankNode::NamedNode(nn(subject)?),
            nn(predicate)?,
            Literal::new_typed_literal(value, nn(datatype)?),
            GraphName::DefaultGraph,
        ))
    }
    /// Parses Turtle into the default graph.
    pub fn load_turtle(&self, turtle: &str) -> Result<(), RdfError> {
        self.load(turtle, RdfFormat::Turtle)
    }
    /// Parses a TriG dataset, preserving named graphs.
    pub fn load_trig(&self, trig: &str) -> Result<(), RdfError> {
        self.load(trig, RdfFormat::TriG)
    }
    /// Parses RDF/XML into the default graph.
    pub fn load_rdfxml(&self, rdfxml: &str) -> Result<(), RdfError> {
        self.load(rdfxml, RdfFormat::RdfXml)
    }
    /// Parses JSON-LD, preserving named graphs when present.
    pub fn load_jsonld(&self, jsonld: &str) -> Result<(), RdfError> {
        self.load(
            jsonld,
            RdfFormat::JsonLd {
                profile: Default::default(),
            },
        )
    }
    fn load(&self, input: &str, format: RdfFormat) -> Result<(), RdfError> {
        // Each load is a distinct RDF document. Renaming prevents same-label
        // blank nodes from separate documents from being merged accidentally.
        let parser = RdfParser::from_format(format).rename_blank_nodes();
        let quads: Result<Vec<_>, _> = parser.for_reader(Cursor::new(input.as_bytes())).collect();
        let quads = quads.map_err(op)?;
        let mut data = self.store.data.borrow_mut();
        for quad in quads {
            data.insert(&quad);
        }
        Ok(())
    }
    /// Serializes the default graph as Turtle.
    pub fn to_turtle(&self) -> Result<String, RdfError> {
        self.serialize(RdfFormat::Turtle)
    }
    /// Serializes the dataset as TriG, preserving named graphs.
    pub fn to_trig(&self) -> Result<String, RdfError> {
        self.serialize(RdfFormat::TriG)
    }
    /// Serializes the dataset as JSON-LD, preserving named graphs.
    pub fn to_jsonld(&self) -> Result<String, RdfError> {
        self.serialize(RdfFormat::JsonLd {
            profile: Default::default(),
        })
    }
    fn serialize(&self, format: RdfFormat) -> Result<String, RdfError> {
        let mut out = Vec::new();
        let serializer = RdfSerializer::from_format(format);
        let mut writer = serializer.for_writer(&mut out);
        let mut quads = self
            .store
            .iter()
            .collect::<Result<Vec<_>, _>>()
            .map_err(op)?;
        quads.sort_by_key(|quad| quad.to_string());
        for q in quads {
            if format.supports_datasets() || q.graph_name.is_default_graph() {
                writer.serialize_quad(&q).map_err(op)?;
            }
        }
        writer.finish().map_err(op)?;
        String::from_utf8(out).map_err(op)
    }
    /// Evaluates SPARQL over exact RDF terms, returning an owned result snapshot.
    pub fn query(&self, query: &str) -> Result<QueryResults<'static>, RdfError> {
        let data = self.store.data.borrow();
        let prepared = SparqlEvaluator::new().parse_query(query).map_err(op)?;
        let result = prepared
            .on_queryable_dataset(&*data)
            .execute()
            .map_err(op)?;
        Ok(match result {
            QueryResults::Boolean(value) => QueryResults::Boolean(value),
            QueryResults::Solutions(rows) => {
                let variables = std::sync::Arc::from(rows.variables());
                QueryResults::Solutions(QuerySolutionIter::new(variables, rows.collect::<Vec<_>>()))
            }
            QueryResults::Graph(rows) => {
                QueryResults::Graph(QueryTripleIter::new(rows.collect::<Vec<_>>().into_iter()))
            }
        })
    }
}

fn nn(value: &str) -> Result<NamedNode, RdfError> {
    NamedNode::new(value).map_err(|e| RdfError::Operation(e.to_string()))
}
fn op(e: impl std::fmt::Display) -> RdfError {
    RdfError::Operation(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turtle_jsonld_and_sparql_smoke() {
        let graph = Graph::new().unwrap();
        graph
            .load_turtle("@prefix ex: <http://example/> . ex:a ex:name \"unit\" .")
            .unwrap();
        let result = graph
            .query("SELECT ?name WHERE { <http://example/a> <http://example/name> ?name }")
            .unwrap();
        let QueryResults::Solutions(mut rows) = result else {
            panic!("expected SELECT")
        };
        assert_eq!(rows.next().unwrap().unwrap()[0].to_string(), "\"unit\"");
        let jsonld = graph.to_jsonld().unwrap();
        let second = Graph::new().unwrap();
        second.load_jsonld(&jsonld).unwrap();
        assert!(second.to_turtle().unwrap().contains("unit"));
    }

    #[test]
    fn separate_documents_do_not_alias_blank_node_labels() {
        let graph = Graph::new().unwrap();
        graph.load_turtle("<urn:a> <urn:p> _:same .").unwrap();
        graph.load_turtle("<urn:b> <urn:p> _:same .").unwrap();
        let turtle = graph.to_turtle().unwrap();
        let reparsed = Graph::new().unwrap();
        reparsed.load_turtle(&turtle).unwrap();
        let quads = reparsed
            .store()
            .iter()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let objects: std::collections::HashSet<_> =
            quads.iter().map(|q| q.object.to_string()).collect();
        assert_eq!(objects.len(), 2);
    }

    #[test]
    fn pinned_ashrae_ontology_parses_with_af_rules() {
        let graph = Graph::new().unwrap();
        graph
            .load_turtle(include_str!("../../../ontology/223p.ttl"))
            .unwrap();
        let query = "PREFIX sh: <http://www.w3.org/ns/shacl#> SELECT (COUNT(?rule) AS ?count) WHERE { ?shape sh:rule ?rule . ?rule a sh:SPARQLRule }";
        let QueryResults::Solutions(mut rows) = graph.query(query).unwrap() else {
            panic!("expected SELECT")
        };
        let row = rows.next().unwrap().unwrap();
        let count = match &row[0] {
            Term::Literal(literal) => literal.value().parse::<u64>().unwrap(),
            _ => 0,
        };
        assert!(count > 0);
    }
}

/// Validate an absolute RDF IRI without modifying a graph.
pub fn validate_iri(value: &str) -> Result<(), RdfError> {
    nn(value).map(|_| ())
}

#[cfg(test)]
mod interchange_tests;
