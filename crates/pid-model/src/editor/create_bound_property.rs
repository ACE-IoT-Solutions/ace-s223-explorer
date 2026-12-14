//! Atomic typed property creation for a real control connector.
use super::{
    control_edit,
    records::{error, target},
    EditorKind,
};
use crate::{ControlEndpoint, Diagnostic, ProjectDocument};
use serde_json::json;

pub(super) fn create(
    doc: &ProjectDocument,
    endpoint: &ControlEndpoint,
    name: Option<&str>,
) -> Result<(ProjectDocument, super::EditorTarget), Diagnostic> {
    let spec = super::control_context::spec(doc, endpoint)?;
    if !spec.dimensions.is_empty()
        || !matches!(spec.data_type.as_str(), "real" | "integer" | "boolean")
    {
        return Err(error("EditorPropertyTypeUnavailable","Choose a scalar real, integer or Boolean connector; indexed array elements may be bound individually.",vec![endpoint.function_id.clone(),endpoint.port.clone()]));
    }
    let function = doc
        .function_blocks
        .iter()
        .find(|f| f.id == endpoint.function_id)
        .expect("validated connector");
    let previous = function
        .bindings
        .iter()
        .find(|b| b.port == endpoint.port)
        .and_then(|b| doc.properties.iter().find(|p| p.id == b.property));
    let basis = previous.or_else(|| super::control_context::property(doc, endpoint));
    let owner = if let Some(template) = &spec.actuation_target_template {
        let compatible: Vec<_> = doc
            .equipment
            .iter()
            .filter(|e| &e.template == template)
            .collect();
        if compatible.len() != 1 {
            return Err(error("EditorPropertyOwnerAmbiguous","This actuation connector needs one explicit compatible physical target. Create a property on the intended equipment and select it.",vec![function.id.clone()]));
        }
        compatible[0].id.clone()
    } else {
        basis
            .map(|p| p.owner.clone())
            .unwrap_or_else(|| function.equipment.clone())
    };
    let mut index = 1;
    let id = loop {
        let id = format!(
            "{}-{}-property-{index}",
            function.id,
            s223_model::control_instance_name(&endpoint.port)
        );
        if !crate::resource_exists(doc, &id)
            && !doc.properties.iter().any(|p| p.id == id)
            && !doc.function_blocks.iter().any(|f| f.id == id)
        {
            break id;
        }
        index += 1;
    };
    let boolean = spec.data_type == "boolean";
    let quantity = if !spec.quantity_kind.is_empty() {
        spec.quantity_kind.as_str()
    } else {
        basis
            .map(|p| p.quantity_kind.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("http://qudt.org/vocab/quantitykind/Dimensionless")
    };
    let unit = if !spec.unit.is_empty() {
        spec.unit.as_str()
    } else {
        basis
            .map(|p| p.unit.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("http://qudt.org/vocab/unit/UNITLESS")
    };
    let initial = basis
        .map(|p| p.value.clone())
        .unwrap_or_else(|| Some("0".into()));
    let property=serde_json::from_value(json!({
        "id":id,"owner":owner,"name":name.filter(|n|!n.trim().is_empty()).map(str::to_owned).unwrap_or_else(||format!("{} {}",function.id,endpoint.port)),
        "quantityKind":if boolean {""} else {quantity},
        "unit":if boolean {""} else {unit},
        "value":if boolean {None} else {initial},
        "enumerationKind":if boolean {Some("Binary-OnOff")} else {None},
        "enumerationValue":if boolean {Some("OnOff-Off")} else {None},
        "behavior":if spec.direction==s223_model::ControlDirection::Output {"actuatable"} else {"value"},
        "aspects":if endpoint.port=="u_s" {vec!["Aspect-Setpoint"]} else {vec![]}
    })).expect("native typed property");
    let mut next = doc.clone();
    next.properties.push(property);
    if endpoint.port == "u_s" {
        if let Some(measured) = function
            .bindings
            .iter()
            .find(|b| b.port == "u_m")
            .and_then(|binding| doc.properties.iter().find(|p| p.id == binding.property))
        {
            if let Some(property) = next.properties.iter_mut().find(|p| p.id == measured.id) {
                property.setpoint = Some(id.clone())
            }
        }
    }
    let next = control_edit::bind(&next, endpoint, Some(&id))?;
    Ok((next, target(EditorKind::Property, &id)))
}
