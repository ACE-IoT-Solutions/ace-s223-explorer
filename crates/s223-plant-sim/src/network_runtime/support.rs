use super::*;
pub(super) fn cp(m: FlowMedium) -> f64 {
    if m == FlowMedium::Air {
        CP_AIR
    } else {
        CP_WATER
    }
}

pub(super) fn node_throughput(n: &Network, f: &FlowSolution, medium: FlowMedium, id: &str) -> f64 {
    let inbound = n
        .edges
        .iter()
        .filter(|e| e.medium == medium)
        .filter_map(|e| {
            let q = f.edge_flows_kg_s[&e.id];
            if q >= 0.0 && e.to == id || q < 0.0 && e.from == id {
                Some(q.abs())
            } else {
                None
            }
        })
        .sum::<f64>();
    let outbound = n
        .edges
        .iter()
        .filter(|e| e.medium == medium)
        .filter_map(|e| {
            let q = f.edge_flows_kg_s[&e.id];
            if q >= 0.0 && e.from == id || q < 0.0 && e.to == id {
                Some(q.abs())
            } else {
                None
            }
        })
        .sum::<f64>();
    inbound.max(outbound)
}

pub(super) fn mapped_component(
    project: &ProjectDocument,
    equipment: &str,
    port: &str,
) -> Option<String> {
    let mut current = (equipment.to_string(), port.to_string());
    let mut seen = std::collections::BTreeSet::new();
    loop {
        if !seen.insert(current.clone()) {
            return None;
        }
        let children = project
            .equipment
            .iter()
            .flat_map(|e| e.ports.iter().map(move |p| (e, p)))
            .filter(|(_, p)| {
                p.maps_to
                    .as_ref()
                    .is_some_and(|m| m.equipment == current.0 && m.port == current.1)
            })
            .collect::<Vec<_>>();
        if children.len() > 1 {
            return None;
        }
        let Some((child, child_port)) = children.first() else {
            return Some(current.0);
        };
        current = (child.id.clone(), child_port.id.clone());
    }
}

pub(super) fn reachable_air(network: &Network, from: &str, to: &str) -> bool {
    distance(network, FlowMedium::Air, from, to).is_some()
}

pub(super) fn distance(
    network: &Network,
    medium: FlowMedium,
    from: &str,
    to: &str,
) -> Option<usize> {
    let mut queue = std::collections::VecDeque::from([(from.to_string(), 0usize)]);
    let mut seen = std::collections::BTreeSet::new();
    while let Some((node, d)) = queue.pop_front() {
        if node == to {
            return Some(d);
        }
        if !seen.insert(node.clone()) {
            continue;
        }
        for e in network
            .edges
            .iter()
            .filter(|e| e.medium == medium && e.from == node)
        {
            queue.push_back((e.to.clone(), d + 1));
        }
    }
    None
}

pub(super) fn validate_control_paths(
    project: &ProjectDocument,
    graph: &Graph,
    network: &Network,
) -> Result<(), Vec<Diagnostic>> {
    if project.function_blocks.is_empty() {
        return Ok(());
    }
    let coils = network
        .nodes
        .iter()
        .filter(|n| n.medium == FlowMedium::Water && n.template == "water-coil")
        .collect::<Vec<_>>();
    for f in &project.function_blocks {
        let m = f.bindings.iter().find(|b| b.port == "u_m").ok_or_else(|| {
            vec![error(
                "MissingFunctionBinding",
                "Controller needs a measurement binding",
                vec![f.id.clone()],
            )]
        })?;
        let y = f.bindings.iter().find(|b| b.port == "y").ok_or_else(|| {
            vec![error(
                "MissingFunctionBinding",
                "Controller needs an actuator binding",
                vec![f.id.clone()],
            )]
        })?;
        let (medium, measurement) =
            crate::topology::resolve_measurement_node(project, graph, network, f, &m.property)?;
        if medium != FlowMedium::Air {
            return Err(vec![error(
                "UnsupportedControlMeasurementMedium",
                "Supply-air controller measurement must resolve to an air node",
                vec![f.id.clone(), m.property.clone()],
            )]);
        }
        let valve = project
            .properties
            .iter()
            .find(|p| p.id == y.property)
            .map(|p| p.owner.as_str())
            .unwrap_or("");
        let pairs = coils
            .iter()
            .filter_map(|coil| {
                let wd = distance(network, FlowMedium::Water, valve, &coil.id)?;
                let ad = distance(network, FlowMedium::Air, &coil.id, &measurement)?;
                Some((wd + ad, coil.id.clone()))
            })
            .collect::<Vec<_>>();
        let best = pairs.iter().map(|x| x.0).min();
        let matches = pairs
            .iter()
            .filter(|x| Some(x.0) == best)
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err(vec![error(
                "UnmatchedControlPath",
                "Controller measurement and valve must identify one supported air/water coil path",
                vec![f.id.clone(), valve.into(), measurement],
            )]);
        }
    }
    Ok(())
}

