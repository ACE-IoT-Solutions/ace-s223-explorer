//! Observation repairs derived from actual missing Property facts, never diagnostic prose.
use crate::LayerManifest;
use pid_model::{editor::ObservationRecipe, GraphProjection};
pub(super) fn apply(projection: &GraphProjection, layer: &mut LayerManifest) {
    if layer.coverage.missing.is_empty() {
        return;
    }
    let doc = &projection.document;
    let generated = projection
        .graph
        .store()
        .iter()
        .filter_map(Result::ok)
        .filter(|quad| quad.predicate.as_str() == format!("{}generatedProperty", pid_model::APP_NS))
        .filter_map(|quad| match quad.object {
            s223_rdf::RdfTerm::NamedNode(node) => Some(node.as_str().to_owned()),
            _ => None,
        })
        .collect::<std::collections::BTreeSet<_>>();
    let mut catalog = s223_model::equipment_catalog();
    // Prefer a class with a matching declared observation constraint. Merely
    // being an unrestricted quantitative Sensor (for example FlowSensor) does
    // not justify choosing that quantity-specific nominal class for Temperature.
    catalog.sort_by_key(|template| {
        (
            if s223_model::sensor_has_typed_property_constraint(&template.s223_class) {
                0
            } else if template.s223_class == "Sensor" {
                1
            } else {
                2
            },
            std::cmp::Reverse(s223_model::class_priority(&template.s223_class)),
            template.id.len(),
            template.id.clone(),
        )
    });
    for missing in &mut layer.coverage.missing {
        let Some(property) = doc
            .properties
            .iter()
            .find(|property| projection.source_iri(&property.id) == missing.iri)
        else {
            continue;
        };
        if !observation_candidate(projection, property)
            || property.value.is_some()
            || property.enumeration_value.is_some()
            || !pid_model::observation_resource_exists(doc, &property.owner)
            || doc
                .sensors
                .iter()
                .any(|sensor| sensor.observes == property.id || sensor.property == property.id)
        {
            continue;
        }
        let Some(template) = catalog.iter().find(|template| {
            // Standalone palette availability does not apply: this recipe
            // supplies the Sensor's required existing Property and location.
            template.sensor
                && !template.requires_reference_location
                && s223_model::sensor_property_compatible(
                    &template.s223_class,
                    &property.quantity_kind,
                    property.enumeration_kind.as_deref(),
                )
        }) else {
            continue;
        };
        missing.observation_recipe = Some(ObservationRecipe {
            location: projection.source_iri(&property.owner),
            property: Some(missing.iri.clone()),
            sensor_template: template.id.clone(),
            quantity_kind: property.quantity_kind.clone(),
            unit: property.unit.clone(),
            enumeration_kind: property.enumeration_kind.clone(),
            name: property.name.clone(),
        });
    }
}

// A missing authored input is not automatically a physical measurement.
// Commands, desired values and source-produced signals need their own repairs.
fn observation_candidate(projection: &GraphProjection, property: &pid_model::Property) -> bool {
    let doc = &projection.document;
    if property
        .behavior
        .as_deref()
        .is_some_and(|behavior| behavior.contains("actuatable"))
        || property.aspects.iter().flatten().any(|aspect| {
            aspect == "Aspect-Setpoint"
                || aspect == &format!("{}Aspect-Setpoint", s223_rdf::S223_NS)
        })
        || doc.properties.iter().any(|p| {
            p.setpoint.as_deref() == Some(property.id.as_str())
                || p.deadband.as_deref() == Some(property.id.as_str())
        })
        || doc
            .design_values
            .iter()
            .flatten()
            .any(|binding| binding.property == property.id)
    {
        return false;
    }
    let iri = pid_model::resource_iri(doc, &property.id);
    !matches!(projection.graph.query(&format!("ASK {{ {{?function <{}hasOutput> <{iri}>}} UNION {{<{iri}> <http://qudt.org/schema/qudt/isDeltaQuantity> ?delta. FILTER(?delta = true)}} }}",s223_rdf::S223_NS)),Ok(s223_rdf::QueryResults::Boolean(true)))
}
