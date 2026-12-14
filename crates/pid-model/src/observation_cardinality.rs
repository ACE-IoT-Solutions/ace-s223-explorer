//! Pinned Property inverse-observes and Sensor observes/location cardinalities.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
pub(crate) fn validate(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let mut observers = BTreeMap::<&str, BTreeSet<&str>>::new();
    let mut by_sensor = BTreeMap::<&str, Vec<&Sensor>>::new();
    for descriptor in &doc.sensors {
        observers
            .entry(&descriptor.observes)
            .or_default()
            .insert(&descriptor.equipment);
        by_sensor
            .entry(&descriptor.equipment)
            .or_default()
            .push(descriptor);
    }
    let mut errors = vec![];
    for (property, equipment) in observers {
        if equipment.len() > 1 {
            errors.push(diag("MultiplePropertyObservers", Severity::Error,
                "The pinned Property shape permits at most one observing entity; create a distinct measured Property for an additional Sensor".into(),
                std::iter::once(property.to_owned()).chain(equipment.into_iter().map(str::to_owned)).collect()));
        }
    }
    for (equipment, descriptors) in by_sensor {
        let observed = descriptors
            .iter()
            .map(|s| s.observes.as_str())
            .collect::<BTreeSet<_>>();
        let locations = descriptors
            .iter()
            .filter_map(|s| crate::observation::location(doc, s))
            .collect::<BTreeSet<_>>();
        let references = descriptors
            .iter()
            .filter_map(|s| s.reference_location.as_deref())
            .collect::<BTreeSet<_>>();
        if observed.len() > 1 || locations.len() > 1 || references.len() > 1 {
            errors.push(diag("ConflictingSensorObservation", Severity::Error,
                "The pinned Sensor shape allows exactly one observed Property and observation location, and at most one reference location".into(),
                std::iter::once(equipment.to_owned()).chain(descriptors.iter().map(|s| s.id.clone())).collect()));
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;
    fn project() -> ProjectDocument {
        parse(include_str!("../../../examples/single-duct-vav.json")).unwrap()
    }
    #[test]
    fn imported_or_edited_duplicate_property_observers_are_diagnosed() {
        let mut doc = project();
        let mut descriptor = doc.sensors[0].clone();
        descriptor.id = "second-observation".into();
        let mut sensor = doc
            .equipment
            .iter()
            .find(|e| e.id == descriptor.equipment)
            .unwrap()
            .clone();
        sensor.id = "second-sensor".into();
        descriptor.equipment = sensor.id.clone();
        doc.equipment.push(sensor);
        doc.sensors.push(descriptor);
        assert!(validate(&doc)
            .iter()
            .any(|d| d.code == "MultiplePropertyObservers"));
    }
    #[test]
    fn one_physical_sensor_cannot_observe_different_properties_or_locations() {
        let mut doc = project();
        let mut descriptor = doc.sensors[0].clone();
        descriptor.id = "other-observation".into();
        descriptor.observes = "supply-temp-setpoint".into();
        descriptor.observation_location = Some("fan:air-out".into());
        doc.sensors.push(descriptor);
        assert!(validate(&doc)
            .iter()
            .any(|d| d.code == "ConflictingSensorObservation"));
    }
    #[test]
    fn identical_descriptors_do_not_invent_a_pinned_cardinality_violation() {
        let mut doc = project();
        let mut descriptor = doc.sensors[0].clone();
        descriptor.id = "same-observation".into();
        doc.sensors.push(descriptor);
        assert!(validate(&doc).is_empty());
    }
}
