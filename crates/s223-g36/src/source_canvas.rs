//! Source CXF and exact S223 provenance for the shared ACE CDL viewer.
//! Layout, routing and artwork belong to the published diagram packages.
use crate::source_document;
use cdl_model::{Annotation, Document};
use pid_model::{Diagnostic, Severity};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// One exact inspected connector's S223 provenance. IDs use JSON path segments.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct G36SourceBinding {
    /// Exact JSON-encoded root-inclusive connector path.
    pub connector_id: String,
    /// Actual S223 Property resource.
    pub property_iri: String,
    /// Model-authored display label, preserved as plain text.
    pub label: String,
}
/// Read-only source data; the shared npm inspector and diagram packages own presentation.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct G36SourceCanvas {
    /// Canonical source CXF, with actual generated-instance assignments when attached.
    pub cxf_json: Option<String>,
    /// Exact selected instance path segments, excluding the root.
    pub scope_path: Vec<String>,
    /// Model Property aliases keyed by exact inspector connector ID.
    pub bindings: Vec<G36SourceBinding>,
    /// Exact inspector instance ID to attached S223 Function identifier.
    pub function_ids: BTreeMap<String, String>,
    /// Native source validation failures.
    pub diagnostics: Vec<Diagnostic>,
    /// Source definition or attached generated instance.
    pub mode: String,
    /// Validated source path for the selected instance, when available.
    pub instance_path: Option<String>,
    /// Actual selected assignments; empty for generic class interfaces.
    pub parameters: BTreeMap<String, s223_model::ControlValue>,
    /// Actual model-authored design settings for attached sequences.
    pub designer_values: Vec<crate::DesignValue>,
}
fn build(
    document: &Document,
    class_iri: &str,
    bindings: &BTreeMap<String, crate::canvas_context::PortBinding>,
    functions: &BTreeMap<String, String>,
    selected_path: Option<&str>,
) -> Result<G36SourceCanvas, String> {
    let class = document
        .library
        .classes
        .get(class_iri)
        .ok_or("Class is not in this source sequence library")?;
    let annotated_path = match class.meta.annotations.get("urn:ace:g36:sourcePath") {
        Some(Annotation::String(v)) => v.as_str(),
        _ => "",
    };
    let source_path = selected_path.unwrap_or(annotated_path);
    let instances = document.instances().map_err(|e| format!("{e:?}"))?;
    let selected = if source_path.is_empty() {
        None
    } else {
        let path = source_path
            .strip_prefix("root")
            .map(|suffix| format!("{}{suffix}", document.root.name))
            .ok_or("Invalid source instance path")?;
        Some(
            instances
                .iter()
                .find(|i| i.path.to_string() == path && i.class.id.0 == class_iri)
                .ok_or("Source path does not match the selected class")?,
        )
    };
    let parameters = selected
        .map(|i| {
            i.instance
                .assignments
                .iter()
                .map(|a| (a.name.clone(), s223_model::ControlValue::from_cdl(&a.value)))
                .collect()
        })
        .unwrap_or_default();
    let mut definition = document.clone();
    // An elementary class reference is an interface, not an invented runtime instance.
    if selected.is_none() {
        definition.root.class = class.id.clone();
        definition.root.assignments.clear();
    }
    let source = if selected.is_some() {
        document
    } else {
        &definition
    };
    let mut function_ids = BTreeMap::new();
    if selected.is_some() {
        for item in &instances {
            let path = format!(
                "root{}",
                item.path
                    .to_string()
                    .strip_prefix(&document.root.name)
                    .unwrap_or("")
            );
            if let Some(id) = functions.get(&path) {
                function_ids.insert(serde_json::to_string(&item.path.0).unwrap(), id.clone());
            }
        }
    }
    Ok(G36SourceCanvas {
        cxf_json: Some(cxf::to_json(source).map_err(|e| format!("{e:?}"))?),
        scope_path: selected.map(|i| i.path.0[1..].to_vec()).unwrap_or_default(),
        bindings: if selected.is_some() {
            crate::canvas_context::aliases(document, bindings)
        } else {
            vec![]
        },
        function_ids,
        diagnostics: vec![],
        mode: "source definition".into(),
        instance_path: (!source_path.is_empty()).then(|| source_path.to_owned()),
        parameters,
        designer_values: vec![],
    })
}
/// Export an imported composite or elementary class interface for shared inspection.
pub fn source_canvas(sequence: &str, class_iri: &str) -> G36SourceCanvas {
    match source_document(sequence, &BTreeMap::new()) {
        Ok(document) => render(
            &document,
            class_iri,
            &BTreeMap::new(),
            &BTreeMap::new(),
            None,
        ),
        Err(message) => failure(class_iri, message),
    }
}
pub(crate) fn render(
    document: &Document,
    class_iri: &str,
    bindings: &BTreeMap<String, crate::canvas_context::PortBinding>,
    functions: &BTreeMap<String, String>,
    selected_path: Option<&str>,
) -> G36SourceCanvas {
    match build(document, class_iri, bindings, functions, selected_path) {
        Ok(v) => v,
        Err(message) => failure(class_iri, message),
    }
}
pub(crate) fn failure(class_iri: &str, message: String) -> G36SourceCanvas {
    G36SourceCanvas {
        cxf_json: None,
        scope_path: vec![],
        bindings: vec![],
        function_ids: BTreeMap::new(),
        mode: "unavailable".into(),
        instance_path: None,
        parameters: BTreeMap::new(),
        designer_values: vec![],
        diagnostics: vec![Diagnostic {
            layer: Some("guideline36".into()),
            code: "Guideline36SourceDiagram".into(),
            severity: Severity::Error,
            message,
            targets: vec![class_iri.into()],
        }],
    }
}
