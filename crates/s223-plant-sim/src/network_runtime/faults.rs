//! Explicit measurement and actual hydraulic faults; commanded values stay intact.
use super::*;

pub(super) struct Faults {
    biases_c: BTreeMap<String, f64>,
    property_sources: BTreeMap<String, String>,
    stuck_valves: BTreeMap<String, f64>,
    valves: Vec<String>,
}
impl Faults {
    pub(super) fn prepare(
        project: &ProjectDocument,
        graph: &Graph,
        network: &Network,
        configured: Option<&crate::PhysicalFaults>,
    ) -> Result<Self, Vec<Diagnostic>> {
        let valves = network
            .nodes
            .iter()
            .filter(|node| node.medium == FlowMedium::Water && node.template == "control-valve")
            .map(|node| node.id.clone())
            .collect::<Vec<_>>();
        let mut result = Self {
            biases_c: BTreeMap::new(),
            property_sources: project
                .sensors
                .iter()
                .flat_map(|s| {
                    [
                        (s.observes.clone(), s.observes.clone()),
                        (s.property.clone(), s.observes.clone()),
                    ]
                })
                .collect(),
            stuck_valves: BTreeMap::new(),
            valves,
        };
        let Some(configured) = configured else {
            return Ok(result);
        };
        for (id, bias) in &configured.temperature_sensor_bias_c {
            let property = project.properties.iter().find(|p| p.id == *id);
            let mut sensors = project
                .sensors
                .iter()
                .filter(|sensor| sensor.property == *id || sensor.observes == *id)
                .collect::<Vec<_>>();
            sensors.sort_by_key(|s| (&s.equipment, &s.observes));
            sensors.dedup_by(|a, b| a.equipment == b.equipment && a.observes == b.observes);
            if !bias.is_finite()
                || sensors.len() != 1
                || sensors[0].reference_location.is_some()
                || !property.is_some_and(|p| {
                    [
                        "http://qudt.org/vocab/quantitykind/Temperature",
                        "http://qudt.org/vocab/quantitykind/ThermodynamicTemperature",
                    ]
                    .contains(&p.quantity_kind.as_str())
                })
            {
                return Err(vec![error("InvalidTemperatureSensorFault", "A calibration offset must be finite and identify one actual absolute Temperature Sensor Property", vec![id.clone()])]);
            }
            // Resolve the actual observation CP before applying a fault; containment
            // alone or an unmodeled quantity cannot masquerade as a measurement.
            crate::topology::resolve_observation_node(project, graph, network, &sensors[0].id, id)?;
            if result
                .biases_c
                .insert(sensors[0].observes.clone(), *bias)
                .is_some()
            {
                return Err(vec![error("DuplicateSensorCalibrationFault", "Observed and reading aliases identify one physical Sensor; specify its calibration once", vec![id.clone(), sensors[0].observes.clone()])]);
            }
        }
        for (id, position) in &configured.stuck_valve_positions {
            if !position.is_finite()
                || !(0.0..=1.0).contains(position)
                || !result.valves.contains(id)
            {
                return Err(vec![error("InvalidStuckValveFault", "A stuck position must identify a connected water control valve and lie between zero and one", vec![id.clone()])]);
            }
            result.stuck_valves.insert(id.clone(), *position);
        }
        Ok(result)
    }

    pub(super) fn assumptions(&self, commands: &BTreeMap<String, f64>) -> Vec<Diagnostic> {
        self.valves.iter().filter(|id|!commands.contains_key(*id) && !self.stuck_valves.contains_key(*id)).map(|id|Diagnostic {
            layer: Some("simulation".into()),
            code:"UnboundValvePositionAssumption".into(), severity:pid_model::Severity::Warning,
            message:format!("Valve {id} has no executed command: the passive hydraulic model holds it fully open at position1. Bind an actuating output or specify an actual position fault to change this assumption."),targets:vec![id.clone()]
        }).collect()
    }
    pub(super) fn observed_c(&self, property: &str, truth_c: f64) -> f64 {
        let source = self
            .property_sources
            .get(property)
            .map(String::as_str)
            .unwrap_or(property);
        truth_c + self.biases_c.get(source).copied().unwrap_or(0.)
    }

    pub(super) fn actual_positions(
        &self,
        commands: &BTreeMap<String, f64>,
    ) -> BTreeMap<String, f64> {
        self.valves
            .iter()
            .map(|id| {
                (
                    id.clone(),
                    self.stuck_valves
                        .get(id)
                        .or_else(|| commands.get(id))
                        .copied()
                        .unwrap_or(1.),
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
