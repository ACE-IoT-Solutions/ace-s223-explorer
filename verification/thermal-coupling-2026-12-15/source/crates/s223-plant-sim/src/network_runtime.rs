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
    let boundary_temperature = |role: &str| match role {
        "outdoor-air" => request.outdoor_air_c,
        "return-air" => request.return_air_c,
        "water-supply" => request.chilled_water_c,
        _ => request.return_air_c,
    };
    let mut command_map = BTreeMap::new();
    let mut controller_commands = BTreeMap::new();
    let mut previous_step_coil_heat = 0.0;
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
        let mut step_assumptions = assumptions.clone();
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
            typed_values.extend(inputs.clone());
            let output = session.step(dt, &inputs)?;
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
        for n in &network.nodes {
            let mut incoming = 0.0;
            let mut outgoing = 0.0;
            for e in network.edges.iter().filter(|e| e.medium == n.medium) {
                let q = flow.edge_flows_kg_s[&e.id];
                let (from, to) = if q >= 0.0 {
                    (&e.from, &e.to)
                } else {
                    (&e.to, &e.from)
                };
                let q = q.abs();
                if to.as_str() == n.id {
                    incoming += q;
                }
                if from.as_str() == n.id {
                    outgoing += q;
                }
            }
            let residual = (incoming + boundary_flow(&flow, n.medium, &n.id) - outgoing) * dt;
            *node_mass_residuals
                .entry(qualified(n.medium, &n.id))
                .or_default() += residual;
        }
        let mut loss_rates = BTreeMap::<String, f64>::new();
        for n in &network.nodes {
            if prescribed_temperature(n, request).is_some() {
                continue;
            }
            let medium = n.medium;
            let cp = cp(medium);
            let key = qualified(medium, &n.id);
            let cap = rho(medium) * volumes[&key] * cp;
            let q_out = network
                .edges
                .iter()
                .filter(|e| {
                    let q = flow.edge_flows_kg_s[&e.id];
                    e.medium == medium
                        && if q >= 0.0 {
                            e.from == n.id
                        } else {
                            e.to == n.id
                        }
                })
                .map(|e| flow.edge_flows_kg_s[&e.id].abs())
                .sum::<f64>();
            let boundary = boundary_flow(&flow, n.medium, &n.id);
            let rate = q_out * cp + (-boundary).max(0.0) * cp;
            loss_rates.insert(key, rate / cap);
        }
        for coil in project.equipment.iter().filter(|e| {
            ["water-coil", "cooling-coil", "heating-coil"].contains(&e.template.as_str())
        }) {
            let ma = node_throughput(&network, &flow, FlowMedium::Air, &coil.id);
            let mw = node_throughput(&network, &flow, FlowMedium::Water, &coil.id);
            let ua = params
                .coil_conductance_ratios
                .get(&coil.id)
                .copied()
                .unwrap_or(request.coil_conductance_ratio)
                * (ma * CP_AIR).min(mw * CP_WATER);
            for medium in [FlowMedium::Air, FlowMedium::Water] {
                let key = qualified(medium, &coil.id);
                if let Some(volume) = volumes.get(&key) {
                    let cap = rho(medium) * volume * cp(medium);
                    if cap > 0.0 {
                        *loss_rates.entry(key).or_default() += ua / cap;
                    }
                }
            }
        }
        let max_rate = loss_rates.values().copied().fold(0.0, f64::max);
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
            let old = temperatures.clone();
            let mut heat = BTreeMap::<String, f64>::new();
            thermal_sources::apply(
                params,
                &network,
                &flow,
                subdt,
                &mut heat,
                &mut boundary_by_node,
            );
            for e in &network.edges {
                let m = flow.edge_flows_kg_s[&e.id];
                let (from, to) = if m >= 0.0 {
                    (&e.from, &e.to)
                } else {
                    (&e.to, &e.from)
                };
                let a = qualified(e.medium, from);
                let b = qualified(e.medium, to);
                let power = m.abs() * cp(e.medium) * old[&a];
                *transport.mass_out.entry(a.clone()).or_default() += m.abs() * subdt;
                *transport.mass_in.entry(b.clone()).or_default() += m.abs() * subdt;
                *transport.enthalpy_out.entry(a.clone()).or_default() += power * subdt;
                *transport.enthalpy_in.entry(b.clone()).or_default() += power * subdt;
                *heat.entry(a.clone()).or_default() -= power;
                *heat.entry(b.clone()).or_default() += power;
                *advected_by_node.entry(a).or_default() -= power * subdt;
                *advected_by_node.entry(b).or_default() += power * subdt;
            }
            for n in &network.nodes {
                let q = boundary_flow(&flow, n.medium, &n.id);
                if q != 0.0 {
                    let key = qualified(n.medium, &n.id);
                    let source_temperature = if n.medium == FlowMedium::Water {
                        request.chilled_water_c
                    } else {
                        boundary_temperature(
                            n.boundary_roles
                                .iter()
                                .find(|role| matches!(role.as_str(), "outdoor-air" | "return-air"))
                                .map(String::as_str)
                                .unwrap_or(""),
                        )
                    };
                    let energy = if q > 0.0 {
                        q * cp(n.medium) * source_temperature
                    } else {
                        q * cp(n.medium) * old[&key]
                    };
                    *heat.entry(key.clone()).or_default() += energy;
                    *boundary_by_node.entry(key.clone()).or_default() += energy * subdt;
                    let boundary_id = key.clone();
                    if q > 0.0 {
                        *transport
                            .boundary_enthalpy_in
                            .entry(boundary_id.clone())
                            .or_default() += energy * subdt;
                        *boundary_mass_in.entry(boundary_id).or_default() += q * subdt;
                    } else {
                        *transport
                            .boundary_enthalpy_out
                            .entry(boundary_id.clone())
                            .or_default() -= energy * subdt;
                        *boundary_mass_out.entry(boundary_id).or_default() += -q * subdt;
                    }
                }
            }
            for coil in project.equipment.iter().filter(|e| {
                ["water-coil", "cooling-coil", "heating-coil"].contains(&e.template.as_str())
            }) {
                let a = qualified(FlowMedium::Air, &coil.id);
                let w = qualified(FlowMedium::Water, &coil.id);
                let (Some(ta), Some(tw)) = (old.get(&a), old.get(&w)) else {
                    continue;
                };
                let ma = node_throughput(&network, &flow, FlowMedium::Air, &coil.id);
                let mw = node_throughput(&network, &flow, FlowMedium::Water, &coil.id);
                let cmin = (ma * CP_AIR).min(mw * CP_WATER);
                let ratio = params
                    .coil_conductance_ratios
                    .get(&coil.id)
                    .copied()
                    .unwrap_or(request.coil_conductance_ratio);
                if !ratio.is_finite() || ratio < 0.0 {
                    return Err(vec![error(
                        "InvalidCoilConductance",
                        "Coil conductance ratios must be finite and nonnegative",
                        vec![coil.id.clone()],
                    )]);
                }
                let q = ratio * cmin * (ta - tw);
                *heat.entry(a).or_default() -= q;
                *heat.entry(w).or_default() += q;
                *coupled_by_node
                    .entry(qualified(FlowMedium::Air, &coil.id))
                    .or_default() -= q * subdt;
                *coupled_by_node
                    .entry(qualified(FlowMedium::Water, &coil.id))
                    .or_default() += q * subdt;
                total_coil_heat += q * subdt;
                this_step_coil_heat += q * subdt;
            }
            for pump in network
                .nodes
                .iter()
                .filter(|n| prescribed_temperature(n, request).is_some())
            {
                let key = qualified(pump.medium, &pump.id);
                let held = heat.get(&key).copied().unwrap_or(0.0) * subdt;
                *boundary_by_node.entry(key.clone()).or_default() -= held;
            }
            for n in &network.nodes {
                let key = qualified(n.medium, &n.id);
                if let Some(value) = prescribed_temperature(n, request) {
                    temperatures.insert(key, value);
                    continue;
                }
                let cap = rho(n.medium) * volumes[&key] * cp(n.medium);
                temperatures.insert(
                    key.clone(),
                    old[&key] + heat.get(&key).copied().unwrap_or(0.0) * subdt / cap,
                );
            }
            if let Some(envelope) = envelope.as_mut() {
                envelope.step(next, &heat, &mut temperatures, &mut coupled_by_node)?;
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
mod thermal_sources;

mod closed_circuit;
mod fan;
mod fan_fault;
mod mixing_damper;

mod air_duct;

mod air_duct_paths;

mod admission;
pub(crate) use admission::check as admission;
