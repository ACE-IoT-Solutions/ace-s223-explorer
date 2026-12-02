use super::*;

pub(super) struct Prepared {
    pub network: Network,
    pub assumptions: FlowAssumptions,
    pub volumes: BTreeMap<String, f64>,
    pub temperatures: BTreeMap<String, f64>,
    pub controller: Option<cdl_exec::State>,
    pub dt: f64,
    pub count: f64,
}

pub(super) fn prepare_network(
    project: &ProjectDocument,
    graph: &Graph,
    request: &SimulationRequest,
    params: &NetworkParameters,
) -> Result<Prepared, Vec<Diagnostic>> {
    let map_values = params
        .boundary_flows_kg_s
        .values()
        .chain(params.split_weights.values())
        .chain(params.node_throughflows_kg_s.values())
        .chain(params.node_volumes_m3.values())
        .chain(params.coil_conductance_ratios.values())
        .chain(params.pump_rated_flows_kg_s.values())
        .chain(params.edge_resistances.values())
        .chain(params.pump_heads.values())
        .copied()
        .chain(params.default_flow_kg_s);
    if map_values.clone().any(|v| !v.is_finite())
        || params.split_weights.values().any(|v| *v < 0.0)
        || params.node_volumes_m3.values().any(|v| *v <= 0.0)
        || params.coil_conductance_ratios.values().any(|v| *v < 0.0)
        || params.pump_rated_flows_kg_s.values().any(|v| *v <= 0.0)
        || params.edge_resistances.values().any(|v| *v <= 0.0)
        || params.node_throughflows_kg_s.values().any(|v| *v <= 0.0)
        || params.default_flow_kg_s.is_some_and(|v| v <= 0.0)
    {
        return Err(vec![error("InvalidNetworkParameters","Network flow, volume, pump, and coil overrides must be finite with physically valid signs",vec![])]);
    }
    let network = derive_network(project, graph)?;
    super::parameters::validate_flow_targets(&network, params)?;
    for id in params.coil_conductance_ratios.keys() {
        if ![FlowMedium::Air, FlowMedium::Water].iter().all(|medium| {
            network.nodes.iter().any(|node| {
                node.id == *id && node.template == "water-coil" && node.medium == *medium
            })
        }) {
            return Err(vec![error(
                "UnknownCoilConductanceTarget",
                "Coil conductance overrides must identify a connected dual-medium water coil",
                vec![id.clone()],
            )]);
        }
    }
    for raw in params.node_volumes_m3.keys() {
        let (medium, id) = super::parameters::parse_node_key(raw)?;
        let matches = network
            .nodes
            .iter()
            .filter(|n| n.id == id)
            .collect::<Vec<_>>();
        let right_medium = medium.is_none_or(|m| matches.iter().any(|n| n.medium == m));
        if matches.is_empty()
            || !right_medium
            || medium.is_none()
                && matches.iter().any(|n| n.medium == FlowMedium::Air)
                && matches.iter().any(|n| n.medium == FlowMedium::Water)
        {
            return Err(vec![error("AmbiguousNodeVolume","Node volume keys must identify a network node; qualify dual-medium equipment as air:ID or water:ID",vec![raw.clone()])]);
        }
    }
    let mut actuator_owners = BTreeMap::<String, Vec<String>>::new();
    for f in &project.function_blocks {
        if let Some(b) = f.bindings.iter().find(|b| b.port == "y") {
            if let Some(p) = project.properties.iter().find(|p| p.id == b.property) {
                actuator_owners
                    .entry(p.owner.clone())
                    .or_default()
                    .push(f.id.clone());
            }
        }
    }
    if let Some((owner, functions)) = actuator_owners.iter().find(|(_, fs)| fs.len() > 1) {
        return Err(vec![error(
            "ConflictingControllerActuation",
            "Multiple controller instances command the same physical valve",
            std::iter::once(owner.clone())
                .chain(functions.clone())
                .collect(),
        )]);
    }
    for (owner, functions) in &actuator_owners {
        let Some(valve) = network.nodes.iter().find(|n| {
            n.id == *owner && n.template == "control-valve" && n.medium == FlowMedium::Water
        }) else {
            return Err(vec![error(
                "UnconnectedActuator",
                "Controller output must actuate a water control valve in the derived network",
                std::iter::once(owner.clone())
                    .chain(functions.clone())
                    .collect(),
            )]);
        };
        if !network
            .edges
            .iter()
            .any(|e| e.medium == FlowMedium::Water && e.to == valve.id)
            || !network
                .edges
                .iter()
                .any(|e| e.medium == FlowMedium::Water && e.from == valve.id)
        {
            return Err(vec![error(
                "UnconnectedActuator",
                "Actuated valve must have connected water inlet and outlet edges",
                vec![owner.clone()],
            )]);
        }
    }
    validate_control_paths(project, graph, &network)?;
    let mut assumptions = FlowAssumptions {
        boundary_flows_kg_s: params.boundary_flows_kg_s.clone(),
        split_weights: params.split_weights.clone(),
        default_flow_kg_s: params
            .default_flow_kg_s
            .or(Some(request.air_mass_flow_kg_s)),
        edge_resistances: params.edge_resistances.clone(),
        pump_rated_flows_kg_s: params.pump_rated_flows_kg_s.clone(),
        pump_heads: params.pump_heads.clone(),
        node_throughflows_kg_s: params.node_throughflows_kg_s.clone(),
    };
    for pump in network.nodes.iter().filter(|n| n.template == "pump") {
        if !assumptions.pump_rated_flows_kg_s.contains_key(&pump.id)
            && !assumptions
                .pump_rated_flows_kg_s
                .contains_key(&qualified(FlowMedium::Water, &pump.id))
        {
            assumptions
                .pump_rated_flows_kg_s
                .insert(pump.id.clone(), request.water_mass_flow_kg_s);
        }
    }
    let mut served_spaces = std::collections::BTreeSet::new();
    for ahu in project
        .equipment
        .iter()
        .filter(|e| e.template == "air-handling-unit")
    {
        let supply_port = ahu
            .ports
            .iter()
            .find(|p| p.boundary_role.as_deref() == Some("supply-air"));
        let outdoor_port = ahu
            .ports
            .iter()
            .find(|p| p.boundary_role.as_deref() == Some("outdoor-air"));
        let mut supply_rate = request.air_mass_flow_kg_s;
        if let Some(port) = supply_port {
            if let Some(node) = mapped_component(project, &ahu.id, &port.id) {
                supply_rate = params
                    .node_throughflows_kg_s
                    .get(&qualified(FlowMedium::Air, &node))
                    .or_else(|| params.node_throughflows_kg_s.get(&node))
                    .copied()
                    .unwrap_or(request.air_mass_flow_kg_s);
                if !params
                    .node_throughflows_kg_s
                    .contains_key(&qualified(FlowMedium::Air, &node))
                {
                    assumptions
                        .node_throughflows_kg_s
                        .entry(node.clone())
                        .or_insert(supply_rate);
                }
                if params.boundary_flows_kg_s.is_empty() {
                    let zones = project
                        .zones
                        .iter()
                        .filter_map(|z| z.air_space.as_ref())
                        .filter(|space| reachable_air(&network, &node, space))
                        .collect::<Vec<_>>();
                    if zones.len() != 1 || !served_spaces.insert(zones[0].clone()) {
                        return Err(vec![error("AmbiguousAirBoundary","Each automatic AHU flow adapter must reach exactly one unique zone; provide explicit boundary flows for shared or multi-zone systems",std::iter::once(ahu.id.clone()).chain(zones.into_iter().cloned()).collect())]);
                    }
                    assumptions.boundary_flows_kg_s.insert(
                        zones[0].clone(),
                        -supply_rate * request.outdoor_air_fraction,
                    );
                }
            }
        }
        if params.boundary_flows_kg_s.is_empty() {
            if let Some(port) = outdoor_port {
                if let Some(node) = mapped_component(project, &ahu.id, &port.id) {
                    assumptions
                        .boundary_flows_kg_s
                        .insert(node, supply_rate * request.outdoor_air_fraction);
                }
            }
        }
    }
    let mut temperatures = BTreeMap::<String, f64>::new();
    let mut declared_volumes = BTreeMap::<String, f64>::new();
    for node in &network.nodes {
        let key = qualified(node.medium, &node.id);
        let mut volume = params
            .node_volumes_m3
            .get(&key)
            .or_else(|| params.node_volumes_m3.get(&node.id))
            .copied();
        if volume.is_none() {
            volume = node.volume_m3;
        }
        if prescribed_temperature(node, request).is_some() {
            if volume.is_some_and(|v| v > 0.0) {
                return Err(vec![error(
                    "ReservoirVolumeUnsupported",
                    "Prescribed reservoir and zone boundaries have no finite-volume storage",
                    vec![node.id.clone()],
                )]);
            }
            declared_volumes.insert(key.clone(), 0.0);
        } else if volume.is_some_and(|v| !v.is_finite() || v <= 0.0) {
            return Err(vec![error(
                "InvalidNodeVolume",
                "Node volumes must be finite and positive",
                vec![node.id.clone()],
            )]);
        }
        if let Some(v) = volume {
            declared_volumes.insert(key.clone(), v);
        }
        let initial = if let Some(value) = prescribed_temperature(node, request) {
            value
        } else if node.boundary_roles.iter().any(|r| r == "outdoor-air") {
            request.outdoor_air_c
        } else if node.boundary_roles.iter().any(|r| r == "return-air") {
            request.return_air_c
        } else {
            match node.medium {
                FlowMedium::Air => request.initial_supply_air_c,
                FlowMedium::Water => request.initial_water_c,
            }
        };
        temperatures.insert(key, initial);
    }
    let mut volumes = BTreeMap::<String, f64>::new();
    for medium in [FlowMedium::Air, FlowMedium::Water] {
        let ids = network
            .nodes
            .iter()
            .filter(|n| n.medium == medium && prescribed_temperature(n, request).is_none())
            .map(|n| n.id.clone())
            .collect::<Vec<_>>();
        if ids.is_empty() {
            continue;
        }
        let total = match medium {
            FlowMedium::Air => request.air_volume_m3,
            FlowMedium::Water => request.water_volume_m3,
        };
        let fixed = ids
            .iter()
            .filter_map(|id| declared_volumes.get(&qualified(medium, id)).copied())
            .sum::<f64>();
        let missing = ids
            .iter()
            .filter(|id| !declared_volumes.contains_key(&qualified(medium, id)))
            .count();
        if (fixed >= total && missing > 0) || (fixed > total && missing == 0) {
            return Err(vec![error(
                "InvalidNodeVolume",
                "Explicit node volumes must leave positive volume for unspecified nodes",
                ids,
            )]);
        }
        for id in ids {
            let v = declared_volumes
                .get(&qualified(medium, &id))
                .copied()
                .unwrap_or_else(|| {
                    if missing == 0 {
                        total / network.nodes.iter().filter(|n| n.medium == medium).count() as f64
                    } else {
                        (total - fixed) / missing as f64
                    }
                });
            volumes.insert(qualified(medium, &id), v);
        }
    }
    for pump in network
        .nodes
        .iter()
        .filter(|n| prescribed_temperature(n, request).is_some())
    {
        volumes.insert(qualified(pump.medium, &pump.id), 0.0);
    }
    let (controller, dt) = if project.function_blocks.is_empty() {
        (None, request.timestep_seconds)
    } else {
        let artifacts = s223_cdl::generate(graph, project)?;
        let registry = cdl_blocks::Registry::new(artifacts.document.library.clone());
        let program = cdl_exec::Program::compile(&artifacts.document, &registry)
            .map_err(|e| vec![error("CdlCompile", e.to_string(), vec![])])?;
        let dt = program
            .aligned_step(request.timestep_seconds as u64)
            .map_err(|e| vec![error("UnalignedTimestep", e.to_string(), vec![])])?
            as f64;
        (Some(program.instantiate()), dt)
    };
    let count = (request.duration_seconds / dt).round();
    if (count * dt - request.duration_seconds).abs() > 1e-9 || count < 1.0 || count > 20_000.0 {
        return Err(vec![error("UnalignedDuration", "Duration must be a positive multiple of the aligned control step (maximum 20,000 steps)",vec![])]);
    }
    Ok(Prepared {
        network,
        assumptions,
        volumes,
        temperatures,
        controller,
        dt,
        count,
    })
}
