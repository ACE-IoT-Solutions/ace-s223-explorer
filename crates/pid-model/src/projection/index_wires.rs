//! The standard connector join evaluated against one exact RDF snapshot.
use super::*;
const S: &str = "http://data.ashrae.org/S231#";
const R: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
fn resource(value: &RdfTerm) -> Option<String> {
    matches!(value, RdfTerm::NamedNode(_) | RdfTerm::BlankNode(_)).then(|| term(value))
}
pub(super) fn read(
    index: &index::Index,
    graph: &Graph,
) -> Result<Vec<Vec<Option<RdfTerm>>>, Vec<Diagnostic>> {
    // Well-formed S231 connector labels are strings. Retain the original
    // evaluator's RDF term ordering for malformed/legacy mixed-type labels.
    for direction in ["Input", "Output"] {
        for (_, ports) in index.links(&format!("{S}has{direction}")) {
            for port in ports {
                if let Some(port) = resource(port) {
                    if index.terms(&port,&format!("{S}label")).iter().any(|label| !matches!(label,RdfTerm::Literal(value) if value.datatype().as_str()=="http://www.w3.org/2001/XMLSchema#string")) {
                        return query(graph);
                    }
                }
            }
        }
    }
    let mut rows = BTreeMap::new();
    for (from, outputs) in index.links(&format!("{S}hasOutput")) {
        for out in outputs {
            let Some(out_id) = resource(out) else {
                continue;
            };
            for input in index.terms(&out_id, &format!("{S}isConnectedTo")) {
                let Some(input_id) = resource(input) else {
                    continue;
                };
                for to in index.inverse_iri(&format!("{S}hasInput"), &input_id) {
                    for signal in index.terms(&out_id, &format!("{R}value")) {
                        if !index
                            .terms(&input_id, &format!("{R}value"))
                            .contains(signal)
                        {
                            continue;
                        }
                        let mut annotations = Vec::new();
                        for statement in index.inverse_iri(&format!("{R}subject"), &out_id) {
                            if index.terms(&statement,&format!("{R}predicate")).iter().any(|value|matches!(value,RdfTerm::NamedNode(node) if node.as_str()==format!("{S}isConnectedTo")))
                                && index
                                    .terms(&statement, &format!("{R}object"))
                                    .contains(input)
                            {
                                annotations.extend(
                                    index
                                        .terms(&statement, &format!("{APP_NS}wireId"))
                                        .iter()
                                        .cloned()
                                        .map(Some),
                                );
                            }
                        }
                        if annotations.is_empty() {
                            annotations.push(None);
                        }
                        for output_label in index.terms(&out_id, &format!("{S}label")) {
                            for input_label in index.terms(&input_id, &format!("{S}label")) {
                                for annotation in &annotations {
                                    let row = vec![
                                        index.subject(from),
                                        Some(output_label.clone()),
                                        index.subject(&to),
                                        Some(input_label.clone()),
                                        Some(signal.clone()),
                                        annotation.clone(),
                                    ];
                                    // DISTINCT uses full RDF terms, including literal types and
                                    // language. The key also supplies the query's first four
                                    // ORDER BY fields; only otherwise-unspecified ties are ordered.
                                    let identity = row
                                        .iter()
                                        .map(|value| value.as_ref().map(ToString::to_string))
                                        .collect::<Vec<_>>();
                                    let order = row
                                        .iter()
                                        .take(4)
                                        .map(|value| value.as_ref().map(term).unwrap_or_default())
                                        .collect::<Vec<_>>();
                                    rows.entry((order, identity)).or_insert(row);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(rows.into_values().collect())
}
fn query(graph: &Graph) -> Result<Vec<Vec<Option<RdfTerm>>>, Vec<Diagnostic>> {
    rows(graph,&format!("SELECT DISTINCT ?from ?output ?to ?input ?signal ?wireId WHERE {{ ?from <{S}hasOutput> ?out. ?out <{S}label> ?output; <{S}isConnectedTo> ?in; <{R}value> ?signal. ?to <{S}hasInput> ?in. ?in <{S}label> ?input; <{R}value> ?signal. OPTIONAL {{ ?statement <{R}subject> ?out; <{R}predicate> <{S}isConnectedTo>; <{R}object> ?in; <{APP_NS}wireId> ?wireId }} }} ORDER BY ?from ?output ?to ?input"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_join_matches_standard_query_including_optional_ids_and_fanout() {
        let doc = parse(include_str!(
            "../../../../examples/sequence-fan-pressure.json"
        ))
        .unwrap();
        let graph = compile(&doc).unwrap().application_union().unwrap();
        let indexed = read(&index::Index::new(&graph).unwrap(), &graph).unwrap();
        let queried=rows(&graph,&format!("SELECT DISTINCT ?from ?output ?to ?input ?signal ?wireId WHERE {{ ?from <{S}hasOutput> ?out. ?out <{S}label> ?output; <{S}isConnectedTo> ?in; <{R}value> ?signal. ?to <{S}hasInput> ?in. ?in <{S}label> ?input; <{R}value> ?signal. OPTIONAL {{ ?statement <{R}subject> ?out; <{R}predicate> <{S}isConnectedTo>; <{R}object> ?in; <{APP_NS}wireId> ?wireId }} }} ORDER BY ?from ?output ?to ?input")).unwrap();
        assert!(!indexed.is_empty());
        assert_eq!(indexed, queried);
    }
}
