use super::super::graph;
use super::super::{FlowAssumptions, FlowMedium, FlowSolution, Network};
use super::linear::solve_linear;
use pid_model::Diagnostic;
use std::collections::{BTreeMap, BTreeSet};
/// Solve mass continuity and branch ratios as a linear system over all edge flows.
pub(crate) fn solve_flows(
    network: &Network,
    assumptions: &FlowAssumptions,
    valve_commands: &BTreeMap<String, f64>,
) -> Result<FlowSolution, Vec<Diagnostic>> {
    if network.nodes.iter().any(|n| n.medium == FlowMedium::Water) {
        if network.nodes.iter().any(|n| n.medium != FlowMedium::Water) {
            return Err(vec![graph::diag(
                "MixedFlowSolve",
                "Solve air and water subnetworks separately",
                vec![],
            )]);
        }
        return solve_water_flows(network, assumptions, valve_commands);
    }
    let n = network.edges.len();
    if n == 0 {
        return Err(vec![graph::diag(
            "EmptyFlowNetwork",
            "Cannot solve an empty network",
            vec![],
        )]);
    }
    let mut rows: Vec<(Vec<f64>, f64)> = Vec::new();
    let mut outgoing = BTreeMap::<String, Vec<usize>>::new();
    for (i, e) in network.edges.iter().enumerate() {
        outgoing.entry(e.from.clone()).or_default().push(i);
    }
    let mut boundary = assumptions.boundary_flows_kg_s.clone();
    if boundary.is_empty() && assumptions.node_throughflows_kg_s.is_empty() {
        let q = assumptions.default_flow_kg_s.ok_or_else(|| {
            vec![graph::diag(
                "MissingFlowBoundary",
                "Provide signed boundary flows or an explicit default flow",
                vec![],
            )]
        })?;
        if !q.is_finite() || q <= 0.0 {
            return Err(vec![graph::diag(
                "InvalidFlowAssumption",
                "Default flow must be finite and positive",
                vec![],
            )]);
        }
        let sources = network
            .nodes
            .iter()
            .filter(|node| {
                node.boundary_role
                    .as_deref()
                    .is_some_and(|r| r == "outdoor-air" || r == "water-supply")
            })
            .collect::<Vec<_>>();
        if sources.len() != 1 {
            return Err(vec![graph::diag(
                "AmbiguousFlowBoundary",
                "Connect the air path to its served DomainSpace and declare the open intake as a System boundary. For multiple sources, enter explicit signed boundary flows in Network assumptions.",
                sources.iter().map(|x| x.id.clone()).collect(),
            )]);
        }
        boundary.insert(sources[0].id.clone(), q);
    }
    for value in boundary.values() {
        if !value.is_finite() {
            return Err(vec![graph::diag(
                "InvalidFlowAssumption",
                "Boundary flows must be finite",
                vec![],
            )]);
        }
    }
    let node_ids = network
        .nodes
        .iter()
        .map(|x| x.id.clone())
        .collect::<BTreeSet<_>>();
    for id in boundary.keys() {
        if !node_ids.contains(id) {
            return Err(vec![graph::diag(
                "UnknownFlowBoundary",
                "Boundary flow references an absent node",
                vec![id.clone()],
            )]);
        }
    }
    for (id, q) in &assumptions.node_throughflows_kg_s {
        if !node_ids.contains(id) || !q.is_finite() || *q < 0.0 {
            return Err(vec![graph::diag(
                "InvalidFlowDriver",
                "Driver flow must reference a present node and be finite and nonnegative",
                vec![id.clone()],
            )]);
        }
        let mut row = vec![0.0; n];
        for (i, e) in network.edges.iter().enumerate() {
            if e.from == *id {
                row[i] = 1.0;
            }
        }
        if row.iter().all(|x| *x == 0.0) && *q > 0.0 {
            return Err(vec![graph::diag(
                "InvalidFlowDriver",
                "A positive flow driver needs at least one outgoing edge",
                vec![id.clone()],
            )]);
        }
        rows.push((row, *q));
    }
    for node in &network.nodes {
        let mut row = vec![0.0; n];
        for (i, e) in network.edges.iter().enumerate() {
            if e.to == node.id {
                row[i] += 1.0;
            }
            if e.from == node.id {
                row[i] -= 1.0;
            }
        }
        rows.push((row, -boundary.get(&node.id).copied().unwrap_or(0.0)));
    }
    for (node, es) in &outgoing {
        if es.len() < 2 {
            continue;
        }
        let mut weights = es
            .iter()
            .map(|i| {
                assumptions
                    .split_weights
                    .get(&network.edges[*i].id)
                    .copied()
                    .unwrap_or(1.0)
            })
            .collect::<Vec<_>>();
        for (j, i) in es.iter().enumerate() {
            let edge = &network.edges[*i];
            if let Some(command) = valve_commands
                .get(&edge.to)
                .or_else(|| valve_commands.get(&edge.from))
            {
                if !command.is_finite() || !(0.0..=1.0).contains(command) {
                    return Err(vec![graph::diag(
                        "InvalidValveCommand",
                        "Valve commands must be finite fractions from zero to one",
                        vec![edge.from.clone(), edge.to.clone()],
                    )]);
                }
                weights[j] *= *command;
            }
        }
        if weights.iter().any(|w| !w.is_finite() || *w < 0.0) {
            return Err(vec![graph::diag(
                "InvalidSplitWeights",
                "Branch weights must be finite and nonnegative",
                vec![node.clone()],
            )]);
        }
        let active = weights
            .iter()
            .enumerate()
            .filter(|(_, w)| **w > 1e-15)
            .map(|(j, _)| j)
            .collect::<Vec<_>>();
        if active.is_empty() {
            for i in es {
                let mut row = vec![0.0; n];
                row[*i] = 1.0;
                rows.push((row, 0.0));
            }
            continue;
        }
        let anchor = active[0];
        for j in 0..es.len() {
            let mut row = vec![0.0; n];
            if weights[j] <= 1e-15 {
                row[es[j]] = 1.0;
            } else if j != anchor {
                row[es[j]] = 1.0;
                row[es[anchor]] = -weights[j] / weights[anchor];
            } else {
                continue;
            }
            rows.push((row, 0.0));
        }
    }
    let solution = solve_linear(rows, n).map_err(|code| {
        vec![graph::diag(
            code,
            "Flow boundaries and branch constraints are inconsistent or underdetermined",
            vec![],
        )]
    })?;
    let mut edge_flows_kg_s = BTreeMap::new();
    for (e, q) in network.edges.iter().zip(solution) {
        if q < -1e-9 {
            return Err(vec![graph::diag("ReverseFlowUnsupported", "This directed educational network produced a reverse edge flow; orient the edge or use a bidirectional loop model", vec![e.id.clone()])]);
        }
        edge_flows_kg_s.insert(e.id.clone(), q.max(0.0));
    }
    let mut node_flows_kg_s = BTreeMap::new();
    for node in &network.nodes {
        node_flows_kg_s.insert(
            node.id.clone(),
            network
                .edges
                .iter()
                .filter(|e| e.from == node.id)
                .map(|e| edge_flows_kg_s[&e.id])
                .sum(),
        );
    }
    let residual = network
        .nodes
        .iter()
        .map(|node| {
            let incoming: f64 = network
                .edges
                .iter()
                .filter(|e| e.to == node.id)
                .map(|e| edge_flows_kg_s[&e.id])
                .sum();
            let outgoing: f64 = *node_flows_kg_s.get(&node.id).unwrap();
            (incoming + boundary.get(&node.id).copied().unwrap_or(0.0) - outgoing).abs()
        })
        .fold(0.0, f64::max);
    Ok(FlowSolution {
        edge_flows_kg_s,
        node_flows_kg_s,
        boundary_flows_kg_s: boundary,
        max_mass_residual_kg_s: residual,
    })
}

