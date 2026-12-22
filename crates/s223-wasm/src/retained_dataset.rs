//! Worker-owned immutable datasets. Handles never outlive their worker registry.
use pid_model::{Diagnostic, Severity};
use s223_rdf::Graph;
use s223_shacl::SemanticReport;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
use wasm_bindgen::prelude::*;

const CAPACITY: usize = 3;
struct Snapshot {
    source: String,
    prepared: Result<(Graph, SemanticReport), Diagnostic>,
}
#[derive(Default)]
struct Registry {
    sequence: u64,
    session: Option<String>,
    entries: BTreeMap<u64, Rc<Snapshot>>,
}
thread_local! {
    static REGISTRY: RefCell<Registry> = RefCell::new(Registry::default());
}
fn busy() -> Diagnostic {
    Diagnostic {
        layer: None,
        code: "DatasetRegistryBusy".into(),
        message: "The worker dataset registry is already in use".into(),
        severity: Severity::Error,
        targets: vec![],
    }
}
pub(crate) fn prepared(source: &str) -> Result<Option<(Graph, SemanticReport)>, Diagnostic> {
    REGISTRY.with(|registry| {
        let registry = registry.try_borrow().map_err(|_| busy())?;
        registry
            .entries
            .values()
            .find(|entry| entry.source == source)
            .map(|entry| entry.prepared.clone())
            .transpose()
    })
}

fn handle_id(handle: &str, registry: &Registry) -> Result<u64, String> {
    let (session, value) = handle.rsplit_once(':').ok_or("InvalidDatasetHandle")?;
    let id = value.parse::<u64>().map_err(|_| "InvalidDatasetHandle")?;
    if id == 0 || id.to_string() != value {
        return Err("InvalidDatasetHandle".into());
    }
    if registry.session.as_deref() != Some(session) {
        return Err("UnknownDatasetHandle: handle belongs to another worker session".into());
    }
    Ok(id)
}

/// Retain an immutable dataset preparation outcome in this worker.
/// Invalid RDF retains its diagnostic so consumers preserve their original error contracts.
///
/// # Errors
/// Returns an error for an invalid session, busy/full registry or exhausted handle IDs.
/// The registry never evicts a caller's live handle implicitly.
#[wasm_bindgen]
pub fn retain_dataset(source: &str, session: &str) -> Result<String, String> {
    if session.is_empty()
        || session.len() > 64
        || !session
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err("InvalidDatasetSession".into());
    }
    REGISTRY.with(|registry| {
        let registry = registry.try_borrow().map_err(|_| busy().message)?;
        if registry
            .session
            .as_deref()
            .is_some_and(|owner| owner != session)
        {
            return Err("DatasetSessionMismatch: restart the worker for a new session".to_owned());
        }
        if registry.entries.len() >= CAPACITY {
            return Err("DatasetRegistryFull: release an unused dataset first".to_owned());
        }
        Ok(())
    })?;
    let prepared = crate::graph_api::prepare(source);
    let accepted = prepared.is_ok();
    REGISTRY.with(|registry| {
        let mut registry = registry.try_borrow_mut().map_err(|_| busy().message)?;
        let id = registry
            .sequence
            .checked_add(1)
            .ok_or("DatasetHandleExhausted")?;
        registry.sequence = id;
        registry.session = Some(session.into());
        registry.entries.insert(
            id,
            Rc::new(Snapshot {
                source: source.into(),
                prepared,
            }),
        );
        Ok(serde_json::json!({"handle":format!("{session}:{id}"),"prepared":accepted}).to_string())
    })
}

/// Release a worker-owned dataset handle. IDs are never reused in this worker.
///
/// # Errors
/// Returns an error for malformed, released or unknown handles, or a busy registry.
#[wasm_bindgen]
pub fn release_dataset(handle: &str) -> Result<String, String> {
    let entry = REGISTRY.with(|registry| {
        let mut registry = registry.try_borrow_mut().map_err(|_| busy().message)?;
        let id = handle_id(handle, &registry)?;
        registry
            .entries
            .remove(&id)
            .ok_or_else(|| "UnknownDatasetHandle: dataset was released".to_owned())
    })?;
    crate::graph_api::forget_prepared(&entry.source)?;
    Ok(serde_json::json!({"released":true}).to_string())
}

/// Execute a supported graph operation using a retained dataset and remaining arguments.
/// Stateless exports remain available; the result and progress contracts are identical.
///
/// # Errors
/// Returns an error for stale handles, unsupported operations, malformed arguments
/// or registry contention. Input/semantic diagnostics retain the original operation's shape.
#[wasm_bindgen]
pub fn invoke_retained_dataset(
    handle: &str,
    operation: &str,
    args_json: &str,
) -> Result<String, String> {
    let entry = REGISTRY.with(|registry| {
        let registry = registry.try_borrow().map_err(|_| busy().message)?;
        let id = handle_id(handle, &registry)?;
        registry
            .entries
            .get(&id)
            .cloned()
            .ok_or_else(|| "UnknownDatasetHandle: dataset was released".to_owned())
    })?;
    let args: Vec<String> =
        serde_json::from_str(args_json).map_err(|e| format!("InvalidDatasetArguments: {e}"))?;
    let source = entry.source.as_str();
    match (operation, args.as_slice()) {
        ("workspace_manifests", []) => Ok(crate::workspace_manifests(source)),
        ("generate_workspace_layer", [layer, hints]) => {
            Ok(crate::generate_workspace_layer(source, layer, hints))
        }
        ("inspect_guideline36", []) => Ok(crate::inspect_guideline36(source)),
        ("simulate_from_graph", [request]) => {
            Ok(crate::graph_api::simulate_from_graph(source, request))
        }
        _ => Err(format!(
            "UnsupportedDatasetOperation: invalid operation or argument count for {operation}"
        )),
    }
}

#[cfg(test)]
#[path = "retained_dataset_tests.rs"]
mod tests;
