//! Provenance and edit protection for mechanically source-generated control Functions.
use crate::*;
/// One imported sequence expansion, regenerated from model facts until explicitly detached.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct GeneratedControlSource {
    /// Actual Equipment/System resource IRI selecting this control.
    pub owner: String,
    /// Exact source sequence identifiers.
    pub sequence_ids: Vec<String>,
    /// SHA256 of the pinned source release/import provenance.
    pub source_hash: String,
    /// Exact source-root input Property IRIs, including topology-aggregated requests.
    #[serde(default)]
    pub input_properties: std::collections::BTreeMap<String, String>,
    /// Exact generated source output Property IRIs, keyed by sequenceId.port.
    #[serde(default)]
    pub output_properties: std::collections::BTreeMap<String, String>,
    /// Generated elementary Function identifiers in this editor project.
    pub function_ids: Vec<String>,
    /// Generated signal Property identifiers, excluding existing model observations/commands.
    pub property_ids: Vec<String>,
    /// Generated wires owned by the expansion.
    pub wire_ids: Vec<String>,
    /// Fingerprint of source model/configuration/design facts used for generation.
    pub model_fingerprint: String,
    /// Detached source remains ordinary authored control and is not regenerated.
    #[serde(default)]
    pub detached: bool,
    /// Generation intent remains active while required model facts are missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub suspended: Option<bool>,
    /// Persistent named prerequisites; stale generated Functions never execute while suspended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub suspension_diagnostics: Option<Vec<Diagnostic>>,
}
/// Whether an editor Function belongs to a protected generated sequence.
pub fn generated_function_read_only(document: &ProjectDocument, id: &str) -> bool {
    document
        .generated_controls
        .iter()
        .flatten()
        .any(|source| !source.detached && source.function_ids.iter().any(|f| f == id))
}
/// Reject direct edits to generated Functions/signals/wires until the owner is detached.
pub(crate) fn guard(
    document: &ProjectDocument,
    operation: &editor::EditorOperation,
) -> Result<(), Diagnostic> {
    let operation = serde_json::to_value(operation).expect("typed editor command");
    let op = operation["op"].as_str().unwrap_or("");
    if matches!(
        op,
        "new" | "create" | "paste" | "copy" | "wrapBrick" | "unwrapBrick"
    ) {
        return Ok(());
    }
    let protected = |id: &str| {
        document.generated_controls.iter().flatten().any(|source| {
            !source.detached
                && (source
                    .function_ids
                    .iter()
                    .chain(&source.property_ids)
                    .chain(&source.wire_ids))
                .any(|key| key == id)
        })
    };
    let mut targets = Vec::new();
    for value in [
        operation.get("functionId"),
        operation.get("id"),
        operation.get("target").and_then(|t| t.get("id")),
        operation.get("endpoint").and_then(|e| e.get("functionId")),
        operation.get("from").and_then(|e| e.get("functionId")),
        operation.get("to").and_then(|e| e.get("functionId")),
    ]
    .into_iter()
    .flatten()
    {
        if let Some(id) = value.as_str() {
            targets.push(id);
        }
    }
    if let Some(ids) = operation.get("ids").and_then(|v| v.as_array()) {
        targets.extend(ids.iter().filter_map(|v| v.as_str()));
    }
    if let Some(id) = targets.into_iter().find(|id| protected(id)) {
        return Err(diag("GeneratedControlReadOnly",Severity::Error,"This control is generated from the equipment model. Detach its sequence before editing blocks, parameters, bindings or wires.".into(),vec![id.into()]));
    }
    Ok(())
}
pub(crate) fn emit(
    document: &ProjectDocument,
    graph: &s223_rdf::Graph,
) -> Result<(), Vec<Diagnostic>> {
    for (index, source) in document.generated_controls.iter().flatten().enumerate() {
        let subject = format!("urn:pid:{}:generated-control:{index}", document.project.id);
        let iri = |v: &str| format!("<{v}>");
        let lit = |v: &str| serde_json::to_string(v).unwrap();
        let mut triples = vec![
            format!(
                "{} <{APP_NS}generatedControlFor> {}",
                iri(&subject),
                iri(&source.owner)
            ),
            format!(
                "{} <{APP_NS}sourceHash> {}",
                iri(&subject),
                lit(&source.source_hash)
            ),
            format!(
                "{} <{APP_NS}generatedControlRecord> {}",
                iri(&subject),
                lit(&serde_json::to_string(source).unwrap())
            ),
        ];
        // Executed source output roles are runtime context, not numeric design
        // values. Explicit RDF identities survive imported-resource renaming.
        for (role, property) in &source.output_properties {
            triples.push(format!(
                "{} <{APP_NS}runtimeParameterFor> {}",
                iri(property),
                lit(role)
            ));
            triples.push(format!(
                "{} <{APP_NS}runtimeParameterOwner> {}",
                iri(property),
                iri(&source.owner)
            ));
        }
        for property in &source.property_ids {
            triples.push(format!(
                "{} <{APP_NS}generatedProperty> {}",
                iri(&subject),
                iri(&resource_iri(document, property))
            ));
        }
        for function in &source.function_ids {
            triples.push(format!(
                "{} <{APP_NS}generatedFunction> {}",
                iri(&subject),
                iri(&resource_iri(document, function))
            ));
        }
        graph
            .load_trig(&format!(
                "<{APP_NS}metadata> {{ {} . }}",
                triples.join(" . ")
            ))
            .map_err(|e| {
                vec![diag(
                    "GeneratedControlMetadata",
                    Severity::Error,
                    e.to_string(),
                    vec![source.owner.clone()],
                )]
            })?;
    }
    Ok(())
}

/// Restore generation provenance from the named application graph, never from sourceProject JSON.
pub(crate) fn recover(graph: &s223_rdf::Graph, document: &mut ProjectDocument) -> Vec<Diagnostic> {
    let query=format!("SELECT DISTINCT ?record WHERE {{ {{ GRAPH <{APP_NS}metadata> {{ ?source <{APP_NS}generatedControlRecord> ?record }} }} UNION {{ ?source <{APP_NS}generatedControlRecord> ?record }} }}");
    let Ok(s223_rdf::QueryResults::Solutions(rows)) = graph.query(&query) else {
        return vec![];
    };
    let mut sources = Vec::new();
    let mut diagnostics = Vec::new();
    for row in rows.flatten() {
        if let Some(s223_rdf::RdfTerm::Literal(record)) = row.get(0) {
            match serde_json::from_str::<GeneratedControlSource>(record.value()){
            Ok(source) if source.function_ids.iter().all(|id|document.function_blocks.iter().any(|f|f.id==*id))=>sources.push(source),
            _=>diagnostics.push(diag("GeneratedControlMetadataUnavailable",Severity::Warning,"Imported control provenance cannot be matched to its actual Functions; the source assertions remain retained.".into(),vec![])),
        }
        }
    }
    if !sources.is_empty() {
        document.generated_controls = Some(sources);
    }
    diagnostics
}
