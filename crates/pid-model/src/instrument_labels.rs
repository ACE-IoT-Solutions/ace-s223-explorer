//! Presentation loop labels derived from actual observed properties and PID bindings.
//! Ordinals are deterministic display labels, not authored field instrument tags.
use crate::ProjectDocument;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

/// Exact Function identity and its generated presentation loop label.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ControllerLoop {
    /// Actual S223 Function resource IRI, restored for imported graphs.
    pub function_iri: String,
    /// Generated presentation label, not an installed asset tag.
    pub tag: String,
}

/// Native presentation labels grouped by physical Sensor and actual Function identity.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InstrumentLabels {
    /// Physical Sensor equipment id to measurement code and loop label.
    pub sensors: BTreeMap<String, (String, String)>,
    /// Registered PID Function id to measurement code and loop label.
    pub functions: BTreeMap<String, (String, String)>,
    /// Actual Controller equipment hosts to all their sorted PID presentation labels.
    pub controllers: BTreeMap<String, Vec<ControllerLoop>>,
}

/// Resolve instrument labels without guessing from equipment names or Sensor subclasses.
pub fn instrument_labels(doc: &ProjectDocument) -> InstrumentLabels {
    let canonical = |id: &str| {
        doc.sensors
            .iter()
            .find(|s| s.property == id || s.observes == id)
            .map(|s| s.observes.clone())
            .unwrap_or_else(|| id.to_owned())
    };
    let pids: Vec<_> =
        doc.function_blocks
            .iter()
            .filter(|f| {
                matches!(f.class_iri.as_str(),
            "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.PID" |
            "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.PIDWithReset")
                    && s223_model::control_implementation(&f.class_iri).is_some()
            })
            .filter_map(|f| {
                f.bindings
                    .iter()
                    .find(|b| b.port == "u_m")
                    .map(|b| (f, canonical(&b.property)))
            })
            .collect();
    let ids: BTreeSet<_> = doc
        .sensors
        .iter()
        .map(|s| s.observes.clone())
        .chain(pids.iter().map(|(_, id)| id.clone()))
        .collect();
    let ordinals: BTreeMap<_, _> = ids
        .into_iter()
        .enumerate()
        .map(|(n, id)| (id, n + 101))
        .collect();
    let code = |id: &str| {
        let property = doc.properties.iter().find(|p| p.id == id);
        let differential = doc
            .sensors
            .iter()
            .any(|s| s.observes == id && s.reference_location.is_some());
        property
            .map(|p| {
                s223_model::glyphs::measurement_code(
                    &p.quantity_kind,
                    p.enumeration_kind.as_deref(),
                    differential,
                )
            })
            .unwrap_or("X")
    };
    let mut out = InstrumentLabels::default();
    for sensor in &doc.sensors {
        let c = code(&sensor.observes);
        out.sensors.insert(
            sensor.equipment.clone(),
            (
                c.into(),
                s223_model::glyphs::instrument_tag(c, ordinals[&sensor.observes], false),
            ),
        );
    }
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (f, id) in &pids {
        groups.entry(id.clone()).or_default().push(f.id.clone());
    }
    for ids in groups.values_mut() {
        ids.sort();
    }
    for (f, id) in pids {
        let c = code(&id);
        let peers = &groups[&id];
        let mut tag = s223_model::glyphs::instrument_tag(c, ordinals[&id], true);
        if peers.len() > 1 {
            tag.push_str(&format!(
                ".{}",
                peers.iter().position(|p| p == &f.id).unwrap() + 1
            ));
        }
        out.functions.insert(f.id.clone(), (c.into(), tag.clone()));
        if doc
            .equipment
            .iter()
            .find(|e| e.id == f.equipment)
            .is_some_and(|e| {
                s223_model::equipment_catalog().iter().any(|t| {
                    t.id == e.template && s223_model::class_is_a(&t.s223_class, "Controller")
                })
            })
        {
            out.controllers
                .entry(f.equipment.clone())
                .or_default()
                .push(ControllerLoop {
                    function_iri: crate::resource_iri(doc, &f.id),
                    tag,
                });
        }
    }
    for tags in out.controllers.values_mut() {
        tags.sort_by(|a, b| a.function_iri.cmp(&b.function_iri));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_property_and_pid_share_the_loop_even_with_a_reading_alias() {
        let mut doc = crate::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
        let sensor = &mut doc.sensors[0];
        let source = sensor.observes.clone();
        let sensor_id = sensor.equipment.clone();
        sensor.property = "derived-reading".into();
        let function = doc
            .function_blocks
            .iter_mut()
            .find(|f| f.bindings.iter().any(|b| b.port == "u_m"))
            .unwrap();
        let function_id = function.id.clone();
        function
            .bindings
            .iter_mut()
            .find(|b| b.port == "u_m")
            .unwrap()
            .property = "derived-reading".into();
        let tags = instrument_labels(&doc);
        assert_eq!(tags.sensors[&sensor_id].0, "T");
        assert_eq!(
            tags.sensors[&sensor_id].1.trim_start_matches("TT"),
            tags.functions[&function_id].1.trim_start_matches("TIC")
        );
        doc.properties
            .iter_mut()
            .find(|p| p.id == source)
            .unwrap()
            .quantity_kind = "http://qudt.org/vocab/quantitykind/Pressure".into();
        assert_eq!(instrument_labels(&doc).sensors[&sensor_id].0, "P");
    }
}
