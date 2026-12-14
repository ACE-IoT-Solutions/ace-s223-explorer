//! Explicit rated-flow mixing assumption, not an inferred pressure/damper curve.
use super::*;
pub(super) struct Model {
    damper: String,
    property: String,
    outdoor: String,
    fan: String,
    zone: String,
    minimum: f64,
    rated_flow: f64,
    stuck: Option<f64>,
    static_command: Option<f64>,
    relief: Option<String>,
    relief_splits: Vec<(String, bool)>,
    companions: Vec<(String, String, bool)>,
}
impl Model {
    pub(super) fn prepare(
        project: &ProjectDocument,
        graph: &Graph,
        network: &Network,
        request: &SimulationRequest,
        params: &NetworkParameters,
    ) -> Result<Option<Self>, Vec<Diagnostic>> {
        let stuck = params
            .faults
            .as_ref()
            .map(|faults| &faults.stuck_damper_positions);
        let Some(config) = &params.mixing_damper else {
            if params.air_duct_model.is_some() {
                return Ok(None);
            }
            let active = project
                .function_blocks
                .iter()
                .flat_map(|f| {
                    f.bindings.iter().filter(move |b| {
                        s223_model::resolved_control_port(
                            &f.class_iri,
                            f.parameters.as_ref(),
                            &b.port,
                        )
                        .is_ok_and(|p| p.direction == s223_model::ControlDirection::Output)
                    })
                })
                .filter_map(|b| project.properties.iter().find(|p| p.id == b.property))
                .filter(|p| {
                    project
                        .equipment
                        .iter()
                        .any(|e| e.id == p.owner && e.template == "damper")
                })
                .map(|p| p.id.clone())
                .collect::<Vec<_>>();
            if !active.is_empty() {
                return Err(vec![error("MissingDamperFlowModel","Executed damper commands need the declared network.mixingDamper flow model; commands were not applied to a fixed-fraction plant",active)]);
            }
            if stuck.is_some_and(|positions| !positions.is_empty()) {
                return Err(vec![error(
                    "MissingDamperFlowModel",
                    "Stuck dampers require an explicitly enabled mixing-damper flow model",
                    vec![],
                )]);
            }
            return Ok(None);
        };
        let invalid = |message| {
            vec![error(
                "InvalidMixingDamperModel",
                message,
                vec![config.damper_id.clone(), config.command_property.clone()],
            )]
        };
        if !params.boundary_flows_kg_s.is_empty() || !params.node_throughflows_kg_s.is_empty() {
            return Err(invalid("The rated-flow mixing model conflicts with explicit boundary/throughflow assumptions"));
        }
        if !config.minimum_outdoor_fraction.is_finite()
            || !(0.0..=1.0).contains(&config.minimum_outdoor_fraction)
        {
            return Err(invalid(
                "Minimum outdoor fraction must lie between zero and one",
            ));
        }
        let outdoors = network
            .nodes
            .iter()
            .filter(|node| {
                node.medium == FlowMedium::Air
                    && node.boundary_roles.iter().any(|role| role == "outdoor-air")
            })
            .collect::<Vec<_>>();
        let fans = network
            .nodes
            .iter()
            .filter(|node| node.medium == FlowMedium::Air && node.template == "fan")
            .collect::<Vec<_>>();
        let zones = network
            .nodes
            .iter()
            .filter(|node| node.medium == FlowMedium::Air && node.template == "zone-air-space")
            .collect::<Vec<_>>();
        if outdoors.len() != 1
            || fans.len() != 1
            || zones.len() != 1
            || outdoors[0].id != config.damper_id
            || outdoors[0].template != "damper"
            || !reachable_air(network, &outdoors[0].id, &fans[0].id)
            || !reachable_air(network, &fans[0].id, &zones[0].id)
        {
            return Err(invalid("The mixing model needs one actual outdoor damper, supply fan and served zone on the same air path"));
        }
        let property = project
            .properties
            .iter()
            .find(|p| p.id == config.command_property);
        let owner = pid_model::resource_iri(project, &config.damper_id);
        let property_iri = pid_model::resource_iri(project, &config.command_property);
        if !property.is_some_and(|p| {
            p.owner == config.damper_id
                && p.unit == "http://qudt.org/vocab/unit/UNITLESS"
                && p.quantity_kind == "http://qudt.org/vocab/quantitykind/DimensionlessRatio"
        }) || !matches!(
            graph.query(&format!(
                "ASK {{ <{owner}> <{}actuatedByProperty> <{property_iri}> }}",
                s223_rdf::S223_NS
            )),
            Ok(s223_rdf::QueryResults::Boolean(true))
        ) {
            return Err(invalid("The damper command must be its actual graph-owned dimensionless actuation Property"));
        }
        let positions = stuck.cloned().unwrap_or_default();
        if positions.iter().any(|(id, position)| {
            id != &config.damper_id || !position.is_finite() || !(0.0..=1.0).contains(position)
        }) {
            return Err(invalid(
                "Stuck position must identify the configured damper and lie between zero and one",
            ));
        }
        let reliefs = network
            .nodes
            .iter()
            .filter(|n| {
                n.medium == FlowMedium::Air && n.boundary_roles.iter().any(|r| r == "relief-air")
            })
            .map(|n| n.id.clone())
            .collect::<Vec<_>>();
        if reliefs.len() > 1 {
            return Err(invalid(
                "One mixing model supports at most one declared relief boundary",
            ));
        }
        let relief = reliefs.first().cloned();
        let mut relief_splits = Vec::new();
        if let Some(relief) = &relief {
            let incoming = network
                .edges
                .iter()
                .find(|e| e.medium == FlowMedium::Air && e.to == *relief)
                .ok_or_else(|| invalid("Relief boundary requires an actual incoming path"))?;
            for edge in network
                .edges
                .iter()
                .filter(|e| e.medium == FlowMedium::Air && e.from == incoming.from)
            {
                relief_splits.push((edge.id.clone(), edge.to == *relief));
            }
        }
        let mut companions = Vec::new();
        for f in &project.function_blocks {
            for b in f.bindings.iter().filter(|b| {
                s223_model::resolved_control_port(&f.class_iri, f.parameters.as_ref(), &b.port)
                    .is_ok_and(|p| p.direction == s223_model::ControlDirection::Output)
            }) {
                let Some(p) = project.properties.iter().find(|p| p.id == b.property) else {
                    continue;
                };
                let Some(node) = network.nodes.iter().find(|n| {
                    n.id == p.owner
                        && n.template == "damper"
                        && n.medium == FlowMedium::Air
                        && n.id != config.damper_id
                }) else {
                    continue;
                };
                let is_relief = relief.as_deref() == Some(&node.id);
                let return_path = distance(network, FlowMedium::Air, &zones[0].id, &node.id)
                    .zip(distance(
                        network,
                        FlowMedium::Air,
                        &zones[0].id,
                        &fans[0].id,
                    ))
                    .is_some_and(|(a, b)| a < b)
                    && reachable_air(network, &node.id, &fans[0].id);
                if !is_relief && !return_path {
                    return Err(invalid("Only the outdoor damper, complementary return damper and following relief damper belong to this mixing model"));
                }
                companions.push((node.id.clone(), p.id.clone(), is_relief));
            }
        }
        Ok(Some(Self {
            relief,
            relief_splits,
            companions,
            damper: config.damper_id.clone(),
            property: config.command_property.clone(),
            outdoor: outdoors[0].id.clone(),
            fan: fans[0].id.clone(),
            zone: zones[0].id.clone(),
            minimum: config.minimum_outdoor_fraction,
            rated_flow: request.air_mass_flow_kg_s,
            stuck: positions.get(&config.damper_id).copied(),
            static_command: property
                .and_then(|p| p.value.as_ref())
                .and_then(|value| value.parse().ok()),
        }))
    }
    pub(super) fn apply(
        &self,
        values: &BTreeMap<String, s223_model::ControlValue>,
        assumptions: &mut FlowAssumptions,
        fan_speed: Option<f64>,
    ) -> Result<BTreeMap<String, f64>, Vec<Diagnostic>> {
        let commanded = match values.get(&self.property) {
            Some(s223_model::ControlValue::Real(value)) => Some(*value),
            None => self.static_command,
            _ => None,
        }
        .filter(|value| value.is_finite() && (0.0..=1.0).contains(value))
        .ok_or_else(|| {
            vec![error(
                "MissingDamperCommand",
                "The physical mixing model needs an actual finite command between zero and one",
                vec![self.property.clone()],
            )]
        })?;
        let mut positions = BTreeMap::new();
        for (id, property, is_relief) in &self.companions {
            let expected = if *is_relief {
                commanded
            } else {
                1. - commanded
            };
            let actual = match values.get(property) {
                Some(s223_model::ControlValue::Real(v))
                    if v.is_finite() && (0.0..=1.0).contains(v) =>
                {
                    *v
                }
                _ => {
                    return Err(vec![error(
                        "MissingDamperCommand",
                        "Each declared companion damper needs an executed scalar0–1 command",
                        vec![property.clone()],
                    )])
                }
            };
            if (actual - expected).abs() > 1e-6 {
                return Err(vec![error("InconsistentCompanionDamperCommand","The rated mixing model requires complementary return and following relief commands; independent damper pressure curves are not modeled",vec![id.clone(),property.clone()])]);
            }
            positions.insert(id.clone(), actual);
        }
        if !self.companions.is_empty()
            && self
                .stuck
                .is_some_and(|position| (position - commanded).abs() > 1e-6)
        {
            return Err(vec![error("UnsupportedCompanionDamperFault","A stuck outdoor damper with separately commanded return/relief dampers needs a pressure-balance model; the simplified flow adapter cannot assume they compensate",vec![self.damper.clone()])]);
        }
        let rated_flow = self.rated_flow * fan_speed.unwrap_or(1.);
        let position = self.stuck.unwrap_or(commanded);
        let fraction = self.minimum + (1. - self.minimum) * position;
        // Explicit model ownership was checked before replacing automatic adapters.
        assumptions.boundary_flows_kg_s.clear();
        assumptions.boundary_flows_kg_s.insert(
            qualified(FlowMedium::Air, &self.outdoor),
            rated_flow * fraction,
        );
        assumptions.boundary_flows_kg_s.insert(
            qualified(FlowMedium::Air, self.relief.as_ref().unwrap_or(&self.zone)),
            -rated_flow * fraction,
        );
        if self.relief.is_some() {
            assumptions
                .boundary_flows_kg_s
                .insert(qualified(FlowMedium::Air, &self.zone), 0.);
        }
        for (edge, is_relief) in &self.relief_splits {
            assumptions.split_weights.insert(
                edge.clone(),
                if *is_relief { fraction } else { 1. - fraction },
            );
        }
        assumptions.node_throughflows_kg_s.clear();
        assumptions
            .node_throughflows_kg_s
            .insert(qualified(FlowMedium::Air, &self.fan), rated_flow);
        positions.insert(self.damper.clone(), position);
        Ok(positions)
    }
}

#[cfg(test)]
mod tests;
