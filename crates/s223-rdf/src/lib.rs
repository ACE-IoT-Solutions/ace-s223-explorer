//! RDF graph and serialization utilities for ASHRAE Standard 223 models.
#![deny(missing_docs)]

use oxigraph::io::{RdfFormat, RdfParser, RdfSerializer};
/// Owned RDF value returned by typed graph queries.
pub use oxigraph::model::Term as RdfTerm;
use oxigraph::model::{Dataset, GraphName, Literal, NamedNode, Quad, Term};
/// Borrowed exact quad supplied to dataset visitors.
pub use oxigraph::model::{NamedOrBlankNode, NamedOrBlankNodeRef, QuadRef};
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
    data: RefCell<std::sync::Arc<DatasetSnapshot>>,
    revision: std::cell::Cell<u64>,
}
#[derive(Clone, Default)]
struct DatasetSnapshot {
    dataset: Dataset,
    fingerprint: std::sync::OnceLock<[u8; 32]>,
}
impl std::ops::Deref for DatasetSnapshot {
    type Target = Dataset;
    fn deref(&self) -> &Dataset {
        &self.dataset
    }
}
impl DatasetStore {
    /// Order-independent cache digest of exact typed quads, including lexical
    /// literals, graph names and scoped blank nodes. Not an interchange identity.
    ///
    /// # Errors
    /// Returns an operation error if a conflicting dataset borrow prevents access.
    pub fn fingerprint(&self) -> Result<[u8; 32], RdfError> {
        use sha2::{Digest, Sha256};
        use std::hash::{Hash, Hasher};
        struct Sink(Sha256);
        impl Hasher for Sink {
            fn finish(&self) -> u64 {
                0
            }
            fn write(&mut self, bytes: &[u8]) {
                self.0.update(bytes);
            }
        }
        let data = self.data.try_borrow().map_err(op)?;
        Ok(*data.fingerprint.get_or_init(|| {
            let mut terms = Vec::new();
            for quad in data.iter() {
                let mut sink = Sink(Sha256::new());
                quad.hash(&mut sink);
                terms.push(<[u8; 32]>::from(sink.0.finalize()));
            }
            terms.sort_unstable();
            let mut hash = Sha256::new();
            for term in terms {
                hash.update(term);
            }
            hash.finalize().into()
        }))
    }
    /// Inserts an exact quad, returning whether the dataset changed.
    ///
    /// # Errors
    /// Returns an operation error if a conflicting dataset borrow prevents access.
    pub fn insert(&self, quad: &Quad) -> Result<bool, RdfError> {
        let mut data = self.data.try_borrow_mut().map_err(op)?;
        if data.contains(quad) {
            return Ok(false);
        }
        let snapshot = std::sync::Arc::make_mut(&mut data);
        let changed = snapshot.dataset.insert(quad);
        if changed {
            snapshot.fingerprint.take();
            self.revision.set(self.revision.get().wrapping_add(1));
        }
        Ok(changed)
    }
    /// Removes an exact quad, returning whether the dataset changed.
    ///
    /// # Errors
    /// Returns an operation error if a conflicting dataset borrow prevents access.
    pub fn remove(&self, quad: &Quad) -> Result<bool, RdfError> {
        let mut data = self.data.try_borrow_mut().map_err(op)?;
        if !data.contains(quad) {
            return Ok(false);
        }
        let snapshot = std::sync::Arc::make_mut(&mut data);
        let changed = snapshot.dataset.remove(quad);
        if changed {
            snapshot.fingerprint.take();
            self.revision.set(self.revision.get().wrapping_add(1));
        }
        Ok(changed)
    }
    /// Iterates an owned snapshot without holding a dataset borrow.
    pub fn iter(&self) -> std::vec::IntoIter<Result<Quad, RdfError>> {
        match self.data.try_borrow() {
            Ok(data) => data
                .iter()
                .map(|quad| Ok(quad.into_owned()))
                .collect::<Vec<_>>()
                .into_iter(),
            Err(error) => vec![Err(op(error))].into_iter(),
        }
    }
    /// Visit borrowed quads without cloning the dataset. Mutation during a visit
    /// returns a borrow diagnostic from `insert`/`remove` rather than panicking.
    ///
    /// # Errors
    /// Returns an operation error if a conflicting dataset borrow prevents access.
    pub fn visit_quads(&self, mut visit: impl FnMut(QuadRef<'_>)) -> Result<(), RdfError> {
        let data = self.data.try_borrow().map_err(op)?;
        for quad in data.iter() {
            visit(quad);
        }
        Ok(())
    }
}

impl IntoIterator for &DatasetStore {
    type Item = Result<Quad, RdfError>;
    type IntoIter = std::vec::IntoIter<Self::Item>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// In-memory RDF dataset with Turtle, JSON-LD, and SPARQL support.
#[derive(Clone)]
pub struct Graph {
    store: DatasetStore,
    queries: RefCell<Option<query_cache::Cache>>,
}
mod query_cache;

impl Graph {
    /// Creates an empty in-memory graph.
    ///
    /// # Errors
    /// Currently infallible; the result type preserves the graph backend API.
    pub fn new() -> Result<Self, RdfError> {
        Ok(Self {
            store: DatasetStore::default(),
            queries: RefCell::new(None),
        })
    }
    /// Returns the exact RDF dataset facade.
    pub fn store(&self) -> &DatasetStore {
        &self.store
    }
    /// Memoize successful queries for a bounded, read-mostly operation such as
    /// candidate layout evaluation. Exact dataset mutations invalidate entries.
    ///
    /// # Errors
    /// Returns an operation error if the query cache is already borrowed.
    pub fn memoize_queries(&self) -> Result<(), RdfError> {
        *self.queries.try_borrow_mut().map_err(op)? = Some(query_cache::Cache::default());
        Ok(())
    }
    /// Returns the exact RDF dataset facade mutably.
    pub fn store_mut(&mut self) -> &mut DatasetStore {
        &mut self.store
    }
    /// Inserts an owned or borrowed exact quad, preserving its graph name.
    ///
    /// # Errors
    /// Returns an operation error if a conflicting dataset borrow prevents access.
    pub fn insert(&self, quad: impl std::borrow::Borrow<Quad>) -> Result<(), RdfError> {
        self.store.insert(quad.borrow()).map(|_| ()).map_err(op)
    }
    /// Adds an IRI object triple to the default graph.
    ///
    /// # Errors
    /// Returns an operation error for invalid subject, predicate or object IRIs, or a conflicting dataset borrow.
    pub fn add_iri(&self, subject: &str, predicate: &str, object: &str) -> Result<(), RdfError> {
        self.insert(Quad::new(
            NamedOrBlankNode::NamedNode(nn(subject)?),
            nn(predicate)?,
            Term::NamedNode(nn(object)?),
            GraphName::DefaultGraph,
        ))
    }
    /// Adds a plain string literal triple to the default graph.
    ///
    /// # Errors
    /// Returns an operation error for invalid subject or predicate IRIs, or a conflicting dataset borrow.
    pub fn add_literal(&self, subject: &str, predicate: &str, value: &str) -> Result<(), RdfError> {
        self.insert(Quad::new(
            NamedOrBlankNode::NamedNode(nn(subject)?),
            nn(predicate)?,
            Literal::new_simple_literal(value),
            GraphName::DefaultGraph,
        ))
    }
    /// Adds a datatype-qualified literal to the default graph.
    ///
    /// # Errors
    /// Returns an operation error for invalid resource/datatype IRIs, or a conflicting dataset borrow.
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
    ///
    /// # Errors
    /// Returns an operation error for malformed Turtle or a conflicting dataset borrow.
    pub fn load_turtle(&self, turtle: &str) -> Result<(), RdfError> {
        self.load(turtle, RdfFormat::Turtle)
    }
    /// Parses a `TriG` dataset, preserving named graphs.
    ///
    /// # Errors
    /// Returns an operation error for malformed `TriG` or a conflicting dataset borrow.
    pub fn load_trig(&self, trig: &str) -> Result<(), RdfError> {
        self.load(trig, RdfFormat::TriG)
    }
    /// Parses RDF/XML into the default graph.
    ///
    /// # Errors
    /// Returns an operation error for malformed RDF/XML or a conflicting dataset borrow.
    pub fn load_rdfxml(&self, rdfxml: &str) -> Result<(), RdfError> {
        self.load(rdfxml, RdfFormat::RdfXml)
    }
    /// Parses JSON-LD, preserving named graphs when present.
    ///
    /// # Errors
    /// Returns an operation error for invalid JSON-LD input or a conflicting dataset borrow.
    pub fn load_jsonld(&self, jsonld: &str) -> Result<(), RdfError> {
        self.load(
            jsonld,
            RdfFormat::JsonLd {
                profile: oxigraph::io::JsonLdProfileSet::default(),
            },
        )
    }
    fn load(&self, input: &str, format: RdfFormat) -> Result<(), RdfError> {
        // Each load is a distinct RDF document. Renaming prevents same-label
        // blank nodes from separate documents from being merged accidentally.
        let parser = RdfParser::from_format(format).rename_blank_nodes();
        let quads: Result<Vec<_>, _> = parser.for_reader(Cursor::new(input.as_bytes())).collect();
        let quads = quads.map_err(op)?;
        if quads.is_empty() {
            return Ok(());
        }
        let mut data = self.store.data.try_borrow_mut().map_err(op)?;
        let data = std::sync::Arc::make_mut(&mut data);
        data.fingerprint.take();
        for quad in quads {
            data.dataset.insert(&quad);
        }
        self.store
            .revision
            .set(self.store.revision.get().wrapping_add(1));
        Ok(())
    }
    /// Serializes the default graph as Turtle.
    ///
    /// # Errors
    /// Returns an operation error if the dataset cannot be borrowed or serialized as Turtle.
    pub fn to_turtle(&self) -> Result<String, RdfError> {
        self.serialize(RdfFormat::Turtle)
    }
    /// Serializes the dataset as `TriG`, preserving named graphs.
    ///
    /// # Errors
    /// Returns an operation error if the dataset cannot be borrowed or serialized as `TriG`.
    pub fn to_trig(&self) -> Result<String, RdfError> {
        self.serialize(RdfFormat::TriG)
    }
    /// Serializes the dataset as JSON-LD, preserving named graphs.
    ///
    /// # Errors
    /// Returns an operation error if the dataset cannot be borrowed or serialized as JSON-LD.
    pub fn to_jsonld(&self) -> Result<String, RdfError> {
        self.serialize(RdfFormat::JsonLd {
            profile: oxigraph::io::JsonLdProfileSet::default(),
        })
    }
    fn serialize(&self, format: RdfFormat) -> Result<String, RdfError> {
        let mut out = Vec::new();
        let serializer = RdfSerializer::from_format(format);
        let mut writer = serializer.for_writer(&mut out);
        let data = self.store.data.try_borrow().map_err(op)?;
        let mut quads: Vec<_> = data.iter().collect();
        quads.sort_by(quad_order);
        for q in quads {
            if format.supports_datasets() || q.graph_name.is_default_graph() {
                writer.serialize_quad(q).map_err(op)?;
            }
        }
        writer.finish().map_err(op)?;
        String::from_utf8(out).map_err(op)
    }
    /// Evaluates SPARQL over exact RDF terms, returning an owned result snapshot.
    ///
    /// # Errors
    /// Returns an operation error for invalid SPARQL, evaluation failure or a conflicting snapshot/cache borrow.
    pub fn query(&self, query: &str) -> Result<QueryResults<'static>, RdfError> {
        if let Some(found) = self
            .queries
            .try_borrow_mut()
            .map_err(op)?
            .as_mut()
            .and_then(|cache| cache.get(self.store.revision.get(), query))
        {
            return Ok(found);
        }
        let data = self.store.data.try_borrow().map_err(op)?;
        let prepared = SparqlEvaluator::new().parse_query(query).map_err(op)?;
        let result = prepared
            .on_queryable_dataset(&data.dataset)
            .execute()
            .map_err(op)?;
        let output = match result {
            QueryResults::Boolean(value) => QueryResults::Boolean(value),
            QueryResults::Solutions(rows) => {
                let variables = std::sync::Arc::from(rows.variables());
                QueryResults::Solutions(QuerySolutionIter::new(variables, rows.collect::<Vec<_>>()))
            }
            QueryResults::Graph(rows) => {
                QueryResults::Graph(QueryTripleIter::new(rows.collect::<Vec<_>>().into_iter()))
            }
        };
        query_cache::retain(&self.queries, self.store.revision.get(), query, output)
    }
}

fn term_key(term: oxigraph::model::TermRef<'_>) -> (u8, &str, &str, Option<&str>) {
    use oxigraph::model::TermRef;
    match term {
        TermRef::NamedNode(node) => (0, node.as_str(), "", None),
        TermRef::BlankNode(node) => (1, node.as_str(), "", None),
        TermRef::Literal(value) => (
            2,
            value.value(),
            value.datatype().as_str(),
            value.language(),
        ),
    }
}
fn quad_order(a: &QuadRef<'_>, b: &QuadRef<'_>) -> std::cmp::Ordering {
    fn graph(q: QuadRef<'_>) -> (u8, &str) {
        match q.graph_name {
            oxigraph::model::GraphNameRef::DefaultGraph => (0, ""),
            oxigraph::model::GraphNameRef::NamedNode(n) => (1, n.as_str()),
            oxigraph::model::GraphNameRef::BlankNode(n) => (2, n.as_str()),
        }
    }
    term_key(a.subject.into())
        .cmp(&term_key(b.subject.into()))
        .then(a.predicate.as_str().cmp(b.predicate.as_str()))
        .then(term_key(a.object).cmp(&term_key(b.object)))
        .then(graph(*a).cmp(&graph(*b)))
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
    fn structural_keys_preserve_lexical_terms_graph_names_and_borrow_safety() {
        let graph = Graph::new().unwrap();
        graph.load_trig_snapshot("<urn:s> <urn:p> \"01\"^^<http://www.w3.org/2001/XMLSchema#integer> . <urn:g> { <urn:s> <urn:p> \"1\"^^<http://www.w3.org/2001/XMLSchema#integer> . }").unwrap();
        let reordered = Graph::new().unwrap();
        reordered.load_trig_snapshot("<urn:g> { <urn:s> <urn:p> \"1\"^^<http://www.w3.org/2001/XMLSchema#integer> . } <urn:s> <urn:p> \"01\"^^<http://www.w3.org/2001/XMLSchema#integer> .").unwrap();
        assert_eq!(
            graph.store().fingerprint().unwrap(),
            reordered.store().fingerprint().unwrap()
        );
        let old = graph.store().fingerprint().unwrap();
        let independent = graph.clone();
        graph
            .store()
            .visit_quads(|_| assert!(graph.add_literal("urn:blocked", "urn:p", "value").is_err()))
            .unwrap();
        assert_eq!(graph.store().fingerprint().unwrap(), old);
        graph
            .add_typed_literal(
                "urn:s",
                "urn:p",
                "1",
                "http://www.w3.org/2001/XMLSchema#integer",
            )
            .unwrap();
        assert_ne!(graph.store().fingerprint().unwrap(), old);
        assert_eq!(independent.store().fingerprint().unwrap(), old);
        assert_ne!(graph.to_trig().unwrap(), independent.to_trig().unwrap());
        assert!(graph.to_trig().unwrap().contains("01"));
    }

    #[test]
    fn operation_query_memoization_observes_insert_remove_and_loaded_mutations() {
        let graph = Graph::new().unwrap();
        graph.memoize_queries().unwrap();
        let query =
            "SELECT ?s ?missing WHERE { ?s <urn:p> ?v OPTIONAL { ?s <urn:absent> ?missing } }";
        let count = || match graph.query(query).unwrap() {
            QueryResults::Solutions(rows) => rows
                .map(|r| {
                    let r = r.unwrap();
                    assert!(r.get("missing").is_none());
                })
                .count(),
            _ => panic!("Expected solutions"),
        };
        assert_eq!(count(), 0);
        assert_eq!(count(), 0);
        graph.add_literal("urn:a", "urn:p", "a").unwrap();
        assert_eq!(count(), 1);
        assert_eq!(count(), 1);
        graph
            .load_trig("<urn:g> { <urn:b> <urn:p> \"b\" . }")
            .unwrap();
        assert_eq!(count(), 1); // SELECT's default graph is not the application union.
        let quad = graph
            .store()
            .iter()
            .map(Result::unwrap)
            .find(|q| q.graph_name.is_default_graph())
            .unwrap();
        graph.store().remove(&quad).unwrap();
        assert_eq!(count(), 0);
    }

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
///
/// # Errors
/// Returns an operation error if the value is not an absolute RDF IRI.
pub fn validate_iri(value: &str) -> Result<(), RdfError> {
    nn(value).map(|_| ())
}

#[cfg(test)]
mod boundary_recovery_tests {
    use super::{Graph, QueryResults};
    #[test]
    fn contended_snapshot_and_cache_return_errors_then_recover() {
        let graph = Graph::new().unwrap();
        graph.add_iri("urn:s", "urn:p", "urn:o").unwrap();
        {
            let _write = graph.store.data.borrow_mut();
            assert!(graph.store.iter().next().unwrap().is_err());
            assert!(graph.to_trig().is_err());
            assert!(graph.query("ASK { ?s ?p ?o }").is_err());
        }
        {
            let _cache = graph.queries.borrow_mut();
            assert!(graph.memoize_queries().is_err());
            assert!(graph.query("ASK { ?s ?p ?o }").is_err());
        }
        graph.memoize_queries().unwrap();
        assert!(matches!(
            graph.query("ASK { ?s ?p ?o }").unwrap(),
            QueryResults::Boolean(true)
        ));
        assert_eq!(
            graph
                .store()
                .into_iter()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
                .len(),
            1
        );
    }
}

#[cfg(test)]
mod interchange_tests;
