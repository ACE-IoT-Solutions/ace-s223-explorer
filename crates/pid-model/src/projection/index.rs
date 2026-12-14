//! One immutable RDF term index for a projection snapshot, never a model approximation.
use super::*;
#[derive(Default)]
pub(super) struct Index {
    subjects: BTreeMap<String, RdfTerm>,
    outgoing: BTreeMap<String, BTreeMap<String, Vec<RdfTerm>>>,
    incoming: BTreeMap<String, BTreeMap<String, BTreeSet<String>>>,
    pub has_legacy_bindings: bool,
}
impl Index {
    pub fn new(graph: &Graph) -> Result<Self, Vec<Diagnostic>> {
        let mut result = Self::default();
        for quad in graph.store().iter() {
            let quad = quad.map_err(|error| {
                vec![diag(
                    "GraphProjection",
                    Severity::Error,
                    error.to_string(),
                    vec![],
                )]
            })?;
            if !quad.graph_name.is_default_graph() {
                continue;
            }
            let subject = quad.subject.to_string().trim_matches(['<', '>']).to_owned();
            result
                .subjects
                .entry(subject.clone())
                .or_insert_with(|| quad.subject.clone().into());
            let predicate = quad.predicate.as_str().to_owned();
            if predicate == "http://www.w3.org/1999/02/22-rdf-syntax-ns#predicate"
                && matches!(&quad.object,RdfTerm::NamedNode(value) if [format!("{NS}hasInput"),format!("{NS}hasOutput")].contains(&value.as_str().to_owned()))
            {
                result.has_legacy_bindings = true;
            }
            result
                .incoming
                .entry(predicate.clone())
                .or_default()
                .entry(quad.object.to_string())
                .or_default()
                .insert(subject.clone());
            result
                .outgoing
                .entry(subject)
                .or_default()
                .entry(predicate)
                .or_default()
                .push(quad.object);
        }
        Ok(result)
    }
    pub fn subject(&self, id: &str) -> Option<RdfTerm> {
        self.subjects.get(id).cloned()
    }
    pub fn links<'a>(
        &'a self,
        predicate: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a [RdfTerm])> + 'a {
        self.outgoing.iter().filter_map(move |(subject, fields)| {
            fields
                .get(predicate)
                .map(|values| (subject.as_str(), values.as_slice()))
        })
    }
    pub fn terms(&self, subject: &str, predicate: &str) -> &[RdfTerm] {
        self.outgoing
            .get(subject)
            .and_then(|predicates| predicates.get(predicate))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
    pub fn values(&self, subject: &str, predicate: &str) -> Result<Vec<String>, Vec<Diagnostic>> {
        let mut result = self
            .terms(subject, predicate)
            .iter()
            .map(term)
            .collect::<Vec<_>>();
        result.sort();
        result.dedup();
        Ok(result)
    }
    pub fn one(&self, subject: &str, predicate: &str) -> Option<String> {
        self.values(subject, predicate).ok()?.into_iter().next()
    }
    pub fn inverse_iri(&self, predicate: &str, iri: &str) -> Vec<String> {
        let key = if iri.starts_with("_:") {
            iri.to_owned()
        } else {
            format!("<{iri}>")
        };
        self.incoming
            .get(predicate)
            .and_then(|targets| targets.get(&key))
            .map(|subjects| subjects.iter().cloned().collect())
            .unwrap_or_default()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_lookups_preserve_query_values_and_exact_typed_terms() {
        let graph = Graph::new().unwrap();
        graph
            .load_trig(
                r#"
            @prefix x: <http://www.w3.org/2001/XMLSchema#>.
            <urn:subject> <urn:value> "01"^^x:integer,"1"^^x:integer,"1",<urn:object>.
            <urn:subject> <urn:links> <urn:object>.
            <urn:other> <urn:links> "urn:object".
            <urn:named> { <urn:subject> <urn:value> "hidden". }
        "#,
            )
            .unwrap();
        let index = Index::new(&graph).unwrap();
        assert_eq!(
            index.values("urn:subject", "urn:value").unwrap(),
            values(&graph, "urn:subject", "urn:value").unwrap()
        );
        assert_eq!(index.terms("urn:subject", "urn:value").len(), 4);
        assert_eq!(
            index.inverse_iri("urn:links", "urn:object"),
            vec!["urn:subject"]
        );
        assert!(!index
            .values("urn:subject", "urn:value")
            .unwrap()
            .contains(&"hidden".into()));
    }
    #[test]
    fn independent_snapshot_rebuilds_after_a_model_change() {
        let graph = Graph::new().unwrap();
        graph.load_turtle("<urn:s> <urn:p> 1.").unwrap();
        let before = Index::new(&graph).unwrap();
        graph.load_turtle("<urn:s> <urn:p> 2.").unwrap();
        let after = Index::new(&graph).unwrap();
        assert_eq!(before.values("urn:s", "urn:p").unwrap(), vec!["1"]);
        assert_eq!(after.values("urn:s", "urn:p").unwrap(), vec!["1", "2"]);
    }
}
