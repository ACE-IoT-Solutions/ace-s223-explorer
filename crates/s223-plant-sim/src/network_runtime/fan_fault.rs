//! Loss of actual fan speed scales one explicitly modelled supply circuit.
use super::*;
pub(super) fn prepare(
    network: &Network,
    params: &NetworkParameters,
) -> Result<f64, Vec<Diagnostic>> {
    let Some(faults) = params.faults.as_ref() else {
        return Ok(1.);
    };
    if faults.fan_speed_multipliers.is_empty() {
        return Ok(1.);
    }
    let fans = network
        .nodes
        .iter()
        .filter(|n| n.medium == FlowMedium::Air && n.template == "fan")
        .collect::<Vec<_>>();
    if fans.len() != 1 || faults.fan_speed_multipliers.len() != 1 {
        return Err(vec![error("UnsupportedFanFaultCircuit","A fan-speed fault requires exactly one connected supply fan circuit. Separate multiple fan circuits before applying this fault.",faults.fan_speed_multipliers.keys().cloned().collect())]);
    }
    let (id, &value) = faults.fan_speed_multipliers.iter().next().unwrap();
    if id != &fans[0].id || !value.is_finite() || !(0. ..=1.).contains(&value) {
        return Err(vec![error("InvalidFanFault","Choose the connected fan and a finite speed multiplier from zero (failed) to one (unimpaired).",vec![id.clone()])]);
    }
    Ok(value)
}
pub(super) fn apply(network: &Network, assumptions: &mut FlowAssumptions, multiplier: f64) {
    for map in [
        &mut assumptions.node_throughflows_kg_s,
        &mut assumptions.boundary_flows_kg_s,
    ] {
        for (id, rate) in map {
            if network.nodes.iter().any(|n| {
                n.medium == FlowMedium::Air && (*id == n.id || *id == qualified(n.medium, &n.id))
            }) {
                *rate *= multiplier
            }
        }
    }
    if let Some(rate) = assumptions.default_flow_kg_s.as_mut() {
        *rate *= multiplier
    }
}