fn solve_water_flows(
    network: &Network,
    assumptions: &FlowAssumptions,
    valve_commands: &BTreeMap<String, f64>,
) -> Result<FlowSolution, Vec<Diagnostic>> {
    let ids = network
        .nodes
        .iter()
        .map(|n| n.id.clone())
        .collect::<Vec<_>>();
    let index = ids
        .iter()
        .enumerate()
        .map(|(i, id)| (id.clone(), i))
        .collect::<BTreeMap<_, _>>();
    let mut conductance = Vec::new();
    let mut all_open_conductance = Vec::new();
    for e in &network.edges {
        let r = assumptions
            .edge_resistances
            .get(&e.id)
            .copied()
            .unwrap_or(1.0);
        if !r.is_finite() || r <= 0.0 {
            return Err(vec![graph::diag(
                "InvalidHydraulicResistance",
                "Water edge resistance must be finite and positive",
                vec![e.id.clone()],
            )]);
        }
        all_open_conductance.push(1.0 / r);
        conductance.push(1.0 / r);
    }
    // Treat each valve as one lumped series resistance on its first canonical incident edge;
    // scaling both adjacent links would incorrectly square the command effect.
    for valve in network
        .nodes
        .iter()
        .filter(|n| n.template == "control-valve")
    {
        if let Some(command) = valve_commands.get(&valve.id) {
            if !command.is_finite() || !(0.0..=1.0).contains(command) {
                return Err(vec![graph::diag(
                    "InvalidValveCommand",
                    "Valve commands must be finite fractions from zero to one",
                    vec![valve.id.clone()],
                )]);
            }
            if let Some((i, _)) = network
                .edges
                .iter()
                .enumerate()
                .filter(|(_, e)| e.from == valve.id || e.to == valve.id)
                .min_by_key(|(_, e)| &e.id)
            {
                conductance[i] *= super::valve::characteristic(*command);
            }
        }
    }
    for id in valve_commands.keys() {
        if !network
            .nodes
            .iter()
            .any(|n| n.id == *id && n.template == "control-valve")
        {
            return Err(vec![graph::diag(
                "UnknownValveCommand",
                "Valve command references a node that is not a control valve",
                vec![id.clone()],
            )]);
        }
    }
    let pumps = network
        .nodes
        .iter()
        .filter(|n| n.template == "pump")
        .map(|n| n.id.clone())
        .collect::<Vec<_>>();
    let mut heads = assumptions.pump_heads.clone();
    if heads.is_empty() {
        if pumps.is_empty() {
            return Err(vec![graph::diag(
                "MissingPump",
                "A closed water circulation needs at least one pump head source",
                vec![],
            )]);
        }
        let ratings = pumps
            .iter()
            .map(|pump| {
                assumptions
                    .pump_rated_flows_kg_s
                    .get(pump)
                    .copied()
                    .or_else(|| {
                        (pumps.len() == 1)
                            .then_some(assumptions.default_flow_kg_s)
                            .flatten()
                    })
                    .ok_or_else(|| {
                        vec![graph::diag(
                            "MissingPumpRating",
                            "Provide an all-open rated circulation for each pump",
                            vec![pump.clone()],
                        )]
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;
        if ratings.iter().any(|q| !q.is_finite() || *q <= 0.0) {
            return Err(vec![graph::diag(
                "InvalidPumpRating",
                "Pump ratings must be finite and positive",
                pumps.clone(),
            )]);
        }
        let mut response = vec![vec![0.0; pumps.len()]; pumps.len()];
        for (j, pump) in pumps.iter().enumerate() {
            let unit = solve_pressures(
                network,
                &index,
                &all_open_conductance,
                &BTreeMap::from([(pump.clone(), 1.0)]),
                &BTreeMap::new(),
            )?;
            for (i, target) in pumps.iter().enumerate() {
                response[i][j] = network
                    .edges
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.from == *target)
                    .map(|(k, e)| {
                        all_open_conductance[k]
                            * (unit[index[&e.from]] - unit[index[&e.to]]
                                + if e.from == *pump { 1.0 } else { 0.0 })
                    })
                    .sum();
            }
        }
        let heads_solved =
            super::linear::solve_linear(response.into_iter().zip(ratings).collect(), pumps.len())
                .map_err(|_| {
                vec![graph::diag(
                    "IncompatiblePumpRatings",
                    "Pump rated flows do not define unique compatible heads for this topology",
                    pumps.clone(),
                )]
            })?;
        if heads_solved.iter().any(|h| !h.is_finite() || *h <= 0.0) {
            return Err(vec![graph::diag(
                "IncompatiblePumpRatings",
                "Pump ratings imply nonpositive or nonfinite head",
                pumps.clone(),
            )]);
        }
        heads.extend(pumps.iter().cloned().zip(heads_solved));
    } else if heads.keys().any(|id| !pumps.contains(id)) {
        return Err(vec![graph::diag(
            "UnknownPumpHead",
            "Pump head references an absent pump node",
            heads.keys().cloned().collect(),
        )]);
    } else if pumps.iter().any(|id| !heads.contains_key(id)) {
        return Err(vec![graph::diag(
            "MissingPumpHead",
            "Explicit multi-pump assumptions must provide a head for every pump",
            pumps
                .iter()
                .filter(|id| !heads.contains_key(*id))
                .cloned()
                .collect(),
        )]);
    }
    if heads.values().any(|h| !h.is_finite()) {
        return Err(vec![graph::diag(
            "InvalidPumpHead",
            "Explicit pump heads must be finite; sign sets the reference flow direction",
            heads.keys().cloned().collect(),
        )]);
    }
    let pressure = solve_pressures(
        network,
        &index,
        &conductance,
        &heads,
        &assumptions.boundary_flows_kg_s,
    )?;
    let mut flows = BTreeMap::new();
    for (i, e) in network.edges.iter().enumerate() {
        let head = heads.get(&e.from).copied().unwrap_or(0.0);
        flows.insert(
            e.id.clone(),
            conductance[i] * (pressure[index[&e.from]] - pressure[index[&e.to]] + head),
        );
    }
    let mut nodeflows = BTreeMap::new();
    let mut residual: f64 = 0.0;
    for node in &network.nodes {
        let net: f64 = network
            .edges
            .iter()
            .map(|e| {
                if e.from == node.id {
                    flows[&e.id]
                } else if e.to == node.id {
                    -flows[&e.id]
                } else {
                    0.0
                }
            })
            .sum();
        let injection = assumptions
            .boundary_flows_kg_s
            .get(&node.id)
            .copied()
            .unwrap_or(0.0);
        residual = residual.max((net - injection).abs());
        nodeflows.insert(node.id.clone(), net);
    }
    Ok(FlowSolution {
        edge_flows_kg_s: flows,
        node_flows_kg_s: nodeflows,
        boundary_flows_kg_s: assumptions.boundary_flows_kg_s.clone(),
        max_mass_residual_kg_s: residual,
    })
}

use super::pressure::solve_pressures;
