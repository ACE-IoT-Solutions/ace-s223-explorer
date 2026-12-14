use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod graph;
mod network;
pub(crate) use network::{
    derive_network, resolve_measurement_node, resolve_observation_node, solve_flows,
};

/// Flowing medium represented by a physical network edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum FlowMedium {
    Air,
    Water,
}

/// A physical flow node after flattening nested S223 port aliases.
#[derive(Clone, Debug)]
pub(crate) struct NetworkNode {
    pub id: String,
    pub medium: FlowMedium,
    pub template: String,
    pub service: String,
    pub prescribed_water_c: Option<f64>,
    /// Exact valued Property selected together with the prescribed water temperature.
    pub prescribed_water_property: Option<String>,
    pub volume_m3: Option<f64>,
    pub boundary_role: Option<String>,
    pub boundary_roles: Vec<String>,
}

impl NetworkNode {
    /// The model value actually used by the water boundary, before request overrides.
    pub fn model_water_temperature(&self) -> Option<f64> {
        (self.medium == FlowMedium::Water && self.template == "pump")
            .then_some(self.prescribed_water_c)
            .flatten()
    }
}

/// A directed connection between canonical physical nodes.
#[derive(Clone, Debug)]
pub(crate) struct NetworkEdge {
    pub id: String,
    pub from: String,
    pub to: String,
    pub medium: FlowMedium,
}

/// Extracted medium-specific graph, retaining the project identifiers used by controls.
#[derive(Clone, Debug)]
pub(crate) struct Network {
    pub nodes: Vec<NetworkNode>,
    pub edges: Vec<NetworkEdge>,
}

/// Explicit educational flow conditions. Positive boundary flow injects fluid at a node;
/// negative flow extracts it. Split weights are relative outgoing branch weights.
#[derive(Clone, Debug, Default)]
pub(crate) struct FlowAssumptions {
    pub boundary_flows_kg_s: BTreeMap<String, f64>,
    /// Explicit total outgoing flow at physical driver nodes (e.g. AHU supply fan).
    pub node_throughflows_kg_s: BTreeMap<String, f64>,
    pub split_weights: BTreeMap<String, f64>,
    pub default_flow_kg_s: Option<f64>,
    /// Positive educational hydraulic resistance for each water edge (default 1).
    pub edge_resistances: BTreeMap<String, f64>,
    /// Rated all-open circulation used to calibrate one ideal constant-head pump.
    pub pump_rated_flows_kg_s: BTreeMap<String, f64>,
    /// Explicit ideal pump head for networks with multiple pumps.
    pub pump_heads: BTreeMap<String, f64>,
}

/// Solved directed edge flow and node continuity diagnostics.
#[derive(Clone, Debug)]
pub(crate) struct FlowSolution {
    pub edge_flows_kg_s: BTreeMap<String, f64>,
    pub node_flows_kg_s: BTreeMap<String, f64>,
    pub boundary_flows_kg_s: BTreeMap<String, f64>,
    pub max_mass_residual_kg_s: f64,
}
