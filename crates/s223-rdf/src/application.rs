use super::{nn, op, Graph, GraphName, NamedOrBlankNode, Quad, RdfError, Term};
use oxigraph::io::{RdfFormat, RdfParser};
use oxigraph::model::BlankNode;
use std::io::Cursor;

impl Graph {
    /// Move extension predicates and extension-class assertions to one named graph.
    /// Default-graph model statements remain available to standards-only consumers.
    ///
    /// # Errors
    /// Returns an operation error for an invalid graph name or a conflicting dataset borrow.
    pub fn isolate_namespace(&self, namespace: &str, graph_name: &str) -> Result<(), RdfError> {
        let name = GraphName::NamedNode(nn(graph_name)?);
        let quads = self.store.iter().collect::<Result<Vec<_>, _>>()?;
        for quad in quads {
            let extension_type = quad.predicate.as_str()
                == "http://www.w3.org/1999/02/22-rdf-syntax-ns#type"
                && matches!(&quad.object, Term::NamedNode(node) if node.as_str().starts_with(namespace));
            if quad.graph_name.is_default_graph()
                && (quad.predicate.as_str().starts_with(namespace) || extension_type)
            {
                self.store.remove(&quad)?;
                self.store.insert(&Quad::new(
                    quad.subject,
                    quad.predicate,
                    quad.object,
                    name.clone(),
                ))?;
            }
        }
        Ok(())
    }
    /// Move all statements about exact application resources into a named metadata graph.
    ///
    /// # Errors
    /// Returns an operation error for an invalid graph name or a conflicting dataset borrow.
    pub fn isolate_subjects(&self, subjects: &[String], graph_name: &str) -> Result<(), RdfError> {
        let name = GraphName::NamedNode(nn(graph_name)?);
        let subjects = subjects
            .iter()
            .map(String::as_str)
            .collect::<std::collections::BTreeSet<_>>();
        for quad in self.store.iter().collect::<Result<Vec<_>, _>>()? {
            let selected = matches!(&quad.subject, NamedOrBlankNode::NamedNode(node) if subjects.contains(node.as_str()));
            if quad.graph_name.is_default_graph() && selected {
                self.store.remove(&quad)?;
                self.store.insert(&Quad::new(
                    quad.subject,
                    quad.predicate,
                    quad.object,
                    name.clone(),
                ))?;
            }
        }
        Ok(())
    }
    /// Copy named metadata graphs without copying default model statements.
    ///
    /// # Errors
    /// Returns an operation error if a conflicting dataset borrow prevents access.
    pub fn copy_named_from(&self, source: &Graph) -> Result<(), RdfError> {
        for quad in &source.store {
            let quad = quad?;
            if !quad.graph_name.is_default_graph() {
                self.store.insert(&quad)?;
            }
        }
        Ok(())
    }
    /// Read-only union snapshot for application adapters that explicitly need metadata.
    /// Never use this snapshot as the standards validation input.
    ///
    /// # Errors
    /// Returns an operation error if a conflicting dataset borrow prevents access.
    pub fn application_union(&self) -> Result<Graph, RdfError> {
        let output = Graph::new()?;
        for quad in &self.store {
            let quad = quad?;
            output.insert(Quad::new(
                quad.subject,
                quad.predicate,
                quad.object,
                GraphName::DefaultGraph,
            ))?;
        }
        Ok(output)
    }
}

impl Graph {
    /// Rename RDF resources bijectively for an internal adapter while preserving literals.
    /// This is an identifier transformation, not graph reconstruction from application JSON.
    ///
    /// # Errors
    /// Returns an operation error if a replacement IRI/blank-node identifier is invalid, or snapshot access fails.
    pub fn renamed(
        &self,
        names: &std::collections::BTreeMap<String, String>,
    ) -> Result<Graph, RdfError> {
        let node = |value: &NamedOrBlankNode| -> Result<NamedOrBlankNode, RdfError> {
            let key = match value {
                NamedOrBlankNode::NamedNode(n) => n.as_str().to_owned(),
                NamedOrBlankNode::BlankNode(b) => format!("_:{b}"),
            };
            Ok(match names.get(&key) {
                Some(name) if name.starts_with("_:") => {
                    NamedOrBlankNode::BlankNode(BlankNode::new(&name[2..]).map_err(op)?)
                }
                Some(name) => NamedOrBlankNode::NamedNode(nn(name)?),
                None => value.clone(),
            })
        };
        let result = Graph::new()?;
        for quad in &self.store {
            let quad = quad?;
            let object = match &quad.object {
                Term::NamedNode(n) => names
                    .get(n.as_str())
                    .map(|name| renamed_term(name))
                    .transpose()?
                    .unwrap_or_else(|| quad.object.clone()),
                Term::BlankNode(b) => names
                    .get(&format!("_:{b}"))
                    .map(|name| renamed_term(name))
                    .transpose()?
                    .unwrap_or_else(|| quad.object.clone()),
                Term::Literal(_) => quad.object.clone(),
            };
            result.insert(Quad::new(
                node(&quad.subject)?,
                quad.predicate,
                object,
                quad.graph_name,
            ))?;
        }
        Ok(result)
    }
}

fn renamed_term(name: &str) -> Result<Term, RdfError> {
    if let Some(id) = name.strip_prefix("_:") {
        Ok(Term::BlankNode(BlankNode::new(id).map_err(op)?))
    } else {
        nn(name).map(Term::NamedNode)
    }
}

impl Graph {
    /// Load one internally serialized dataset snapshot, preserving its scoped blank labels.
    /// Use ordinary `load_trig` for independent documents; this method is for a
    /// snapshot and its own subsequent edit baseline, never unrelated RDF sources.
    ///
    /// # Errors
    /// Returns an operation error for malformed `TriG` or a conflicting dataset borrow.
    pub fn load_trig_snapshot(&self, trig: &str) -> Result<(), RdfError> {
        for quad in RdfParser::from_format(RdfFormat::TriG).for_reader(Cursor::new(trig.as_bytes()))
        {
            self.insert(quad.map_err(op)?)?;
        }
        Ok(())
    }
    /// Compare complete datasets modulo blank-node names, retaining exact RDF terms.
    pub fn isomorphic(&self, other: &Graph) -> bool {
        let (Ok(a), Ok(b)) = (self.store.data.try_borrow(), other.store.data.try_borrow()) else {
            return false;
        };
        let mut a = a.dataset.clone();
        let mut b = b.dataset.clone();
        a.canonicalize(oxigraph::model::graph::CanonicalizationAlgorithm::default());
        b.canonicalize(oxigraph::model::graph::CanonicalizationAlgorithm::default());
        a == b
    }
}
