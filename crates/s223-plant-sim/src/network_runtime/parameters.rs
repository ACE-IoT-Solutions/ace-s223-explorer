use super::*;

pub(super) fn validate_flow_targets(
    network: &Network,
    params: &NetworkParameters,
) -> Result<(), Vec<Diagnostic>> {
    let mut temperature_targets = std::collections::BTreeSet::new();
    for (raw, value) in &params.boundary_temperatures_c {
        let (medium, id) = parse_node_key(raw)?;
        let nodes = network
            .nodes
            .iter()
            .filter(|n| n.id == id && medium.is_none_or(|m| m == n.medium))
            .collect::<Vec<_>>();
        if !value.is_finite()
            || nodes.len() != 1
            || !matches!(
                (nodes[0].medium, nodes[0].template.as_str()),
                (FlowMedium::Water, "pump") | (FlowMedium::Air, "zone-air-space")
            )
        {
            return Err(vec![error("InvalidTemperatureBoundary","Temperature overrides must identify one actual ideal pump or zone reservoir and have finite Celsius values",vec![raw.clone()])]);
        }
        if !temperature_targets.insert(qualified(nodes[0].medium, &id)) {
            return Err(vec![error(
                "DuplicateTemperatureBoundary",
                "Two temperature keys identify the same reservoir",
                vec![raw.clone()],
            )]);
        }
    }
    for id in params.split_weights.keys() {
        match network.edges.iter().find(|edge| edge.id == *id) {
            None => {
                return Err(vec![error(
                    "UnknownSplitWeightTarget",
                    "Split weights must identify a network edge",
                    vec![id.clone()],
                )])
            }
            Some(edge) if edge.medium != FlowMedium::Air => {
                return Err(vec![error(
                    "WrongSplitWeightMedium",
                    "Split weights are supported only on air edges",
                    vec![id.clone()],
                )])
            }
            _ => {}
        }
    }
    for id in params.edge_resistances.keys() {
        match network.edges.iter().find(|edge| edge.id == *id) {
            None => {
                return Err(vec![error(
                    "UnknownEdgeResistanceTarget",
                    "Edge resistances must identify a network edge",
                    vec![id.clone()],
                )])
            }
            Some(edge) if edge.medium != FlowMedium::Water => {
                return Err(vec![error(
                    "WrongEdgeResistanceMedium",
                    "Edge resistances are supported only on water edges",
                    vec![id.clone()],
                )])
            }
            _ => {}
        }
    }
    for values in [&params.pump_heads, &params.pump_rated_flows_kg_s] {
        let mut targets = BTreeMap::<String, String>::new();
        for raw in values.keys() {
            let (medium, id) = parse_node_key(raw)?;
            let matches = network
                .nodes
                .iter()
                .filter(|node| node.id == id)
                .collect::<Vec<_>>();
            if matches.is_empty() {
                return Err(vec![error(
                    "UnknownPumpTarget",
                    "Pump assumptions must identify a water pump node",
                    vec![raw.clone()],
                )]);
            }
            let pump = matches.iter().find(|node| {
                node.medium == FlowMedium::Water
                    && node.template == "pump"
                    && medium.is_none_or(|m| m == node.medium)
            });
            let Some(_pump) = pump else {
                return Err(vec![error(
                    "InvalidPumpTarget",
                    "Pump assumptions must identify a water pump node",
                    vec![raw.clone()],
                )]);
            };
            if let Some(previous) = targets.insert(id.to_string(), raw.clone()) {
                return Err(vec![error(
                    "ConflictingNetworkNodeAliases",
                    "A pump map cannot specify the same physical node more than once",
                    vec![previous, raw.clone()],
                )]);
            }
        }
    }
    for (values, code) in [
        (&params.node_throughflows_kg_s, "throughflow"),
        (&params.boundary_flows_kg_s, "boundary"),
    ] {
        let mut targets = BTreeMap::<(FlowMedium, String), String>::new();
        for raw in values.keys() {
            let (medium, id) = parse_node_key(raw)?;
            let matches = network
                .nodes
                .iter()
                .filter(|node| node.id == id)
                .collect::<Vec<_>>();
            if matches.is_empty() {
                let code = if code == "throughflow" {
                    "UnknownThroughflowTarget"
                } else {
                    "UnknownBoundaryFlowTarget"
                };
                return Err(vec![error(
                    code,
                    "Flow assumptions must identify a supported network node",
                    vec![raw.clone()],
                )]);
            }
            if medium.is_none()
                && matches.iter().any(|n| n.medium == FlowMedium::Air)
                && matches.iter().any(|n| n.medium == FlowMedium::Water)
            {
                let code = if code == "throughflow" {
                    "AmbiguousThroughflowTarget"
                } else {
                    "AmbiguousBoundaryFlowTarget"
                };
                return Err(vec![error(
                    code,
                    "Qualify IDs shared by air and water as air:ID or water:ID",
                    vec![raw.clone()],
                )]);
            }
            let supported = matches.iter().any(|node| {
                medium.is_none_or(|m| m == node.medium)
                    && (code != "throughflow" || node.medium == FlowMedium::Air)
            });
            if !supported {
                let diagnostic = if code == "throughflow" {
                    (
                        "WrongThroughflowMedium",
                        "Node throughflows are supported only at air nodes",
                    )
                } else {
                    (
                        "InvalidBoundaryFlowTarget",
                        "Boundary flows must identify a node in the qualified medium",
                    )
                };
                return Err(vec![error(diagnostic.0, diagnostic.1, vec![raw.clone()])]);
            }
            let resolved_medium = medium.unwrap_or(matches[0].medium);
            let target = (resolved_medium, id.to_string());
            if let Some(previous) = targets.insert(target, raw.clone()) {
                return Err(vec![error(
                    "ConflictingNetworkNodeAliases",
                    "A node flow map cannot specify the same physical node more than once",
                    vec![previous, raw.clone()],
                )]);
            }
        }
    }
    Ok(())
}

pub(super) fn parse_node_key(raw: &str) -> Result<(Option<FlowMedium>, &str), Vec<Diagnostic>> {
    match raw.split_once(':') {
        Some(("air", id)) => Ok((Some(FlowMedium::Air), id)),
        Some(("water", id)) => Ok((Some(FlowMedium::Water), id)),
        Some(_) => Err(vec![error(
            "InvalidNetworkQualifier",
            "Network node qualifiers must be air or water",
            vec![raw.to_string()],
        )]),
        None => Ok((None, raw)),
    }
}
