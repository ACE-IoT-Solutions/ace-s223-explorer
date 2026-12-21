//! Explicit map-key and request identity adapters; no generic literal rewriting.
use super::*;
use std::collections::BTreeMap;
fn source(projection: &pid_model::GraphProjection, key: &str) -> String {
    if key.is_empty() {
        String::new()
    } else {
        projection.source_iri(key)
    }
}
fn qualified_source(projection: &pid_model::GraphProjection, key: &str) -> String {
    match key.split_once(':') {
        Some((medium, id)) if ["air", "water"].contains(&medium) => {
            format!("{medium}:{}", source(projection, id))
        }
        _ => source(projection, key),
    }
}
impl SimulationResult {
    /// Restore all resource-valued fields and map keys to original source graph identities.
    /// Canonical authored projects and imported models both expose full source IRIs.
    pub fn restore_source_ids(&mut self, projection: &pid_model::GraphProjection) {
        if let Some(envelope) = &mut self.thermal_envelope {
            for id in envelope.air_node_bindings.values_mut() {
                *id = source(projection, id);
            }
            for balance in envelope.network.balances.values_mut() {
                balance.space_id = source(projection, &balance.space_id);
            }
        }
        let exhaust_key = format!("{}:{}", self.zone_space_id, self.exhaust_boundary_id);
        let exhaust = source(projection, &exhaust_key);
        if exhaust != exhaust_key && !self.exhaust_boundary_id.is_empty() {
            self.exhaust_boundary_id = exhaust;
        }
        for pair in &mut self.paired_trends {
            pair.measured_property = source(projection, &pair.measured_property);
            pair.setpoint_property = source(projection, &pair.setpoint_property);
        }
        for metadata in &mut self.property_metadata {
            metadata.property_id = source(projection, &metadata.property_id);
            metadata.owner_id = source(projection, &metadata.owner_id);
        }
        for sample in &mut self.samples {
            sample.restore_source_ids(projection);
        }
        for item in &mut self.node_balances {
            item.node_id = source(projection, &item.node_id);
        }
        for item in &mut self.boundary_exchanges {
            item.boundary_id = source(projection, &item.boundary_id);
        }
        for path in [&mut self.air_path, &mut self.water_path] {
            for id in path {
                *id = source(projection, id);
            }
        }
        for id in [
            &mut self.mixer_id,
            &mut self.zone_space_id,
            &mut self.outdoor_damper_id,
            &mut self.return_damper_id,
            &mut self.supply_fan_id,
            &mut self.actuated_valve_id,
        ] {
            *id = source(projection, id);
        }
    }
}
fn model_key(projection: &pid_model::GraphProjection, raw: &str) -> String {
    let direct = projection.model_id(raw);
    if direct != raw {
        return direct;
    }
    match raw.split_once(':') {
        Some((medium, id)) if ["air", "water"].contains(&medium) => {
            format!("{medium}:{}", projection.model_id(id))
        }
        _ => raw.into(),
    }
}
fn map_keys(
    values: &BTreeMap<String, f64>,
    projection: &pid_model::GraphProjection,
) -> Result<BTreeMap<String, f64>, Vec<Diagnostic>> {
    let mut result = BTreeMap::new();
    for (key, value) in values {
        let mapped = model_key(projection, key);
        if result.insert(mapped, *value).is_some() {
            return Err(vec![error(
                "DuplicateSourceOverride",
                "Two request keys identify the same source resource",
                vec![key.clone()],
            )]);
        }
    }
    Ok(result)
}
impl SimulationRequest {
    /// Resolve explicit source IRI assumption keys before running an internal graph projection.
    pub fn for_projection(
        mut self,
        projection: &pid_model::GraphProjection,
    ) -> Result<Self, Vec<Diagnostic>> {
        if let Some(faults) = self.faults.as_mut() {
            faults.fan_speed_multipliers = map_keys(&faults.fan_speed_multipliers, projection)?;
            faults.stuck_damper_positions = map_keys(&faults.stuck_damper_positions, projection)?;
            faults.temperature_sensor_bias_c =
                map_keys(&faults.temperature_sensor_bias_c, projection)?;
            faults.stuck_valve_positions = map_keys(&faults.stuck_valve_positions, projection)?;
        }
        if let Some(p) = self.network.as_mut() {
            if let Some(envelope) = &mut p.thermal_envelope {
                for node in &mut envelope.network.nodes {
                    if let Some((internal, _)) = projection
                        .resources
                        .iter()
                        .find(|(_, original)| **original == node.space_id)
                    {
                        node.space_id = internal.clone();
                    }
                }
                for id in envelope.air_node_bindings.values_mut() {
                    *id = projection.model_id(id);
                }
            }
            p.zone_heat_loads_w = map_keys(&p.zone_heat_loads_w, projection)?;
            p.dynamic_zone_ids = p
                .dynamic_zone_ids
                .iter()
                .map(|id| projection.model_id(id))
                .collect();
            if let Some(model) = p.air_duct_model.as_mut() {
                model.fan_id = projection.model_id(&model.fan_id);
                for branch in &mut model.branches {
                    branch.damper_id = projection.model_id(&branch.damper_id);
                    branch.zone_id = projection.model_id(&branch.zone_id);
                }
            }
            p.fan_rated_pressures_pa = map_keys(&p.fan_rated_pressures_pa, projection)?;
            if let Some(values) = p.fan_sensible_heat_w.as_mut() {
                *values = map_keys(values, projection)?;
            }
            if let Some(model) = p.mixing_damper.as_mut() {
                model.damper_id = projection.model_id(&model.damper_id);
                model.command_property = projection.model_id(&model.command_property);
            }
            if let Some(faults) = p.faults.as_mut() {
                faults.fan_speed_multipliers = map_keys(&faults.fan_speed_multipliers, projection)?;
                faults.stuck_damper_positions =
                    map_keys(&faults.stuck_damper_positions, projection)?;
                faults.temperature_sensor_bias_c =
                    map_keys(&faults.temperature_sensor_bias_c, projection)?;
                faults.stuck_valve_positions = map_keys(&faults.stuck_valve_positions, projection)?;
            }
            for values in [
                &mut p.boundary_temperatures_c,
                &mut p.boundary_flows_kg_s,
                &mut p.split_weights,
                &mut p.node_volumes_m3,
                &mut p.coil_conductance_ratios,
                &mut p.pump_rated_flows_kg_s,
                &mut p.edge_resistances,
                &mut p.pump_heads,
                &mut p.node_throughflows_kg_s,
            ] {
                *values = map_keys(values, projection)?;
            }
        }
        Ok(self)
    }
}

