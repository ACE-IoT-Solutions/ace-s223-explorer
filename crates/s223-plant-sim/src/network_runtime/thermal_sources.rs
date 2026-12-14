//! Declared external sensible heat, accounted in node/global energy balances.
use super::*;
pub(super) fn validate(
    network: &Network,
    params: &NetworkParameters,
) -> Result<(), Vec<Diagnostic>> {
    let mut seen = std::collections::BTreeSet::new();
    for id in &params.dynamic_zone_ids {
        let explicit = params
            .node_volumes_m3
            .get(id)
            .or_else(|| params.node_volumes_m3.get(&qualified(FlowMedium::Air, id)));
        if !seen.insert(id)
            || !network.nodes.iter().any(|n| {
                n.id == *id && n.medium == FlowMedium::Air && n.template == "zone-air-space"
            })
            || !explicit.is_some_and(|v| v.is_finite() && *v > 0.)
            || params.boundary_temperatures_c.contains_key(id)
            || params
                .boundary_temperatures_c
                .contains_key(&qualified(FlowMedium::Air, id))
        {
            return Err(vec![error("InvalidDynamicZone", "Dynamic zones require unique connected DomainSpaces, explicit positive room volumes, and no prescribed temperature override", vec![id.clone()])]);
        }
    }
    for (id, watts) in &params.zone_heat_loads_w {
        if !watts.is_finite() || !params.dynamic_zone_ids.contains(id) {
            return Err(vec![error("InvalidZoneHeatLoad", "Sensible zone heat loads require finite watts at an explicitly dynamic DomainSpace", vec![id.clone()])]);
        }
    }
    for (id, watts) in params.fan_sensible_heat_w.iter().flatten() {
        if !watts.is_finite()
            || *watts < 0.
            || !network.nodes.iter().any(|node| {
                node.id == *id && node.medium == FlowMedium::Air && node.template == "fan"
            })
        {
            return Err(vec![error(
                "InvalidFanHeatSource",
                "Fan sensible heat must be finite nonnegative watts at an actual connected air Fan",
                vec![id.clone()],
            )]);
        }
    }
    Ok(())
}
pub(super) fn apply(
    params: &NetworkParameters,
    network: &Network,
    flow: &FlowSolution,
    seconds: f64,
    rates: &mut BTreeMap<String, f64>,
    external_energy: &mut BTreeMap<String, f64>,
) {
    for (id, watts) in &params.zone_heat_loads_w {
        let key = qualified(FlowMedium::Air, id);
        *rates.entry(key.clone()).or_default() += watts;
        *external_energy.entry(key).or_default() += watts * seconds;
    }
    for (id, watts) in params.fan_sensible_heat_w.iter().flatten() {
        if node_throughput(network, flow, FlowMedium::Air, id) <= 1e-9 {
            continue;
        }
        let key = qualified(FlowMedium::Air, id);
        *rates.entry(key.clone()).or_default() += watts;
        *external_energy.entry(key).or_default() += watts * seconds;
    }
}

#[cfg(test)]
mod tests {
    use crate::{simulate, SimulationRequest};
    use std::collections::BTreeMap;
    #[test]
    fn declared_fan_heat_is_actual_external_energy_with_no_added_mass() {
        let mut project = pid_model::parse(include_str!(
            "../../../../examples/apar-instrumented-ahu.json"
        ))
        .unwrap();
        // Isolate the sensible fan source: both coils have no active heat transfer.
        project.function_blocks.clear();
        project.function_wires = None;
        let mut request: SimulationRequest = serde_json::from_str(include_str!(
            "../../../../examples/apar-instrumented-ahu-request.json"
        ))
        .unwrap();
        request.duration_seconds = 7200.;
        request.outdoor_air_c = 24.;
        request.return_air_c = 24.;
        request.initial_supply_air_c = 24.;
        request.coil_conductance_ratio = 0.;
        request.network.as_mut().unwrap().mixing_damper = None; // no command graph in this isolated fan-heat case
        request.network.as_mut().unwrap().fan_sensible_heat_w = None;
        let no_heat = simulate(&project, request.clone()).unwrap();
        request.network.as_mut().unwrap().fan_sensible_heat_w =
            Some(BTreeMap::from([("fan".into(), 1006.)]));
        let heated = simulate(&project, request.clone()).unwrap();
        let rise = heated.samples.last().unwrap().supply_air_c
            - no_heat.samples.last().unwrap().supply_air_c;
        assert!(
            (rise - 1.).abs() < 1e-6,
            "At1kg/s and cp1006,1006W must add1K; actual={rise}"
        );
        let exchange = heated
            .boundary_exchanges
            .iter()
            .find(|b| b.boundary_id == "fan")
            .unwrap();
        assert!((exchange.energy_from_boundary_j - 1006. * 7200.).abs() < 1e-5);
        assert_eq!((exchange.mass_in_kg, exchange.mass_out_kg), (0., 0.));
        assert!(heated.combined_energy_balance_residual_j.abs() < 1e-3);
        for target in ["missing", "coil"] {
            request.network.as_mut().unwrap().fan_sensible_heat_w =
                Some(BTreeMap::from([(target.into(), 1006.)]));
            assert!(simulate(&project, request.clone())
                .unwrap_err()
                .iter()
                .any(|d| d.code == "InvalidFanHeatSource"));
        }
    }
}
