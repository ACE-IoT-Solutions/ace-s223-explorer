//! A declared nominal fan rate can anchor a closed single-fan/served-space loop.
//! This is a physical flow assumption, not an invented open System boundary.
use super::*;
pub(super) fn anchor(network: &Network, assumptions: &mut FlowAssumptions, rate: f64) {
    if !assumptions.boundary_flows_kg_s.is_empty() || !assumptions.node_throughflows_kg_s.is_empty()
    {
        return;
    }
    let air = network
        .nodes
        .iter()
        .filter(|n| n.medium == FlowMedium::Air)
        .collect::<Vec<_>>();
    let fans = air
        .iter()
        .filter(|n| n.template == "fan")
        .collect::<Vec<_>>();
    if fans.len() != 1
        || air
            .iter()
            .filter(|n| n.template == "zone-air-space")
            .count()
            != 1
    {
        return;
    }
    if air.iter().any(|n| {
        !network
            .edges
            .iter()
            .any(|e| e.medium == FlowMedium::Air && e.from == n.id)
            || !network
                .edges
                .iter()
                .any(|e| e.medium == FlowMedium::Air && e.to == n.id)
    }) {
        return;
    }
    assumptions
        .node_throughflows_kg_s
        .insert(qualified(FlowMedium::Air, &fans[0].id), rate);
}
