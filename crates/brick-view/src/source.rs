//! Small semantic read index; no editor document or embedded JSON is consulted.
use crate::{diag, ProjectionResult};
use s223_rdf::{Graph, QueryResults, RdfTerm};
use std::collections::BTreeMap;

pub(crate) const S223: &str = "http://data.ashrae.org/standard223#";
pub(crate) const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
pub(crate) const APP: &str = "urn:ace:s223-portal:";
pub(crate) const QUDT: &str = "http://qudt.org/schema/qudt/";
pub(crate) struct Model {
    facts: BTreeMap<String, BTreeMap<String, Vec<RdfTerm>>>,
    inverse: BTreeMap<String, BTreeMap<String, Vec<String>>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_matches_exact_named_node_relations_across_graphs_and_mutations() {
        let graph = Graph::new().unwrap();
        graph
            .load_trig(
                r#"
            <urn:z> <urn:p> <urn:target> .
            <urn:a> <urn:p> <urn:target>, "urn:target" .
            <urn:literal> <urn:p> "urn:target" .
            _:anonymous <urn:p> <urn:target> .
            <urn:metadata> {
                <urn:a> <urn:p> <urn:target> .
                <urn:b> <urn:p> <urn:target> .
                <urn:b> <urn:q> <urn:elsewhere> .
            }
        "#,
            )
            .unwrap();
        let original = Model::read(&graph).unwrap();
        assert_eq!(
            original.inverse("urn:p", "urn:target"),
            ["urn:a", "urn:b", "urn:z"]
        );
        for (predicate, object) in [
            ("urn:p", "urn:target"),
            ("urn:q", "urn:elsewhere"),
            ("urn:absent", "urn:target"),
            ("urn:p", "urn:absent"),
        ] {
            let scanned: Vec<_> = original
                .subjects()
                .filter(|s| original.has(s, predicate, object))
                .cloned()
                .collect();
            assert_eq!(original.inverse(predicate, object), scanned);
        }
        graph.load_turtle("<urn:c> <urn:p> <urn:target> .").unwrap();
        let updated = Model::read(&graph).unwrap();
        assert_eq!(
            updated.inverse("urn:p", "urn:target"),
            ["urn:a", "urn:b", "urn:c", "urn:z"]
        );
        assert_eq!(original.inverse("urn:p", "urn:target").len(), 3);
        assert_eq!(original.terms("urn:a", "urn:p").len(), 2);
    }
}

impl Model {
    pub(crate) fn read(graph: &Graph) -> ProjectionResult<Self> {
        let union = graph
            .application_union()
            .map_err(|e| vec![diag("BrickQueryFailed", e.to_string(), vec![])])?;
        let query = format!("SELECT ?s ?p ?o WHERE {{ ?s ?p ?o . FILTER(isIRI(?s)) FILTER(?p != <{APP}sourceProject>) }}");
        let QueryResults::Solutions(rows) = union
            .query(&query)
            .map_err(|e| vec![diag("BrickQueryFailed", e.to_string(), vec![])])?
        else {
            return Err(vec![diag(
                "BrickQueryFailed",
                "Expected graph rows".into(),
                vec![],
            )]);
        };
        let mut facts: BTreeMap<String, BTreeMap<String, Vec<RdfTerm>>> = BTreeMap::new();
        for row in rows {
            let row = row.map_err(|e| vec![diag("BrickQueryFailed", e.to_string(), vec![])])?;
            let (Some(RdfTerm::NamedNode(s)), Some(RdfTerm::NamedNode(p)), Some(o)) =
                (row.get("s"), row.get("p"), row.get("o"))
            else {
                continue;
            };
            facts
                .entry(s.as_str().into())
                .or_default()
                .entry(p.as_str().into())
                .or_default()
                .push(o.clone());
        }
        // Build once after collecting facts so inverse subjects retain the
        // lexical, unique ordering of the previous full-subject scan.
        let mut inverse: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();
        for (subject, predicates) in &facts {
            for (predicate, terms) in predicates {
                let objects: std::collections::BTreeSet<_> = terms
                    .iter()
                    .filter_map(|term| {
                        if let RdfTerm::NamedNode(node) = term {
                            Some(node.as_str())
                        } else {
                            None
                        }
                    })
                    .collect();
                for object in objects {
                    inverse
                        .entry(predicate.clone())
                        .or_default()
                        .entry(object.into())
                        .or_default()
                        .push(subject.clone());
                }
            }
        }
        Ok(Self { facts, inverse })
    }
    pub(crate) fn subjects(&self) -> impl Iterator<Item = &String> {
        self.facts.keys()
    }
    pub(crate) fn terms(&self, s: &str, p: &str) -> &[RdfTerm] {
        self.facts
            .get(s)
            .and_then(|v| v.get(p))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
    pub(crate) fn iris(&self, s: &str, p: &str) -> Vec<String> {
        self.terms(s, p)
            .iter()
            .filter_map(|v| match v {
                RdfTerm::NamedNode(n) => Some(n.as_str().into()),
                _ => None,
            })
            .collect()
    }
    pub(crate) fn first_iri(&self, s: &str, p: &str) -> Option<String> {
        self.iris(s, p).into_iter().next()
    }
    pub(crate) fn boolean(&self, s: &str, p: &str) -> Option<bool> {
        self.terms(s, p).iter().find_map(|term| match term {
            RdfTerm::Literal(value)
                if value.datatype().as_str() == "http://www.w3.org/2001/XMLSchema#boolean" =>
            {
                match value.value() {
                    "true" | "1" => Some(true),
                    "false" | "0" => Some(false),
                    _ => None,
                }
            }
            _ => None,
        })
    }
    pub(crate) fn literal(&self, s: &str, p: &str) -> Option<String> {
        self.terms(s, p).iter().find_map(|v| match v {
            RdfTerm::Literal(v) => Some(v.value().into()),
            _ => None,
        })
    }
    pub(crate) fn has(&self, s: &str, p: &str, o: &str) -> bool {
        self.iris(s, p).iter().any(|v| v == o)
    }
    pub(crate) fn typed(&self, s: &str, local: &str) -> bool {
        self.types(s).iter().any(|class| class == local)
    }
    pub(crate) fn types(&self, s: &str) -> Vec<String> {
        let mut classes = std::collections::BTreeSet::new();
        for iri in self.iris(s, RDF_TYPE) {
            if let Some(local) = iri.strip_prefix(S223) {
                classes.insert(local.to_owned());
                classes.extend(
                    s223_model::class_ancestors(local)
                        .iter()
                        .map(|v| (*v).to_owned()),
                );
            }
        }
        classes.into_iter().collect()
    }
    pub(crate) fn label(&self, s: &str) -> String {
        self.literal(s, "http://www.w3.org/2000/01/rdf-schema#label")
            .unwrap_or_else(|| s.rsplit(['#', '/', ':']).next().unwrap_or(s).into())
    }
    pub(crate) fn inverse(&self, p: &str, o: &str) -> Vec<String> {
        self.inverse
            .get(p)
            .and_then(|objects| objects.get(o))
            .cloned()
            .unwrap_or_default()
    }
}
