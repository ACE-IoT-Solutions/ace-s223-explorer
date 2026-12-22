//! Contextual sensor creation choices from actual properties and observation resources.
use super::{inspector_candidates, EditorChoice};
use crate::ProjectDocument;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
/// Required inputs for one actual contextual Sensor authoring action.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorSensorRecipe {
    /// Actual catalog template identifier.
    pub template: String,
    /// Actual S223 class label.
    pub label: String,
    /// Pinned differential-sensor requirement.
    pub requires_reference: bool,
    /// Only existing properties satisfying this sensor's pinned quantity restriction.
    pub properties: Vec<EditorChoice>,
    /// Existing Equipment/ConnectionPoint/Connection/space observation resources.
    pub locations: Vec<EditorChoice>,
}
/// No properties, interfaces or measurement locations are fabricated by this preparation step.
pub fn sensor_recipes(doc: &ProjectDocument) -> Vec<EditorSensorRecipe> {
    let locations: Vec<_> = inspector_candidates::resource_choices(doc)
        .into_iter()
        .filter(|choice| crate::observation_resource_exists(doc, &choice.value))
        .collect();
    let mut seen = std::collections::BTreeSet::new();
    let mut templates = s223_model::equipment_catalog().to_vec();
    templates.sort_by_key(|item| (item.id.len(), item.id.clone()));
    templates
        .iter()
        .filter(|template| template.sensor && seen.insert(template.s223_class.clone()))
        .map(|template| EditorSensorRecipe {
            template: template.id.clone(),
            label: template.s223_class.clone(),
            requires_reference: template.requires_reference_location,
            properties: doc
                .properties
                .iter()
                .filter(|property| {
                    !doc.sensors
                        .iter()
                        .any(|sensor| sensor.observes == property.id)
                        && s223_model::sensor_property_compatible(
                            &template.s223_class,
                            &property.quantity_kind,
                            property.enumeration_kind.as_deref(),
                        )
                })
                .map(|property| {
                    inspector_candidates::named_choice(doc, &property.id, &property.name)
                })
                .collect(),
            locations: locations.clone(),
        })
        .collect()
}
