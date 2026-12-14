use pid_model::{Diagnostic, ProjectDocument};

// Ordinary projects avoid source inspection. Generated controls are refreshed
// at the native compilation boundary, including consumers outside the editor.
pub(crate) fn refresh(document: ProjectDocument) -> (ProjectDocument, Vec<Diagnostic>) {
    if !document
        .generated_controls
        .iter()
        .flatten()
        .any(|source| !source.detached)
    {
        return (document, vec![]);
    }
    let refreshed = s223_g36::refresh_generated_controls(&document);
    (
        refreshed.document.unwrap_or(document),
        refreshed.diagnostics,
    )
}

// Keep runtime-facing diagnostics on the same RDF identities as layer lineage.
// Unknown connector names remain diagnostic text; they are never invented IRIs.
pub(crate) fn qualify(document: &ProjectDocument, diagnostics: &mut [Diagnostic]) {
    for diagnostic in diagnostics {
        for target in &mut diagnostic.targets {
            if pid_model::resource_exists(document, target)
                || document.properties.iter().any(|p| p.id == *target)
                || document.function_blocks.iter().any(|f| f.id == *target)
            {
                *target = pid_model::resource_iri(document, target);
            }
        }
    }
}

// RDF compilation succeeded even if the semantic evaluator could not finish.
// Retain asserted data for inspection without claiming a validated export.
pub(crate) fn semantic_failure(
    document: ProjectDocument,
    graph: &s223_rdf::Graph,
    mut refresh_diagnostics: Vec<Diagnostic>,
    diagnostic: Diagnostic,
) -> String {
    let mut diagnostics = pid_model::validate(&document);
    diagnostics.append(&mut refresh_diagnostics);
    diagnostics.push(diagnostic);
    qualify(&document, &mut diagnostics);
    serde_json::json!({
        "document": document,
        "diagnostics": diagnostics,
        "dataset": graph.to_trig().ok(),
        "turtle": null,
        "semanticConformance": "incomplete",
        "semantic": null
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn semantic_failure_keeps_compiled_assertions_and_named_diagnostics_without_conformance() {
        let document =
            pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap();
        let graph = pid_model::compile_layers(&document).unwrap();
        let diagnostic = Diagnostic {
            layer: None,
            code: "SemanticEngineFailure".into(),
            severity: pid_model::Severity::Error,
            message: "Evaluator unavailable".into(),
            targets: vec![],
        };
        let refresh = Diagnostic {
            layer: None,
            code: "MissingRequiredPoint".into(),
            severity: pid_model::Severity::Error,
            message: "Source binding needs repair".into(),
            targets: vec!["ahu".into()],
        };
        let result: serde_json::Value = serde_json::from_str(&semantic_failure(
            document.clone(),
            &graph,
            vec![refresh],
            diagnostic,
        ))
        .unwrap();
        assert_eq!(result["document"], serde_json::to_value(&document).unwrap());
        assert_eq!(result["dataset"], graph.to_trig().unwrap());
        assert!(result["turtle"].is_null());
        assert!(result["semantic"].is_null());
        assert_eq!(result["semanticConformance"], "incomplete");
        let diagnostics = result["diagnostics"].as_array().unwrap();
        assert!(diagnostics
            .iter()
            .any(|d| d["code"] == "SemanticEngineFailure"));
        assert!(diagnostics
            .iter()
            .any(|d| d["code"] == "MissingRequiredPoint"
                && d["targets"][0] == pid_model::resource_iri(&document, "ahu")));
    }
}
