//! Typed parameter validation through the published CDL configuration resolver.
use crate::{control_library, ControlValue};
use std::collections::BTreeMap;

/// Resolve one actual published parameter and check its type and instantiated shape.
/// The authored map and immutable core declarations are never modified.
pub fn resolved_control_parameter(
    class_iri: &str,
    parameters: Option<&BTreeMap<String, ControlValue>>,
    name: &str,
) -> Result<ControlValue, String> {
    let library = control_library();
    let class = library
        .classes
        .get(class_iri)
        .ok_or("Class has no published parameter declaration")?;
    let declaration = class
        .parameters
        .iter()
        .find(|p| p.name == name)
        .ok_or("Unknown published parameter")?;
    fn safe_authored(value: &ControlValue) -> bool {
        match value {
            ControlValue::Real(v) => v.is_finite(),
            ControlValue::Integer(v) => v.unsigned_abs() <= 9007199254740991,
            ControlValue::Array(items) => items.iter().all(safe_authored),
            _ => true,
        }
    }
    if parameters
        .and_then(|p| p.get(name))
        .is_some_and(|v| !safe_authored(v))
    {
        return Err("Authored values must be finite and integer literals must be exactly representable in JSON clients".into());
    }
    let mut instance = cdl_model::Instance::new("parameter", class.id.clone());
    instance.assignments = parameters
        .into_iter()
        .flatten()
        .map(|(name, value)| cdl_model::Assignment {
            name: name.clone(),
            value: value.to_cdl(),
            meta: Default::default(),
        })
        .collect();
    let config = cdl_blocks::ConfiguredInstance::new(&instance, class, "parameter");
    let value = config.resolved_parameter(name)?;
    let mut connector = cdl_model::Connector::new(
        "parameter",
        cdl_model::Direction::Input,
        declaration.data_type.clone(),
    );
    connector.dimensions = declaration.dimensions.clone();
    // A parameter's ':' dimensions are unconstrained extents, not names of
    // missing parameters. Infer only those extents from its typed literal;
    // the recursive check below still rejects ragged/rank-mismatched arrays.
    fn literal_shape(value: &cdl_model::Value) -> Vec<usize> {
        match value {
            cdl_model::Value::Array(items) => std::iter::once(items.len())
                .chain(items.first().map(literal_shape).unwrap_or_default())
                .collect(),
            _ => vec![],
        }
    }
    let actual = literal_shape(&value);
    for (axis, dimension) in connector.dimensions.iter_mut().enumerate() {
        if matches!(dimension,cdl_model::Dimension::Expr(text) if text.trim()==":") {
            *dimension = cdl_model::Dimension::Size(
                *actual
                    .get(axis)
                    .ok_or("Parameter array rank differs from its declaration")?
                    as u64,
            );
        }
    }
    let shape = config.connector_shape(&connector)?;
    fn matches(value: &cdl_model::Value, shape: &[usize]) -> bool {
        match (value, shape.split_first()) {
            (cdl_model::Value::Array(items), Some((size, rest))) => {
                items.len() == *size && items.iter().all(|v| matches(v, rest))
            }
            (cdl_model::Value::Array(_), None) | (_, Some(_)) => false,
            (cdl_model::Value::Real(v), None) => v.is_finite(),
            (cdl_model::Value::Integer(v), None) => v.unsigned_abs() <= 9007199254740991,
            (cdl_model::Value::Expr(_), None) => false,
            (_, None) => true,
        }
    }
    if !matches(&value, &shape) {
        return Err("Parameter value does not match its finite typed shape".into());
    }
    if let cdl_model::DataType::Enumeration(id) = &declaration.data_type {
        let members = &library
            .enumerations
            .get(id)
            .ok_or("Missing declared enumeration")?
            .members;
        fn valid(value: &cdl_model::Value, members: &[String]) -> bool {
            match value {
                cdl_model::Value::Array(items) => items.iter().all(|v| valid(v, members)),
                cdl_model::Value::Enum(member) => members.contains(member),
                _ => false,
            }
        }
        if !valid(&value, members) {
            return Err("Parameter is not a member of its declared enumeration".into());
        }
    }
    let number = |v: &cdl_model::Value| match v {
        cdl_model::Value::Real(v) => Some(*v),
        cdl_model::Value::Integer(v) => Some(*v as f64),
        _ => None,
    };
    if let Some(n) = number(&value) {
        if declaration
            .min
            .as_ref()
            .and_then(number)
            .is_some_and(|min| n < min)
            || declaration
                .max
                .as_ref()
                .and_then(number)
                .is_some_and(|max| n > max)
        {
            return Err("Parameter lies outside its declared literal bounds".into());
        }
    }
    Ok(ControlValue::from_cdl(&value))
}
