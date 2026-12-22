//! Conservative air/water simulation and explicit sensible thermal networks.
#![deny(missing_docs)]

use pid_model::{Diagnostic, ProjectDocument};
use s223_rdf::Graph;
mod admission;
mod diagnostic;
pub use admission::{physical_constants, simulation_admission, SimulationAdmission};
mod topology;
use diagnostic::error;

mod thermal;
pub use thermal::*;

mod air_duct_types;
pub use air_duct_types::{AirDuctBranch, AirDuctModel};
mod identity;
mod paired_trends;
pub use paired_trends::{PairedTrend, PairedTrendSample};
mod input_catalog;
mod types;
pub use input_catalog::{simulation_inputs, FaultInput, SimulationInputs};
pub use types::{
    AirBoundaryFlows, BoundaryExchange, MixingDamperModel, NetworkParameters, NodeBalance,
    PhysicalFaults, PropertyTraceMetadata, Sample, SimulationRequest, SimulationResult,
};
mod network_runtime;

/// Simulate an inferred graph using only its topology, property and Function facts.
/// Missing implementations, observations and unsupported physical components are diagnostics.
pub fn simulate_graph(
    graph: &Graph,
    request: SimulationRequest,
) -> Result<SimulationResult, Vec<Diagnostic>> {
    let projection = pid_model::project_graph(graph, None)?;
    if !projection.control_diagnostics.is_empty() {
        return Err(projection.control_diagnostics);
    }
    let request = request.for_projection(&projection)?;
    let mut result = simulate_validated(&projection.document, &projection.graph, request).map_err(
        |mut errors| {
            for diagnostic in &mut errors {
                for target in &mut diagnostic.targets {
                    *target = projection.source_iri(target);
                }
            }
            errors
        },
    )?;
    result.restore_source_ids(&projection);
    Ok(result)
}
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
    simulate_validated_with_progress(project, graph, request, &mut |_| {})
}
/// Run the same validated solver while observing each actual reported physical sample.
/// The observer cannot change solver state; partial samples are not final conservation results.
pub fn simulate_validated_with_progress(
    project: &ProjectDocument,
    graph: &Graph,
    request: SimulationRequest,
    observer: &mut dyn FnMut(&Sample),
) -> Result<SimulationResult, Vec<Diagnostic>> {
    let application = graph
        .application_union()
        .map_err(|e| vec![error("ApplicationMetadata", e.to_string(), vec![])])?;
    let graph = &application;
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
    let mut assumptions = request.network.clone().unwrap_or_default();
    if let Some(faults) = &request.faults {
        if assumptions.faults.is_some() {
            return Err(vec![error(
                "DuplicateFaultConfiguration",
                "Use request faults or legacy network.faults, not both",
                vec![],
            )]);
        }
        assumptions.faults = Some(faults.clone());
    }
    let mut result =
        network_runtime::simulate_network(project, graph, &request, &assumptions, observer)?;
    let (pairs, diagnostics) = paired_trends::derive(project, graph, &result.samples);
    result.paired_trends = pairs;
    result.diagnostics.extend(diagnostics);
    Ok(result)
}

#[cfg(test)]
mod paired_trends_tests;

#[cfg(test)]
mod progress_tests;
