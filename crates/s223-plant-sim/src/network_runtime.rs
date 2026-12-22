use crate::{
    diagnostic::error,
    topology::{derive_network, solve_flows, FlowAssumptions, FlowMedium, FlowSolution, Network},
    NetworkParameters, Sample, SimulationRequest, SimulationResult,
};
use pid_model::{Diagnostic, ProjectDocument};
use s223_rdf::Graph;
use std::collections::BTreeMap;

pub(crate) const CP_AIR: f64 = 1006.0;
pub(crate) const RHO_AIR: f64 = 1.2;
pub(crate) const CP_WATER: f64 = 4182.0;
pub(crate) const RHO_WATER: f64 = 998.0;

/// Run a graph-derived composable thermal network using explicit flow assumptions.
pub(super) fn simulate_network(
    project: &ProjectDocument,
    graph: &Graph,
    request: &SimulationRequest,
    params: &NetworkParameters,
    observer: &mut dyn FnMut(&Sample),
) -> Result<SimulationResult, Vec<Diagnostic>> {
    let Prepared {
        network,
        assumptions,
        volumes,
        mut temperatures,
        mut controller,
        dt,
        count,
        mut thermal,
    } = prepare::prepare_network(project, graph, request, params)?;
    let mut ducts = air_duct::Model::prepare(project, graph, &network, params)?;
    let mixing = mixing_damper::Model::prepare(project, graph, &network, request, params)?;
    let mut fan = fan::Model::prepare(project, &network, params, controller.as_ref())?;
    let fan_multiplier = fan_fault::prepare(&network, params)?;
    thermal_sources::validate(&network, params)?;
    let mut envelope =
        envelope::Envelope::prepare(project, graph, request, params, &volumes, &temperatures)?;
    let faults = faults::Faults::prepare(project, graph, &network, params.faults.as_ref())?;
    let mut samples = Vec::new();
    let mut total_coil_heat = 0.0;

    let mut total_mass = 0.0;
    let initial_temperatures = temperatures.clone();
    let mut transport = result::TransportTotals::default();
    let mut advected_by_node = BTreeMap::<String, f64>::new();
    let mut coupled_by_node = BTreeMap::<String, f64>::new();
    let mut boundary_by_node = BTreeMap::<String, f64>::new();
    let mut boundary_mass_in = BTreeMap::<String, f64>::new();
    let mut boundary_mass_out = BTreeMap::<String, f64>::new();
    let mut node_mass_residuals = BTreeMap::<String, f64>::new();
    let metadata = project
        .function_blocks
        .iter()
        .flat_map(|f| {
            f.bindings.iter().filter_map(|b| {
                project
                    .properties
                    .iter()
                    .find(|p| p.id == b.property)
                    .map(|p| crate::PropertyTraceMetadata {
                        unit_label: s223_model::qudt::unit_label(&p.unit).map(str::to_owned),
                        property_id: p.id.clone(),
                        owner_id: p.owner.clone(),
                        port: b.port.clone(),
                        unit: p.unit.clone(),
                        quantity_kind: p.quantity_kind.clone(),
                        direction: if s223_model::resolved_control_port(
                            &f.class_iri,
                            f.parameters.as_ref(),
                            &b.port,
                        )
                        .is_ok_and(|p| p.direction == s223_model::ControlDirection::Output)
                        {
                            "output".into()
                        } else {
                            "input".into()
                        },
                    })
            })
        })
        .chain(watch::metadata(project))
        .map(|metadata| (metadata.property_id.clone(), metadata))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect::<Vec<_>>();
    let mut command_map = BTreeMap::new();
    let mut controller_commands = BTreeMap::new();
    let mut previous_step_coil_heat = 0.0;
    let mut step_assumptions = assumptions.clone();
    for step in 0..=count as usize {
        let mut physical = fan.observations()?;
        if let Some(ducts) = &ducts {
            physical.extend(ducts.observations()?);
        }
        let mut running = network
            .nodes
            .iter()
            .filter(|n| n.template == "fan" && n.medium == FlowMedium::Air)
            .map(|n| (n.id.clone(), fan_multiplier > 0.))
            .collect::<BTreeMap<_, _>>();
        running.extend(fan.running());
        physical.extend(watch::operating(project, &network, request, &running)?);
        step_assumptions.clone_from(&assumptions);
        let mut property_values = BTreeMap::new();
        let mut typed_values = BTreeMap::new();
        if let Some(session) = controller.as_mut() {
            let inputs = control_inputs::values(
                session,
                project,
                graph,
                &network,
                &temperatures,
                &faults,
                &physical,
            )?;
            let output = session.step(dt, &inputs)?;
            typed_values.extend(inputs);
            typed_values.extend(output.telemetry);
            command_map = output.actuations;
            controller_commands = session.actuator_commands(&command_map);
        }
        typed_values.extend(physical);
        watch::sample(
            project,
            graph,
            &network,
            &temperatures,
            &faults,
            &mut typed_values,
        )?;
        for (id, value) in &typed_values {
            if let s223_model::ControlValue::Real(value) = value {
                property_values.insert(id.clone(), *value);
            }
        }
        let fan_speed = fan.apply(&typed_values, &mut step_assumptions, fan_multiplier)?;
        let mut actual_dampers = if let Some(model) = &mixing {
            model.apply(&typed_values, &mut step_assumptions, fan_speed)?
        } else {
            BTreeMap::new()
        };
        let actual_positions = faults.actual_positions(&command_map);
        if fan_speed.is_none() {
            fan_fault::apply(&network, &mut step_assumptions, fan_multiplier);
        }
        if let Some(ducts) = &mut ducts {
            actual_dampers.extend(ducts.apply(
                &network,
                &typed_values,
                &actual_positions,
                fan_speed.unwrap_or(fan_multiplier),
                dt,
                request.outdoor_air_fraction,
                &mut step_assumptions,
            )?);
            fan.set_pressure(ducts.pressure());
            fan.set_speed(ducts.speed());
            typed_values.extend(fan.observations()?);
            typed_values.extend(ducts.observations()?);
            for (id, value) in &typed_values {
                if let s223_model::ControlValue::Real(value) = value {
                    property_values.insert(id.clone(), *value);
                }
            }
        }
        let flow = solve_all_flows(&network, &step_assumptions, &actual_positions)?;
        let running = network
            .nodes
            .iter()
            .filter(|n| n.template == "fan" && n.medium == FlowMedium::Air)
            .map(|n| {
                (
                    n.id.clone(),
                    node_throughput(&network, &flow, FlowMedium::Air, &n.id) > 1e-9,
                )
            })
            .collect();
        typed_values.extend(watch::operating(project, &network, request, &running)?);
        let output_stride = if params.control_timestep_seconds.is_some()
            || params.physics_timestep_seconds.is_some()
        {
            (request.timestep_seconds / dt).round() as usize
        } else {
            1
        };
        if step % output_stride == 0 {
            let mut sample = make_sample(
                step as f64 * dt,
                &network,
                &temperatures,
                &flow,
                &property_values,
                &controller_commands,
                request,
                previous_step_coil_heat,
            );
            sample.typed_control_values = typed_values;
            sample.actual_valve_positions = actual_positions;
            sample.actual_damper_positions = actual_dampers;
            observer(&sample);
            samples.push(sample);
            previous_step_coil_heat = 0.;
        }
        if step == count as usize {
            break;
        }
        let max_rate = thermal.prepare_step(&network, &flow, dt, &mut node_mass_residuals);
        let substeps = (dt * max_rate / 0.8).ceil().max(1.0) as usize;
        if substeps > 10_000 {
            return Err(vec![error(
                "UnstableNetworkVolume",
                "Declared volumes and flows require more than 10,000 passive substeps",
                vec![],
            )]);
        }
        let passive_subdt = dt / substeps as f64;
        let mut this_step_coil_heat = 0.0;
        let mut physical_time = step as f64 * dt;
        let physical_end = (step + 1) as f64 * dt;
        let mut passive_step_count = 0;
        while if envelope.is_some() {
            physical_time < physical_end
        } else {
            passive_step_count < substeps
        } {
            passive_step_count += 1;
            if passive_step_count > 10_000 {
                return Err(vec![error(
                    "ThermalSubstepBudget",
                    "Combined flow/envelope events exceed 10,000 substeps per controller interval",
                    vec![],
                )]);
            }
            let next = (physical_time + passive_subdt).min(physical_end);
            let next = envelope.as_ref().map_or(next, |e| e.next_boundary(next));
            let subdt = if envelope.is_some() {
                next - physical_time
            } else {
                passive_subdt
            };
            if subdt <= 0.0 {
                return Err(vec![error(
                    "ThermalSubstepTime",
                    "Thermal subdivision cannot advance time at the requested precision",
                    vec![],
                )]);
            }
            thermal.advance(
                &network,
                &flow,
                subdt,
                &mut temperatures,
                thermal_frame::Ledger {
                    total_coil_heat: &mut total_coil_heat,
                    step_coil_heat: &mut this_step_coil_heat,
                    transport: &mut transport,
                    advected: &mut advected_by_node,
                    coupled: &mut coupled_by_node,
                    boundary: &mut boundary_by_node,
                    mass_in: &mut boundary_mass_in,
                    mass_out: &mut boundary_mass_out,
                },
            );
            if let Some(envelope) = envelope.as_mut() {
                envelope.step(
                    next,
                    thermal.heat_for_envelope(),
                    &mut temperatures,
                    &mut coupled_by_node,
                )?;
            }
            physical_time = next;
        }
        for pump in network
            .nodes
            .iter()
            .filter(|n| n.template == "pump" && n.medium == FlowMedium::Water)
        {
            let mass = node_throughput(&network, &flow, FlowMedium::Water, &pump.id) * dt;
            total_mass += mass;
        }
        previous_step_coil_heat += this_step_coil_heat;
    }
    let diagnostics = faults.assumptions(&command_map);
    let mut result = result::summarize(
        project,
        request,
        result::RunLedger {
            transport,
            network,
            assumptions,
            volumes,
            temperatures,
            initial_temperatures,
            samples,
            total_coil_heat,
            total_mass,
            advected_by_node,
            coupled_by_node,
            boundary_by_node,
            boundary_mass_in,
            boundary_mass_out,
            node_mass_residuals,
            metadata,
            command_map,
            envelope: envelope.map(|e| e.finish()).transpose()?,
        },
    )?;
    result.diagnostics = diagnostics;
    Ok(result)
}

mod parameters;
mod prepare;
mod result;
mod support;
use prepare::Prepared;
use support::*;

mod control;
mod control_inputs;
mod control_paths;

pub(crate) mod physics_support;

mod watch;

mod faults;

mod envelope;
mod thermal_frame;
mod thermal_sources;

mod closed_circuit;
mod fan;
mod fan_fault;
mod mixing_damper;

mod air_duct;

mod air_duct_paths;

mod admission;
pub(crate) use admission::check as admission;
