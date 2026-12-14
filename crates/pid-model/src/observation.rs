use super::*;
pub(crate) fn location<'a>(doc: &'a ProjectDocument, sensor: &'a Sensor) -> Option<&'a str> {
    if let Some(location) = sensor.observation_location.as_deref() {
        return observation_resource_exists(doc, location).then_some(location);
    }
    let property = doc
        .properties
        .iter()
        .find(|property| property.id == sensor.observes)?;
    if observation_resource_exists(doc, &property.owner) {
        return Some(&property.owner);
    }
    doc.zones
        .iter()
        .find(|zone| zone.id == property.owner)?
        .air_space
        .as_deref()
}
pub(crate) fn validate(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let mut errors = crate::observation_cardinality::validate(doc);
    errors.extend(crate::observation_aliases::validate(doc));
    for sensor in &doc.sensors {
        let template = doc
            .equipment
            .iter()
            .find(|node| node.id == sensor.equipment)
            .and_then(|node| {
                s223_model::equipment_catalog()
                    .into_iter()
                    .find(|t| t.id == node.template)
            });
        if template.as_ref().is_none_or(|t| !t.sensor) {
            errors.push(diag(
                "InvalidSensorEquipment",
                Severity::Error,
                "Observation binding must identify physical Sensor equipment".into(),
                vec![sensor.id.clone(), sensor.equipment.clone()],
            ));
        }
        if template
            .as_ref()
            .is_some_and(|t| t.requires_reference_location)
            && sensor.reference_location.is_none()
        {
            errors.push(diag(
                "MissingReferenceLocation",
                Severity::Error,
                "Differential sensor requires a baseline location".into(),
                vec![sensor.id.clone()],
            ));
        }
        if sensor.reference_location.as_deref().is_some_and(|r| {
            !observation_resource_exists(doc, r) || Some(r) == location(doc, sensor)
        }) {
            errors.push(diag("InvalidReferenceLocation", Severity::Error, "Reference location must name a distinct Connectable, Connection, or ConnectionPoint".into(), vec![sensor.id.clone()]));
        }
        if location(doc, sensor).is_none() {
            errors.push(diag("MissingObservationLocation",Severity::Error,"Observation location must be a modeled Connectable property owner or a zone's enclosed DomainSpace".into(),vec![sensor.id.clone(),sensor.observes.clone()]));
        }
        if let Some(property) = doc.properties.iter().find(|p| p.id == sensor.observes) {
            if template.as_ref().is_some_and(|t| {
                !s223_model::sensor_property_compatible(
                    &t.s223_class,
                    &property.quantity_kind,
                    property.enumeration_kind.as_deref(),
                )
            }) {
                errors.push(diag(
                    "IncompatibleSensorQuantity",
                    Severity::Error,
                    "Sensor observed value class, QuantityKind or EnumerationKind disagrees with its pinned class shape".into(),
                    vec![sensor.id.clone(), property.id.clone()],
                ));
            }
            if sensor.reference_location.is_some() && property.enumeration_kind.is_some() {
                errors.push(diag(
                    "InvalidDifferentialProperty",
                    Severity::Error,
                    "Differential observations require a quantifiable property".into(),
                    vec![sensor.id.clone(), property.id.clone()],
                ));
            }
        }
    }
    errors
}
pub(crate) fn emit(doc: &ProjectDocument, graph: &s223_rdf::Graph) -> Result<(), Vec<Diagnostic>> {
    crate::observation_aliases::emit(doc, graph)?;
    let base = format!("urn:pid:{}:entity:", doc.project.id);
    let ns = s223_rdf::S223_NS;
    let err = |error: s223_rdf::RdfError| {
        vec![diag("RdfError", Severity::Error, error.to_string(), vec![])]
    };
    for sensor in &doc.sensors {
        let equipment = format!("{base}{}", sensor.equipment);
        let descriptor = format!("{base}{}", sensor.id);
        graph
            .add_iri(
                &equipment,
                &format!("{ns}observes"),
                &format!("{base}{}", sensor.observes),
            )
            .map_err(err)?;
        graph
            .add_iri(
                &equipment,
                &format!("{ns}hasObservationLocation"),
                &resource_iri(
                    doc,
                    location(doc, sensor).expect("validated observation location"),
                ),
            )
            .map_err(err)?;
        if let Some(reference) = &sensor.reference_location {
            graph
                .add_iri(
                    &equipment,
                    &format!("{ns}hasReferenceLocation"),
                    &resource_iri(doc, reference),
                )
                .map_err(err)?;
        }
        graph
            .add_iri(
                &descriptor,
                "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                &format!("{APP_NS}ObservationBinding"),
            )
            .map_err(err)?;
        for (predicate, target) in [
            ("sensorEquipment", &sensor.equipment),
            ("observedProperty", &sensor.observes),
            ("outputProperty", &sensor.property),
        ] {
            graph
                .add_iri(
                    &descriptor,
                    &format!("{APP_NS}{predicate}"),
                    &format!("{base}{target}"),
                )
                .map_err(err)?;
        }
    }
    Ok(())
}
