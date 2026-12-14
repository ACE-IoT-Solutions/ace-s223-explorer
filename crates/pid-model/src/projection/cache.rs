//! Reuse identical RDF projection work across independent consumers of one revision.
use super::*;
use std::cell::RefCell;
use std::collections::VecDeque;
thread_local! {
    static ENTRIES:RefCell<VecDeque<(Vec<String>,GraphProjection)>>=const{RefCell::new(VecDeque::new())};
    #[cfg(test)] static READS:RefCell<usize>=const{RefCell::new(0)};
}
pub(super) fn project(graph: &Graph) -> Result<GraphProjection, Vec<Diagnostic>> {
    // Exact dataset terms, including named graphs, literal lexical forms and
    // blank-node identities. No hash collisions or approximate fingerprints.
    let mut key = graph
        .store()
        .iter()
        .map(|q| q.map(|q| q.to_string()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| {
            vec![diag(
                "GraphProjection",
                Severity::Error,
                e.to_string(),
                vec![],
            )]
        })?;
    key.sort_unstable();
    if let Some(value) = ENTRIES.with(|cache| {
        cache
            .borrow()
            .iter()
            .find(|(input, _)| *input == key)
            .map(|(_, value)| value.clone())
    }) {
        return Ok(value);
    }
    #[cfg(test)]
    READS.with(|count| *count.borrow_mut() += 1);
    let value = super::read_graph(graph, None)?;
    ENTRIES.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.push_back((key, value.clone()));
        while cache.len() > 2 {
            cache.pop_front();
        }
    });
    Ok(value)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn clear() {
        ENTRIES.with(|cache| cache.borrow_mut().clear());
        READS.with(|count| *count.borrow_mut() = 0);
    }
    fn reads() -> usize {
        READS.with(|count| *count.borrow())
    }
    #[test]
    fn exact_revision_reuse_preserves_independent_mutation_and_invalidates_changed_facts() {
        clear();
        let document =
            crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap();
        let graph = crate::compile(&document).unwrap();
        let mut first = crate::project_graph(&graph, None).unwrap();
        let expected = first.document.clone();
        first.document.equipment.clear();
        first
            .graph
            .load_turtle("<urn:cache:mutated> <urn:cache:value> 1 .")
            .unwrap();
        let second = crate::project_graph(&graph, None).unwrap();
        assert_eq!(second.document, expected);
        assert_eq!(reads(), 1);
        assert!(!matches!(
            second.graph.query("ASK {<urn:cache:mutated> ?p ?o}"),
            Ok(QueryResults::Boolean(true))
        ));
        graph.load_turtle("<urn:cache:external> <urn:cache:literal> \"01\"^^<http://www.w3.org/2001/XMLSchema#integer> .").unwrap();
        crate::project_graph(&graph, None).unwrap();
        assert_eq!(reads(), 2);
        graph.load_trig("<urn:cache:named> {<urn:cache:external> <urn:cache:literal> \"1\"^^<http://www.w3.org/2001/XMLSchema#integer> .}").unwrap();
        crate::project_graph(&graph, None).unwrap();
        assert_eq!(reads(), 3);
        assert_eq!(ENTRIES.with(|cache| cache.borrow().len()), 2);
        crate::project_graph(&graph, Some(&document)).unwrap();
        assert_eq!(reads(), 3);
    }
    #[test]
    fn insertion_order_does_not_change_the_exact_revision_key() {
        clear();
        let a = Graph::new().unwrap();
        let b = Graph::new().unwrap();
        a.load_turtle("<urn:cache:fan> a <http://data.ashrae.org/standard223#Fan>; <http://www.w3.org/2000/01/rdf-schema#label> \"Fan\".").unwrap();
        b.load_turtle("<urn:cache:fan> <http://www.w3.org/2000/01/rdf-schema#label> \"Fan\"; a <http://data.ashrae.org/standard223#Fan>.").unwrap();
        crate::project_graph(&a, None).unwrap();
        crate::project_graph(&b, None).unwrap();
        assert_eq!(reads(), 1);
    }
}
