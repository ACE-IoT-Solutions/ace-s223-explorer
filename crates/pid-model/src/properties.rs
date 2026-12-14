use super::*;
const QUDT: &str = "http://qudt.org/schema/qudt/";
const BACNET: &str = "http://data.ashrae.org/bacnet/2020#";
pub(crate) fn validate(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for property in &doc.properties {
        for aspect in property.aspects.iter().flatten() {
            if !vocabulary_is(aspect, "EnumerationKind") {
                out.push(diag(
                    "InvalidPropertyAspect",
                    Severity::Error,
                    "Property aspect must be a pinned EnumerationKind value".into(),
                    vec![property.id.clone(), aspect.clone()],
                ));
            }
        }
        if let Some(kind) = &property.enumeration_kind {
            if !vocabulary_is(kind, "EnumerationKind")
                || property
                    .enumeration_value
                    .as_deref()
                    .is_some_and(|v| !vocabulary_is(v, kind))
                || property.value.is_some()
                || property.setpoint.is_some()
                || property.deadband.is_some()
            {
                out.push(diag("InvalidEnumeration", Severity::Error, "Enumerated properties require a pinned kind and a value of that kind, without quantitative value/setpoint/deadband fields".into(), vec![property.id.clone()]));
            }
        } else {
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
            if property.enumeration_value.is_some() {
                out.push(diag(
                    "MissingEnumerationKind",
                    Severity::Error,
                    "Enumeration values require an EnumerationKind".into(),
                    vec![property.id.clone()],
                ));
            }
            if property
                .value
                .as_deref()
                .is_some_and(|v| !v.parse::<f64>().is_ok_and(f64::is_finite))
            {
                out.push(diag(
                    "InvalidNumericValue",
                    Severity::Error,
                    "Quantitative values must be finite numeric lexical forms".into(),
                    vec![property.id.clone()],
                ));
            }
        }
        if property
            .of_medium
            .as_deref()
            .is_some_and(|m| s223_model::medium_class(m).is_none())
        {
            out.push(diag(
                "UnknownMedium",
                Severity::Error,
                "Property ofMedium must be a supported medium key".into(),
                vec![property.id.clone()],
            ));
        }
        if property
            .of_substance
            .as_deref()
            .is_some_and(|s| !vocabulary_is(s, "EnumerationKind-Substance"))
        {
            out.push(diag(
                "InvalidPropertySubstance",
                Severity::Error,
                "ofSubstance must identify a pinned constituent or particulate".into(),
                vec![property.id.clone()],
            ));
        }
        if property.of_substance.is_some() && property.of_medium.is_none() {
            out.push(diag("MissingPropertyMedium",Severity::Error,"ofSubstance requires an explicit ofMedium; choose the measured medium before the substance.".into(),vec![property.id.clone()]));
        }
        if property
            .quantity_kind
            .rsplit(['#', '/'])
            .next()
            .is_some_and(|q| q.contains("Concentration"))
            && (property.of_substance.is_none() || property.of_medium.is_none())
        {
            out.push(diag("IncompleteConcentrationContext",Severity::Error,"Concentration properties require explicit ofSubstance and ofMedium; no substance or medium is guessed.".into(),vec![property.id.clone()]));
        }
        if property.behavior.as_deref().is_some_and(|b| {
            !["observable", "actuatable", "observable-actuatable", "value"].contains(&b)
        }) {
            out.push(diag(
                "InvalidPropertyBehavior",
                Severity::Error,
                "Property behavior must be observable, actuatable, observable-actuatable, or value"
                    .into(),
                vec![property.id.clone()],
            ));
        }
        for (relation, target) in [
            ("setpoint", &property.setpoint),
            ("deadband", &property.deadband),
        ] {
            if let Some(target) = target {
                if target == &property.id
                    || doc
                        .properties
                        .iter()
                        .find(|p| &p.id == target)
                        .is_none_or(|p| {
                            p.enumeration_kind.is_some()
                                || !s223_model::qudt::quantity_kinds_compatible(
                                    &property.quantity_kind,
                                    &p.quantity_kind,
                                )
                                || s223_model::qudt::conversion(&property.unit, &p.unit).is_err()
                        })
                {
                    out.push(diag("InvalidPropertyRelation", Severity::Error, format!("{relation} must reference a distinct quantitative property with commensurate pinned quantity kinds and units"), vec![property.id.clone(), target.clone()]));
                }
            }
        }
        if property
            .external_references
            .as_ref()
            .is_some_and(|r| !r.is_empty())
            && (property.value.is_some() || property.enumeration_value.is_some())
        {
            out.push(diag(
                "ConflictingPropertySource",
                Severity::Error,
                "A property cannot have both an external reference and an authored value".into(),
                vec![property.id.clone()],
            ));
        }
        for reference in property.external_references.iter().flatten() {
            for identifier in [&reference.device_identifier, &reference.object_identifier]
                .into_iter()
                .flatten()
            {
                let valid = identifier.split_once(',').is_some_and(|(kind, instance)| {
                    !kind.is_empty()
                        && kind.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                        && !instance.starts_with('0')
                        && instance.parse::<u32>().is_ok_and(|n| n > 0)
                });
                if !valid {
                    out.push(diag(
                        "InvalidBacnetReference",
                        Severity::Error,
                        "BACnet identifiers must match the pinned type,positive-instance pattern"
                            .into(),
                        vec![property.id.clone()],
                    ));
                }
            }
            if reference
                .priority_for_writing
                .is_some_and(|p| !(1..=16).contains(&p))
            {
                out.push(diag(
                    "InvalidBacnetPriority",
                    Severity::Error,
                    "BACnet command priority must be 1 through 16".into(),
                    vec![property.id.clone()],
                ));
            }
        }
    }
    out
}

