//! Authoritative application control registry and semantic property interfaces.
use crate::{
    control_data_type, control_dimensions, control_qudt_iri, ControlParameter, ControlValue,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Application implementation IRI for the educational supply-air cooling controller.
pub const SUPPLY_AIR_CONTROL: &str = "urn:ace:s223-cdl:SupplyAirTemperatureControl";
/// Connector direction relative to a Function.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ControlDirection {
    /// Input property.
    Input,
    /// Calculated output property.
    Output,
}
/// Required semantic data contract for one control connector.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ControlPortSpec {
    /// Stable connector name.
    pub name: String,
    /// Input or output direction.
    pub direction: ControlDirection,
    /// Exact supported QUDT quantity-kind IRI.
    pub quantity_kind: String,
    /// Exact supported QUDT unit IRI; no conversion is implicit.
    pub unit: String,
    /// Required physical actuator template for outputs with an explicit actuation purpose.
    pub actuation_target_template: Option<String>,
    /// Whether the connector must have a property binding.
    pub required: bool,
    /// Registry scalar type.
    pub data_type: String,
    /// Exact connector dimensions, including unresolved expressions.
    pub dimensions: Vec<String>,
    /// Declared enumeration class, when applicable.
    pub enumeration_type: Option<String>,
    /// Members of that exact declared enumeration.
    pub enumeration_members: Vec<String>,
}
/// Supported application Function implementation and executable lowering identity.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ControlImplementation {
    /// Application implementation IRI stored in the editor document.
    pub class_iri: String,
    /// Human-facing catalog title.
    pub label: String,
    /// Published CDL registry class used by the generator.
    pub cdl_class_iri: String,
    /// Modelica class with the corresponding non-reset PI interface.
    pub modelica_class: String,
    /// Authoritative semantic connector specifications.
    pub ports: Vec<ControlPortSpec>,
    /// Authoritative parameter declarations.
    pub parameters: Vec<ControlParameter>,
    /// Registered elementary implementation can execute in the pinned runtime.
    pub executable: bool,
}
/// Return the same supported Function registry consumed by compilation and generation.
pub fn control_catalog() -> Vec<ControlImplementation> {
    static CATALOG: std::sync::OnceLock<Vec<ControlImplementation>> = std::sync::OnceLock::new();
    CATALOG
        .get_or_init(|| {
            let registry = cdl_blocks::Registry::new(crate::control_library().clone());
            let mut catalog = registry
                .standard_classes()
                .map(|(class, executable)| {
                    let parameters = class
                        .parameters
                        .iter()
                        .map(|p| ControlParameter {
                            name: p.name.clone(),
                            data_type: control_data_type(&p.data_type).into(),
                            enumeration_type: if let cdl_model::DataType::Enumeration(id) =
                                &p.data_type
                            {
                                Some(id.0.clone())
                            } else {
                                None
                            },
                            enumeration_members: if let cdl_model::DataType::Enumeration(id) =
                                &p.data_type
                            {
                                registry
                                    .library()
                                    .enumerations
                                    .get(id)
                                    .map(|e| e.members.clone())
                                    .unwrap_or_default()
                            } else {
                                vec![]
                            },
                            default_value: p.default.as_ref().map(ControlValue::from_cdl),
                            dimensions: control_dimensions(&p.dimensions),
                            unit: p.units.unit.as_deref().map(control_qudt_iri),
                            quantity_kind: p.units.quantity_kind.as_deref().map(control_qudt_iri),
                        })
                        .collect();
                    ControlImplementation {
                        class_iri: class.id.0.clone(),
                        label: class
                            .meta
                            .label
                            .clone()
                            .unwrap_or_else(|| class.id.0.clone()),
                        cdl_class_iri: class.id.0.clone(),
                        modelica_class: class.id.0.rsplit('#').next().unwrap_or(&class.id.0).into(),
                        executable,
                        parameters,
                        ports: class
                            .inputs
                            .iter()
                            .chain(&class.outputs)
                            .map(|p| ControlPortSpec {
                                name: p.name.clone(),
                                direction: if p.direction == cdl_model::Direction::Input {
                                    ControlDirection::Input
                                } else {
                                    ControlDirection::Output
                                },
                                quantity_kind: p
                                    .units
                                    .quantity_kind
                                    .as_deref()
                                    .map(control_qudt_iri)
                                    .unwrap_or_default(),
                                unit: p
                                    .units
                                    .unit
                                    .as_deref()
                                    .map(control_qudt_iri)
                                    .unwrap_or_default(),
                                actuation_target_template: None,
                                required: p.required,
                                data_type: control_data_type(&p.data_type).into(),
                                dimensions: control_dimensions(&p.dimensions),
                                enumeration_type: if let cdl_model::DataType::Enumeration(id) =
                                    &p.data_type
                                {
                                    Some(id.0.clone())
                                } else {
                                    None
                                },
                                enumeration_members: if let cdl_model::DataType::Enumeration(id) =
                                    &p.data_type
                                {
                                    registry
                                        .library()
                                        .enumerations
                                        .get(id)
                                        .map(|e| e.members.clone())
                                        .unwrap_or_default()
                                } else {
                                    vec![]
                                },
                            })
                            .collect(),
                    }
                })
                .collect::<Vec<_>>();
            catalog.push(ControlImplementation {
                class_iri: SUPPLY_AIR_CONTROL.into(),
                label: "Supply-air cooling PI".into(),
                cdl_class_iri: "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.PID"
                    .into(),
                modelica_class: "Buildings.Controls.OBC.CDL.Reals.PID".into(),
                parameters: vec![],
                executable: true,
                ports: [
                    ("u_s", ControlDirection::Input, "Temperature", "DEG_C"),
                    ("u_m", ControlDirection::Input, "Temperature", "DEG_C"),
                    (
                        "y",
                        ControlDirection::Output,
                        "DimensionlessRatio",
                        "UNITLESS",
                    ),
                ]
                .into_iter()
                .map(|(name, direction, quantity, unit)| ControlPortSpec {
                    name: name.into(),
                    direction,
                    quantity_kind: format!("http://qudt.org/vocab/quantitykind/{quantity}"),
                    unit: format!("http://qudt.org/vocab/unit/{unit}"),
                    required: true,
                    data_type: "real".into(),
                    dimensions: vec![],
                    enumeration_type: None,
                    enumeration_members: vec![],
                    actuation_target_template: (name == "y").then(|| "control-valve".into()),
                })
                .collect(),
            });
            catalog
        })
        .clone()
}
/// Property interface of an application implementation, distinct from S223 vocabulary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionInterface {
    /// Input connector names.
    pub inputs: Vec<String>,
    /// Output connector names.
    pub outputs: Vec<String>,
}
/// Resolve a supported control implementation interface from the authoritative registry.
#[must_use]
pub fn function_interface(class_iri: &str) -> Option<FunctionInterface> {
    let implementation = crate::control_implementation(class_iri)?;
    Some(FunctionInterface {
        inputs: implementation
            .ports
            .iter()
            .filter(|port| port.direction == ControlDirection::Input)
            .map(|port| port.name.clone())
            .collect(),
        outputs: implementation
            .ports
            .iter()
            .filter(|port| port.direction == ControlDirection::Output)
            .map(|port| port.name.clone())
            .collect(),
    })
}

/// Lower a URI-safe editor identifier to an injective Modelica/CDL instance name.
/// Underscores and punctuation are escaped so `a-b` and `a_b` can never merge.
#[must_use]
pub fn control_instance_name(id: &str) -> String {
    let mut name = String::from("f_");
    for byte in id.bytes() {
        if byte.is_ascii_alphanumeric() {
            name.push(byte as char);
        } else {
            name.push_str(&format!("_{byte:02x}"));
        }
    }
    name
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn punctuation_escapes_preserve_distinct_valid_identifiers() {
        assert_ne!(control_instance_name("a-b"), control_instance_name("a_b"));
        assert!(control_instance_name("a.b~c")
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_'));
    }
}
