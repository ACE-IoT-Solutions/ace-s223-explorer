use pid_model::ProjectDocument;
pub(crate) fn trace_series(
    document: &ProjectDocument,
    result: &s223_plant_sim::SimulationResult,
) -> Vec<s223_fdd::PointSeries> {
    let mut series = result
        .property_metadata
        .iter()
        .map(|property| {
            let mut boolean = false;
            let samples = result
                .samples
                .iter()
                .filter_map(|sample| {
                    let value = sample
                        .property_values
                        .get(&property.property_id)
                        .copied()
                        .or_else(|| {
                            match sample.typed_control_values.get(&property.property_id) {
                                Some(s223_model::ControlValue::Boolean(value)) => {
                                    boolean = true;
                                    Some(if *value { 1. } else { 0. })
                                }
                                Some(s223_model::ControlValue::Integer(value))
                                    if (-(1i64 << 53)..=(1i64 << 53)).contains(value) =>
                                {
                                    Some(*value as f64)
                                }
                                _ => None,
                            }
                        })?;
                    Some(s223_fdd::Sample {
                        timestamp: sample.time_seconds.round() as i64,
                        value,
                    })
                })
                .collect();
            s223_fdd::PointSeries {
                property_id: if property.property_id.contains(":") {
                    property.property_id.clone()
                } else {
                    pid_model::resource_iri(document, &property.property_id)
                },
                unit_iri: if boolean {
                    "http://qudt.org/vocab/unit/UNITLESS".into()
                } else {
                    property.unit.clone()
                },
                samples,
            }
        })
        .collect::<Vec<_>>();
    series.sort_by(|a, b| a.property_id.cmp(&b.property_id));
    series.dedup_by(|a, b| a.property_id == b.property_id);
    series
}