pub(crate) fn emit(doc: &ProjectDocument, graph: &s223_rdf::Graph) -> Result<(), Vec<Diagnostic>> {
    let ns = s223_rdf::S223_NS;
    let rdf_type = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
    let error =
        |e: s223_rdf::RdfError| vec![diag("RdfError", Severity::Error, e.to_string(), vec![])];
    let actuated_properties = doc
        .function_blocks
        .iter()
        .flat_map(|block| {
            let implementation = s223_model::control_implementation(&block.class_iri);
            block.bindings.iter().filter_map(move |binding| {
                implementation
                    .is_some_and(|implementation| {
                        implementation.ports.iter().any(|port| {
                            port.name == binding.port && port.actuation_target_template.is_some()
                        })
                    })
                    .then_some(binding.property.as_str())
            })
        })
        .collect::<std::collections::BTreeSet<_>>();
    for property in &doc.properties {
        let iri = resource_iri(doc, &property.id);
        let output = property
            .behavior
            .as_deref()
            .is_some_and(|b| b.contains("actuatable"))
            || actuated_properties.contains(property.id.as_str());
        let observed = property
            .behavior
            .as_deref()
            .is_some_and(|b| b.starts_with("observable"))
            || doc
                .sensors
                .iter()
                .any(|sensor| sensor.observes == property.id);
        let prefix = if property.enumeration_kind.is_some() {
            "Enumerated"
        } else {
            "Quantifiable"
        };
        let base_class = if property.enumeration_kind.is_some() {
            "EnumerableProperty"
        } else {
            "QuantifiableProperty"
        };
        graph
            .add_iri(&iri, rdf_type, &format!("{ns}{base_class}"))
            .map_err(error)?;
        for (active, suffix) in [
            (observed, "ObservableProperty"),
            (output, "ActuatableProperty"),
        ] {
            if active {
                graph
                    .add_iri(&iri, rdf_type, &format!("{ns}{prefix}{suffix}"))
                    .map_err(error)?;
            }
        }
        if doc
            .properties
            .iter()
            .any(|measured| measured.setpoint.as_deref() == Some(property.id.as_str()))
        {
            graph
                .add_iri(
                    &iri,
                    &format!("{ns}hasAspect"),
                    &format!("{ns}Aspect-Setpoint"),
                )
                .map_err(error)?;
        }
        for aspect in property.aspects.iter().flatten() {
            graph
                .add_iri(&iri, &format!("{ns}hasAspect"), &vocabulary_iri(aspect))
                .map_err(error)?;
        }
        if let Some(kind) = &property.enumeration_kind {
            graph
                .add_iri(
                    &iri,
                    &format!("{ns}hasEnumerationKind"),
                    &vocabulary_iri(kind),
                )
                .map_err(error)?;
            if let Some(value) = &property.enumeration_value {
                graph
                    .add_iri(&iri, &format!("{ns}hasValue"), &vocabulary_iri(value))
                    .map_err(error)?;
            }
        } else {
            graph
                .add_iri(
                    &iri,
                    &format!("{QUDT}hasQuantityKind"),
                    &property.quantity_kind,
                )
                .map_err(error)?;
            graph
                .add_iri(&iri, &format!("{QUDT}hasUnit"), &property.unit)
                .map_err(error)?;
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
            if doc
                .properties
                .iter()
                .any(|source| source.deadband.as_deref() == Some(&property.id))
                || property.quantity_kind.ends_with("TemperatureDifference")
                || doc
                    .sensors
                    .iter()
                    .any(|s| s.observes == property.id && s.reference_location.is_some())
            {
                graph
                    .add_typed_literal(
                        &iri,
                        &format!("{QUDT}isDeltaQuantity"),
                        "true",
                        "http://www.w3.org/2001/XMLSchema#boolean",
                    )
                    .map_err(error)?;
            }
        }
        if output {
            graph
                .add_iri(
                    &resource_iri(doc, &property.owner),
                    &format!("{ns}actuatedByProperty"),
                    &iri,
                )
                .map_err(error)?;
        }
        for (relation, target) in [
            ("hasSetpoint", &property.setpoint),
            ("hasDeadband", &property.deadband),
        ] {
            if let Some(target) = target {
                graph
                    .add_iri(&iri, &format!("{ns}{relation}"), &resource_iri(doc, target))
                    .map_err(error)?;
            }
        }
        if let Some(medium) = &property.of_medium {
            graph
                .add_iri(
                    &iri,
                    &format!("{ns}ofMedium"),
                    &format!(
                        "{ns}{}",
                        s223_model::medium_class(medium).expect("validated medium")
                    ),
                )
                .map_err(error)?;
        }
        if let Some(substance) = &property.of_substance {
            graph
                .add_iri(
                    &iri,
                    &format!("{ns}ofSubstance"),
                    &vocabulary_iri(substance),
                )
                .map_err(error)?;
        }
        for (index, reference) in property.external_references.iter().flatten().enumerate() {
            let target = format!(
                "urn:pid:{}:reference:{}:{index}",
                doc.project.id, property.id
            );
            graph
                .add_iri(&iri, &format!("{ns}hasExternalReference"), &target)
                .map_err(error)?;
            graph
                .add_iri(&target, rdf_type, &format!("{ns}BACnetExternalReference"))
                .map_err(error)?;
            for (name, value) in [
                ("device-identifier", &reference.device_identifier),
                ("object-identifier", &reference.object_identifier),
                ("property-identifier", &reference.property_identifier),
                ("device-name", &reference.device_name),
                ("object-name", &reference.object_name),
            ] {
                if let Some(value) = value {
                    graph
                        .add_literal(&target, &format!("{BACNET}{name}"), value)
                        .map_err(error)?;
                }
            }
            for (name, value) in [
                ("property-array-index", reference.property_array_index),
                (
                    "priority-for-writing",
                    reference.priority_for_writing.map(u32::from),
                ),
            ] {
                if let Some(value) = value {
                    graph
                        .add_typed_literal(
                            &target,
                            &format!("{BACNET}{name}"),
                            &value.to_string(),
                            "http://www.w3.org/2001/XMLSchema#nonNegativeInteger",
                        )
                        .map_err(error)?;
                }
            }
        }
    }
    Ok(())
}
