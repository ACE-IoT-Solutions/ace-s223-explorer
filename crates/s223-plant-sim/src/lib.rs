//! Conservative graph-derived air/water network simulation with explicit educational flow assumptions.
#![deny(missing_docs)]

use pid_model::{Diagnostic, ProjectDocument};
use s223_rdf::Graph;
mod diagnostic;
mod topology;
use diagnostic::error;

mod types;
pub use types::{
    AirBoundaryFlows, BoundaryExchange, NetworkParameters, NodeBalance, PropertyTraceMetadata,
    Sample, SimulationRequest, SimulationResult,
};
mod network_runtime;

/// Run a supported air/water network and its generated CDL controllers.
///
/// Legacy global inputs adapt to resolved AHU drivers; optional network inputs provide local
/// boundaries, flow/head and thermal parameters. Prescribed DomainSpaces are held boundaries.
pub fn simulate(
    project: &ProjectDocument,
    request: SimulationRequest,
) -> Result<SimulationResult, Vec<Diagnostic>> {
    let graph = pid_model::compile(project).map_err(|mut d| {
        d.push(error("ProjectCompile", "Project failed validation", vec![]));
        d
    })?;
    simulate_validated(project, &graph, request)
}

/// Run the supported plant from a graph already validated and inferred by the official engine.
/// The caller owns the semantic policy decision; this function uses the supplied closure for all
/// topology and control graph queries instead of recompiling asserted-only RDF.
pub fn simulate_validated(
    project: &ProjectDocument,
    graph: &Graph,
    request: SimulationRequest,
) -> Result<SimulationResult, Vec<Diagnostic>> {
    let numbers = [
        request.duration_seconds,
        request.timestep_seconds,
        request.outdoor_air_c,
        request.return_air_c,
        request.outdoor_air_fraction,
        request.initial_supply_air_c,
        request.chilled_water_c,
        request.initial_water_c,
        request.air_mass_flow_kg_s,
        request.air_volume_m3,
        request.water_volume_m3,
        request.water_mass_flow_kg_s,
        request.coil_conductance_ratio,
    ];
    if numbers.iter().any(|v| !v.is_finite())
        || request.duration_seconds <= 0.0
        || request.timestep_seconds < 15.0
        || request.timestep_seconds > 300.0
        || request.duration_seconds / request.timestep_seconds > 20_000.0
        || request.air_mass_flow_kg_s <= 0.0
        || request.air_volume_m3 <= 0.0
        || request.water_volume_m3 <= 0.0
        || request.water_mass_flow_kg_s <= 0.0
        || !(0.0..=1.0).contains(&request.outdoor_air_fraction)
        || request.coil_conductance_ratio < 0.0
    {
        return Err(vec![error("InvalidSimulationParameters","Use finite values, 15–300 second steps, positive duration/flows/volume, an outdoor fraction from zero to one, and nonnegative coil conductance",vec![])]);
    }
    let assumptions = request.network.clone().unwrap_or_default();
    network_runtime::simulate_network(project, graph, &request, &assumptions)
}
