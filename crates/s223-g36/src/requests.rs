//! Topology-derived terminal requests use ordinary Integer Functions in the shared runtime.
use crate::*;
use pid_model::{GeneratedControlSource, ProjectDocument};
use std::collections::BTreeMap;
pub(super) fn expose_requests(document: &ProjectDocument, inspection: &mut G36Inspection) {
    expose_records(
        document.generated_controls.as_deref().unwrap_or_default(),
        inspection,
    )
}
pub(super) fn expose_records(records: &[GeneratedControlSource], inspection: &mut G36Inspection) {
    if records.is_empty() {
        return;
    }
    let source = crate::source_document("vav-reheat", &BTreeMap::new()).expect("pinned source");
    let outputs = &source.library.classes[&source.root.class].outputs;
    for record in records.iter() {
        for port in [
            "yLowFloAla",
            "yFloSenAla",
            "yLeaDamAla",
            "yLeaValAla",
            "yLowTemAla",
        ] {
            if let Some(iri) = record.output_properties.get(&format!("vav-reheat.{port}")) {
                inspection
                    .analytics_channels
                    .push(crate::G36AnalyticsChannel {
                        property_iri: iri.clone(),
                        label: outputs
                            .iter()
                            .find(|p| p.name == port)
                            .and_then(|p| p.meta.label.clone())
                            .unwrap_or_else(|| port.into()),
                        owner_iri: record.owner.clone(),
                        source_sequence: "vav-reheat".into(),
                        source_port: port.into(),
                        scope: "terminal".into(),
                    });
            }
        }
    }
    for configuration in &mut inspection.configurations {
        for point in &mut configuration.required_points {
            if crate::request_aggregation::aggregated(&point.port) {
                if let Some(iri) = records
                    .iter()
                    .filter(|s| s.owner == configuration.id)
                    .find_map(|s| {
                        s.input_properties
                            .get(&format!("{}.{}", point.sequence_id, point.port))
                    })
                {
                    point.property_iri = Some(iri.clone());
                    point.missing_reason = None;
                }
            }
        }
        for zone in &mut configuration.served_zones {
            for source in records.iter().filter(|s| s.owner == zone.terminal_iri) {
                for (port, property) in &source.output_properties {
                    if port.ends_with(".yZonTemResReq") {
                        zone.request_properties
                            .insert("temperature".into(), property.clone());
                    }
                    if port.ends_with(".yZonPreResReq") {
                        zone.request_properties
                            .insert("pressure".into(), property.clone());
                    }
                }
            }
        }
    }
}
