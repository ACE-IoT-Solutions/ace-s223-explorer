//! Checked-in typed composites imported automatically from Buildings Modelica sources.
use crate::parameters::Parameters;
use cdl_model::{DataType, Document, Value};
use serde_json::Value as Json;
use std::collections::BTreeMap;
/// Available source-imported sequence identifiers.
pub const SEQUENCES: &[&str] = &[
    "vav-reheat",
    "supply-temperature",
    "supply-fan",
    "trim-respond",
];
fn files(sequence: &str) -> Result<(&'static str, &'static str, &'static str), String> {
    Ok(match sequence {
        "vav-reheat" => (
            include_str!("../../../data/g36/vav-reheat/document.json"),
            include_str!("../../../data/g36/vav-reheat/import.json"),
            "rehBoxCon",
        ),
        "supply-temperature" => (
            include_str!("../../../data/g36/supply-temperature/document.json"),
            include_str!("../../../data/g36/supply-temperature/import.json"),
            "conTSupSet",
        ),
        "supply-fan" => (
            include_str!("../../../data/g36/supply-fan/document.json"),
            include_str!("../../../data/g36/supply-fan/import.json"),
            "conSupFan",
        ),
        "ahu-controller" => (
            include_str!("../../../data/g36/ahu-controller/document.json"),
            include_str!("../../../data/g36/ahu-controller/import.json"),
            "",
        ),
        "trim-respond" => (
            include_str!("../../../data/g36/trim-respond/document.json"),
            include_str!("../../../data/g36/trim-respond/import.json"),
            "",
        ),
        _ => {
            return Err(format!(
                "No source-imported Guideline 36 sequence {sequence}"
            ))
        }
    })
}
fn literal(value: Json, kind: &DataType) -> Result<Value, String> {
    if let Some(v) = value.as_array() {
        return v
            .iter()
            .map(|v| literal(v.clone(), kind))
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array);
    }
    Ok(match kind {
        DataType::Boolean => {
            Value::Boolean(value.as_bool().ok_or("Boolean source value required")?)
        }
        DataType::Integer => {
            let n = value.as_f64().ok_or("Integer source value required")?;
            if n.fract() != 0. {
                return Err("Integer source value must be integral".into());
            }
            Value::Integer(n as i64)
        }
        DataType::Real => Value::Real(
            value
                .as_f64()
                .filter(|n| n.is_finite())
                .ok_or("Finite Real source value required")?,
        ),
        DataType::Enumeration(_) => Value::Enum(
            value
                .as_str()
                .ok_or("Enum source value required")?
                .rsplit('.')
                .next()
                .unwrap()
                .into(),
        ),
        DataType::String => {
            Value::String(value.as_str().ok_or("String source value required")?.into())
        }
    })
}
/// Build the exact imported composite with numeric designer values evaluated through source parameter expressions.
/// Structural Boolean/enumeration alternatives require their separately imported source configuration.
pub fn source_document(
    sequence: &str,
    designer_values: &BTreeMap<String, f64>,
) -> Result<Document, String> {
    let (text, metadata, original_root) = files(sequence)?;
    build(text, metadata, original_root, designer_values)
}
pub(super) fn build(
    text: &str,
    metadata: &str,
    original_root: &str,
    designer_values: &BTreeMap<String, f64>,
) -> Result<Document, String> {
    let mut document: Document = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let metadata: Json = serde_json::from_str(metadata).map_err(|e| e.to_string())?;
    let mut parameters = Parameters::new(&metadata["parameters"], original_root, designer_values)?;
    let core = crate::core();
    for class in document.library.classes.values_mut() {
        let path = match class.meta.annotations.get("urn:ace:g36:sourcePath") {
            Some(cdl_model::Annotation::String(path)) => path.clone(),
            _ => return Err("Imported source class has no specialization path".into()),
        };
        if let Some(body) = &mut class.body {
            for child in &mut body.instances {
                if let Some(declaration) = core.classes.get(&child.class) {
                    for assignment in &mut child.assignments {
                        let key = format!("{path}.{}.{}", child.name, assignment.name);
                        let value = parameters.value(&key)?;
                        let kind = &declaration
                            .parameters
                            .iter()
                            .find(|p| p.name == assignment.name)
                            .ok_or("Source parameter absent from pinned core")?
                            .data_type;
                        assignment.value = literal(value, kind)?;
                    }
                }
            }
        }
    }
    document.library.classes.extend(core.classes);
    document.library.enumerations.extend(core.enumerations);
    Ok(document)
}
/// Metadata for designer parameter forms, taken from the actual imported source declarations.
pub fn source_parameters(sequence: &str) -> Result<Json, String> {
    let (_, metadata, _) = files(sequence)?;
    let metadata: Json = serde_json::from_str(metadata).map_err(|e| e.to_string())?;
    Ok(metadata["parameters"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(name, _)| name.starts_with("root.") && !name[5..].contains('.'))
        .map(|(name, value)| (name[5..].into(), value.clone()))
        .collect::<serde_json::Map<_, _>>()
        .into())
}

/// Exact imported Modelica class identity, without evaluating its composite parameters.
pub fn source_class(sequence: &str) -> Result<String, String> {
    let (text, _, _) = files(sequence)?;
    let document: Document = serde_json::from_str(text).map_err(|e| e.to_string())?;
    match document.library.classes[&document.root.class]
        .meta
        .annotations
        .get("urn:ace:g36:sourceClass")
    {
        Some(cdl_model::Annotation::String(value)) => Ok(value.clone()),
        _ => Err("Source class provenance missing".into()),
    }
}

/// Literal numeric declaration defaults, before any validation-model specialization.
/// Design conditions without a declaration default remain explicitly required model data.
pub fn source_declared_defaults(sequence: &str) -> Result<BTreeMap<String, f64>, String> {
    let parameters = source_parameters(sequence)?;
    Ok(parameters
        .as_object()
        .ok_or("Source parameters missing")?
        .iter()
        .filter_map(|(name, d)| {
            if !matches!(d["type"].as_str(), Some("Real" | "Integer")) {
                return None;
            }
            d["modifiers"]["$value"]
                .as_str()
                .and_then(|v| v.parse::<f64>().ok())
                .filter(|v| v.is_finite())
                .map(|v| (name.clone(), v))
        })
        .collect())
}
