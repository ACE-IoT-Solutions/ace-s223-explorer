use super::*;
use std::collections::{BTreeMap, BTreeSet};
/// Resolve the unique property resource for a wire's source output, shared by all fan-out edges.
pub fn control_signal_iri(doc: &ProjectDocument, wire: &FunctionWire) -> String {
    let binding = doc
        .function_blocks
        .iter()
        .find(|f| f.id == wire.from.function_id)
        .and_then(|f| f.bindings.iter().find(|b| b.port == wire.from.port));
    if let Some(id) = wire
        .property
        .as_ref()
        .or_else(|| binding.map(|b| &b.property))
        .or_else(|| {
            doc.function_wires
                .iter()
                .flatten()
                .filter(|other| other.from == wire.from)
                .find_map(|other| other.property.as_ref())
        })
    {
        resource_iri(doc, id)
    } else {
        let from_port = s223_model::control_instance_name(&wire.from.port);
        format!(
            "urn:pid:{}:control-signal:{}:{from_port}",
            doc.project.id, wire.from.function_id
        )
    }
}
pub(crate) fn validate(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let catalog = s223_model::control_catalog();
    let mut out = vec![];
    let mut ids = BTreeSet::new();
    let mut drivers = BTreeSet::new();
    let mut sources = BTreeMap::new();
    let issue = |message: String, targets: Vec<String>| {
        diag("InvalidControlWire", Severity::Error, message, targets)
    };
    for wire in doc.function_wires.iter().flatten() {
        if !valid_id(&wire.id) || !ids.insert(wire.id.clone()) {
            out.push(issue(
                "Wire id must be unique and URI-safe".into(),
                vec![wire.id.clone()],
            ));
        }
        let find = |endpoint: &ControlEndpoint| {
            doc.function_blocks
                .iter()
                .find(|f| f.id == endpoint.function_id)
                .ok_or("Function not found".to_owned())
                .and_then(|f| {
                    s223_model::resolved_control_port(
                        &f.class_iri,
                        f.parameters.as_ref(),
                        &endpoint.port,
                    )
                })
        };
        let (Ok(from), Ok(to)) = (find(&wire.from), find(&wire.to)) else {
            out.push(issue(
                "Wire endpoint must name an in-range declared Function connector".into(),
                vec![wire.id.clone()],
            ));
            continue;
        };
        if from.direction != s223_model::ControlDirection::Output
            || to.direction != s223_model::ControlDirection::Input
            || from.data_type != to.data_type
            || from.dimensions != to.dimensions
            || from.enumeration_type != to.enumeration_type
            || (!from.unit.is_empty() && !to.unit.is_empty() && from.unit != to.unit)
            || (!from.quantity_kind.is_empty()
                && !to.quantity_kind.is_empty()
                && from.quantity_kind != to.quantity_kind)
        {
            out.push(issue("Wire requires output-to-input direction and matching type, dimensions and constrained units/quantity".into(),vec![wire.id.clone()]));
        }
        let target = doc
            .function_blocks
            .iter()
            .find(|f| f.id == wire.to.function_id)
            .unwrap();
        let elements = s223_model::control_port_elements(
            &target.class_iri,
            target.parameters.as_ref(),
            &wire.to.port,
        )
        .unwrap_or_default();
        let bound = target
            .bindings
            .iter()
            .filter_map(|binding| {
                s223_model::control_port_elements(
                    &target.class_iri,
                    target.parameters.as_ref(),
                    &binding.port,
                )
                .ok()
            })
            .flatten()
            .collect::<BTreeSet<_>>();
        if elements.iter().any(|element| {
            !drivers.insert((wire.to.function_id.clone(), element.clone()))
                || bound.contains(element)
        }) {
            out.push(issue("An input element has exactly one driver: a whole-array/element wire or property binding".into(),vec![wire.id.clone(),wire.to.function_id.clone()]));
        }
        if let Some(property) = &wire.property {
            if !doc.properties.iter().any(|p| p.id == *property) {
                out.push(issue(
                    "Explicit wire Property does not exist".into(),
                    vec![wire.id.clone(), property.clone()],
                ));
            }
        }
        let signal = control_signal_iri(doc, wire);
        let source = (wire.from.function_id.clone(), wire.from.port.clone());
        if sources
            .insert(source, signal.clone())
            .is_some_and(|old| old != signal)
        {
            out.push(issue(
                "All fan-out edges must preserve the same source output Property identity".into(),
                vec![wire.id.clone()],
            ));
        }
        if let Some(binding) = doc
            .function_blocks
            .iter()
            .find(|f| f.id == wire.from.function_id)
            .and_then(|f| f.bindings.iter().find(|b| b.port == wire.from.port))
        {
            if resource_iri(doc, &binding.property) != signal {
                out.push(issue(
                    "Wire Property must equal its source output's bound Property".into(),
                    vec![wire.id.clone()],
                ));
            }
        }
    }
    for function in &doc.function_blocks {
        if function
            .layout
            .as_ref()
            .is_some_and(|p| !p.x.is_finite() || !p.y.is_finite())
        {
            out.push(diag(
                "InvalidControlLayout",
                Severity::Error,
                "Control layout must be finite".into(),
                vec![function.id.clone()],
            ));
        }
        let Some(class) = catalog.iter().find(|c| c.class_iri == function.class_iri) else {
            continue;
        };
        for (name, value) in function.parameters.iter().flatten() {
            let parameter = class.parameters.iter().find(|p| p.name == *name);
            let valid = parameter.is_some_and(|p| match (value, p.data_type.as_str()) {
                (s223_model::ControlValue::Real(v), "real") => v.is_finite(),
                (s223_model::ControlValue::Integer(v), "integer" | "real") => {
                    v.unsigned_abs() <= 9007199254740991
                }
                (s223_model::ControlValue::Boolean(_), "boolean")
                | (s223_model::ControlValue::String(_), "string") => true,
                (s223_model::ControlValue::Enumeration(member), "enumeration") => {
                    p.enumeration_members.contains(member)
                }
                (s223_model::ControlValue::Array(_), _) => !p.dimensions.is_empty(),
                (s223_model::ControlValue::Expression(_), _) => true,
                _ => false,
            });
            if !valid {
                out.push(diag(
                    "InvalidControlParameter",
                    Severity::Error,
                    "Parameter must match its pinned declaration and enumeration members".into(),
                    vec![function.id.clone(), name.clone()],
                ));
            }
        }
    }
    out
}
pub(crate) fn emit(doc: &ProjectDocument, graph: &s223_rdf::Graph) -> Result<(), Vec<Diagnostic>> {
    let ns = s223_rdf::S223_NS;
    let error = |e: s223_rdf::RdfError| {
        vec![diag(
            "ControlGraphEmit",
            Severity::Error,
            e.to_string(),
            vec![],
        )]
    };
    for function in &doc.function_blocks {
        let iri = resource_iri(doc, &function.id);
        if let Some(layout) = &function.layout {
            for (name, value) in [("layoutX", layout.x), ("layoutY", layout.y)] {
                graph
                    .add_typed_literal(
                        &iri,
                        &format!("{APP_NS}{name}"),
                        &value.to_string(),
                        "http://www.w3.org/2001/XMLSchema#double",
                    )
                    .map_err(error)?;
            }
        }
    }
    for wire in doc.function_wires.iter().flatten() {
        let signal = control_signal_iri(doc, wire);
        graph
            .add_iri(
                &signal,
                "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                &format!("{ns}Property"),
            )
            .map_err(error)?;
        if signal.starts_with(&format!("urn:pid:{}:control-signal:", doc.project.id)) {
            if let Some(function) = doc
                .function_blocks
                .iter()
                .find(|f| f.id == wire.from.function_id)
            {
                graph
                    .add_iri(
                        &resource_iri(doc, &function.id),
                        &format!("{ns}hasProperty"),
                        &signal,
                    )
                    .map_err(error)?;
            }
            let function = doc
                .function_blocks
                .iter()
                .find(|f| f.id == wire.from.function_id)
                .expect("validated Function");
            let spec = s223_model::resolved_control_port(
                &function.class_iri,
                function.parameters.as_ref(),
                &wire.from.port,
            )
            .expect("validated connector");
            graph
                .add_literal(
                    &signal,
                    "http://www.w3.org/2000/01/rdf-schema#label",
                    &format!("{} {} signal", function.id, wire.from.port),
                )
                .map_err(error)?;
            if spec.data_type == "boolean" {
                graph
                    .add_iri(
                        &signal,
                        "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                        &format!("{ns}EnumerableProperty"),
                    )
                    .map_err(error)?;
                graph
                    .add_iri(
                        &signal,
                        &format!("{ns}hasEnumerationKind"),
                        &format!("{ns}EnumerationKind-Binary"),
                    )
                    .map_err(error)?;
            } else {
                graph
                    .add_iri(
                        &signal,
                        "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                        &format!("{ns}QuantifiableProperty"),
                    )
                    .map_err(error)?;
                graph
                    .add_iri(
                        &signal,
                        "http://qudt.org/schema/qudt/hasQuantityKind",
                        if spec.quantity_kind.is_empty() {
                            "http://qudt.org/vocab/quantitykind/Dimensionless"
                        } else {
                            &spec.quantity_kind
                        },
                    )
                    .map_err(error)?;
                graph
                    .add_iri(
                        &signal,
                        "http://qudt.org/schema/qudt/hasUnit",
                        if spec.unit.is_empty() {
                            "http://qudt.org/vocab/unit/UNITLESS"
                        } else {
                            &spec.unit
                        },
                    )
                    .map_err(error)?;
            }
            graph
                .add_typed_literal(
                    &signal,
                    &format!("{APP_NS}generatedControlSignal"),
                    "true",
                    "http://www.w3.org/2001/XMLSchema#boolean",
                )
                .map_err(error)?;
        }
        graph
            .add_iri(
                &resource_iri(doc, &wire.from.function_id),
                &format!("{ns}hasOutput"),
                &signal,
            )
            .map_err(error)?;
        graph
            .add_iri(
                &resource_iri(doc, &wire.to.function_id),
                &format!("{ns}hasInput"),
                &signal,
            )
            .map_err(error)?;
    }
    Ok(())
}
