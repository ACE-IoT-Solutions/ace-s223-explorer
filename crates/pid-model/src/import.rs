use super::*;

/// Lossless project recovery or preserved read-only RDF import.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    /// Exact editable source document when its graph can be recovered without dropping semantics.
    pub project: Option<ProjectDocument>,
    /// Normalized imported RDF, including all input graph triples; absent on parse failure.
    pub turtle: Option<String>,
    /// Complete TriG dataset, retaining named application metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub dataset: Option<String>,
    /// Information about preservation, unsupported editing, or parse failures.
    pub diagnostics: Vec<Diagnostic>,
}
/// Import Turtle without silently reducing arbitrary RDF to the editor's supported templates.
/// Project exports carry an application source document. It is recovered only when recompiling it
/// yields the same complete RDF graph. Otherwise the full RDF is retained for read-only inspection.
pub fn import_turtle(input: &str) -> ImportResult {
    let graph = match s223_rdf::Graph::new().and_then(|graph| graph.load_trig(input).map(|_| graph))
    {
        Ok(graph) => graph,
        Err(error) => {
            return ImportResult {
                project: None,
                turtle: None,
                dataset: None,
                diagnostics: vec![diag(
                    "InvalidTurtle",
                    Severity::Error,
                    error.to_string(),
                    vec![],
                )],
            }
        }
    };
    let turtle = match graph.to_turtle() {
        Ok(turtle) => turtle,
        Err(error) => {
            return ImportResult {
                project: None,
                turtle: None,
                dataset: None,
                diagnostics: vec![diag(
                    "RdfSerialization",
                    Severity::Error,
                    error.to_string(),
                    vec![],
                )],
            }
        }
    };
    if let Some(project) = source_project_from_graph(&graph) {
        if let Ok(compiled) = compile(&project) {
            if compiled.isomorphic(&graph) {
                return ImportResult {
                    project: Some(project),
                    turtle: Some(turtle),
                    dataset: graph.to_trig().ok(),
                    diagnostics: vec![],
                };
            }
        }
    }
    match crate::retained_rdf::recover(&graph) {
        Ok((project, diagnostics)) => ImportResult {
            project: Some(project),
            turtle: Some(turtle),
            dataset: graph.to_trig().ok(),
            diagnostics,
        },
        Err(diagnostics) => ImportResult {
            project: None,
            turtle: Some(turtle),
            dataset: graph.to_trig().ok(),
            diagnostics,
        },
    }
}

/// Recover a project document carried in source metadata without claiming RDF losslessness.
/// Callers that use this candidate must verify the complete asserted/inferred projection separately.
pub fn project_from_turtle(input: &str) -> Option<ProjectDocument> {
    let graph = s223_rdf::Graph::new().ok()?;
    graph.load_trig(input).ok()?;
    source_project_from_graph(&graph)
}

fn source_project_from_graph(graph: &s223_rdf::Graph) -> Option<ProjectDocument> {
    let candidates = graph
        .query(&format!(
            "SELECT ?source WHERE {{ {{ ?s <{APP_NS}sourceProject> ?source }} UNION {{ GRAPH <{APP_GRAPH}> {{ ?s <{APP_NS}sourceProject> ?source }} }} }}"
        ))
        .ok()?;
    let s223_rdf::QueryResults::Solutions(rows) = candidates else {
        return None;
    };
    let mut sources = rows
        .filter_map(Result::ok)
        .filter_map(|row| match row.get(0) {
            Some(s223_rdf::RdfTerm::Literal(source)) => Some(source.value().to_owned()),
            _ => None,
        });
    let source = sources.next()?;
    if sources.next().is_some() {
        return None;
    }
    parse(&source).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compiled_project_recovers_layout_and_semantics_losslessly() {
        let source = parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
        let turtle = compile(&source).unwrap().to_trig().unwrap();
        let imported = import_turtle(&turtle);
        assert!(
            imported.diagnostics.is_empty(),
            "{:?}",
            imported.diagnostics
        );
        assert_eq!(
            stable_json(&source).unwrap(),
            stable_json(&imported.project.unwrap()).unwrap()
        );
    }
    #[test]
    fn arbitrary_or_modified_rdf_is_preserved_instead_of_silently_lost() {
        let input =
            "<urn:unsupported:resource> <urn:unknown:predicate> [ <urn:another:predicate> 2 ] .";
        let imported = import_turtle(input);
        assert!(imported.project.is_none());
        assert!(imported.turtle.unwrap().contains("urn:unknown:predicate"));
        let source = parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
        let mut turtle = compile(&source).unwrap().to_trig().unwrap();
        turtle.push_str("\n<urn:extra:resource> <urn:extra:predicate> true .");
        let imported = import_turtle(&turtle);
        let editable = imported
            .project
            .expect("known S223 content remains editable");
        assert!(editable.rdf_source.is_some());
        assert!(compile(&editable)
            .unwrap()
            .to_turtle()
            .unwrap()
            .contains("urn:extra:resource"));
    }
    #[test]
    fn malformed_turtle_returns_structured_failure() {
        let result = import_turtle("broken");
        assert!(result.turtle.is_none());
        assert_eq!(result.diagnostics[0].code, "InvalidTurtle");
    }
}
