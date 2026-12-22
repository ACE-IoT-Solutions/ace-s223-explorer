//! Shared CXF/execution/Modelica affine adapters at public SI temperature ports.
use super::{
    diagnostic, Assignment, ClassId, Connection, Diagnostic, Document, Endpoint, Instance, Meta,
    Value, TS,
};
use s223_model::ControlValue;
const K: &str = "http://qudt.org/vocab/unit/K";
fn conversion(kind: &str, unit: &str) -> Result<Option<s223_model::qudt::UnitConversion>, String> {
    let kind = s223_model::control_qudt_iri(kind);
    let unit = s223_model::control_qudt_iri(unit);
    let delta = s223_model::qudt::is_temperature_difference(&kind);
    if !delta
        && ![
            "http://qudt.org/vocab/quantitykind/Temperature",
            "http://qudt.org/vocab/quantitykind/ThermodynamicTemperature",
        ]
        .contains(&kind.as_str())
    {
        return Ok(None);
    }
    let mut c = s223_model::qudt::conversion(&unit, K)?;
    if delta {
        c.offset = 0.;
    }
    Ok(Some(c))
}
/// Convert semantic Property values to/from the exact public SI CXF interface.
/// Internal elementary CDL values retain their authored units; arrays preserve shape.
pub fn boundary_value(
    kind: &str,
    unit: &str,
    value: &ControlValue,
    to_si: bool,
) -> Result<ControlValue, String> {
    let Some(c) = conversion(kind, unit)? else {
        return Ok(value.clone());
    };
    fn walk(value: &ControlValue, m: f64, o: f64) -> Result<ControlValue, String> {
        Ok(match value {
            ControlValue::Real(v) => ControlValue::Real(v * m + o),
            ControlValue::Array(v) => {
                ControlValue::Array(v.iter().map(|v| walk(v, m, o)).collect::<Result<_, _>>()?)
            }
            _ => {
                return Err(
                    "Temperature interface requires Real values with its declared shape".into(),
                )
            }
        })
    }
    let (m, o) = if to_si {
        (c.multiplier, c.offset)
    } else {
        (1. / c.multiplier, -c.offset / c.multiplier)
    };
    walk(value, m, o)
}
fn suffixes(dimensions: &[cdl_model::Dimension]) -> Result<Vec<String>, Vec<Diagnostic>> {
    let mut indices = vec![Vec::<u64>::new()];
    for d in dimensions {
        let cdl_model::Dimension::Size(size) = d else {
            return Err(vec![diagnostic(
                "UnresolvedTemperatureBoundaryShape",
                "Resolve public temperature array extents before export",
                vec![],
            )]);
        };
        indices = indices
            .into_iter()
            .flat_map(|prefix| {
                (1..=*size).map(move |i| {
                    let mut p = prefix.clone();
                    p.push(i);
                    p
                })
            })
            .collect();
    }
    Ok(indices
        .into_iter()
        .map(|i| {
            if i.is_empty() {
                String::new()
            } else {
                format!(
                    "[{}]",
                    i.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
                )
            }
        })
        .collect())
}
pub(super) fn normalize(document: &mut Document) -> Result<(), Vec<Diagnostic>> {
    let root_id = document.root.class.clone();
    let mut root = document.library.classes.shift_remove(&root_id).unwrap();
    let mut conversions = std::collections::BTreeMap::new();
    for port in root.inputs.iter_mut().chain(&mut root.outputs) {
        let (Some(kind), Some(unit)) = (port.units.quantity_kind.clone(), port.units.unit.clone())
        else {
            continue;
        };
        let Some(c) = conversion(&kind, &unit).map_err(|e| {
            vec![diagnostic(
                "TemperatureBoundaryUnit",
                e,
                vec![port.name.clone()],
            )]
        })?
        else {
            continue;
        };
        conversions.insert(port.name.clone(), (c, port.dimensions.clone()));
        port.units.unit = Some(K.into());
        port.units.display_unit = Some(if s223_model::qudt::is_temperature_difference(&kind) {
            K.into()
        } else {
            unit
        });
    }
    let body = root.body.as_mut().unwrap();
    let wires = std::mem::take(&mut body.connections);
    let mut index = 0;
    for wire in wires {
        let outside = if wire.a.instance.is_none() {
            Some((&wire.a, true))
        } else if wire.b.instance.is_none() {
            Some((&wire.b, false))
        } else {
            None
        };
        let Some((outside, input)) = outside else {
            body.connections.push(wire);
            continue;
        };
        let Some((c, dims)) = conversions.get(&outside.connector) else {
            body.connections.push(wire);
            continue;
        };
        let (m, o) = if input {
            (1. / c.multiplier, -c.offset / c.multiplier)
        } else {
            (c.multiplier, c.offset)
        };
        if m == 1. && o == 0. {
            body.connections.push(wire);
            continue;
        }
        for suffix in suffixes(dims)? {
            let mut a = wire.a.clone();
            a.connector.push_str(&suffix);
            let mut b = wire.b.clone();
            b.connector.push_str(&suffix);
            for (class, parameter, value) in
                [("MultiplyByParameter", "k", m), ("AddParameter", "p", o)]
            {
                if (parameter == "k" && value == 1.) || (parameter == "p" && value == 0.) {
                    continue;
                }
                let id: ClassId =
                    format!("http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.{class}")
                        .into();
                let definition = s223_model::control_library()
                    .classes
                    .get(&id)
                    .cloned()
                    .ok_or_else(|| {
                        vec![diagnostic(
                            "MissingBoundaryAdapter",
                            "Published CDL affine adapter is unavailable",
                            vec![id.0.clone()],
                        )]
                    })?;
                document.library.classes.insert(id.clone(), definition);
                let name = format!("si_boundary_{index}");
                index += 1;
                let mut instance = Instance::new(&name, id);
                instance.assignments.push(Assignment {
                    name: parameter.into(),
                    value: Value::Real(value),
                    meta: Meta::default(),
                });
                body.instances.push(instance);
                body.connections.push(Connection {
                    a,
                    b: Endpoint::child(&name, "u"),
                    meta: Meta::default(),
                });
                a = Endpoint::child(&name, "y");
            }
            body.connections.push(Connection {
                a,
                b,
                meta: Meta::default(),
            });
        }
    }
    document.library.classes.insert(root_id, root);
    Ok(())
}
