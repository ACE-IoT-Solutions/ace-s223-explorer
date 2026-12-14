//! Standards-only equivalent reading references for the retained Sensor output field.
use super::*;
pub(crate) fn validate(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let mut errors = vec![];
    for sensor in doc.sensors.iter().filter(|s| s.property != s.observes) {
        let source = doc.properties.iter().find(|p| p.id == sensor.observes);
        let reading = doc.properties.iter().find(|p| p.id == sensor.property);
        let (Some(source), Some(reading)) = (source, reading) else {
            continue;
        };
        if reading.value.is_some()
            || reading.enumeration_value.is_some()
            || reading
                .external_references
                .as_ref()
                .is_some_and(|refs| !refs.is_empty())
        {
            errors.push(diag("SensorReadingReferenceConflict", Severity::Error,
                "A Sensor reading reference cannot also declare a static value or external reference".into(), vec![sensor.id.clone(), reading.id.clone()]));
        }
        let compatible = if source.enumeration_kind.is_some() {
            source.enumeration_kind == reading.enumeration_kind
        } else {
            reading.enumeration_kind.is_none()
                && source.quantity_kind == reading.quantity_kind
                && s223_model::qudt::conversion(&source.unit, &reading.unit).is_ok()
        };
        if !compatible {
            errors.push(diag("UnsupportedSensorReadingAlias", Severity::Error,
                "The reading alias must represent the same measured quantity or EnumerationKind, with convertible units".into(), vec![sensor.id.clone(), source.id.clone(), reading.id.clone()]));
        }
    }
    errors
}
pub(crate) fn emit(doc: &ProjectDocument, graph: &s223_rdf::Graph) -> Result<(), Vec<Diagnostic>> {
    for sensor in doc.sensors.iter().filter(|s| s.property != s.observes) {
        let reading = resource_iri(doc, &sensor.property);
        graph
            .add_iri(
                &reading,
                &format!("{}hasInternalReference", s223_rdf::S223_NS),
                &resource_iri(doc, &sensor.observes),
            )
            .map_err(|e| {
                vec![diag(
                    "ObservationReferenceRdf",
                    Severity::Error,
                    e.to_string(),
                    vec![sensor.id.clone()],
                )]
            })?;
        if sensor.reference_location.is_some() {
            graph
                .add_typed_literal(
                    &reading,
                    "http://qudt.org/schema/qudt/isDeltaQuantity",
                    "true",
                    "http://www.w3.org/2001/XMLSchema#boolean",
                )
                .map_err(|e| {
                    vec![diag(
                        "ObservationReferenceRdf",
                        Severity::Error,
                        e.to_string(),
                        vec![sensor.id.clone()],
                    )]
                })?;
        }
    }
    Ok(())
}
