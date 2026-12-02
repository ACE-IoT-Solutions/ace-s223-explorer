use super::*;
fn location<'a>(doc: &'a ProjectDocument, sensor: &Sensor) -> Option<&'a str> {
    let property = doc
        .properties
        .iter()
        .find(|property| property.id == sensor.observes)?;
    if let Some(node) = doc.equipment.iter().find(|node| node.id == property.owner) {
        return Some(node.id.as_str());
    }
    doc.zones
        .iter()
        .find(|zone| zone.id == property.owner)?
        .air_space
        .as_deref()
}
pub(crate) fn validate(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let mut errors = Vec::new();
    for sensor in &doc.sensors {
        if doc
            .equipment
            .iter()
            .find(|node| node.id == sensor.equipment)
            .is_some_and(|node| node.template != "temperature-sensor")
        {
            errors.push(diag(
                "InvalidSensorEquipment",
                Severity::Error,
                "Observation binding must identify supported physical sensor equipment".into(),
                vec![sensor.id.clone(), sensor.equipment.clone()],
            ));
        }
        if location(doc, sensor).is_none() {
            errors.push(diag("MissingObservationLocation",Severity::Error,"Observation location must be a modeled Connectable property owner or a zone's enclosed DomainSpace".into(),vec![sensor.id.clone(),sensor.observes.clone()]));
        }
        if doc
            .properties
            .iter()
            .find(|p| p.id == sensor.observes)
            .is_some_and(|property| {
                property.quantity_kind != "http://qudt.org/vocab/quantitykind/Temperature"
            })
        {
            errors.push(diag(
                "IncompatibleSensorQuantity",
                Severity::Error,
                "Temperature sensor must observe a Temperature quantity".into(),
                vec![sensor.id.clone(), sensor.observes.clone()],
            ));
        }
    }
    errors
}
pub(crate) fn emit(doc: &ProjectDocument, graph: &s223_rdf::Graph) -> Result<(), Vec<Diagnostic>> {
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
                &format!(
                    "{base}{}",
                    location(doc, sensor).expect("validated observation location")
                ),
            )
            .map_err(err)?;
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
