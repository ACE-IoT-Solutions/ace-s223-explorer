//! Infer editor binding context from actual authored bindings, never display labels.
use crate::{ControlEndpoint, ProjectDocument, Property};
use s223_model::ControlPortSpec;

pub(super) fn property<'a>(
    doc: &'a ProjectDocument,
    endpoint: &ControlEndpoint,
) -> Option<&'a Property> {
    let function = doc
        .function_blocks
        .iter()
        .find(|f| f.id == endpoint.function_id)?;
    let paired = if function.class_iri.ends_with(".PID") {
        match endpoint.port.as_str() {
            "u_s" => "u_m",
            "u_m" => "u_s",
            other => other,
        }
    } else {
        endpoint.port.as_str()
    };
    let id = function
        .bindings
        .iter()
        .find(|b| b.port == paired)
        .or_else(|| function.bindings.iter().find(|b| b.port == endpoint.port))?;
    doc.properties.iter().find(|p| p.id == id.property)
}

pub(super) fn spec(
    doc: &ProjectDocument,
    endpoint: &ControlEndpoint,
) -> Result<ControlPortSpec, crate::Diagnostic> {
    let mut spec = super::control_edit::port_spec(doc, endpoint)?;
    if let Some(property) = property(doc, endpoint) {
        if spec.unit.is_empty() {
            spec.unit = property.unit.clone()
        }
        if spec.quantity_kind.is_empty() {
            spec.quantity_kind = property.quantity_kind.clone()
        }
    }
    Ok(spec)
}
