use super::*;

#[derive(Default)]
pub(super) struct TransportTotals {
    pub mass_in: BTreeMap<String, f64>,
    pub mass_out: BTreeMap<String, f64>,
    pub enthalpy_in: BTreeMap<String, f64>,
    pub enthalpy_out: BTreeMap<String, f64>,
    pub boundary_enthalpy_in: BTreeMap<String, f64>,
    pub boundary_enthalpy_out: BTreeMap<String, f64>,
}

pub(super) struct RunLedger {
    pub envelope: Option<crate::CoupledThermalResult>,
    pub transport: TransportTotals,
    pub network: Network,
    pub assumptions: FlowAssumptions,
    pub volumes: BTreeMap<String, f64>,
    pub temperatures: BTreeMap<String, f64>,
    pub initial_temperatures: BTreeMap<String, f64>,
    pub samples: Vec<Sample>,
    pub total_coil_heat: f64,
    pub total_mass: f64,
    pub advected_by_node: BTreeMap<String, f64>,
    pub coupled_by_node: BTreeMap<String, f64>,
    pub boundary_by_node: BTreeMap<String, f64>,
    pub boundary_mass_in: BTreeMap<String, f64>,
    pub boundary_mass_out: BTreeMap<String, f64>,
    pub node_mass_residuals: BTreeMap<String, f64>,
    pub metadata: Vec<crate::PropertyTraceMetadata>,
    pub command_map: BTreeMap<String, f64>,
}

