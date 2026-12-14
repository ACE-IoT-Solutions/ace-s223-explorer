//! Small typed graph query helpers for configuration recognition.
use s223_rdf::{Graph, QueryResults, RdfTerm};
use std::collections::BTreeSet;
pub(super) fn rows(graph: &Graph, select: &str, pattern: &str) -> Result<Vec<Vec<String>>, String> {
    let query=format!("PREFIX s223:<{}> PREFIX qudt:<http://qudt.org/schema/qudt/> PREFIX rdfs:<http://www.w3.org/2000/01/rdf-schema#> SELECT DISTINCT {select} WHERE {{ {pattern} }}",s223_rdf::S223_NS);
    let QueryResults::Solutions(rows) = graph.query(&query).map_err(|e| e.to_string())? else {
        return Err("Expected graph query solutions".into());
    };
    rows.map(|row| {
        row.map_err(|e| e.to_string()).map(|row| {
            row.iter()
                .map(|(_, term)| match term {
                    RdfTerm::NamedNode(node) => node.as_str().into(),
                    RdfTerm::Literal(v) => v.value().into(),
                    other => other.to_string(),
                })
                .collect()
        })
    })
    .collect()
}
pub(super) fn ids(graph: &Graph, pattern: &str) -> Result<Vec<String>, String> {
    Ok(rows(graph, "?item", pattern)?
        .into_iter()
        .filter_map(|r| r.into_iter().next())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect())
}
pub(super) fn label(graph: &Graph, iri: &str) -> String {
    ids(graph, &format!("<{iri}> rdfs:label ?item"))
        .ok()
        .and_then(|v| v.into_iter().next())
        .unwrap_or_else(|| iri.rsplit(['#', '/', ':']).next().unwrap_or(iri).into())
}
pub(super) fn descendants(graph: &Graph, owner: &str, kind: &str) -> Result<Vec<String>, String> {
    ids(
        graph,
        &format!("<{owner}> (s223:contains|s223:hasMember)+ ?item. ?item a s223:{kind}"),
    )
}
