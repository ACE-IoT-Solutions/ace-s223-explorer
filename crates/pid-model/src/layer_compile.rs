//! Compile independent model layers even when authored controls are incomplete.
use crate::*;
/// Error codes belonging to authored control context rather than physical model compilation.
pub fn control_context_error(code: &str) -> bool {
    matches!(
        code,
        "MissingFunctionBinding"
            | "InvalidControlShape"
            | "InvalidControlParameter"
            | "UnknownFunctionPort"
            | "UnsupportedFunctionImplementation"
            | "InvalidActuationTarget"
            | "MissingBindingProperty"
            | "DuplicateBinding"
            | "MissingFunctionBlockEquipment"
            | "InvalidControlWire"
            | "ConflictingControlFacts"
    )
}
/// Compile the model independently; invalid control context remains explicit named-graph data.
/// Structural model errors still fail compilation. No invalid control graph is executed.
pub fn compile_layers(document: &ProjectDocument) -> Result<s223_rdf::Graph, Vec<Diagnostic>> {
    let mut errors: Vec<_> = validate(document)
        .into_iter()
        .filter(|d| d.severity == Severity::Error && control_context_error(&d.code))
        .collect();
    if errors.is_empty() {
        return compile(document);
    }
    for error in &mut errors {
        for target in &mut error.targets {
            if resource_exists(document, target)
                || document.properties.iter().any(|p| p.id == *target)
                || document.function_blocks.iter().any(|f| f.id == *target)
            {
                *target = resource_iri(document, target);
            }
        }
    }
    let mut physical = document.clone();
    physical.function_blocks.clear();
    physical.function_wires = None;
    let functions = document
        .function_blocks
        .iter()
        .map(|f| f.id.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    physical
        .properties
        .retain(|p| !functions.contains(p.owner.as_str()));
    let graph = compile(&physical)?;
    for function in &document.function_blocks {
        let iri = resource_iri(document, &function.id);
        graph
            .add_iri(
                &iri,
                "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                &format!("{}Function", s223_rdf::S223_NS),
            )
            .map_err(|e| {
                vec![diag(
                    "RdfError",
                    Severity::Error,
                    e.to_string(),
                    vec![iri.clone()],
                )]
            })?;
        if document
            .equipment
            .iter()
            .any(|e| e.id == function.equipment)
        {
            graph
                .add_iri(
                    &resource_iri(document, &function.equipment),
                    &format!("{}executes", s223_rdf::S223_NS),
                    &iri,
                )
                .map_err(|e| {
                    vec![diag(
                        "RdfError",
                        Severity::Error,
                        e.to_string(),
                        vec![iri.clone()],
                    )]
                })?;
        }
    }
    // Preserve the authored context and its exact diagnostics for control-layer repair.
    let context = format!("urn:pid:{}:control-context", document.project.id);
    graph
        .add_literal(
            &context,
            &format!("{APP_NS}controlErrors"),
            &serde_json::to_string(&errors).unwrap(),
        )
        .and_then(|_| {
            graph.add_literal(
                &context,
                &format!("{APP_NS}authoredFunctions"),
                &serde_json::to_string(&document.function_blocks).unwrap(),
            )
        })
        .and_then(|_| {
            graph.add_literal(
                &context,
                &format!("{APP_NS}authoredWires"),
                &serde_json::to_string(&document.function_wires).unwrap(),
            )
        })
        .and_then(|_| graph.isolate_namespace(APP_NS, APP_GRAPH))
        .map_err(|e| vec![diag("RdfError", Severity::Error, e.to_string(), vec![])])?;
    Ok(graph)
}