pub(super) fn solve_all_flows(
    n: &Network,
    a: &FlowAssumptions,
    commands: &BTreeMap<String, f64>,
) -> Result<FlowSolution, Vec<Diagnostic>> {
    let mut edges = BTreeMap::new();
    let mut nodes = BTreeMap::new();
    let mut boundary = BTreeMap::new();
    let mut residual: f64 = 0.0;
    for medium in [FlowMedium::Air, FlowMedium::Water] {
        let sub = Network {
            nodes: n
                .nodes
                .iter()
                .filter(|x| x.medium == medium)
                .cloned()
                .collect(),
            edges: n
                .edges
                .iter()
                .filter(|x| x.medium == medium)
                .cloned()
                .collect(),
        };
        if sub.edges.is_empty() {
            continue;
        }
        let mut local = a.clone();
        local.boundary_flows_kg_s = select_node_map(&a.boundary_flows_kg_s, n, medium)?;
        local.node_throughflows_kg_s = select_node_map(&a.node_throughflows_kg_s, n, medium)?;
        local.pump_rated_flows_kg_s = select_node_map(&a.pump_rated_flows_kg_s, n, medium)?;
        local.pump_heads = select_node_map(&a.pump_heads, n, medium)?;
        local
            .edge_resistances
            .retain(|id, _| sub.edges.iter().any(|e| e.id == *id));
        local
            .split_weights
            .retain(|id, _| sub.edges.iter().any(|e| e.id == *id));
        local.default_flow_kg_s = if medium == FlowMedium::Air {
            a.default_flow_kg_s
        } else {
            None
        };
        let solved = solve_flows(&sub, &local, commands)?;
        edges.extend(solved.edge_flows_kg_s);
        nodes.extend(
            solved
                .node_flows_kg_s
                .into_iter()
                .map(|(id, q)| (qualified(medium, &id), q)),
        );
        boundary.extend(
            solved
                .boundary_flows_kg_s
                .into_iter()
                .map(|(id, q)| (qualified(medium, &id), q)),
        );
        residual = residual.max(solved.max_mass_residual_kg_s);
    }
    Ok(FlowSolution {
        edge_flows_kg_s: edges,
        node_flows_kg_s: nodes,
        boundary_flows_kg_s: boundary,
        max_mass_residual_kg_s: residual,
    })
}

pub(super) fn select_node_map(
    values: &BTreeMap<String, f64>,
    network: &Network,
    medium: FlowMedium,
) -> Result<BTreeMap<String, f64>, Vec<Diagnostic>> {
    let mut out = BTreeMap::new();
    for (raw, value) in values {
        let (explicit, id) = if let Some((m, id)) = raw.split_once(':') {
            (Some(m), id)
        } else {
            (None, raw.as_str())
        };
        let matches = network
            .nodes
            .iter()
            .filter(|n| n.id == id)
            .collect::<Vec<_>>();
        if matches.is_empty() {
            return Err(vec![error(
                "UnknownNetworkNode",
                "A flow or pump assumption references an unknown node",
                vec![raw.clone()],
            )]);
        }
        if explicit.is_none()
            && matches.iter().any(|n| n.medium == medium)
            && matches.iter().any(|n| n.medium != medium)
        {
            return Err(vec![error(
                "AmbiguousNetworkNode",
                "Qualify IDs shared by air and water as air:ID or water:ID",
                vec![raw.clone()],
            )]);
        }
        if explicit.is_some_and(|m| {
            m != (if medium == FlowMedium::Air {
                "air"
            } else {
                "water"
            })
        }) {
            continue;
        }
        if matches.iter().any(|n| n.medium == medium) {
            out.insert(id.to_string(), *value);
        }
    }
    Ok(out)
}

