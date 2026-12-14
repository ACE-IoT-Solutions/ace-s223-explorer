//! Model-keyed defaults for an explicitly declared educational mixing-flow adapter.
use s223_plant_sim::{MixingDamperModel, SimulationRequest};
pub(crate) fn for_projection(
    projection: &pid_model::GraphProjection,
    mut request: SimulationRequest,
) -> SimulationRequest {
    if request.network.as_ref().is_some_and(|p| {
        p.air_duct_model.is_some()
            || p.mixing_damper.is_some()
            || !p.boundary_flows_kg_s.is_empty()
            || !p.node_throughflows_kg_s.is_empty()
    }) {
        return request;
    }
    let doc = &projection.document;
    let candidates = doc
        .equipment
        .iter()
        .filter(|e| {
            e.template == "damper" && e.ports.iter().any(|p| p.air_role() == Some("outdoor-air"))
        })
        .flat_map(|e| {
            doc.properties
                .iter()
                .filter(move |p| {
                    p.owner == e.id
                        && p.behavior.as_deref() == Some("actuatable")
                        && p.unit == "http://qudt.org/vocab/unit/UNITLESS"
                        && doc.function_blocks.iter().any(|function| {
                            function.bindings.iter().any(|binding| {
                                binding.property == p.id
                                    && s223_model::resolved_control_port(
                                        &function.class_iri,
                                        function.parameters.as_ref(),
                                        &binding.port,
                                    )
                                    .is_ok_and(|port| {
                                        port.direction == s223_model::ControlDirection::Output
                                    })
                            })
                        })
                })
                .map(move |p| (e, p))
        })
        .collect::<Vec<_>>();
    if candidates.len() == 1
        && doc.equipment.iter().filter(|e| e.template == "fan").count() == 1
        && doc.zones.len() == 1
    {
        let (damper, property) = candidates[0];
        // The command already expresses the outdoor fraction including the
        // model-owned minimum. Zero is the flow curve's intercept, not a second
        // minimum-ventilation design value.
        request
            .network
            .get_or_insert_with(Default::default)
            .mixing_damper = Some(MixingDamperModel {
            damper_id: projection.source_iri(&damper.id),
            command_property: projection.source_iri(&property.id),
            minimum_outdoor_fraction: 0.,
        });
    }
    request
}
