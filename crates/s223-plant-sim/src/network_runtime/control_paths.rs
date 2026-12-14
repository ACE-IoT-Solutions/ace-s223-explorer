use super::*;
use std::collections::BTreeSet;
impl control::ControlSession {
    pub(super) fn validate_paths(
        &self,
        project: &ProjectDocument,
        graph: &Graph,
        network: &Network,
    ) -> Result<(), Vec<Diagnostic>> {
        for (valve, (_, function)) in &self.actuators {
            if !network.nodes.iter().any(|n| {
                n.id == *valve && n.template == "control-valve" && n.medium == FlowMedium::Water
            }) {
                continue;
            }
            let mut ancestors = BTreeSet::new();
            let mut pending = vec![function.clone()];
            while let Some(id) = pending.pop() {
                if !ancestors.insert(id.clone()) {
                    continue;
                }
                for wire in project
                    .function_wires
                    .iter()
                    .flatten()
                    .filter(|w| w.to.function_id == id)
                {
                    pending.push(wire.from.function_id.clone());
                }
                if let Some(f) = project.function_blocks.iter().find(|f| f.id == id) {
                    for input in f.bindings.iter().filter(|b| {
                        s223_model::resolved_control_port(
                            &f.class_iri,
                            f.parameters.as_ref(),
                            &b.port,
                        )
                        .is_ok_and(|p| p.direction == s223_model::ControlDirection::Input)
                    }) {
                        for producer in &project.function_blocks {
                            if producer.bindings.iter().any(|b| {
                                b.property == input.property
                                    && s223_model::resolved_control_port(
                                        &producer.class_iri,
                                        producer.parameters.as_ref(),
                                        &b.port,
                                    )
                                    .is_ok_and(|p| {
                                        p.direction == s223_model::ControlDirection::Output
                                    })
                            }) {
                                pending.push(producer.id.clone());
                            }
                        }
                    }
                }
            }
            let mut found = false;
            let mut temperature_observations = vec![];
            for input in self.inputs().into_iter().filter(|i| {
                ancestors.contains(&i.function_id)
                    && i.source == control::InputSource::Observed
                    && [
                        "http://qudt.org/vocab/quantitykind/Temperature",
                        "http://qudt.org/vocab/quantitykind/ThermodynamicTemperature",
                    ]
                    .contains(&i.quantity_kind.as_str())
            }) {
                let f = project
                    .function_blocks
                    .iter()
                    .find(|f| f.id == input.function_id)
                    .unwrap();
                let (medium, measurement) = crate::topology::resolve_measurement_node(
                    project,
                    graph,
                    network,
                    f,
                    &input.property_id,
                )?;
                if medium != FlowMedium::Air {
                    continue;
                }
                let pairs = network
                    .nodes
                    .iter()
                    .filter(|n| {
                        n.medium == FlowMedium::Water
                            && ["water-coil", "cooling-coil", "heating-coil"]
                                .contains(&n.template.as_str())
                    })
                    .filter_map(|coil| {
                        Some((
                            distance(network, FlowMedium::Water, valve, &coil.id)?
                                + distance(network, FlowMedium::Air, &coil.id, &measurement)?,
                            coil.id.clone(),
                        ))
                    })
                    .collect::<Vec<_>>();
                temperature_observations.push(measurement.clone());
                let best = pairs.iter().map(|p| p.0).min();
                // Supervisory reset inputs can be upstream (e.g. outdoor air).
                // They are valid dependencies, but cannot prove a coil feedback path.
                if best.is_none() {
                    continue;
                }
                if pairs.iter().filter(|p| Some(p.0) == best).count() != 1 {
                    return Err(vec![error(
                        "UnmatchedControlPath",
                        "Actuating Function graph must observe one downstream air/water coil path",
                        vec![function.clone(), valve.clone(), measurement],
                    )]);
                }
                found = true;
            }
            // No observation means an explicit open-loop graph; its declared static/constant
            // inputs are still checked by the typed session. Missing inputs never become zero.
            if !temperature_observations.is_empty() && !found {
                return Err(vec![error("UnmatchedControlPath","The actuated valve has observed temperature dependencies but no downstream coil feedback path",std::iter::once(valve.clone()).chain(temperature_observations).collect())]);
            }
        }
        Ok(())
    }
}
