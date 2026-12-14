//! Persist designer data on actual model Properties and convert only at the source boundary.
use crate::*;
use pid_model::{DesignValueBinding, ProjectDocument, Property};
use std::collections::BTreeMap;
/// Source parameter unit symbol as declared by the imported Modelica class.
pub fn parameter_unit(sequence: &str, name: &str) -> Result<String, String> {
    let parameters = source_parameters(sequence)?;
    let d = &parameters[name]["modifiers"]["unit"];
    Ok(d.as_str()
        .or_else(|| d["$value"].as_str())
        .unwrap_or("")
        .trim_matches('"')
        .into())
}
fn qudt(symbol: &str) -> (&'static str, &'static str) {
    match symbol {
        "m3/s" => ("M3-PER-SEC", "VolumeFlowRate"),
        "Pa" => ("PA", "Pressure"),
        "K" => ("K", "Temperature"),
        "degC" => ("DEG_C", "Temperature"),
        "s" => ("SEC", "Time"),
        _ => ("UNITLESS", "DimensionlessRatio"),
    }
}
/// Convert one stored Property value into its exact source parameter unit.
pub fn model_parameter(
    graph: &s223_rdf::Graph,
    owner: &str,
    sequence: &str,
    name: &str,
) -> Result<Option<(String, f64)>, String> {
    let key = sequence_parameter_key(sequence, name)?;
    let Some(value) =
        pid_model::model_design_value(graph, Some(owner), &key).map_err(|d| format!("{d:?}"))?
    else {
        return Ok(None);
    };
    let symbol = parameter_unit(sequence, name)?;
    let (unit, _) = qudt(&symbol);
    let target = format!("http://qudt.org/vocab/unit/{unit}");
    let number = if value.unit == target || value.unit.is_empty() {
        value.value
    } else {
        s223_model::qudt::conversion(&value.unit, &target)?.apply(value.value)?
    };
    Ok(Some((value.iri, number)))
}
pub(super) fn persist(
    document: &mut ProjectDocument,
    owner: &str,
    configuration: &G36Configuration,
    provided: &BTreeMap<String, f64>,
) -> Result<(), String> {
    for design in &configuration.design_values {
        let (_, name) = design
            .key
            .rsplit_once('#')
            .ok_or("Invalid source parameter key")?;
        let Some(number) = provided
            .get(&design.key)
            .or_else(|| provided.get(name))
            .copied()
        else {
            continue;
        };
        if !number.is_finite() {
            return Err(format!("{} must be finite", design.label));
        }
        let sequence = configuration
            .sequence_ids
            .iter()
            .find(|s| sequence_parameter_key(s, name).ok().as_ref() == Some(&design.key))
            .ok_or("Unknown designer parameter")?;
        let symbol = parameter_unit(sequence, name)?;
        let (unit, kind) = qudt(&symbol);
        let source_unit = format!("http://qudt.org/vocab/unit/{unit}");
        if let Some(iri) = &design.source_iri {
            let index = document
                .properties
                .iter()
                .position(|p| pid_model::resource_iri(document, &p.id) == *iri)
                .ok_or("Designer source Property absent")?;
            let property = &mut document.properties[index];
            let value = if property.unit == source_unit {
                number
            } else {
                s223_model::qudt::conversion(&source_unit, &property.unit)?.apply(number)?
            };
            property.value = Some(value.to_string());
        } else {
            let id = format!("g36.design.{owner}.{sequence}.{name}");
            let property:Property=serde_json::from_value(serde_json::json!({"id":id,"owner":owner,"name":design.label,"quantityKind":format!("http://qudt.org/vocab/quantitykind/{kind}"),"unit":source_unit,"value":number.to_string(),"behavior":"value"})).map_err(|e|e.to_string())?;
            document.properties.push(property);
            document
                .design_values
                .get_or_insert_with(Vec::new)
                .push(DesignValueBinding {
                    property: id,
                    keys: vec![design.key.clone()],
                });
        }
    }
    Ok(())
}
