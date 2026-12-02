use crate::{
    diagnostic::error,
    topology::{derive_network, solve_flows, FlowAssumptions, FlowMedium, FlowSolution, Network},
    NetworkParameters, Sample, SimulationRequest, SimulationResult,
};
use pid_model::{Diagnostic, ProjectDocument};
use s223_rdf::Graph;
use std::collections::BTreeMap;

const CP_AIR: f64 = 1006.0;
const RHO_AIR: f64 = 1.2;
const CP_WATER: f64 = 4182.0;
const RHO_WATER: f64 = 998.0;

/// Run a graph-derived composable thermal network using explicit flow assumptions.
pub(super) fn simulate_network(
    project: &ProjectDocument,
    graph: &Graph,
    request: &SimulationRequest,
    params: &NetworkParameters,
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
                        property_id: p.id.clone(),
                        owner_id: p.owner.clone(),
                        port: b.port.clone(),
                        unit: p.unit.clone(),
                        quantity_kind: p.quantity_kind.clone(),
                        direction: if b.port == "y" {
                            "output".into()
                        } else {
                            "input".into()
                        },
                    })
            })
        })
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
        let mut property_values = BTreeMap::new();
        for f in &project.function_blocks {
            let prefix = format!("{}", s223_model::control_instance_name(&f.id));
            for b in &f.bindings {
                let prop = project
                    .properties
                    .iter()
                    .find(|p| p.id == b.property)
                    .ok_or_else(|| {
                        vec![error(
                            "MissingBoundProperty",
                            "Control binding property does not exist",
                            vec![f.id.clone(), b.property.clone()],
                        )]
                    })?;
                let value = if b.port == "u_s" {
                    prop.value
                        .as_deref()
                        .and_then(|v| v.parse::<f64>().ok())
                        .filter(|v| v.is_finite())
                        .ok_or_else(|| {
                            vec![error(
                                "MissingSetpointValue",
                                "Setpoint must be finite numeric temperature",
                                vec![prop.id.clone()],
                            )]
                        })?
                } else if b.port == "u_m" {
                    let (medium, node) = crate::topology::resolve_measurement_node(
                        project, graph, &network, f, &prop.id,
                    )?;
                    let key = qualified(medium, &node);
                    temperatures.get(&key).copied().ok_or_else(||vec![error("UnresolvedMeasurementLocation","Controller measurement property does not resolve to a flowing finite-volume node",vec![f.id.clone(),prop.id.clone(),key])])?
                } else {
                    controller_commands.get(&f.id).copied().unwrap_or(0.0)
                };
                if b.port != "y" {
                    if let Some(state) = controller.as_mut() {
                        state
                            .set_input(
                                &format!("{prefix}_{}", b.port),
                                cdl_exec::Scalar::Real(value),
                            )
                            .map_err(|e| {
                                vec![error("CdlInput", e.to_string(), vec![f.id.clone()])]
                            })?;
                    }
                }
                property_values.insert(prop.id.clone(), value);
            }
        }
        {
            if let Some(state) = controller.as_mut() {
                state
                    .step(dt)
                    .map_err(|e| vec![error("CdlStep", e.to_string(), vec![])])?;
            }
        }
        if let Some(state) = controller.as_mut() {
            for f in &project.function_blocks {
                let out = state
                    .output(&format!("{}_y", s223_model::control_instance_name(&f.id)))
                    .map_err(|e| vec![error("CdlOutput", e.to_string(), vec![f.id.clone()])])?;
                let y = match out {
                    cdl_exec::Scalar::Real(v) if v.is_finite() => v.clamp(0.0, 1.0),
                    _ => {
                        return Err(vec![error(
                            "InvalidCdlOutput",
                            "Controller y must be a finite Real value",
                            vec![f.id.clone()],
                        )])
                    }
                };
                controller_commands.insert(f.id.clone(), y);
                if let Some(binding) = f.bindings.iter().find(|b| b.port == "y") {
                    property_values.insert(binding.property.clone(), y);
                    if let Some(p) = project.properties.iter().find(|p| p.id == binding.property) {
                        command_map.insert(p.owner.clone(), y);
                    }
                }
            }
        }
        let flow = solve_all_flows(&network, &assumptions, &command_map)?;
        samples.push(make_sample(
            step as f64 * dt,
            &network,
            &temperatures,
            &flow,
            &property_values,
            &controller_commands,
            request,
            previous_step_coil_heat,
        ));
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
        for coil in project
            .equipment
            .iter()
            .filter(|e| e.template == "water-coil")
        {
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
        let subdt = dt / substeps as f64;
        let mut this_step_coil_heat = 0.0;
        for _ in 0..substeps {
            let old = temperatures.clone();
            let mut heat = BTreeMap::<String, f64>::new();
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
            for coil in project
                .equipment
                .iter()
                .filter(|e| e.template == "water-coil")
            {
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
        }
        for pump in network
            .nodes
            .iter()
            .filter(|n| n.template == "pump" && n.medium == FlowMedium::Water)
        {
            let mass = node_throughput(&network, &flow, FlowMedium::Water, &pump.id) * dt;
            total_mass += mass;
        }
        previous_step_coil_heat = this_step_coil_heat;
    }
    result::summarize(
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
        },
    )
}

mod parameters;
mod prepare;
mod result;
mod support;
use prepare::Prepared;
use support::*;
