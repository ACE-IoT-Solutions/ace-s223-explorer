//! Explicit source-boundary conversions, using the same elementary authored Function path.
use cdl_model::{DataType, Direction, Document};
use pid_model::{Binding, ControlEndpoint, FunctionBlock, FunctionWire, ProjectDocument, Property};
use std::collections::BTreeMap;
/// Additional elementary adapters and the actual source-unit boundary Properties they provide.
pub struct UnitBridges {
    /// Source-root connector bindings after explicit unit conversion.
    pub boundaries: BTreeMap<String, String>,
    /// Ordinary elementary conversion Functions.
    pub functions: Vec<FunctionBlock>,
    /// Ordinary wires between conversion Functions.
    pub wires: Vec<FunctionWire>,
    /// Derived source-unit Properties; no second copy of a model design value.
    pub properties: Vec<Property>,
}
/// Insert only conversions required by declared source connector and model Property units.
pub fn source_unit_bridges(
    source: &Document,
    project: &ProjectDocument,
    namespace: &str,
    host: &str,
    owner: &str,
    bindings: &BTreeMap<String, String>,
) -> Result<UnitBridges, String> {
    let mut result = UnitBridges {
        boundaries: bindings.clone(),
        functions: vec![],
        wires: vec![],
        properties: vec![],
    };
    let root = &source.library.classes[&source.root.class];
    for port in root.inputs.iter().chain(&root.outputs) {
        if port.data_type != DataType::Real {
            continue;
        }
        let Some(property) = bindings
            .get(&port.name)
            .and_then(|id| project.properties.iter().find(|p| p.id == *id))
        else {
            continue;
        };
        let Some(unit) = port.units.unit.as_ref() else {
            continue;
        };
        if property.unit == *unit {
            continue;
        }
        if property.unit.is_empty() {
            return Err(format!(
                "{} needs an explicit model unit compatible with {unit}",
                property.name
            ));
        }
        let input = port.direction == Direction::Input;
        let (from, to) = if input {
            (property.unit.as_str(), unit.as_str())
        } else {
            (unit.as_str(), property.unit.as_str())
        };
        let mut conversion = s223_model::qudt::conversion(from, to)?;
        if s223_model::qudt::is_temperature_difference(&property.quantity_kind) {
            conversion.offset = 0.;
        }
        if (conversion.multiplier - 1.).abs() < 1e-15 && conversion.offset.abs() < 1e-15 {
            continue;
        }
        let intermediate = format!("{namespace}.source-unit.{}", port.name);
        let mut derived = property.clone();
        derived.id = intermediate.clone();
        derived.owner = owner.into();
        derived.unit = unit.clone();
        derived.name = format!("{} · source sequence units", property.name);
        derived.behavior = Some("value".into());
        derived.value = None;
        derived.setpoint = None;
        derived.deadband = None;
        derived.external_references = None;
        result.properties.push(derived);
        result
            .boundaries
            .insert(port.name.clone(), intermediate.clone());
        let (start, end) = if input {
            (property.id.clone(), intermediate)
        } else {
            (intermediate, property.id.clone())
        };
        let mut previous = None;
        for (suffix, class, parameter, value, needed) in [
            (
                "scale",
                "MultiplyByParameter",
                "k",
                conversion.multiplier,
                (conversion.multiplier - 1.).abs() > 1e-15,
            ),
            (
                "offset",
                "AddParameter",
                "p",
                conversion.offset,
                conversion.offset.abs() > 1e-15,
            ),
        ] {
            if !needed {
                continue;
            }
            let id = format!("{namespace}.convert.{}.{suffix}", port.name);
            let mut function = FunctionBlock {
                id: id.clone(),
                equipment: host.into(),
                class_iri: format!(
                    "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.{class}"
                ),
                bindings: vec![],
                layout: None,
                parameters: Some(BTreeMap::from([(
                    parameter.into(),
                    s223_model::ControlValue::Real(value),
                )])),
            };
            if let Some(previous) = previous {
                result.wires.push(FunctionWire {
                    id: format!("{id}.wire"),
                    from: ControlEndpoint {
                        function_id: previous,
                        port: "y".into(),
                    },
                    to: ControlEndpoint {
                        function_id: id.clone(),
                        port: "u".into(),
                    },
                    property: None,
                });
            } else {
                function.bindings.push(Binding {
                    port: "u".into(),
                    property: start.clone(),
                });
            }
            previous = Some(id);
            result.functions.push(function);
        }
        result
            .functions
            .last_mut()
            .ok_or("Empty conversion chain")?
            .bindings
            .push(Binding {
                port: "y".into(),
                property: end,
            });
    }
    Ok(result)
}
