//! Explicit quasi-steady fan affinity model; not an inferred duct-pressure curve.
use super::*;
use s223_model::ControlValue;
struct Fan {
    id: String,
    rated_pa: f64,
    command: String,
    enables: Vec<String>,
    pressures: Vec<(String, String)>,
    speed: f64,
    actual_pressure: Option<f64>,
}
pub(super) struct Model {
    fans: Vec<Fan>,
    air_nodes: std::collections::BTreeSet<String>,
}
impl Model {
    pub(super) fn prepare(
        project: &ProjectDocument,
        network: &Network,
        params: &NetworkParameters,
        controller: Option<&control::ControlSession>,
    ) -> Result<Self, Vec<Diagnostic>> {
        let mut fans = vec![];
        for (id, (command, _)) in controller.into_iter().flat_map(|c| &c.actuators) {
            if !network
                .nodes
                .iter()
                .any(|n| n.id == *id && n.template == "fan" && n.medium == FlowMedium::Air)
            {
                continue;
            }
            let rated_pa=params.fan_rated_pressures_pa.get(id).copied().or_else(||params.air_duct_model.as_ref().filter(|m|m.fan_id==*id).map(|m|m.shutoff_pressure_pa)).filter(|p|p.is_finite() && *p>0.).ok_or_else(||vec![error("MissingFanPressureModel","An actuated fan requires its explicit positive rated pressure in network.fanRatedPressuresPa",vec![id.clone()])])?;
            let enables = project
                .properties
                .iter()
                .filter(|p| {
                    p.owner == *id
                        && p.enumeration_kind
                            .as_deref()
                            .is_some_and(s223_model::is_boolean_enumeration_kind)
                        && project.function_blocks.iter().any(|f| {
                            f.bindings.iter().any(|b| {
                                b.property == p.id
                                    && s223_model::resolved_control_port(
                                        &f.class_iri,
                                        f.parameters.as_ref(),
                                        &b.port,
                                    )
                                    .is_ok_and(|port| {
                                        port.direction == s223_model::ControlDirection::Output
                                    })
                            })
                        })
                })
                .map(|p| p.id.clone())
                .collect();
            let mut pressures = vec![];
            for sensor in &project.sensors {
                let Some(property) = project.properties.iter().find(|p| {
                    p.id == sensor.observes
                        && p.quantity_kind == "http://qudt.org/vocab/quantitykind/Pressure"
                }) else {
                    continue;
                };
                let Some(location) = sensor.observation_location.as_ref() else {
                    continue;
                };
                let Some((owner, port)) = location.split_once(':') else {
                    continue;
                };
                let leaf = mapped_component(project, owner, port);
                if leaf.as_deref() != Some(id) {
                    continue;
                }
                let reference = sensor.reference_location.as_deref().and_then(|ref_id| {
                    network
                        .nodes
                        .iter()
                        .find(|n| n.id == ref_id && n.template == "zone-air-space")
                });
                if reference.is_none() {
                    return Err(vec![error("UnsupportedFanPressureReference","Fan pressure requires a differential Sensor referenced to the served air DomainSpace",vec![sensor.id.clone()])]);
                }
                pressures.push((property.id.clone(), property.unit.clone()));
            }
            if pressures.is_empty() {
                return Err(vec![error("MissingFanPressureObservation","The fan model needs an actual downstream differential-pressure Sensor and served-space reference",vec![id.clone()])]);
            }
            fans.push(Fan {
                id: id.clone(),
                rated_pa,
                command: command.clone(),
                enables,
                pressures,
                speed: 0.,
                actual_pressure: None,
            });
        }
        for property in project.properties.iter().filter(|p| {
            p.behavior.as_deref() == Some("actuatable")
                && p.enumeration_kind
                    .as_deref()
                    .is_some_and(s223_model::is_boolean_enumeration_kind)
                && network
                    .nodes
                    .iter()
                    .any(|n| n.id == p.owner && n.template == "fan")
        }) {
            let produced = project.function_blocks.iter().any(|f| {
                f.bindings.iter().any(|b| {
                    b.property == property.id
                        && s223_model::resolved_control_port(
                            &f.class_iri,
                            f.parameters.as_ref(),
                            &b.port,
                        )
                        .is_ok_and(|p| p.direction == s223_model::ControlDirection::Output)
                })
            });
            if produced && !fans.iter().any(|fan| fan.id == property.owner) {
                fans.push(Fan {
                    id: property.owner.clone(),
                    rated_pa: 0.,
                    command: String::new(),
                    enables: vec![property.id.clone()],
                    pressures: vec![],
                    speed: 0.,
                    actual_pressure: None,
                });
            }
        }
        for id in params.fan_rated_pressures_pa.keys() {
            if !fans.iter().any(|f| f.id == *id) {
                return Err(vec![error(
                    "UnknownFanModelTarget",
                    "Rated fan pressure must identify a connected actuated Fan",
                    vec![id.clone()],
                )]);
            }
        }
        if !fans.is_empty()
            && network
                .nodes
                .iter()
                .filter(|n| n.template == "fan" && n.medium == FlowMedium::Air)
                .count()
                != 1
        {
            return Err(vec![error(
                "UnsupportedMultipleFanPressureModels",
                "The affinity adapter requires exactly one supply fan air circuit",
                vec![],
            )]);
        }
        if !fans.is_empty()
            && (!params.node_throughflows_kg_s.is_empty() || !params.boundary_flows_kg_s.is_empty())
        {
            return Err(vec![error("ConflictingFanFlowModel","The fan affinity model owns its air flow anchors; remove explicit boundary/throughflow overrides",vec![])]);
        }
        if fans.len() > 1 {
            return Err(vec![error("UnsupportedMultipleFanPressureModels","The rated-flow affinity adapter supports one supply fan; multiple fan circuits need explicit separate models",fans.iter().map(|f|f.id.clone()).collect())]);
        }
        Ok(Self {
            fans,
            air_nodes: network
                .nodes
                .iter()
                .filter(|n| n.medium == FlowMedium::Air)
                .flat_map(|n| [n.id.clone(), qualified(FlowMedium::Air, &n.id)])
                .collect(),
        })
    }
    pub(super) fn set_speed(&mut self, speed: f64) {
        for fan in &mut self.fans {
            fan.speed = speed;
        }
    }
    pub(super) fn set_pressure(&mut self, pressure: f64) {
        for fan in &mut self.fans {
            fan.actual_pressure = Some(pressure);
        }
    }
    pub(super) fn running(&self) -> BTreeMap<String, bool> {
        self.fans
            .iter()
            .map(|fan| (fan.id.clone(), fan.speed > 1e-9))
            .collect()
    }
    pub(super) fn observations(&self) -> Result<BTreeMap<String, ControlValue>, Vec<Diagnostic>> {
        let mut result = BTreeMap::new();
        for fan in &self.fans {
            for (id, unit) in &fan.pressures {
                let value = s223_model::qudt::convert_unit(
                    fan.actual_pressure
                        .unwrap_or(fan.rated_pa * fan.speed * fan.speed),
                    "http://qudt.org/vocab/unit/PA",
                    unit,
                )
                .map_err(|message| {
                    vec![error(
                        "FanPressureUnitConversion",
                        message,
                        vec![id.clone()],
                    )]
                })?;
                result.insert(id.clone(), ControlValue::Real(value));
            }
        }
        Ok(result)
    }
    pub(super) fn apply(
        &mut self,
        values: &BTreeMap<String, ControlValue>,
        assumptions: &mut FlowAssumptions,
        multiplier: f64,
    ) -> Result<Option<f64>, Vec<Diagnostic>> {
        let Some(fan) = self.fans.first_mut() else {
            return Ok(None);
        };
        let commanded = if fan.command.is_empty() {
            1.
        } else {
            match values.get(&fan.command) {
                Some(ControlValue::Real(v)) if v.is_finite() && (0.0..=1.0).contains(v) => *v,
                _ => {
                    return Err(vec![error(
                        "MissingFanCommand",
                        "Fan speed requires a finite scalar command in0–1",
                        vec![fan.command.clone()],
                    )])
                }
            }
        };
        let mut enabled = true;
        for id in &fan.enables {
            match values.get(id) {
                Some(ControlValue::Boolean(value)) => enabled &= *value,
                None => {}
                _ => {
                    return Err(vec![error(
                        "InvalidFanEnable",
                        "Fan enable must be a Boolean command",
                        vec![id.clone()],
                    )])
                }
            }
        }
        fan.speed = if enabled { commanded * multiplier } else { 0. };
        for (id, rate) in &mut assumptions.node_throughflows_kg_s {
            if id == &fan.id || id == &qualified(FlowMedium::Air, &fan.id) {
                *rate *= fan.speed;
            }
        }
        for (id, rate) in &mut assumptions.boundary_flows_kg_s {
            if self.air_nodes.contains(id) {
                *rate *= fan.speed;
            }
        }
        Ok(Some(fan.speed))
    }
}
