//! Model-valued Constant outputs: one authored value, reusable by every consumer.
use super::{diagnostic, Diagnostic, ProjectDocument};
pub(super) fn assignments(
    project: &ProjectDocument,
    function: &pid_model::FunctionBlock,
) -> Result<std::collections::BTreeMap<String, s223_model::ControlValue>, Vec<Diagnostic>> {
    let mut values = function.parameters.clone().unwrap_or_default();
    if function.class_iri.ends_with(".Reals.Sources.Constant") {
        if let Some(property) = function
            .bindings
            .iter()
            .find(|b| b.port == "y")
            .and_then(|b| project.properties.iter().find(|p| p.id == b.property))
        {
            if let Some(value) = property.value.as_ref().and_then(|v| v.parse::<f64>().ok()) {
                let value = s223_model::ControlValue::Real(value);
                if values.get("k").is_some_and(|old| old != &value) {
                    return Err(vec![diagnostic("ConflictingDesignValue","The Constant parameter contradicts its valued S223 Property. Edit the shared model value once.",vec![property.id.clone(),function.id.clone()])]);
                }
                values.insert("k".into(), value);
            }
        }
    }
    for binding in project.design_values.iter().flatten() {
        let Some(property) = project
            .properties
            .iter()
            .find(|p| p.id == binding.property && p.owner == function.equipment)
        else {
            continue;
        };
        for key in &binding.keys {
            let prefix = format!("{}#", function.class_iri);
            if let Some(parameter) = key.strip_prefix(&prefix) {
                let Some(number) = property
                    .value
                    .as_deref()
                    .and_then(|v| v.parse::<f64>().ok())
                else {
                    continue;
                };
                let value = s223_model::ControlValue::Real(number);
                if values.get(parameter).is_some_and(|old| old != &value) {
                    return Err(vec![diagnostic(
                        "ConflictingDesignValue",
                        "Sequence parameter contradicts the shared valued model Property",
                        vec![property.id.clone(), function.id.clone()],
                    )]);
                }
                values.insert(parameter.into(), value);
            }
        }
    }
    Ok(values)
}
