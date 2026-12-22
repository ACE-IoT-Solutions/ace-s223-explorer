//! Solver provenance and declared request context, never the editor's equipment inventory.
use crate::layer_manifest::{context, diagnostics, missing};
use crate::layer_requirements::require;
use crate::layer_resources::{read, ReadIndex};
use crate::{LayerManifest, LayerUse};
pub(super) fn apply(
    projection: &pid_model::GraphProjection,
    layer: &mut LayerManifest,
    index: &mut ReadIndex,
    consumers: &mut Vec<(String, LayerUse)>,
) {
    let request = crate::layer_context::physical_defaults_for(&projection.document);
    let request = crate::simulation_context::for_projection(&projection, request);
    apply_request(projection, layer, index, consumers, &request);
}
pub(super) fn actual(
    graph: &s223_rdf::Graph,
    projection: &pid_model::GraphProjection,
    request: &s223_plant_sim::SimulationRequest,
) -> LayerManifest {
    let mut layer = crate::layer_manifest::layer("simulation", "Simulation");
    let mut index = ReadIndex::new(graph);
    apply_request(projection, &mut layer, &mut index, &mut vec![], request);
    crate::layer_requirements::finish_indexed(&index, &mut layer);
    crate::layer_observation::apply(projection, &mut layer);
    layer
}
fn apply_request(
    projection: &pid_model::GraphProjection,
    layer: &mut LayerManifest,
    index: &mut ReadIndex,
    consumers: &mut Vec<(String, LayerUse)>,
    request: &s223_plant_sim::SimulationRequest,
) {
    let local = request
        .clone()
        .for_projection(&projection)
        .unwrap_or_else(|_| request.clone());
    let admission =
        s223_plant_sim::simulation_admission(&projection.document, &projection.graph, &local);
    if local.network.is_none()
        && admission.diagnostics.iter().any(|d| {
            d.message.contains("boundary flows") || d.message.contains("Network assumptions")
        })
    {
        layer.designer_inputs.push(crate::DesignerInput {
            key: "network.boundaryFlowsKgS".into(),
            label: "Signed boundary flows for the connected spaces".into(),
            owner: projection.source_iri(&crate::layer_requirements::root(&projection.graph)),
            source: "Simulation assumptions · Network boundary flows".into(),
        });
    }
    for id in &admission.component_ids {
        let iri = projection.source_iri(id);
        require(layer, &iri, index.name(&iri), "solved physical component");
        read(layer, index, &iri, "solved physical component");
    }
    for id in &admission.connection_ids {
        let iri = projection.source_iri(id);
        require(layer, &iri, index.name(&iri), "solved flow path");
        read(layer, index, &iri, "solved flow path");
    }
    for (property, sensor) in &admission.observed_properties {
        let iri = projection.source_iri(property);
        read(layer, index, &iri, "physical observation reading");
        require(
            layer,
            &iri,
            index.name(&iri),
            "physical observation reading",
        );
        consumers.push((
            iri,
            LayerUse {
                layer: "simulation".into(),
                role: "physical observation".into(),
                target: projection.source_iri(sensor),
            },
        ));
        if let Some(setpoint) = projection
            .document
            .properties
            .iter()
            .find(|p| p.id == *property)
            .and_then(|p| p.setpoint.as_ref())
        {
            let iri = projection.source_iri(setpoint);
            read(layer, index, &iri, "linked setpoint trend Property");
            require(
                layer,
                &iri,
                index.name(&iri),
                "linked setpoint trend Property",
            );
            consumers.push((
                iri,
                LayerUse {
                    layer: "simulation".into(),
                    role: "linked setpoint trend Property".into(),
                    target: projection.source_iri(property),
                },
            ));
        }
    }
    let mut errors = admission.diagnostics;
    for error in &mut errors {
        for target in &mut error.targets {
            *target = projection.source_iri(target);
        }
    }
    diagnostics(layer, &errors);
    if layer.coverage.required.is_empty() && errors.is_empty() {
        missing(
            layer,
            &crate::layer_requirements::root(&projection.graph),
            "Add a connected supported physical air or water path",
        );
    }
    for (property, owner) in &admission.model_properties {
        let iri = projection.source_iri(property);
        read(
            layer,
            index,
            &iri,
            "prescribed physical boundary temperature",
        );
        require(
            layer,
            &iri,
            index.name(&iri),
            "prescribed physical boundary temperature",
        );
        consumers.push((
            iri,
            LayerUse {
                layer: "simulation".into(),
                role: "prescribed physical boundary temperature".into(),
                target: projection.source_iri(owner),
            },
        ));
    }
    for (key, value) in serde_json::to_value(request).unwrap().as_object().unwrap() {
        if !value.is_null() {
            layer.added_context.push(context(
                key,
                key,
                "Declared simulation request; editable independently of S223",
                value.clone(),
            ));
        }
    }
    layer.added_context.push(context(
        "solverConstants",
        "Fluid property constants",
        "Native thermal solver constant-property approximation",
        serde_json::to_value(s223_plant_sim::physical_constants()).unwrap(),
    ));
}
