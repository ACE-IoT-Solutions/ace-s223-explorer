use super::*;

/// Application extension vocabulary; these terms are never emitted under the official S223 IRI.
pub const APP_NS: &str = "urn:ace:s223-portal:";

pub(crate) fn validate_semantics(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for property in &doc.properties {
        for (name, iri) in [
            ("quantityKind", &property.quantity_kind),
            ("unit", &property.unit),
        ] {
            if s223_rdf::validate_iri(iri).is_err() {
                out.push(diag(
                    "InvalidPropertyIri",
                    Severity::Error,
                    format!("{name} must be an absolute RDF IRI"),
                    vec![property.id.clone()],
                ));
            }
        }
        if let Some(value) = &property.value {
            if !value.parse::<f64>().is_ok_and(f64::is_finite) {
                out.push(diag(
                    "InvalidNumericValue",
                    Severity::Error,
                    "Quantitative property values must be finite numeric lexical forms".into(),
                    vec![property.id.clone()],
                ));
            }
        }
    }
    for block in &doc.function_blocks {
        let Some(interface) = s223_model::function_interface(&block.class_iri) else {
            out.push(diag(
                "UnsupportedFunctionImplementation",
                Severity::Error,
                format!("No supported interface for {}", block.class_iri),
                vec![block.id.clone()],
            ));
            continue;
        };
        for port in interface.inputs.iter().chain(&interface.outputs) {
            if !block.bindings.iter().any(|binding| &binding.port == port) {
                out.push(diag(
                    "MissingFunctionBinding",
                    Severity::Error,
                    format!("Required function port {port} is unbound"),
                    vec![block.id.clone(), port.clone()],
                ));
            }
        }
        let implementation = s223_model::control_catalog()
            .into_iter()
            .find(|item| item.class_iri == block.class_iri)
            .expect("validated implementation");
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
            if !interface.inputs.contains(&binding.port)
                && !interface.outputs.contains(&binding.port)
            {
                out.push(diag(
                    "UnknownFunctionPort",
                    Severity::Error,
                    format!("Unknown control port {}", binding.port),
                    vec![block.id.clone(), binding.port.clone()],
                ));
            }
        }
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
        equipment.template != "junction" && equipment.template != "zone-air-space"
    }) {
        add(
            &system,
            &format!("{ns}hasMember"),
            &format!("{base}{}", equipment.id),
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
    for property in &doc.properties {
        let iri = format!("{base}{}", property.id);
        let is_output = doc.function_blocks.iter().any(|block| {
            s223_model::control_catalog()
                .into_iter()
                .find(|item| item.class_iri == block.class_iri)
                .is_some_and(|implementation| {
                    block.bindings.iter().any(|binding| {
                        binding.property == property.id
                            && implementation.ports.iter().any(|port| {
                                port.name == binding.port
                                    && port.actuation_target_template.is_some()
                            })
                    })
                })
        });
        let observed = doc
            .sensors
            .iter()
            .any(|sensor| sensor.observes == property.id);
        let class = if is_output {
            "QuantifiableActuatableProperty"
        } else if observed {
            "QuantifiableObservableProperty"
        } else {
            "QuantifiableProperty"
        };
        add(&iri, rdf_type, &format!("{ns}{class}"))?;
        add(
            &iri,
            "http://qudt.org/schema/qudt/hasQuantityKind",
            &property.quantity_kind,
        )?;
        add(&iri, "http://qudt.org/schema/qudt/hasUnit", &property.unit)?;
        if let Some(value) = &property.value {
            graph
                .add_typed_literal(
                    &iri,
                    &format!("{ns}hasValue"),
                    value,
                    "http://www.w3.org/2001/XMLSchema#double",
                )
                .map_err(error)?;
        }
    }
    for block in &doc.function_blocks {
        let iri = format!("{base}{}", block.id);
        let interface =
            s223_model::function_interface(&block.class_iri).expect("validated interface");
        add(&iri, rdf_type, &format!("{ns}Function"))?;
        add(
            &iri,
            &format!("{APP_NS}implementationClass"),
            &block.class_iri,
        )?;
        add(
            &iri,
            &format!("{APP_NS}hostedBy"),
            &format!("{base}{}", block.equipment),
        )?;
        for binding in &block.bindings {
            let property = format!("{base}{}", binding.property);
            let output = interface.outputs.contains(&binding.port);
            if s223_model::control_catalog()
                .into_iter()
                .find(|item| item.class_iri == block.class_iri)
                .is_some_and(|implementation| {
                    implementation.ports.iter().any(|port| {
                        port.name == binding.port && port.actuation_target_template.is_some()
                    })
                })
            {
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
            let binding_iri = format!(
                "urn:pid:{}:binding:{}:{}",
                doc.project.id, block.id, binding.port
            );
            add(&iri, &format!("{APP_NS}hasBinding"), &binding_iri)?;
            add(&binding_iri, &format!("{APP_NS}boundProperty"), &property)?;
            graph
                .add_literal(&binding_iri, &format!("{APP_NS}portName"), &binding.port)
                .map_err(error)?;
            graph
                .add_literal(
                    &binding_iri,
                    &format!("{APP_NS}direction"),
                    if output { "output" } else { "input" },
                )
                .map_err(error)?;
        }
    }
    Ok(())
}
