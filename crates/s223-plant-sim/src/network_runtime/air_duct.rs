//! Restricted parallel-branch pressure network. All edge flow remains solved by continuity.
use super::air_duct_paths::path;
use super::*;
use s223_model::ControlValue;
use std::collections::BTreeSet;
#[path = "air_duct_mixing.rs"]
mod outdoor_mixing;
pub(super) struct Branch {
    damper: String,
    zone: String,
    resistance: f64,
    command: Option<String>,
    static_position: Option<f64>,
    supply: Vec<String>,
    returning: Vec<String>,
}
pub(super) struct Model {
    fan: String,
    head: f64,
    curve: f64,
    leak: f64,
    intake: String,
    outdoor: Vec<String>,
    branches: Vec<Branch>,
    pressure: f64,
    speed: f64,
    speed_time_constant: Option<f64>,
    observations: Vec<(String, String, String)>,
    flows: BTreeMap<String, f64>,
    stuck: BTreeMap<String, f64>,
    mixing: Option<outdoor_mixing::Mixing>,
}
pub(super) fn invalid(message: &str, ids: Vec<String>) -> Vec<Diagnostic> {
    vec![error("UnsupportedAirDuctModel", message, ids)]
}
// Enumerate at most two simple directed paths; multiple routes are unsupported, not guessed.
impl Model {
    pub(super) fn prepare(
        project: &ProjectDocument,
        graph: &Graph,
        network: &Network,
        params: &NetworkParameters,
    ) -> Result<Option<Self>, Vec<Diagnostic>> {
        let Some(c) = &params.air_duct_model else {
            return Ok(None);
        };
        if !c.shutoff_pressure_pa.is_finite()
            || c.shutoff_pressure_pa <= 0.
            || !c.fan_curve_coefficient.is_finite()
            || c.fan_curve_coefficient < 0.
            || !c.leakage_fraction.is_finite()
            || !(0.0..=1.).contains(&c.leakage_fraction)
            || c.leakage_fraction == 0.
            || c.branches.is_empty()
        {
            return Err(invalid("Supply fan head/resistances must be positive, curve coefficient nonnegative, leakage in (0,1], with explicit branches",vec![c.fan_id.clone()]));
        }
        if params.mixing_damper.is_some()
            || !params.boundary_flows_kg_s.is_empty()
            || !params.node_throughflows_kg_s.is_empty()
            || !params.split_weights.is_empty()
        {
            return Err(invalid("The parallel duct model owns its air boundaries and splits; remove legacy mixingDamper and explicit airflow anchors",vec![]));
        }
        if project
            .equipment
            .iter()
            .filter(|e| e.template == "air-handling-unit")
            .count()
            != 1
            || network
                .nodes
                .iter()
                .filter(|n| n.medium == FlowMedium::Air && n.template == "fan")
                .count()
                != 1
            || !network
                .nodes
                .iter()
                .any(|n| n.id == c.fan_id && n.template == "fan" && n.medium == FlowMedium::Air)
        {
            return Err(invalid(
                "Parallel ducts support exactly one actual AHU and one supply Fan",
                vec![c.fan_id.clone()],
            ));
        }
        let ahu = project
            .equipment
            .iter()
            .find(|e| e.template == "air-handling-unit")
            .unwrap();
        let mut ancestor = c.fan_id.as_str();
        let mut seen = BTreeSet::new();
        while ancestor != ahu.id {
            if !seen.insert(ancestor) {
                return Err(invalid(
                    "Fan containment must resolve to the actual AHU",
                    vec![c.fan_id.clone()],
                ));
            }
            ancestor = project
                .equipment
                .iter()
                .find(|e| e.id == ancestor)
                .and_then(|e| e.contained_in.as_deref())
                .ok_or_else(|| {
                    invalid(
                        "Fan must be physically contained by the actual AHU",
                        vec![c.fan_id.clone()],
                    )
                })?;
        }
        if c.fan_speed_time_constant_seconds
            .is_some_and(|v| !v.is_finite() || v <= 0.)
        {
            return Err(invalid(
                "Fan speed time constant must be finite positive seconds",
                vec![c.fan_id.clone()],
            ));
        }
        let zones = network
            .nodes
            .iter()
            .filter(|n| n.template == "zone-air-space" && n.medium == FlowMedium::Air)
            .map(|n| n.id.clone())
            .collect::<BTreeSet<_>>();
        if zones != c.branches.iter().map(|b| b.zone_id.clone()).collect()
            || c.branches.len() != zones.len()
        {
            return Err(invalid(
                "Each connected DomainSpace requires exactly one parallel terminal branch",
                zones.into_iter().collect(),
            ));
        }
        let intakes = network
            .nodes
            .iter()
            .filter(|n| {
                n.medium == FlowMedium::Air && n.boundary_roles.iter().any(|r| r == "outdoor-air")
            })
            .collect::<Vec<_>>();
        if intakes.len() != 1 {
            return Err(invalid(
                "Parallel duct model requires exactly one outdoor intake",
                vec![],
            ));
        }
        let outdoor = path(network, &intakes[0].id, &c.fan_id, &zones)?;
        let mut covered = outdoor.iter().cloned().collect::<BTreeSet<_>>();
        let mut branches = vec![];
        let mut dampers = BTreeSet::new();
        for b in &c.branches {
            if !b.resistance_pa_per_kg_s2.is_finite()
                || b.resistance_pa_per_kg_s2 <= 0.
                || !dampers.insert(b.damper_id.clone())
                || !network.nodes.iter().any(|n| {
                    n.id == b.damper_id && n.template == "damper" && n.medium == FlowMedium::Air
                })
            {
                return Err(invalid(
                    "Every branch needs a unique actual Damper and positive finite resistance",
                    vec![b.damper_id.clone()],
                ));
            }
            let mut blocked = zones.clone();
            blocked.remove(&b.zone_id);
            let supply = path(network, &c.fan_id, &b.zone_id, &blocked)?;
            if !supply
                .iter()
                .filter_map(|id| network.edges.iter().find(|e| e.id == *id))
                .any(|e| e.from == b.damper_id || e.to == b.damper_id)
            {
                return Err(invalid(
                    "Configured branch Damper must lie on the actual fan-to-zone path",
                    vec![b.damper_id.clone(), b.zone_id.clone()],
                ));
            }
            let returning = path(network, &b.zone_id, &c.fan_id, &blocked)?;
            // No supply link may be shared with any return route: reject cross-connected loops.
            if supply.iter().any(|e| returning.contains(e)) {
                return Err(invalid(
                    "Supply and return paths must be separate",
                    vec![b.zone_id.clone()],
                ));
            }
            covered.extend(supply.iter().chain(&returning).cloned());
            let commands = project
                .properties
                .iter()
                .filter(|p| {
                    let owner = pid_model::resource_iri(project, &p.owner);
                    let target = pid_model::resource_iri(project, &b.damper_id);
                    p.behavior.as_deref() == Some("actuatable")
                        && (p.owner == b.damper_id
                            || matches!(
                                graph.query(&format!(
                                    "ASK {{ <{owner}> <{}actuates> <{target}> }}",
                                    s223_rdf::S223_NS
                                )),
                                Ok(s223_rdf::QueryResults::Boolean(true))
                            ))
                })
                .collect::<Vec<_>>();
            if commands.len() != 1 {
                return Err(invalid(
                    "Each terminal Damper requires exactly one scalar opening command Property",
                    vec![b.damper_id.clone()],
                ));
            }
            let command = commands[0];
            if command.quantity_kind != "http://qudt.org/vocab/quantitykind/DimensionlessRatio"
                || command.unit != "http://qudt.org/vocab/unit/UNITLESS"
            {
                return Err(invalid(
                    "Damper opening command must be DimensionlessRatio in UNITLESS",
                    vec![command.id.clone()],
                ));
            }
            branches.push(Branch {
                damper: b.damper_id.clone(),
                zone: b.zone_id.clone(),
                resistance: b.resistance_pa_per_kg_s2,
                command: Some(command.id.clone()),
                static_position: command.value.as_ref().and_then(|v| v.parse().ok()),
                supply,
                returning,
            });
        }
        for branch in &branches {
            for edge in branch
                .supply
                .iter()
                .filter_map(|id| network.edges.iter().find(|e| e.id == *id))
            {
                if [&edge.from, &edge.to]
                    .iter()
                    .any(|id| dampers.contains(*id) && **id != branch.damper)
                {
                    return Err(invalid(
                        "Terminal dampers must occupy separate parallel branches",
                        vec![branch.damper.clone()],
                    ));
                }
            }
            if branches
                .iter()
                .any(|other| branch.supply.iter().any(|e| other.returning.contains(e)))
            {
                return Err(invalid(
                    "Supply and return paths must not cross",
                    vec![branch.zone.clone()],
                ));
            }
        }
        if network
            .edges
            .iter()
            .filter(|e| e.medium == FlowMedium::Air)
            .any(|e| !covered.contains(&e.id))
        {
            return Err(invalid("Additional bypass, exhaust or disconnected air edges require a different pressure topology",vec![]));
        }
        let stuck = params
            .faults
            .as_ref()
            .map(|f| f.stuck_damper_positions.clone())
            .unwrap_or_default();
        if stuck
            .iter()
            .any(|(id, v)| !dampers.contains(id) || !v.is_finite() || !(0.0..=1.).contains(v))
        {
            return Err(invalid("Stuck duct dampers must identify configured terminal branches with positions in [0,1]",vec![]));
        }
        let mut observations = vec![];
        for sensor in &project.sensors {
            let Some(p) = project
                .properties
                .iter()
                .find(|p| p.id == sensor.observes || p.id == sensor.property)
            else {
                continue;
            };
            if p.quantity_kind != "http://qudt.org/vocab/quantitykind/VolumeFlowRate" {
                continue;
            }
            let (medium, node) = crate::topology::resolve_observation_node(
                project, graph, network, &sensor.id, &p.id,
            )?;
            if medium != FlowMedium::Air {
                return Err(invalid(
                    "Duct flow observations require actual air CPs or DomainSpaces",
                    vec![p.id.clone()],
                ));
            }
            observations.push((p.id.clone(), p.unit.clone(), node));
        }
        let mixing = outdoor_mixing::Mixing::prepare(project, network)?;
        Ok(Some(Self {
            mixing,
            fan: c.fan_id.clone(),
            head: c.shutoff_pressure_pa,
            curve: c.fan_curve_coefficient,
            leak: c.leakage_fraction,
            intake: intakes[0].id.clone(),
            outdoor,
            branches,
            pressure: 0.,
            speed: 0.,
            speed_time_constant: c.fan_speed_time_constant_seconds,
            observations,
            flows: BTreeMap::new(),
            stuck,
        }))
    }
    pub(super) fn speed(&self) -> f64 {
        self.speed
    }
    pub(super) fn pressure(&self) -> f64 {
        self.pressure
    }
    pub(super) fn observations(&self) -> Result<BTreeMap<String, ControlValue>, Vec<Diagnostic>> {
        self.observations
            .iter()
            .map(|(id, unit, node)| {
                let q = self.flows.get(node).copied().unwrap_or(0.) / RHO_AIR;
                let converted = s223_model::qudt::convert_unit(
                    q,
                    "http://qudt.org/vocab/unit/M3-PER-SEC",
                    unit,
                )
                .map_err(|m| invalid(&m, vec![id.clone()]))?;
                Ok((id.clone(), ControlValue::Real(converted)))
            })
            .collect()
    }
    pub(super) fn apply(
        &mut self,
        network: &Network,
        values: &BTreeMap<String, ControlValue>,
        actual: &BTreeMap<String, f64>,
        speed: f64,
        seconds: f64,
        fraction: f64,
        assumptions: &mut FlowAssumptions,
    ) -> Result<BTreeMap<String, f64>, Vec<Diagnostic>> {
        let (fraction, mut openings) = match &self.mixing {
            Some(mixing) => mixing.apply(values, actual)?,
            None => (fraction, BTreeMap::new()),
        };
        let mut conductance = vec![];
        for b in &self.branches {
            let commanded = b
                .command
                .as_ref()
                .and_then(|id| values.get(id))
                .and_then(|v| {
                    if let ControlValue::Real(v) = v {
                        Some(*v)
                    } else {
                        None
                    }
                })
                .or(b.static_position)
                .ok_or_else(|| {
                    invalid(
                        "Executed terminal opening command is missing",
                        vec![b.damper.clone()],
                    )
                })?;
            let opening = self
                .stuck
                .get(&b.damper)
                .or_else(|| actual.get(&b.damper))
                .copied()
                .unwrap_or(commanded);
            if !opening.is_finite() || !(0.0..=1.).contains(&opening) {
                return Err(invalid(
                    "Terminal opening must be a finite fraction in [0,1]",
                    vec![b.damper.clone()],
                ));
            }
            openings.insert(b.damper.clone(), opening);
            conductance.push(opening.max(self.leak) / b.resistance.sqrt());
        }
        let sum = conductance.iter().sum::<f64>();
        self.speed = if let Some(tau) = self.speed_time_constant {
            self.speed + (speed - self.speed) * (-(-seconds / tau).exp_m1())
        } else {
            speed
        };
        self.pressure = self.head * self.speed * self.speed / (1. + self.curve * sum * sum);
        let rates = conductance
            .iter()
            .map(|g| g * self.pressure.sqrt())
            .collect::<Vec<_>>();
        let total = rates.iter().sum::<f64>();
        if !self.pressure.is_finite() || !total.is_finite() || !sum.is_finite() {
            return Err(invalid(
                "Duct parameters exceed finite numerical range",
                vec![self.fan.clone()],
            ));
        }
        let mut edges = BTreeMap::<String, f64>::new();
        for (b, q) in self.branches.iter().zip(rates) {
            for id in &b.supply {
                *edges.entry(id.clone()).or_default() += q;
            }
            for id in &b.returning {
                *edges.entry(id.clone()).or_default() += q * (1. - fraction);
            }
            assumptions
                .boundary_flows_kg_s
                .insert(b.zone.clone(), -q * fraction);
        }
        for id in &self.outdoor {
            *edges.entry(id.clone()).or_default() += total * fraction;
        }
        assumptions
            .boundary_flows_kg_s
            .insert(self.intake.clone(), total * fraction);
        // Every split receives actual flow ratios; pass these through the conservative solver.
        self.flows.clear();
        for node in network.nodes.iter().filter(|n| n.medium == FlowMedium::Air) {
            let outgoing = network
                .edges
                .iter()
                .filter(|e| e.medium == FlowMedium::Air && e.from == node.id)
                .collect::<Vec<_>>();
            let q = outgoing
                .iter()
                .map(|e| edges.get(&e.id).copied().unwrap_or(0.))
                .sum();
            let incoming = network
                .edges
                .iter()
                .filter(|e| e.medium == FlowMedium::Air && e.to == node.id)
                .map(|e| edges.get(&e.id).copied().unwrap_or(0.))
                .sum::<f64>();
            self.flows.insert(node.id.clone(), f64::max(q, incoming));
            if outgoing.len() > 1 {
                for e in outgoing {
                    assumptions
                        .split_weights
                        .insert(e.id.clone(), edges.get(&e.id).copied().unwrap_or(0.));
                }
            }
        }
        assumptions
            .node_throughflows_kg_s
            .insert(self.fan.clone(), total);
        Ok(openings)
    }
}

#[cfg(test)]
#[path = "air_duct_tests.rs"]
mod tests;
