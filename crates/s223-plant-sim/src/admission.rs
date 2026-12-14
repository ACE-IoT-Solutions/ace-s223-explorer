//! Physical capability report using the same preparation and initial input sources as a run.
use crate::{Diagnostic, ProjectDocument, SimulationRequest};
use s223_rdf::Graph;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
/// Actual medium-specific solver requirements and first-step admission failures.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SimulationAdmission {
    /// Leaf physical components actually passed to the air/water solver.
    pub component_ids: Vec<String>,
    /// Physical flow edges actually passed to the air/water solver.
    pub connection_ids: Vec<String>,
    /// Valued model temperature Properties actually selected by water boundaries.
    pub model_properties: std::collections::BTreeMap<String, String>,
    /// Exact observed Properties and reading aliases resolved on the solved network.
    pub observed_properties: std::collections::BTreeMap<String, String>,
    /// Preparation and missing physical/control input failures.
    pub diagnostics: Vec<Diagnostic>,
}
/// Check a prepared model against an explicit request without integrating a trajectory.
/// The result describes initial admission, not a guarantee against later numerical failures.
pub fn simulation_admission(
    project: &ProjectDocument,
    graph: &Graph,
    request: &SimulationRequest,
) -> SimulationAdmission {
    let mut result = SimulationAdmission {
        component_ids: vec![],
        connection_ids: vec![],
        model_properties: Default::default(),
        observed_properties: Default::default(),
        diagnostics: vec![],
    };
    match crate::topology::derive_network(project, graph) {
        Ok(network) => {
            result.model_properties = network
                .nodes
                .iter()
                .filter_map(|node| {
                    node.model_water_temperature()?;
                    Some((node.prescribed_water_property.clone()?, node.id.clone()))
                })
                .collect();
            for sensor in &project.sensors {
                if crate::topology::resolve_observation_node(
                    project,
                    graph,
                    &network,
                    &sensor.id,
                    &sensor.observes,
                )
                .is_ok()
                {
                    for property in [&sensor.observes, &sensor.property] {
                        result
                            .observed_properties
                            .insert(property.clone(), sensor.equipment.clone());
                    }
                }
            }
            result.component_ids = network.nodes.iter().map(|node| node.id.clone()).collect();
            result.component_ids.sort();
            result.component_ids.dedup();
            result.connection_ids = network.edges.iter().map(|edge| edge.id.clone()).collect();
            result.connection_ids.sort();
            result.connection_ids.dedup();
        }
        Err(errors) => {
            result.diagnostics = errors;
            return result;
        }
    }
    if let Err(errors) = crate::network_runtime::admission(project, graph, request) {
        result.diagnostics = errors;
    }
    result
}

/// Declared constant fluid properties actually used by the educational thermal solver.
pub fn physical_constants() -> std::collections::BTreeMap<String, f64> {
    [
        ("airSpecificHeatJKgK", crate::network_runtime::CP_AIR),
        ("airDensityKgM3", crate::network_runtime::RHO_AIR),
        ("waterSpecificHeatJKgK", crate::network_runtime::CP_WATER),
        ("waterDensityKgM3", crate::network_runtime::RHO_WATER),
    ]
    .into_iter()
    .map(|(key, value)| (key.into(), value))
    .collect()
}
