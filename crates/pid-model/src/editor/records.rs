//! Mechanical record access and native identity allocation for edit commands.
use super::types::{EditorKind, EditorTarget};
use crate::{Diagnostic, Severity};
use serde_json::{json, Value};
use std::collections::BTreeSet;

pub(super) fn error(code: &str, message: impl Into<String>, ids: Vec<String>) -> Diagnostic {
    Diagnostic {
        layer: None,
        code: code.into(),
        severity: Severity::Error,
        message: message.into(),
        targets: ids,
    }
}
pub(super) fn target(kind: EditorKind, id: impl Into<String>) -> EditorTarget {
    EditorTarget {
        kind,
        id: id.into(),
        owner: None,
    }
}
pub(super) fn section(kind: &EditorKind) -> Option<&'static str> {
    match kind {
        EditorKind::Equipment => Some("equipment"),
        EditorKind::Connection => Some("connections"),
        EditorKind::Property => Some("properties"),
        EditorKind::Sensor => Some("sensors"),
        EditorKind::Control => Some("functionBlocks"),
        EditorKind::ControlWire => Some("functionWires"),
        EditorKind::Space => Some("zones"),
        EditorKind::System => Some("systems"),
        EditorKind::SemanticZone => Some("semanticZones"),
        EditorKind::BrickContainer => Some("brickContainers"),
        EditorKind::BrickGroup => Some("brickGroups"),
        _ => None,
    }
}
pub(super) fn rows<'a>(document: &'a Value, key: &str) -> &'a [Value] {
    document
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}
pub(super) fn rows_mut<'a>(document: &'a mut Value, key: &str) -> &'a mut Vec<Value> {
    if !document.get(key).is_some_and(Value::is_array) {
        document[key] = json!([]);
    }
    document[key].as_array_mut().expect("initialized array")
}
pub(super) fn id(record: &Value) -> &str {
    record["id"].as_str().unwrap_or("")
}
pub(super) fn find<'a>(document: &'a Value, kind: &EditorKind, key: &str) -> Option<&'a Value> {
    rows(document, section(kind)?)
        .iter()
        .find(|record| id(record) == key)
}
pub(super) fn record_mut<'a>(
    document: &'a mut Value,
    target: &EditorTarget,
) -> Result<&'a mut Value, Diagnostic> {
    if target.kind == EditorKind::Project {
        return Ok(&mut document["project"]);
    }
    if target.kind == EditorKind::Port {
        let owner = target.owner.as_deref().ok_or_else(|| {
            error(
                "EditorMissingPortOwner",
                "Choose the equipment that owns this connection point.",
                vec![target.id.clone()],
            )
        })?;
        let equipment = rows_mut(document, "equipment")
            .iter_mut()
            .find(|record| id(record) == owner)
            .ok_or_else(|| {
                error(
                    "EditorMissingTarget",
                    "The equipment is no longer in this model.",
                    vec![owner.into()],
                )
            })?;
        return equipment["ports"]
            .as_array_mut()
            .and_then(|ports| ports.iter_mut().find(|port| id(port) == target.id))
            .ok_or_else(|| {
                error(
                    "EditorMissingTarget",
                    "The connection point is no longer in this model.",
                    vec![owner.into(), target.id.clone()],
                )
            });
    }
    let key = section(&target.kind).expect("record entity kind");
    rows_mut(document, key)
        .iter_mut()
        .find(|record| id(record) == target.id)
        .ok_or_else(|| {
            error(
                "EditorMissingTarget",
                "This record is no longer in the model.",
                vec![target.id.clone()],
            )
        })
}
pub(super) fn all_ids(document: &Value) -> BTreeSet<String> {
    document
        .as_object()
        .into_iter()
        .flat_map(|object| object.values())
        .filter_map(Value::as_array)
        .flat_map(|records| records.iter())
        .filter_map(|record| record.get("id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}
pub(super) fn allocate(base: &str, used: &BTreeSet<String>) -> String {
    let mut normalized = String::new();
    let mut separator = false;
    for ch in base.to_ascii_lowercase().chars() {
        if ch.is_ascii_alphanumeric() || "._~-".contains(ch) {
            normalized.push(ch);
            separator = false;
        } else if !separator {
            normalized.push('-');
            separator = true;
        }
    }
    if normalized.is_empty() {
        normalized = "item".into();
    }
    if !normalized.starts_with(|ch: char| ch.is_ascii_alphabetic()) {
        normalized = format!("item-{normalized}");
    }
    let mut candidate = normalized.clone();
    let mut index = 2;
    while used.contains(&candidate) {
        candidate = format!("{normalized}-{index}");
        index += 1;
    }
    candidate
}
pub(super) fn requested_id(
    document: &Value,
    requested: Option<&str>,
    base: &str,
) -> Result<String, Diagnostic> {
    let used = all_ids(document);
    if let Some(requested) = requested {
        if !crate::valid_id(requested) || used.contains(requested) {
            return Err(error(
                "EditorInvalidId",
                "Choose a valid identifier that is not already used.",
                vec![requested.into()],
            ));
        }
        return Ok(requested.into());
    }
    Ok(allocate(base, &used))
}
pub(super) fn string(value: &Value) -> Result<&str, Diagnostic> {
    value.as_str().ok_or_else(|| {
        error(
            "EditorInvalidValue",
            "This field requires a text value.",
            vec![],
        )
    })
}
pub(super) fn nullable_string(value: &Value) -> Result<Option<&str>, Diagnostic> {
    if value.is_null() {
        Ok(None)
    } else {
        string(value).map(|text| (!text.is_empty()).then_some(text))
    }
}