pub(super) fn summarize(
    project: &ProjectDocument,
    request: &SimulationRequest,
    ledger: RunLedger,
) -> Result<SimulationResult, Vec<Diagnostic>> {
    let RunLedger {
        mut envelope,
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
    } = ledger;
    let initial_air = storage_medium(&network, &volumes, &initial_temperatures, FlowMedium::Air);
    let final_air = storage_medium(&network, &volumes, &temperatures, FlowMedium::Air);
    let initial_water =
        storage_medium(&network, &volumes, &initial_temperatures, FlowMedium::Water);
    let final_water = storage_medium(&network, &volumes, &temperatures, FlowMedium::Water);
    let air_boundary_energy = network
        .nodes
        .iter()
        .filter(|n| n.medium == FlowMedium::Air)
        .map(|n| {
            boundary_by_node
                .get(&qualified(n.medium, &n.id))
                .copied()
                .unwrap_or(0.0)
        })
        .sum::<f64>();
    let water_boundary_energy = network
        .nodes
        .iter()
        .filter(|n| n.medium == FlowMedium::Water)
        .map(|n| {
            boundary_by_node
                .get(&qualified(n.medium, &n.id))
                .copied()
                .unwrap_or(0.0)
        })
        .sum::<f64>();
    let total_reservoir = -water_boundary_energy;
    let envelope_to_air = envelope
        .as_ref()
        .map_or(0.0, |e| e.heat_to_air_j.values().sum());
    let air_residual =
        final_air - initial_air - air_boundary_energy + total_coil_heat - envelope_to_air;
    let water_residual = final_water - initial_water - water_boundary_energy - total_coil_heat;
    let mut residual = air_residual + water_residual;
    if let Some(e) = &mut envelope {
        e.combined_storage_change_j =
            final_air - initial_air + final_water - initial_water + e.additional_storage_change_j;
        e.combined_external_heat_j =
            air_boundary_energy + water_boundary_energy + e.external_thermal_heat_j;
        e.combined_energy_residual_j = e.combined_storage_change_j - e.combined_external_heat_j;
        residual = e.combined_energy_residual_j;
    }
    let node_balances = network
        .nodes
        .iter()
        .map(|n| {
            let key = qualified(n.medium, &n.id);
            let storage_change = rho(n.medium)
                * volumes[&key]
                * cp(n.medium)
                * (temperatures[&key] - initial_temperatures[&key]);
            let adv = advected_by_node.get(&key).copied().unwrap_or(0.0);
            let coupling = coupled_by_node.get(&key).copied().unwrap_or(0.0);
            let boundary = boundary_by_node.get(&key).copied().unwrap_or(0.0);
            crate::NodeBalance {
                node_id: n.id.clone(),
                medium: if n.medium == FlowMedium::Air {
                    "air".into()
                } else {
                    "water".into()
                },
                mass_residual_kg: node_mass_residuals.get(&key).copied().unwrap_or(0.0),
                energy_residual_j: storage_change - adv - coupling - boundary,
                storage_change_j: storage_change,
                net_advection_j: adv,
                boundary_energy_j: boundary,
                coupling_heat_j: coupling,
            }
        })
        .collect::<Vec<_>>();
    let boundary_exchanges = network
        .nodes
        .iter()
        .filter_map(|n| {
            if boundary_flow_key_missing(&assumptions, n)
                && prescribed_temperature(n, request).is_none()
                && !boundary_by_node.contains_key(&qualified(n.medium, &n.id))
            {
                return None;
            }
            let id = n.id.clone();
            Some(crate::BoundaryExchange {
                boundary_id: id.clone(),
                medium: if n.medium == FlowMedium::Air {
                    "air".into()
                } else {
                    "water".into()
                },
                mass_in_kg: boundary_mass_in
                    .get(&qualified(n.medium, &id))
                    .copied()
                    .unwrap_or(0.0)
                    + if prescribed_temperature(n, request).is_some() {
                        transport
                            .mass_in
                            .get(&qualified(n.medium, &id))
                            .copied()
                            .unwrap_or(0.0)
                    } else {
                        0.0
                    },
                mass_out_kg: boundary_mass_out
                    .get(&qualified(n.medium, &id))
                    .copied()
                    .unwrap_or(0.0)
                    + if prescribed_temperature(n, request).is_some() {
                        transport
                            .mass_out
                            .get(&qualified(n.medium, &id))
                            .copied()
                            .unwrap_or(0.0)
                    } else {
                        0.0
                    },
                energy_from_boundary_j: boundary_by_node
                    .get(&qualified(n.medium, &n.id))
                    .copied()
                    .unwrap_or(0.0),
            })
        })
        .collect::<Vec<_>>();
    let sum_for = |map: &BTreeMap<String, f64>, nodes: &[&crate::topology::NetworkNode]| -> f64 {
        nodes
            .iter()
            .map(|node| {
                map.get(&qualified(node.medium, &node.id))
                    .copied()
                    .unwrap_or(0.0)
            })
            .sum()
    };
    let zones = network
        .nodes
        .iter()
        .filter(|node| node.medium == FlowMedium::Air && node.template == "zone-air-space")
        .collect::<Vec<_>>();
    let outdoor = network
        .nodes
        .iter()
        .filter(|node| {
            node.medium == FlowMedium::Air
                && node.boundary_roles.iter().any(|role| role == "outdoor-air")
        })
        .collect::<Vec<_>>();
    let mixers = network
        .nodes
        .iter()
        .filter(|node| {
            node.medium == FlowMedium::Air
                && node.template == "junction"
                && network
                    .edges
                    .iter()
                    .filter(|edge| edge.medium == FlowMedium::Air && edge.to == node.id)
                    .count()
                    > 1
        })
        .collect::<Vec<_>>();
    let total_air_mass = sum_for(&transport.mass_in, &zones);
    let outdoor_mass = sum_for(&boundary_mass_in, &outdoor);
    let return_mass = sum_for(&transport.mass_out, &zones);
    let exhaust_mass = sum_for(&boundary_mass_out, &zones);
    let outdoor_h = sum_for(&transport.boundary_enthalpy_in, &outdoor);
    let return_h = sum_for(&transport.enthalpy_out, &zones);
    let supply_h = sum_for(&transport.enthalpy_in, &zones);
    let exhaust_h = sum_for(&transport.boundary_enthalpy_out, &zones);
    // Zone return may still include a relief fraction which never recirculates.
    // Use actual incoming transport at each first outdoor/return mixing junction,
    // rather than adding the entire zone return to outdoor mass a second time.
    let mut first_mixers = BTreeMap::new();
    for source in &outdoor {
        let nearest = mixers
            .iter()
            .filter_map(|m| distance(&network, FlowMedium::Air, &source.id, &m.id))
            .min();
        if let Some(nearest) = nearest {
            for mixer in &mixers {
                if distance(&network, FlowMedium::Air, &source.id, &mixer.id) == Some(nearest) {
                    first_mixers.insert(&mixer.id, *mixer);
                }
            }
        }
    }
    let first_mixers = first_mixers.into_values().collect::<Vec<_>>();
    let mixed_mass = sum_for(&transport.mass_in, &first_mixers);
    let mixed_air = if mixed_mass > 0.0 {
        sum_for(&transport.enthalpy_in, &first_mixers) / (mixed_mass * CP_AIR)
    } else {
        0.0
    };
    let selected_residual = |nodes: &[&crate::topology::NetworkNode], energy: bool| -> f64 {
        nodes
            .iter()
            .map(|node| {
                node_balances
                    .iter()
                    .find(|balance| balance.node_id == node.id && balance.medium == "air")
                    .map(|balance| {
                        if energy {
                            balance.energy_residual_j
                        } else {
                            balance.mass_residual_kg
                        }
                    })
                    .unwrap_or(0.0)
            })
            .sum()
    };
    let boundary_flows = crate::AirBoundaryFlows {
        outdoor_in_mass_kg: outdoor_mass,
        return_in_mass_kg: return_mass,
        supply_to_zone_mass_kg: total_air_mass,
        exhaust_out_mass_kg: exhaust_mass,
        outdoor_in_enthalpy_j: outdoor_h,
        return_in_enthalpy_j: return_h,
        mixed_in_enthalpy_j: sum_for(&transport.enthalpy_out, &mixers),
        supply_to_zone_enthalpy_j: supply_h,
        return_from_zone_enthalpy_j: return_h,
        exhaust_out_enthalpy_j: exhaust_h,
        mixer_mass_residual_kg: selected_residual(&mixers, false),
        zone_mass_residual_kg: selected_residual(&zones, false),
        mixer_enthalpy_residual_j: selected_residual(&mixers, true),
        zone_net_enthalpy_j: supply_h - return_h - exhaust_h,
    };
    let ahus = project
        .equipment
        .iter()
        .filter(|e| e.template == "air-handling-unit")
        .collect::<Vec<_>>();
    let air_junctions = project
        .equipment
        .iter()
        .filter(|e| e.template == "junction" && e.ports.iter().any(|p| p.medium == "air"))
        .collect::<Vec<_>>();
    let mixer_id = if air_junctions.len() == 1 {
        air_junctions[0].id.clone()
    } else {
        String::new()
    };
    let zone_spaces = project
        .zones
        .iter()
        .filter_map(|z| z.air_space.clone())
        .collect::<Vec<_>>();
    let zone_space_id = if zone_spaces.len() == 1 {
        zone_spaces[0].clone()
    } else {
        String::new()
    };
    let exhaust_boundary_id = project
        .equipment
        .iter()
        .find(|e| e.id == zone_space_id)
        .and_then(|e| e.ports.iter().find(|p| p.air_role() == Some("exhaust-air")))
        .map(|p| p.id.clone())
        .unwrap_or_default();
    let boundary_leaf = |role: &str| -> String {
        let declared = network
            .nodes
            .iter()
            .filter(|node| {
                node.medium == FlowMedium::Air
                    && node.template != "domain-space"
                    && node.boundary_roles.iter().any(|r| r == role)
            })
            .map(|node| node.id.clone())
            .collect::<std::collections::BTreeSet<_>>();
        if !declared.is_empty() {
            return if declared.len() == 1 {
                declared.into_iter().next().unwrap()
            } else {
                String::new()
            };
        }
        (if ahus.len() == 1 { ahus.first() } else { None })
            .and_then(|ahu| {
                ahu.ports
                    .iter()
                    .find(|p| p.air_role() == Some(role))
                    .and_then(|p| mapped_component(project, &ahu.id, &p.id))
            })
            .unwrap_or_default()
    };
    let outdoor_damper_id = boundary_leaf("outdoor-air");
    let return_damper_id = boundary_leaf("return-air");
    let supply_fan_id = boundary_leaf("supply-air");
    let supply_count = network
        .nodes
        .iter()
        .filter(|node| {
            node.medium == FlowMedium::Air
                && node.boundary_roles.iter().any(|role| role == "supply-air")
        })
        .count();
    let water_coil_count = network
        .nodes
        .iter()
        .filter(|node| {
            node.medium == FlowMedium::Water
                && ["water-coil", "cooling-coil", "heating-coil"].contains(&node.template.as_str())
        })
        .count();
    let air_summary_label = network
        .nodes
        .iter()
        .any(|node| node.medium == FlowMedium::Air)
        .then(|| {
            match supply_count {
                0 => "Air node mean",
                1 => "Supply air",
                _ => "Supply air (flow-weighted)",
            }
            .to_string()
        });
    let water_summary_label = network
        .nodes
        .iter()
        .any(|node| node.medium == FlowMedium::Water)
        .then(|| {
            match water_coil_count {
                0 => "Water node mean",
                1 => "Coil water",
                _ => "Coil water (flow-weighted)",
            }
            .to_string()
        });
    let control_summary_label = (!project.function_blocks.is_empty()).then(|| {
        if project.function_blocks.len() == 1 {
            "Cooling command"
        } else {
            "Cooling commands (mean)"
        }
        .to_string()
    });
    let result = SimulationResult {
        thermal_envelope: envelope,
        diagnostics: vec![],
        air_summary_label,
        water_summary_label,
        control_summary_label,
        samples,
        total_cooling_energy_j: total_coil_heat,
        total_air_mass_kg: total_air_mass,
        total_water_mass_circulated_kg: total_mass,
        reservoir_energy_removed_j: total_reservoir,
        water_energy_balance_residual_j: water_residual,
        combined_energy_balance_residual_j: residual,
        mixed_air_c: mixed_air,
        boundary_flows,
        energy_balance_residual_j: air_residual,
        property_metadata: metadata,
        paired_trends: vec![],
        node_balances,
        boundary_exchanges,
        air_path: network
            .nodes
            .iter()
            .filter(|n| n.medium == FlowMedium::Air)
            .map(|n| n.id.clone())
            .collect(),
        water_path: network
            .nodes
            .iter()
            .filter(|n| n.medium == FlowMedium::Water)
            .map(|n| n.id.clone())
            .collect(),
        mixer_id,
        zone_space_id,
        exhaust_boundary_id,
        outdoor_damper_id,
        return_damper_id,
        supply_fan_id,
        actuated_valve_id: if command_map.len() == 1 {
            command_map.keys().next().cloned().unwrap_or_default()
        } else {
            String::new()
        },
    };
    if !result.samples.iter().all(|s| {
        [
            s.time_seconds,
            s.supply_air_c,
            s.cooling_command,
            s.cooling_energy_j,
            s.water_supply_c,
            s.water_coil_c,
            s.water_return_c,
        ]
        .iter()
        .all(|v| v.is_finite())
            && s.property_values
                .values()
                .chain(s.node_temperatures_c.values())
                .chain(s.edge_mass_flows_kg_s.values())
                .chain(s.controller_commands.values())
                .all(|v| v.is_finite())
    }) || [
        result.total_cooling_energy_j,
        result.total_air_mass_kg,
        result.total_water_mass_circulated_kg,
        result.reservoir_energy_removed_j,
        result.water_energy_balance_residual_j,
        result.combined_energy_balance_residual_j,
        result.energy_balance_residual_j,
    ]
    .iter()
    .any(|v| !v.is_finite())
    {
        return Err(vec![error(
            "SimulationNumericRange",
            "Integrated network values exceeded the finite result range",
            vec![],
        )]);
    }
    Ok(result)
}

fn boundary_flow_key_missing(
    assumptions: &FlowAssumptions,
    node: &crate::topology::NetworkNode,
) -> bool {
    !assumptions.boundary_flows_kg_s.contains_key(&node.id)
        && !assumptions
            .boundary_flows_kg_s
            .contains_key(&qualified(node.medium, &node.id))
}
