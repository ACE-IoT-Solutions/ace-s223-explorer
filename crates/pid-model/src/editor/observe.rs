//! Atomic observation repair using an explicit native prerequisite's typed recipe.
use super::{records::*, CreateOptions, EditorCatalog, EditorKind, EditorTarget};
use crate::{Diagnostic, ProjectDocument};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

/// Typed observation requirement; identities may be local keys or original RDF IRIs.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ObservationRecipe {
    /// Exact existing equipment, Connection or ConnectionPoint.
    pub location: String,
    /// Existing unobserved Property, if available.
    pub property: Option<String>,
    /// Explicit pinned sensor catalog template.
    pub sensor_template: String,
    /// Required QUDT QuantityKind for quantitative observations.
    pub quantity_kind: String,
    /// Required QUDT unit for quantitative observations.
    pub unit: String,
    /// Required S223 EnumerationKind for enumerated observations.
    pub enumeration_kind: Option<String>,
    /// Human-facing observation name.
    pub name: String,
}
fn key(doc: &ProjectDocument, input: &str) -> String {
    super::inspector_candidates::resource_choices(doc)
        .into_iter()
        .find(|choice| choice.value == input || choice.source_id.as_deref() == Some(input))
        .map(|choice| choice.value)
        .or_else(|| {
            doc.properties
                .iter()
                .find(|p| p.id == input || crate::resource_iri(doc, &p.id) == input)
                .map(|p| p.id.clone())
        })
        .unwrap_or_else(|| input.into())
}
pub(super) fn create(
    doc: &ProjectDocument,
    recipe: &ObservationRecipe,
    catalog: &EditorCatalog,
) -> Result<(ProjectDocument, EditorTarget), Diagnostic> {
    let location = key(doc, &recipe.location);
    if !crate::observation_resource_exists(doc, &location) {
        return Err(error(
            "EditorInvalidObservationLocation",
            "The required observation location is no longer present.",
            vec![recipe.location.clone()],
        ));
    }
    let template = catalog
        .equipment
        .iter()
        .find(|t| t.id == recipe.sensor_template && t.sensor && !t.requires_reference_location)
        .ok_or_else(|| {
            error(
                "EditorInvalidObservationRecipe",
                "Choose a compatible non-differential Sensor recipe for this requirement.",
                vec![recipe.location.clone()],
            )
        })?;
    if !s223_model::sensor_property_compatible(
        &template.s223_class,
        &recipe.quantity_kind,
        recipe.enumeration_kind.as_deref(),
    ) {
        return Err(error(
            "EditorIncompatibleObservation",
            "The Sensor recipe does not match the required value type.",
            vec![recipe.location.clone()],
        ));
    }
    let mut value = serde_json::to_value(doc).expect("typed document");
    let candidates: Vec<_> = doc
        .properties
        .iter()
        .filter(|p| {
            p.owner == location
                && p.behavior.as_deref() == Some("observable")
                && p.quantity_kind == recipe.quantity_kind
                && p.enumeration_kind == recipe.enumeration_kind
                && !doc.sensors.iter().any(|sensor| sensor.observes == p.id)
        })
        .map(|p| p.id.clone())
        .collect();
    if recipe.property.is_none() && candidates.len() > 1 {
        return Err(error(
            "EditorAmbiguousObservation",
            "Choose which existing compatible Property this Sensor should observe.",
            candidates,
        ));
    }
    let existing = recipe
        .property
        .clone()
        .or_else(|| (candidates.len() == 1).then(|| candidates[0].clone()));
    let property = if let Some(existing) = &existing {
        let existing = key(doc, existing);
        let p = doc
            .properties
            .iter()
            .find(|p| p.id == existing)
            .ok_or_else(|| {
                error(
                    "EditorMissingProperty",
                    "The required Property is no longer present.",
                    vec![existing.clone()],
                )
            })?;
        if p.quantity_kind != recipe.quantity_kind || p.enumeration_kind != recipe.enumeration_kind
        {
            return Err(error(
                "EditorIncompatibleObservation",
                "The existing Property does not match the required observation.",
                vec![existing],
            ));
        }
        existing
    } else {
        let id = requested_id(
            &value,
            None,
            &format!("{}-measurement", location.replace(':', "-")),
        )?;
        rows_mut(&mut value,"properties").push(json!({"id":id,"owner":location,"name":recipe.name,"quantityKind":recipe.quantity_kind,"unit":recipe.unit,"value":null,"behavior":"observable","enumerationKind":recipe.enumeration_kind}));
        id
    };
    let created = super::create::create(
        &mut value,
        &EditorKind::Sensor,
        &CreateOptions {
            template: Some(recipe.sensor_template.clone()),
            location: Some(location),
            observes: Some(property),
            name: Some(format!("{} sensor", recipe.name)),
            ..Default::default()
        },
        catalog,
    )?;
    Ok((
        serde_json::from_value(value).expect("atomic typed observation"),
        created,
    ))
}
