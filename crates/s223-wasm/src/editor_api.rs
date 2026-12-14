//! Cheap semantic editing worker boundary; graph validation is invoked separately.
use pid_model::editor::{EditorRequest, EditorTarget};
use wasm_bindgen::prelude::*;

fn selection(input: &str) -> Result<Option<EditorTarget>, String> {
    if input.trim().is_empty() {
        return Ok(None);
    }
    serde_json::from_str(input).map_err(|error| format!("InvalidEditorSelection: {error}"))
}

/// Return pinned catalogs, compatible QUDT metadata and native authoring presets.
#[wasm_bindgen]
pub fn editor_catalog() -> Result<String, String> {
    serde_json::to_string(&pid_model::editor::catalog()?).map_err(|error| error.to_string())
}

/// Return native geometry and a selected-target inspector without RDF/SHACL inference.
#[wasm_bindgen]
pub fn editor_state(
    document_json: &str,
    selection_json: &str,
    include_control_geometry_json: Option<String>,
) -> Result<String, String> {
    let document = pid_model::parse(document_json)?;
    let selection = selection(selection_json)?;
    serde_json::to_string(&if include_control_geometry_json
        .as_deref()
        .and_then(|v| serde_json::from_str::<bool>(v).ok())
        .unwrap_or(false)
    {
        pid_model::editor::state(&document, selection.as_ref())
    } else {
        pid_model::editor::state_without_controls(&document, selection.as_ref())
    })
    .map_err(|error| error.to_string())
}

/// Copy exact native editor targets into an opaque typed clipboard envelope.
#[wasm_bindgen]
pub fn editor_copy(document_json: &str, targets_json: &str) -> Result<String, String> {
    let document = pid_model::parse(document_json)?;
    if document.schema != pid_model::SCHEMA {
        return Err(format!("UnsupportedSchema: {}", document.schema));
    }
    let targets: Vec<EditorTarget> = serde_json::from_str(targets_json)
        .map_err(|error| format!("InvalidEditorSelection: {error}"))?;
    let (clipboard, diagnostics) = match pid_model::editor::editor_copy(&document, &targets) {
        Ok(clipboard) => (Some(clipboard), vec![]),
        Err(diagnostics) => (None, diagnostics),
    };
    serde_json::to_string(&serde_json::json!({"clipboard":clipboard,"diagnostics":diagnostics}))
        .map_err(|error| error.to_string())
}

/// Execute one atomic Rust command and return its document, diagnostics and snapshot.
#[wasm_bindgen]
pub fn editor_operation(
    request_json: &str,
    selection_json: &str,
    include_control_geometry_json: Option<String>,
) -> Result<String, String> {
    let request: EditorRequest = serde_json::from_str(request_json)
        .map_err(|error| format!("InvalidEditorRequest: {error}"))?;
    if request.document.schema != pid_model::SCHEMA {
        return Err(format!("UnsupportedSchema: {}", request.document.schema));
    }
    let selection = selection(selection_json)?;
    let include_controls = include_control_geometry_json
        .as_deref()
        .and_then(|v| serde_json::from_str::<bool>(v).ok())
        .unwrap_or(false);
    let mut response = if include_controls {
        pid_model::editor::operation(&request, selection.as_ref())
    } else {
        pid_model::editor::operation_without_controls(&request, selection.as_ref())
    };
    if response.applied
        && response
            .document
            .generated_controls
            .as_ref()
            .is_some_and(|sources| !sources.is_empty())
    {
        let refresh = s223_g36::refresh_generated_controls(&response.document);
        response.diagnostics.extend(refresh.diagnostics);
        if let Some(document) = refresh.document {
            response.document = document;
            response.state = if include_controls {
                pid_model::editor::state(
                    &response.document,
                    response.created.as_ref().or(selection.as_ref()),
                )
            } else {
                pid_model::editor::state_without_controls(
                    &response.document,
                    response.created.as_ref().or(selection.as_ref()),
                )
            };
        }
    }
    // Refresh can alter generated implementations even after a geometric edit.
    // Classify the final accepted document, never just the requested opcode.
    response.presentation_only = response.applied
        && !response
            .diagnostics
            .iter()
            .any(|d| d.severity == pid_model::Severity::Error)
        && pid_model::editor::same_execution_model(&request.document, &response.document);
    serde_json::to_string(&response).map_err(|error| error.to_string())
}

/// Prepare contextual sensor inputs from the actual document without mutating it.
#[wasm_bindgen]
pub fn editor_sensor_recipes(input: &str) -> Result<String, String> {
    let document = pid_model::parse(input)?;
    serde_json::to_string(&pid_model::editor::sensor_recipes(&document))
        .map_err(|error| error.to_string())
}