pub(super) fn boundary_flow(flow: &FlowSolution, medium: FlowMedium, id: &str) -> f64 {
    flow.boundary_flows_kg_s
        .get(&qualified(medium, id))
        .copied()
        .unwrap_or(0.0)
}
pub(super) fn rho(m: FlowMedium) -> f64 {
    if m == FlowMedium::Air {
        RHO_AIR
    } else {
        RHO_WATER
    }
}
pub(super) fn qualified(m: FlowMedium, id: &str) -> String {
    format!(
        "{}:{id}",
        if m == FlowMedium::Air { "air" } else { "water" }
    )
}
pub(super) fn storage_medium(
    n: &crate::topology::Network,
    v: &BTreeMap<String, f64>,
    t: &BTreeMap<String, f64>,
    medium: FlowMedium,
) -> f64 {
    n.nodes
        .iter()
        .filter(|x| x.medium == medium)
        .map(|x| {
            let k = qualified(x.medium, &x.id);
            rho(x.medium) * v[&k] * cp(x.medium) * t[&k]
        })
        .sum()
}
pub(super) fn make_sample(
    time: f64,
    n: &crate::topology::Network,
    t: &BTreeMap<String, f64>,
    flow: &crate::topology::FlowSolution,
    props: &BTreeMap<String, f64>,
    commands: &BTreeMap<String, f64>,
    r: &SimulationRequest,
    step_heat: f64,
) -> Sample {
    let supply_nodes = n
        .nodes
        .iter()
        .filter(|x| x.boundary_roles.iter().any(|r| r == "supply-air"))
        .collect::<Vec<_>>();
    let (air_weight, air_sum) = supply_nodes.iter().fold((0.0, 0.0), |(w, s), x| {
        let q = node_throughput(n, flow, FlowMedium::Air, &x.id);
        (w + q, s + q * t[&qualified(FlowMedium::Air, &x.id)])
    });
    let air = if air_weight > 0.0 {
        air_sum / air_weight
    } else if supply_nodes.len() == 1 {
        t[&qualified(FlowMedium::Air, &supply_nodes[0].id)]
    } else {
        let nodes = if supply_nodes.is_empty() {
            n.nodes
                .iter()
                .filter(|node| node.medium == FlowMedium::Air)
                .collect::<Vec<_>>()
        } else {
            supply_nodes.clone()
        };
        if nodes.is_empty() {
            0.0
        } else {
            nodes
                .iter()
                .map(|node| t[&qualified(FlowMedium::Air, &node.id)])
                .sum::<f64>()
                / nodes.len() as f64
        }
    };
    let water_coils = n
        .nodes
        .iter()
        .filter(|x| x.template == "water-coil" && x.medium == FlowMedium::Water)
        .map(|x| {
            let q = node_throughput(n, flow, FlowMedium::Water, &x.id);
            (q, t[&qualified(FlowMedium::Water, &x.id)])
        })
        .collect::<Vec<_>>();
    let water_weight = water_coils.iter().map(|x| x.0).sum::<f64>();
    let water = if water_coils.is_empty() {
        let nodes = n
            .nodes
            .iter()
            .filter(|node| node.medium == FlowMedium::Water)
            .collect::<Vec<_>>();
        if nodes.is_empty() {
            0.0
        } else {
            nodes
                .iter()
                .map(|node| t[&qualified(FlowMedium::Water, &node.id)])
                .sum::<f64>()
                / nodes.len() as f64
        }
    } else {
        if water_weight > 0.0 {
            water_coils.iter().map(|(q, t)| q * t).sum::<f64>() / water_weight
        } else {
            water_coils.iter().map(|x| x.1).sum::<f64>() / water_coils.len() as f64
        }
    };
    let mut return_weight = 0.0;
    let mut return_sum = 0.0;
    for pump in n
        .nodes
        .iter()
        .filter(|x| x.template == "pump" && x.medium == FlowMedium::Water)
    {
        for e in n
            .edges
            .iter()
            .filter(|e| e.medium == FlowMedium::Water && (e.to == pump.id || e.from == pump.id))
        {
            let q = flow.edge_flows_kg_s[&e.id];
            let (from, to) = if q >= 0.0 {
                (&e.from, &e.to)
            } else {
                (&e.to, &e.from)
            };
            if to.as_str() == pump.id {
                let w = q.abs();
                return_weight += w;
                return_sum += w * t[&qualified(FlowMedium::Water, from)];
            }
        }
    }
    let water_return = if return_weight > 0.0 {
        return_sum / return_weight
    } else if water_coils.is_empty() {
        if n.nodes.iter().any(|x| x.medium == FlowMedium::Water) {
            n.nodes
                .iter()
                .filter(|x| x.medium == FlowMedium::Water)
                .map(|x| t[&qualified(FlowMedium::Water, &x.id)])
                .sum::<f64>()
                / n.nodes
                    .iter()
                    .filter(|x| x.medium == FlowMedium::Water)
                    .count() as f64
        } else {
            0.0
        }
    } else {
        water_coils.iter().map(|x| x.1).sum::<f64>() / water_coils.len() as f64
    };
    Sample {
        time_seconds: time,
        supply_air_c: air,
        cooling_command: if commands.is_empty() {
            0.0
        } else {
            commands.values().sum::<f64>() / commands.len() as f64
        },
        cooling_energy_j: step_heat,
        water_supply_c: if n.nodes.iter().any(|x| x.medium == FlowMedium::Water) {
            r.chilled_water_c
        } else {
            0.0
        },
        water_coil_c: water,
        water_return_c: water_return,
        property_values: props.clone(),
        node_temperatures_c: n
            .nodes
            .iter()
            .map(|x| (qualified(x.medium, &x.id), t[&qualified(x.medium, &x.id)]))
            .collect(),
        edge_mass_flows_kg_s: flow.edge_flows_kg_s.clone(),
        controller_commands: commands.clone(),
    }
}

pub(super) fn prescribed_temperature(
    node: &crate::topology::NetworkNode,
    request: &SimulationRequest,
) -> Option<f64> {
    match (node.medium, node.template.as_str()) {
        (FlowMedium::Water, "pump") => Some(request.chilled_water_c),
        (FlowMedium::Air, "zone-air-space") => Some(request.return_air_c),
        _ => None,
    }
}
