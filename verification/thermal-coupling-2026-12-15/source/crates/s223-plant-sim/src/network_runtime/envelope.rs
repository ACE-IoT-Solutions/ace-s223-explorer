//! One shared room-air capacity; explicit HVAC transport and implicit envelope exchange.
use super::*;
use crate::{thermal::ThermalSession, CoupledThermalResult, ThermalCoupling};

pub(super) struct Envelope {
    config: ThermalCoupling,
    session: ThermalSession,
    bindings: Vec<(usize, String, String, f64)>,
    hvac: BTreeMap<String, f64>,
    heat_to_air: BTreeMap<String, f64>,
}
fn fail(message: impl Into<String>) -> Vec<Diagnostic> {
    vec![error("InvalidThermalCoupling", message, vec![])]
}
impl Envelope {
    pub(super) fn prepare(
        project: &ProjectDocument,
        graph: &Graph,
        request: &SimulationRequest,
        params: &NetworkParameters,
        volumes: &BTreeMap<String, f64>,
        temperatures: &BTreeMap<String, f64>,
    ) -> Result<Option<Self>, Vec<Diagnostic>> {
        let Some(config) = &params.thermal_envelope else {
            return Ok(None);
        };
        if config.network.duration_seconds != request.duration_seconds
            || config.network.output_interval_seconds != request.timestep_seconds
            || config.air_node_bindings.is_empty()
        {
            return Err(fail("Envelope duration and output interval must match the HVAC run, with at least one explicit room-air binding"));
        }
        crate::thermal::validate_spaces(graph, &config.network).map_err(fail)?;
        let mut seen = std::collections::BTreeSet::new();
        let mut bindings = Vec::new();
        let mut config = config.clone();
        for (thermal, target) in &mut config.air_node_bindings {
            let Some(room) = project
                .equipment
                .iter()
                .find(|e| e.id == *target || pid_model::resource_iri(project, &e.id) == *target)
            else {
                return Err(fail(format!("Unknown coupled room {target}")));
            };
            *target = room.id.clone();
            let Some(index) = config.network.nodes.iter().position(|n| n.id == *thermal) else {
                return Err(fail(format!("Unknown thermal air state {thermal}")));
            };
            let node = &config.network.nodes[index];
            let key = qualified(FlowMedium::Air, &room.id);
            let capacity = volumes.get(&key).copied().unwrap_or(0.0) * RHO_AIR * CP_AIR;
            if !params.dynamic_zone_ids.contains(&room.id)
                || !seen.insert(room.id.clone())
                || node.space_id != pid_model::resource_iri(project, &room.id)
                || node.prescribed_temperature_c.is_some()
                || capacity <= 0.0
                || (node.capacity_j_per_k - capacity).abs() > 1e-9 * capacity
                || !temperatures
                    .get(&key)
                    .is_some_and(|t| (node.initial_temperature_c - t).abs() < 1e-9)
            {
                return Err(fail(format!("Thermal air state {thermal} must bind a unique dynamic DomainSpace with matching source IRI, actual air capacity rho*cp*volume and initial temperature; prescribed or massless shared air is unsupported")));
            }
            bindings.push((index, thermal.clone(), key, capacity));
        }
        let session = ThermalSession::new(&config.network).map_err(fail)?;
        Ok(Some(Self {
            config,
            session,
            bindings,
            hvac: BTreeMap::new(),
            heat_to_air: BTreeMap::new(),
        }))
    }
    pub(super) fn next_boundary(&self, end: f64) -> f64 {
        self.session.next_boundary(end)
    }
    pub(super) fn step(
        &mut self,
        end: f64,
        heat: &BTreeMap<String, f64>,
        temperatures: &mut BTreeMap<String, f64>,
        coupled: &mut BTreeMap<String, f64>,
    ) -> Result<(), Vec<Diagnostic>> {
        let dt = end - self.session.time;
        let mut extra = vec![0.0; self.config.network.nodes.len()];
        let old = self.session.temperatures.clone();
        for (index, _, key, _) in &self.bindings {
            extra[*index] = heat.get(key).copied().unwrap_or(0.0);
        }
        self.session.advance(end, &extra).map_err(fail)?;
        for (index, id, key, cap) in &self.bindings {
            let hvac = extra[*index] * dt;
            let added = cap * (self.session.temperatures[*index] - old[*index]) - hvac;
            *self.hvac.entry(id.clone()).or_default() += hvac;
            *self.heat_to_air.entry(id.clone()).or_default() += added;
            *coupled.entry(key.clone()).or_default() += added;
            temperatures.insert(key.clone(), self.session.temperatures[*index]);
        }
        Ok(())
    }
    pub(super) fn finish(self) -> Result<CoupledThermalResult, Vec<Diagnostic>> {
        let network = self.session.finish().map_err(fail)?;
        let additional_storage_change_j = network
            .balances
            .iter()
            .filter(|(id, _)| !self.config.air_node_bindings.contains_key(*id))
            .map(|(_, b)| b.storage_change_j)
            .sum();
        let external_thermal_heat_j = network
            .balances
            .values()
            .map(|b| b.input_heat_j + b.reservoir_heat_j)
            .sum::<f64>()
            - self.hvac.values().sum::<f64>();
        Ok(CoupledThermalResult {
            network,
            air_node_bindings: self.config.air_node_bindings,
            hvac_heat_input_j: self.hvac,
            heat_to_air_j: self.heat_to_air,
            additional_storage_change_j,
            external_thermal_heat_j,
            combined_storage_change_j: 0.0,
            combined_external_heat_j: 0.0,
            combined_energy_residual_j: 0.0,
        })
    }
}
