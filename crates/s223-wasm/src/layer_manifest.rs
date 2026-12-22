//! Evidence taken from actual native projection results, joined by source RDF identity.
use crate::layer_resources::{read, ReadIndex};
use crate::{GeneratedArtifacts, LayerContext, LayerCoverage, LayerManifest, MissingLayerResource};
use pid_model::{Diagnostic, Severity};
use s223_rdf::Graph;

pub(super) fn layer(id: &str, label: &str) -> LayerManifest {
    LayerManifest {
        designer_inputs: vec![],
        pending: false,
        id: id.into(),
        label: label.into(),
        consumed: vec![],
        added_context: vec![],
        implementation: vec![],
        coverage: LayerCoverage::default(),
        diagnostics: vec![],
    }
}
pub(super) fn missing(layer: &mut LayerManifest, iri: &str, reason: &str) {
    if !layer
        .coverage
        .missing
        .iter()
        .any(|m| m.iri == iri && m.reason == reason)
    {
        layer.coverage.missing.push(MissingLayerResource {
            observation_recipe: None,
            iri: iri.into(),
            reason: reason.into(),
        });
    }
}
pub(super) fn diagnostics(layer: &mut LayerManifest, items: &[Diagnostic]) {
    layer.diagnostics.extend_from_slice(items);
    for d in items.iter().filter(|d| {
        d.severity == Severity::Error || d.code.contains("Missing") || d.code.contains("Ambiguous")
    }) {
        for target in &d.targets {
            missing(layer, target, &d.message);
        }
    }
}
pub(super) fn context(
    key: &str,
    label: &str,
    source: &str,
    value: serde_json::Value,
) -> LayerContext {
    LayerContext {
        key: key.into(),
        label: crate::context_labels::label(label),
        source: source.into(),
        value,
    }
}
/// Construct manifests from precisely the records each successful generator returned.
pub(crate) fn manifests(graph: &Graph, output: &GeneratedArtifacts) -> Vec<LayerManifest> {
    build(graph, output).0
}
pub(crate) fn build(
    graph: &Graph,
    output: &GeneratedArtifacts,
) -> (Vec<LayerManifest>, Vec<(String, crate::LayerUse)>) {
    build_inner(graph, output, None)
}
pub(crate) fn build_selected(
    graph: &Graph,
    output: &GeneratedArtifacts,
    evaluated: &std::collections::BTreeSet<String>,
) -> (Vec<LayerManifest>, Vec<(String, crate::LayerUse)>) {
    build_inner(graph, output, Some(evaluated))
}
fn build_inner(
    graph: &Graph,
    output: &GeneratedArtifacts,
    evaluated: Option<&std::collections::BTreeSet<String>>,
) -> (Vec<LayerManifest>, Vec<(String, crate::LayerUse)>) {
    let enabled = |id: &str| evaluated.is_none_or(|set| set.contains(id));
    let mut consumers = Vec::new();
    let mut index = ReadIndex::new(graph);
    let mut hmi = layer("hmi", "HMI");
    let mut brick = layer("brick", "Brick");
    let mut analytics = layer("analytics", "Analytics");
    let mut simulation = layer("simulation", "Simulation");
    let mut control = layer("control", "Control");
    let mut rdf = layer("rdf", "RDF");
    if let Some(scene) = output.scene.as_ref().filter(|_| enabled("hmi")) {
        for symbol in &scene.symbols {
            read(&mut hmi, &mut index, &symbol.id, "equipment symbol");
        }
        for group in &scene.groups {
            read(&mut hmi, &mut index, &group.id, "equipment assembly");
        }
        for binding in &scene.bindings {
            read(
                &mut hmi,
                &mut index,
                &binding.property_id,
                "equipment reading",
            );
            if let Some(location) = &binding.location_id {
                read(&mut hmi, &mut index, location, "measurement location");
            }
        }
        for line in &scene.lines {
            read(&mut hmi, &mut index, &line.id, "physical connection");
        }
        diagnostics(&mut hmi, &scene.diagnostics);
    }
    if let Some(artifact) = output.brick.as_ref().filter(|_| enabled("brick")) {
        for entity in &artifact.entities {
            read(&mut brick, &mut index, &entity.source_id, "projected class");
        }
        for point in &artifact.points {
            for source in &point.source_ids {
                read(&mut brick, &mut index, source, &point.role);
            }
        }
        for flow in &artifact.leaf_flows {
            for source in &flow.source_ids {
                read(&mut brick, &mut index, source, "flow path");
            }
        }
        diagnostics(&mut brick, &artifact.diagnostics);
        for group in artifact.containers.iter().filter(|g| g.presentation_only) {
            brick.added_context.push(context(&group.source_id,"Presentation container",&group.source_id,serde_json::json!({"class":group.class_iri,"label":group.label,"members":group.source_members})));
        }
    }
    if let Some(fdd) = output.fdd.as_ref().filter(|_| enabled("analytics")) {
        for instance in &fdd.apar_instances {
            read(
                &mut analytics,
                &mut index,
                &instance.handler_id,
                "AHU configuration",
            );
            read(
                &mut analytics,
                &mut index,
                &instance.location_id,
                "supply observation location",
            );
            for (signal, iri) in &instance.bindings {
                read(&mut analytics, &mut index, iri, &format!("APAR {signal:?}"));
            }
            for (parameter, iri) in &instance.parameter_bindings {
                read(
                    &mut analytics,
                    &mut index,
                    iri,
                    &format!("APAR source-produced {parameter:?}"),
                );
            }
            diagnostics(&mut analytics, &instance.diagnostics);
        }
        for instance in &fdd.guideline36_instances {
            read(
                &mut analytics,
                &mut index,
                &instance.handler_id,
                "Guideline36 AHU configuration",
            );
            for (role, iri) in &instance.bindings {
                read(
                    &mut analytics,
                    &mut index,
                    iri,
                    &format!("Guideline36 {role}"),
                );
            }
            diagnostics(&mut analytics, &instance.diagnostics);
        }
        for (key, value) in serde_json::to_value(s223_fdd::guideline36::Parameters::default())
            .unwrap()
            .as_object()
            .unwrap()
        {
            analytics.added_context.push(context(
                &format!("guideline36:{key}"),
                key,
                "G36-2021 Addendum p (2024) AHU AFDD defaults",
                value.clone(),
            ));
        }
        for rule in &fdd.rules {
            let value = serde_json::to_value(rule).unwrap();
            for key in ["propertyId", "setpointPropertyId"] {
                if let Some(iri) = value[key].as_str() {
                    read(&mut analytics, &mut index, iri, "rule input");
                }
            }
        }
        diagnostics(&mut analytics, &fdd.diagnostics);
        if let serde_json::Value::Object(parameters) =
            serde_json::to_value(s223_fdd::AparParameters::default()).unwrap()
        {
            for (key, value) in parameters {
                if value.is_null() {
                    continue;
                }
                analytics.added_context.push(context(
                    &key,
                    &key,
                    "NIST IR7365 Table 4.1 / explicitly declared educational defaults",
                    value,
                ));
            }
            for instance in &fdd.apar_instances {
                for key in [
                    "minimumOutdoorFraction",
                    "minimumDamperPosition",
                    "coolingChangeoverC",
                ] {
                    if (instance.uses_runtime_parameters || !instance.parameter_bindings.is_empty())
                        && key != "coolingChangeoverC"
                    {
                        continue;
                    }
                    match pid_model::model_design_value(
                        graph,
                        Some(&instance.handler_id),
                        &format!("urn:ace:s223-context:{key}"),
                    ) {
                        Ok(Some(value)) => read(
                            &mut analytics,
                            &mut index,
                            &value.iri,
                            &format!("shared design value: {key}"),
                        ),
                        Ok(None) => {
                            analytics.designer_inputs.push(crate::DesignerInput {
                                key: key.into(),
                                label: crate::context_labels::label(key),
                                owner: instance.handler_id.clone(),
                                source: format!("urn:ace:s223-context:{key}"),
                            });
                            missing(&mut analytics,&instance.handler_id,&format!("APAR needs a model design value or explicit analytics context for {key}"));
                        }
                        Err(errors) => diagnostics(&mut analytics, &errors),
                    }
                }
            }
        }
    }
    let projection = if enabled("control") || enabled("simulation") || enabled("guideline36") {
        pid_model::project_graph(graph, None).ok()
    } else {
        None
    };
    if let Some(projection) = projection.as_ref() {
        if enabled("control") {
            crate::layer_control::apply(graph, projection, output, &mut control, &mut index);
        }
        if enabled("simulation") {
            crate::layer_simulation::apply(projection, &mut simulation, &mut index, &mut consumers);
        }
    }
    let guideline36 = if enabled("guideline36") {
        crate::layer_control::guideline36(projection.as_ref(), &mut index)
    } else {
        layer("guideline36", "Guideline 36")
    };
    if enabled("hmi") && hmi.consumed.is_empty() {
        missing(
            &mut hmi,
            "",
            "Add Equipment and its ConnectionPoints to generate a spatial HMI",
        );
    }
    if enabled("brick") && brick.consumed.is_empty() {
        missing(
            &mut brick,
            "",
            "Add typed Equipment, spaces or Properties to project into Brick",
        );
    }
    if enabled("analytics")
        && output
            .fdd
            .as_ref()
            .is_none_or(|f| f.apar_instances.is_empty())
    {
        missing(&mut analytics,"","Needs a connected AHU fan and coil, classified supply/outdoor/return temperatures, actuator commands and operating proofs");
    }
    if enabled("control") && control.consumed.is_empty() && control.coverage.missing.is_empty() {
        missing(
            &mut control,
            "",
            "Add a recognised generated sequence or an authored control Function",
        );
    }
    if enabled("rdf") {
        for q in graph
            .store()
            .iter()
            .filter_map(Result::ok)
            .filter(|q| q.graph_name.is_default_graph())
        {
            let iri = q.subject.to_string();
            let iri = iri.trim_matches(['<', '>']);
            read(&mut rdf, &mut index, iri, "model assertion");
        }
    }
    let mut layers = vec![hmi, brick, analytics, simulation, control, guideline36, rdf];
    for layer in &mut layers {
        layer.pending = !enabled(&layer.id);
    }
    if evaluated.is_none() {
        finish_evaluated(graph, output, &mut layers);
    }
    (layers, consumers)
}
/// Refresh provenance/coverage without rerunning a completed projector or solver admission.
pub(crate) fn finish_evaluated(
    graph: &Graph,
    output: &GeneratedArtifacts,
    layers: &mut [LayerManifest],
) {
    let index = ReadIndex::new(graph);
    for diagnostic in &output.diagnostics {
        let id = match diagnostic.layer.as_deref() {
            Some("control" | "analytics" | "simulation" | "hmi" | "brick" | "guideline36") => {
                diagnostic.layer.as_deref().unwrap()
            }
            _ if pid_model::control_context_error(&diagnostic.code) => "control",
            _ => "rdf",
        };
        if let Some(layer) = layers.iter_mut().find(|l| l.id == id && !l.pending) {
            if !layer.diagnostics.contains(diagnostic) {
                diagnostics(layer, std::slice::from_ref(diagnostic));
            }
        }
    }
    for layer in layers.iter_mut().filter(|l| !l.pending) {
        layer.consumed.sort_by(|a, b| a.iri.cmp(&b.iri));
        crate::layer_requirements::finish_indexed(&index, layer);
        // Requirements normalize global targets to actual model resources.
        // Compare after that normalization when refreshing a completed manifest.
        let mut unique = Vec::new();
        layer.diagnostics.retain(|diagnostic| {
            if unique.contains(diagnostic) {
                false
            } else {
                unique.push(diagnostic.clone());
                true
            }
        });
        if layer.id == "control" && output.cdl.is_none() {
            layer.coverage.supported = 0;
        }
    }
    if layers
        .iter()
        .any(|layer| !layer.pending && !layer.coverage.missing.is_empty())
    {
        if let Ok(projection) = pid_model::project_graph(graph, None) {
            crate::layer_observation::apply_layers(&projection, layers);
        }
    }
}
pub(crate) use crate::layer_stages::complete;
