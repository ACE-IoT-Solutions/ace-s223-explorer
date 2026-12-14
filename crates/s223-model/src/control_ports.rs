use crate::{control_catalog, ControlPortSpec, ControlValue};
use std::collections::BTreeMap;
use std::sync::OnceLock;
/// Exact published CXF core declarations, cached without altering classes or enumeration members.
pub fn control_library() -> &'static cdl_model::Library {
    static CORE: OnceLock<cdl_model::Library> = OnceLock::new();
    CORE.get_or_init(cxf::core_library)
}
/// Borrow a declaration derived from the authoritative catalog without cloning every class.
pub fn control_implementation(class_iri: &str) -> Option<&'static crate::ControlImplementation> {
    static INDEX: OnceLock<BTreeMap<String, crate::ControlImplementation>> = OnceLock::new();
    INDEX
        .get_or_init(|| {
            control_catalog()
                .into_iter()
                .map(|c| (c.class_iri.clone(), c))
                .collect()
        })
        .get(class_iri)
}
/// Resolve an instance connector and one-based optional subscripts using the published runtime.
/// The returned dimensions are concrete; an indexed element is scalar.
pub fn resolved_control_port(
    class_iri: &str,
    parameters: Option<&BTreeMap<String, ControlValue>>,
    name: &str,
) -> Result<ControlPortSpec, String> {
    let (base, indices) = if let Some((base, rest)) = name.split_once('[') {
        let raw = rest
            .strip_suffix(']')
            .ok_or("Connector subscript must end with ]")?;
        let values = raw
            .split(',')
            .map(|v| v.trim().parse::<usize>().ok().filter(|n| *n > 0))
            .collect::<Option<Vec<_>>>()
            .ok_or("Connector subscripts must be positive one-based integers")?;
        (base, values)
    } else {
        (name, vec![])
    };
    let mut spec = control_implementation(class_iri)
        .and_then(|c| c.ports.iter().find(|p| p.name == base))
        .cloned()
        .ok_or_else(|| format!("Unknown declared connector {class_iri}:{base}"))?;
    let shape = if let Some(class) = control_library().classes.get(class_iri) {
        let mut instance = cdl_model::Instance::new("shape", class.id.clone());
        instance.assignments = parameters
            .into_iter()
            .flatten()
            .map(|(name, value)| cdl_model::Assignment {
                name: name.clone(),
                value: value.to_cdl(),
                meta: Default::default(),
            })
            .collect();
        cdl_blocks::ConfiguredInstance::new(&instance, class, "shape").connector_shape(
            class
                .connector(base)
                .ok_or("Connector declaration is absent")?,
        )?
    } else {
        if !spec.dimensions.is_empty() {
            return Err("Application composite has unresolved connector dimensions".into());
        }
        vec![]
    };
    if !indices.is_empty() {
        if indices.len() != shape.len()
            || indices.iter().zip(&shape).any(|(index, size)| index > size)
        {
            return Err(format!(
                "Subscripts for {name} exceed resolved shape {shape:?}"
            ));
        }
        spec.dimensions.clear();
    } else {
        spec.dimensions = shape.iter().map(usize::to_string).collect();
    }
    spec.name = if indices.is_empty() {
        base.into()
    } else {
        format!(
            "{base}[{}]",
            indices
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(",")
        )
    };
    Ok(spec)
}
/// Expand a declared whole-array connector into canonical row-major scalar element names.
pub fn control_port_elements(
    class: &str,
    parameters: Option<&BTreeMap<String, ControlValue>>,
    name: &str,
) -> Result<Vec<String>, String> {
    let port = resolved_control_port(class, parameters, name)?;
    let shape = port
        .dimensions
        .iter()
        .map(|n| {
            n.parse::<usize>()
                .map_err(|_| "Unresolved connector extent".to_owned())
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(cdl_blocks::element_names(&port.name, &shape))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn published_shape_evaluation_and_one_based_indices_are_authoritative() {
        let class = "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.MultiMax";
        let params = BTreeMap::from([("nin".into(), ControlValue::Integer(3))]);
        assert_eq!(
            control_port_elements(class, Some(&params), "u").unwrap(),
            vec!["u[1]", "u[2]", "u[3]"]
        );
        assert!(resolved_control_port(class, Some(&params), "u[3]")
            .unwrap()
            .dimensions
            .is_empty());
        assert!(resolved_control_port(class, Some(&params), "u[0]").is_err());
        assert!(resolved_control_port(class, Some(&params), "u[4]").is_err());
        assert!(resolved_control_port(class, Some(&params), "u[1,2]").is_err());
        assert!(resolved_control_port(class, Some(&params), "u[1];end").is_err());
    }
}
