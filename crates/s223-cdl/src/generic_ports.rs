use super::{diagnostic, BlockClass, Connector, Diagnostic, TS};
pub(super) fn connector(
    function: &pid_model::FunctionBlock,
    class: &BlockClass,
    name: &str,
) -> Result<Connector, Vec<Diagnostic>> {
    let spec =
        s223_model::resolved_control_port(&function.class_iri, function.parameters.as_ref(), name)
            .map_err(|reason| {
                vec![diagnostic(
                    "InvalidControlConnector",
                    reason,
                    vec![function.id.clone(), name.into()],
                )]
            })?;
    let base = name.split('[').next().unwrap();
    let mut port = class.connector(base).cloned().ok_or_else(|| {
        vec![diagnostic(
            "UnknownControlPort",
            "Connector declaration absent",
            vec![function.id.clone(), name.into()],
        )]
    })?;
    port.name = name.into();
    port.dimensions = spec
        .dimensions
        .iter()
        .map(|n| n.parse::<u64>().map(cdl_model::Dimension::Size))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| {
            vec![diagnostic(
                "InvalidControlShape",
                e.to_string(),
                vec![function.id.clone(), name.into()],
            )]
        })?;
    Ok(port)
}
pub(super) fn boundary_name(instance: &str, port: &str) -> String {
    if port.contains('[') {
        format!(
            "{instance}_element_{}",
            s223_model::control_instance_name(port)
        )
    } else {
        format!("{instance}_{port}")
    }
}
pub(super) fn literal(value: &s223_model::ControlValue) -> bool {
    match value {
        s223_model::ControlValue::Expression(_) => false,
        s223_model::ControlValue::Array(values) => values.iter().all(literal),
        s223_model::ControlValue::Real(v) => v.is_finite(),
        s223_model::ControlValue::Integer(v) => v.unsigned_abs() <= 9007199254740991,
        _ => true,
    }
}
