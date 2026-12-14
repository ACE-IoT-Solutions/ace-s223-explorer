//! Actual temperature observations and explicitly authored operating-status proofs.
use super::*;
use s223_model::ControlValue;
/// Trace static enumeration proofs as Boolean values without asserting fake QUDT properties.
fn boolean(property: &pid_model::Property) -> Option<bool> {
    s223_model::boolean_enumeration_value(
        property.enumeration_kind.as_deref()?,
        property.enumeration_value.as_deref()?,
    )
}
pub(super) fn metadata(project: &ProjectDocument) -> Vec<crate::PropertyTraceMetadata> {
    project
        .properties
        .iter()
        .filter(|p| {
            project
                .sensors
                .iter()
                .any(|s| s.property == p.id || s.observes == p.id)
                || boolean(p).is_some()
                || p.enumeration_kind
                    .as_deref()
                    .is_some_and(|kind| kind.rsplit('#').next() == Some("Occupancy-Occupied"))
                || p.aspects
                    .iter()
                    .flatten()
                    .any(|aspect| aspect.rsplit('#').next() == Some("Aspect-OperatingStatus"))
        })
        .map(|p| crate::PropertyTraceMetadata {
            unit_label: s223_model::qudt::unit_label(&p.unit).map(str::to_owned),
            property_id: p.id.clone(),
            owner_id: p.owner.clone(),
            port: "observation".into(),
            unit: p.unit.clone(),
            quantity_kind: p.quantity_kind.clone(),
            direction: "observed".into(),
        })
        .collect()
}
pub(super) fn sample(
    project: &ProjectDocument,
    graph: &Graph,
    network: &Network,
    temperatures: &BTreeMap<String, f64>,
    faults: &faults::Faults,
    values: &mut BTreeMap<String, ControlValue>,
) -> Result<(), Vec<Diagnostic>> {
    for property in &project.properties {
        if values.contains_key(&property.id) {
            continue;
        }
        if let Some(value) = boolean(property) {
            values.insert(property.id.clone(), ControlValue::Boolean(value));
            continue;
        }
        let mut sensors = project
            .sensors
            .iter()
            .filter(|s| s.property == property.id || s.observes == property.id)
            .collect::<Vec<_>>();
        sensors.sort_by_key(|s| (&s.equipment, &s.observes));
        sensors.dedup_by(|a, b| a.equipment == b.equipment && a.observes == b.observes);
        if sensors.is_empty() {
            continue;
        }
        if sensors.len() != 1
            || ![
                "http://qudt.org/vocab/quantitykind/Temperature",
                "http://qudt.org/vocab/quantitykind/ThermodynamicTemperature",
            ]
            .contains(&property.quantity_kind.as_str())
        {
            return Err(vec![error("UnsupportedPhysicalObservation","Physical trace needs one scalar Temperature sensor; unmodeled quantities require explicit standalone samples",vec![property.id.clone()])]);
        }
        let (medium, node) = crate::topology::resolve_observation_node(
            project,
            graph,
            network,
            &sensors[0].id,
            &property.id,
        )?;
        let key = qualified(medium, &node);
        let temperature = temperatures.get(&key).ok_or_else(|| {
            vec![error(
                "UnresolvedMeasurementLocation",
                "Actual Sensor CP has no thermal node",
                vec![property.id.clone(), key],
            )]
        })?;
        let value = s223_model::qudt::convert_unit(
            faults.observed_c(&property.id, *temperature),
            "http://qudt.org/vocab/unit/DEG_C",
            &property.unit,
        )
        .map_err(|e| {
            vec![error(
                "ObservationUnitConversion",
                e,
                vec![property.id.clone()],
            )]
        })?;
        values.insert(property.id.clone(), ControlValue::Real(value));
    }
    Ok(())
}

/// Operating proofs come from executed air flow and the explicit run boundary,
/// never from an authored constant which happens to claim the fan is running.
pub(super) fn operating(
    project: &ProjectDocument,
    network: &Network,
    request: &SimulationRequest,
    running: &BTreeMap<String, bool>,
) -> Result<BTreeMap<String, ControlValue>, Vec<Diagnostic>> {
    let mut result = BTreeMap::new();
    for p in &project.properties {
        if p.enumeration_kind
            .as_deref()
            .is_some_and(|kind| kind.rsplit('#').next() == Some("Occupancy-Occupied"))
        {
            let occupied = request.occupied.ok_or_else(|| {
                vec![error(
                    "MissingOccupancyBoundary",
                    "Occupancy proof requires the explicit request.occupied operating boundary",
                    vec![p.id.clone()],
                )]
            })?;
            result.insert(p.id.clone(), ControlValue::Boolean(occupied));
        } else if p
            .aspects
            .iter()
            .flatten()
            .any(|aspect| aspect.rsplit('#').next() == Some("Aspect-OperatingStatus"))
            && network
                .nodes
                .iter()
                .any(|n| n.id == p.owner && n.template == "fan" && n.medium == FlowMedium::Air)
        {
            result.insert(
                p.id.clone(),
                ControlValue::Boolean(running.get(&p.owner).copied().unwrap_or(false)),
            );
        } else if p
            .aspects
            .iter()
            .flatten()
            .any(|aspect| aspect.rsplit('#').next() == Some("Aspect-OperatingStatus"))
            && network
                .nodes
                .iter()
                .any(|n| n.id == p.owner && n.template == "pump" && n.medium == FlowMedium::Water)
        {
            // This physical slice solves fixed-speed circulation pumps. Their enabled
            // status is the executed positive circulation boundary, not a point value.
            let rate = request
                .network
                .as_ref()
                .and_then(|n| n.pump_rated_flows_kg_s.get(&p.owner))
                .copied()
                .unwrap_or(request.water_mass_flow_kg_s);
            result.insert(p.id.clone(), ControlValue::Boolean(rate > 0.));
        }
    }
    Ok(result)
}
