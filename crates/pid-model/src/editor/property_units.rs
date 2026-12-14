//! Preserve the meaning of a stored numeric property when its authored unit is changed.
use super::records::{error, find, rows};
use super::EditorKind;
use crate::Diagnostic;
use serde_json::Value;
pub(super) fn converted_value(
    document: &Value,
    id: &str,
    next: &str,
) -> Result<Option<String>, Diagnostic> {
    let property = find(document, &EditorKind::Property, id).ok_or_else(|| {
        error(
            "EditorMissingTarget",
            "Choose an existing property.",
            vec![id.into()],
        )
    })?;
    let before = property["unit"].as_str().unwrap_or("");
    if before == next {
        return Ok(None);
    }
    let Some(text) = property["value"].as_str() else {
        return Ok(None);
    };
    let value = text.parse::<f64>().map_err(|_| {
        error(
            "EditorInvalidPropertyValue",
            "Correct the numeric value before changing its unit.",
            vec![id.into()],
        )
    })?;
    let kind = property["quantityKind"].as_str().unwrap_or("");
    let interval = s223_model::qudt::is_temperature_difference(kind)
        || rows(document, "properties")
            .iter()
            .any(|owner| owner["deadband"].as_str() == Some(id))
        || property["aspects"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .any(|aspect| {
                crate::vocabulary_iri(aspect) == crate::vocabulary_iri("Aspect-Deadband")
            });
    let converted = if interval {
        s223_model::qudt::convert_delta(value, before, next)
    } else {
        s223_model::qudt::convert_quantity(value, kind, before, next)
    }
    .map_err(|message| error("EditorUnitConversion", message, vec![id.into()]))?;
    Ok(Some(converted.to_string()))
}