impl Sample {
    /// Restore resource map keys on an actual progress sample using the same mapping as final results.
    pub fn restore_source_ids(&mut self, projection: &pid_model::GraphProjection) {
        self.property_values = std::mem::take(&mut self.property_values)
            .into_iter()
            .map(|(key, value)| (source(projection, &key), value))
            .collect();
        self.typed_control_values = std::mem::take(&mut self.typed_control_values)
            .into_iter()
            .map(|(key, value)| (source(projection, &key), value))
            .collect();
        self.node_temperatures_c = std::mem::take(&mut self.node_temperatures_c)
            .into_iter()
            .map(|(key, value)| (qualified_source(projection, &key), value))
            .collect();
        self.edge_mass_flows_kg_s = std::mem::take(&mut self.edge_mass_flows_kg_s)
            .into_iter()
            .map(|(key, value)| (source(projection, &key), value))
            .collect();
        self.actual_damper_positions = std::mem::take(&mut self.actual_damper_positions)
            .into_iter()
            .map(|(key, value)| (source(projection, &key), value))
            .collect();
        self.actual_valve_positions = std::mem::take(&mut self.actual_valve_positions)
            .into_iter()
            .map(|(key, value)| (source(projection, &key), value))
            .collect();
        self.controller_commands = std::mem::take(&mut self.controller_commands)
            .into_iter()
            .map(|(key, value)| (source(projection, &key), value))
            .collect();
    }
}
