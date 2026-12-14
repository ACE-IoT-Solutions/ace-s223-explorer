//! Standards-only S231 instance data and an explicit RDF binding profile.
use super::*;
use s223_model::{ControlDirection, ControlValue};
const S: &str = "http://data.ashrae.org/S231#";
const R: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
const X: &str = "http://www.w3.org/2001/XMLSchema#";
fn err(e: impl std::fmt::Display) -> Vec<Diagnostic> {
    vec![diag(
        "StandardControlRdf",
        Severity::Error,
        e.to_string(),
        vec![],
    )]
}
fn connector(doc: &ProjectDocument, function: &str, port: &str) -> String {
    format!(
        "urn:pid:{}:cdl-port:{}:{}",
        doc.project.id,
        function,
        s223_model::control_instance_name(port)
    )
}
fn value(
    graph: &s223_rdf::Graph,
    subject: &str,
    predicate: &str,
    value: &ControlValue,
    path: &str,
) -> Result<(), Vec<Diagnostic>> {
    match value {
        ControlValue::Array(items) => {
            if items.is_empty() {
                graph
                    .add_iri(subject, predicate, &format!("{R}nil"))
                    .map_err(err)?;
            } else {
                graph
                    .add_iri(subject, predicate, &format!("{path}:0"))
                    .map_err(err)?;
                for (i, item) in items.iter().enumerate() {
                    let cell = format!("{path}:{i}");
                    self::value(
                        graph,
                        &cell,
                        &format!("{R}first"),
                        item,
                        &format!("{cell}:nested"),
                    )?;
                    graph
                        .add_iri(
                            &cell,
                            &format!("{R}rest"),
                            &if i + 1 == items.len() {
                                format!("{R}nil")
                            } else {
                                format!("{path}:{}", i + 1)
                            },
                        )
                        .map_err(err)?;
                }
            }
        }
        value => {
            let (lexical, datatype) = match value {
                ControlValue::Real(v) => (v.to_string(), format!("{X}double")),
                ControlValue::Integer(v) => (v.to_string(), format!("{X}integer")),
                ControlValue::Boolean(v) => (v.to_string(), format!("{X}boolean")),
                ControlValue::String(v) => (v.clone(), format!("{X}string")),
                ControlValue::Enumeration(v) => (v.clone(), format!("{S}EnumerationType")),
                ControlValue::Expression(v) => (v.clone(), format!("{X}string")),
                _ => unreachable!(),
            };
            graph
                .add_typed_literal(subject, predicate, &lexical, &datatype)
                .map_err(err)?;
        }
    }
    Ok(())
}
pub(crate) fn emit(doc: &ProjectDocument, graph: &s223_rdf::Graph) -> Result<(), Vec<Diagnostic>> {
    let mut metadata_subjects = Vec::new();
    for function in &doc.function_blocks {
        // The compatibility implementation is exactly this standard PID with these assignments.
        let compatibility = function.class_iri == s223_model::SUPPLY_AIR_CONTROL;
        let class = if compatibility {
            format!("{S}Buildings.Controls.OBC.CDL.Reals.PID")
        } else {
            function.class_iri.clone()
        };
        let iri = resource_iri(doc, &function.id);
        graph
            .add_iri(&iri, &format!("{R}type"), &class)
            .map_err(err)?;
        let parameters = if compatibility {
            s223_model::legacy_supply_control_parameters()
        } else {
            function.parameters.clone().unwrap_or_default()
        };
        for (name, assignment) in parameters {
            let parameter = format!(
                "urn:pid:{}:cdl-parameter:{}:{}",
                doc.project.id,
                function.id,
                s223_model::control_instance_name(&name)
            );
            graph
                .add_iri(&iri, &format!("{S}hasParameter"), &parameter)
                .map_err(err)?;
            graph
                .add_iri(&parameter, &format!("{R}type"), &format!("{S}Parameter"))
                .map_err(err)?;
            graph
                .add_literal(&parameter, &format!("{S}label"), &name)
                .map_err(err)?;
            if let Some(declaration) = s223_model::control_library()
                .classes
                .get(class.as_str())
                .and_then(|c| c.parameters.iter().find(|p| p.name == name))
            {
                let kind = match s223_model::control_data_type(&declaration.data_type) {
                    "real" => format!("{S}Real"),
                    "integer" => format!("{S}Integer"),
                    "boolean" => format!("{S}Boolean"),
                    "string" => format!("{S}String"),
                    _ => format!("{S}EnumerationType"),
                };
                graph
                    .add_iri(&parameter, &format!("{S}isOfDataType"), &kind)
                    .map_err(err)?;
            }
            value(
                graph,
                &parameter,
                &format!("{S}value"),
                &assignment,
                &format!("{parameter}:list"),
            )?;
        }
        let ports = function
            .bindings
            .iter()
            .map(|b| (b.port.clone(), resource_iri(doc, &b.property), true))
            .chain(doc.function_wires.iter().flatten().filter_map(|w| {
                if w.from.function_id == function.id {
                    Some((w.from.port.clone(), control_signal_iri(doc, w), false))
                } else if w.to.function_id == function.id {
                    Some((w.to.port.clone(), control_signal_iri(doc, w), false))
                } else {
                    None
                }
            }));
        for (name, property, bound) in ports {
            let spec = s223_model::resolved_control_port(
                &function.class_iri,
                function.parameters.as_ref(),
                &name,
            )
            .map_err(err)?;
            let direction = if spec.direction == ControlDirection::Input {
                "Input"
            } else {
                "Output"
            };
            let port = connector(doc, &function.id, &name);
            graph
                .add_iri(&iri, &format!("{S}has{direction}"), &port)
                .map_err(err)?;
            let kind = match spec.data_type.as_str() {
                "real" => "Real",
                "integer" => "Integer",
                "boolean" => "Boolean",
                _ => "Enumeration",
            };
            graph
                .add_iri(&port, &format!("{R}type"), &format!("{S}{kind}{direction}"))
                .map_err(err)?;
            graph
                .add_literal(&port, &format!("{S}label"), &name)
                .map_err(err)?;
            graph
                .add_iri(&port, &format!("{R}value"), &property)
                .map_err(err)?;
            if bound {
                // The standard connector carries the one authoritative Property
                // identity. No application-graph copy of hasInput/hasOutput.
                graph
                    .add_typed_literal(
                        &port,
                        &format!("{APP_NS}externalBinding"),
                        "true",
                        &format!("{X}boolean"),
                    )
                    .map_err(err)?;
            }
        }
    }
    for wire in doc.function_wires.iter().flatten() {
        let statement = format!("urn:pid:{}:control-wire:{}", doc.project.id, wire.id);
        for (predicate, object) in [
            ("type", format!("{R}Statement")),
            (
                "subject",
                connector(doc, &wire.from.function_id, &wire.from.port),
            ),
            ("predicate", format!("{S}isConnectedTo")),
            (
                "object",
                connector(doc, &wire.to.function_id, &wire.to.port),
            ),
        ] {
            graph
                .add_iri(&statement, &format!("{R}{predicate}"), &object)
                .map_err(err)?;
        }
        graph
            .add_literal(&statement, &format!("{APP_NS}wireId"), &wire.id)
            .map_err(err)?;
        metadata_subjects.push(statement);
        graph
            .add_iri(
                &connector(doc, &wire.from.function_id, &wire.from.port),
                &format!("{S}isConnectedTo"),
                &connector(doc, &wire.to.function_id, &wire.to.port),
            )
            .map_err(err)?;
    }
    graph
        .isolate_subjects(&metadata_subjects, APP_GRAPH)
        .map_err(err)?;
    Ok(())
}
