use super::*;

/// Application extension vocabulary; these terms are never emitted under the official S223 IRI.
pub const APP_NS: &str = "urn:ace:s223-portal:";
/// Named graph holding application metadata, excluded from default S223 validation.
pub const APP_GRAPH: &str = "urn:ace:s223-portal:application";

pub(crate) fn validate_semantics(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    out.extend(crate::properties::validate(doc));
    for block in &doc.function_blocks {
        let Some(_interface) = s223_model::function_interface(&block.class_iri) else {
            out.push(diag(
                "UnsupportedFunctionImplementation",
                Severity::Error,
                format!("No supported interface for {}", block.class_iri),
                vec![block.id.clone()],
            ));
            continue;
        };
        let implementation =
            s223_model::control_implementation(&block.class_iri).expect("validated implementation");
        for port in implementation.ports.iter().filter(|p| p.required) {
            let driven = |name: &str| {
                block.bindings.iter().any(|binding| binding.port == name)
                    || doc.function_wires.iter().flatten().any(|wire| {
                        if port.direction == s223_model::ControlDirection::Input {
                            wire.to.function_id == block.id && wire.to.port == name
                        } else {
                            wire.from.function_id == block.id && wire.from.port == name
                        }
                    })
            };
            if driven(&port.name) {
                continue;
            }
            match s223_model::control_port_elements(
                &block.class_iri,
                block.parameters.as_ref(),
                &port.name,
            ) {
                Ok(elements) => {
                    for element in elements {
                        if !driven(&element) {
                            out.push(diag(
                                "MissingFunctionBinding",
                                Severity::Error,
                                format!("Required function element {element} is unbound"),
                                vec![block.id.clone(), element],
                            ));
                        }
                    }
                }
                Err(reason) => out.push(diag(
                    "InvalidControlShape",
                    Severity::Error,
                    reason,
                    vec![block.id.clone(), port.name.clone()],
                )),
            }
        }
        for binding in &block.bindings {
            if let Some(target) = implementation
                .ports
                .iter()
                .find(|port| port.name == binding.port)
                .and_then(|port| port.actuation_target_template.as_deref())
            {
                let owner = doc
                    .properties
                    .iter()
                    .find(|p| p.id == binding.property)
                    .and_then(|property| {
                        doc.equipment.iter().find(|node| node.id == property.owner)
                    });
                if owner.is_none_or(|node| node.template != target) {
                    out.push(diag(
                        "InvalidActuationTarget",
                        Severity::Error,
                        format!(
                            "{} must bind a property owned by physical {target} equipment",
                            binding.port
                        ),
                        vec![block.id.clone(), binding.property.clone()],
                    ));
                }
            }
            if let Err(reason) = s223_model::resolved_control_port(
                &block.class_iri,
                block.parameters.as_ref(),
                &binding.port,
            ) {
                out.push(diag(
                    "UnknownFunctionPort",
                    Severity::Error,
                    reason,
                    vec![block.id.clone(), binding.port.clone()],
                ));
            }
        }
    }
    out.extend(crate::control_graph::validate(doc));
    for diagnostic in &mut out {
        diagnostic.layer = Some("control".into());
    }
    out
}

pub(crate) fn emit_semantics(
    doc: &ProjectDocument,
    graph: &s223_rdf::Graph,
) -> Result<(), Vec<Diagnostic>> {
    let ns = s223_rdf::S223_NS;
    let base = format!("urn:pid:{}:entity:", doc.project.id);
    let rdf_type = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
    let error =
        |e: s223_rdf::RdfError| vec![diag("RdfError", Severity::Error, e.to_string(), vec![])];
    let add = |subject: &str, predicate: &str, object: &str| {
        graph.add_iri(subject, predicate, object).map_err(error)
    };
    let system = format!("urn:pid:{}:system", doc.project.id);
    add(&system, rdf_type, &format!("{ns}System"))?;
    graph
        .add_typed_literal(
            &system,
            &format!("{APP_NS}projectRoot"),
            "true",
            "http://www.w3.org/2001/XMLSchema#boolean",
        )
        .map_err(error)?;
    graph
        .add_literal(
            &system,
            &format!("{APP_NS}sourceProject"),
            &stable_json(doc).map_err(|e| {
                vec![diag(
                    "Serialization",
                    Severity::Error,
                    e.to_string(),
                    vec![],
                )]
            })?,
        )
        .map_err(error)?;
    graph
        .add_literal(
            &system,
            "http://www.w3.org/2000/01/rdf-schema#label",
            &doc.project.name,
        )
        .map_err(error)?;
    for equipment in doc.equipment.iter().filter(|equipment| {
        equipment.template != "zone-air-space"
            && equipment.contained_in.is_none()
            && !doc
                .systems
                .iter()
                .flatten()
                .any(|s| s.members.contains(&equipment.id))
    }) {
        add(
            &system,
            &format!("{ns}hasMember"),
            &format!("{base}{}", equipment.id),
        )?;
    }
    for child in doc.systems.iter().flatten().filter(|child| {
        !doc.systems
            .iter()
            .flatten()
            .any(|parent| parent.members.contains(&child.id))
    }) {
        add(
            &system,
            &format!("{ns}hasMember"),
            &format!("{base}{}", child.id),
        )?;
    }
    for zone in &doc.zones {
        graph
            .add_literal(
                &format!("{base}{}", zone.id),
                "http://www.w3.org/2000/01/rdf-schema#label",
                &zone.name,
            )
            .map_err(error)?;
    }
    crate::properties::emit(doc, graph)?;
    for block in &doc.function_blocks {
        let iri = format!("{base}{}", block.id);

        add(&iri, rdf_type, &format!("{ns}Function"))?;
        let title = block
            .id
            .rsplit(['#', '/', ':'])
            .next()
            .unwrap_or(&block.id)
            .replace(['-', '_'], " ");
        graph
            .add_literal(&iri, "http://www.w3.org/2000/01/rdf-schema#label", &title)
            .map_err(error)?;
        if doc.equipment.iter().any(|node| {
            node.id == block.equipment
                && !["junction", "zone-air-space"].contains(&node.template.as_str())
        }) {
            add(
                &format!("{base}{}", block.equipment),
                &format!("{ns}executes"),
                &iri,
            )?;
        } else {
            add(
                &iri,
                &format!("{APP_NS}hostedBy"),
                &format!("{base}{}", block.equipment),
            )?;
        }
        for binding in &block.bindings {
            let property = format!("{base}{}", binding.property);
            let output = s223_model::resolved_control_port(
                &block.class_iri,
                block.parameters.as_ref(),
                &binding.port,
            )
            .expect("validated control connector")
            .direction
                == s223_model::ControlDirection::Output;
            if s223_model::control_implementation(&block.class_iri).is_some_and(|implementation| {
                implementation.ports.iter().any(|port| {
                    port.name == binding.port && port.actuation_target_template.is_some()
                })
            }) {
                let source = doc
                    .properties
                    .iter()
                    .find(|candidate| candidate.id == binding.property)
                    .expect("validated property");
                add(
                    &format!("{base}{}", source.owner),
                    &format!("{ns}actuatedByProperty"),
                    &property,
                )?;
            }
            add(
                &iri,
                &format!("{ns}{}", if output { "hasOutput" } else { "hasInput" }),
                &property,
            )?;
        }
    }
    crate::control_graph::emit(doc, graph)?;
    Ok(())
}
