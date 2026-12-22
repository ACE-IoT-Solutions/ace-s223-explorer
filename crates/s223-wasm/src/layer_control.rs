//! Public model points and designer values, with implementation detail kept separately.
use crate::layer_manifest::{context, diagnostics, layer, missing};
use crate::layer_requirements::require;
use crate::layer_resources::{read, ReadIndex};
use crate::{GeneratedArtifacts, LayerManifest, LayerResource};
use s223_rdf::Graph;
use std::collections::BTreeSet;

pub(super) fn apply(
    _graph: &Graph,
    projection: &pid_model::GraphProjection,
    output: &GeneratedArtifacts,
    control: &mut LayerManifest,
    index: &mut ReadIndex,
) {
    let doc = &projection.document;
    crate::layer_resources::suspended_controls(&projection, control, index);
    let generated: BTreeSet<_> = doc
        .generated_controls
        .iter()
        .flatten()
        .filter(|g| !g.detached)
        .flat_map(|g| g.function_ids.iter())
        .collect();
    let internal_properties: BTreeSet<_> = doc
        .generated_controls
        .iter()
        .flatten()
        .filter(|g| !g.detached)
        .flat_map(|g| g.property_ids.iter())
        .collect();
    let outputs: BTreeSet<_> = doc
        .function_blocks
        .iter()
        .flat_map(|function| {
            function
                .bindings
                .iter()
                .filter(|b| {
                    s223_model::resolved_control_port(
                        &function.class_iri,
                        function.parameters.as_ref(),
                        &b.port,
                    )
                    .is_ok_and(|p| p.direction == s223_model::ControlDirection::Output)
                })
                .map(|b| b.property.as_str())
        })
        .collect();
    let external: BTreeSet<_> = output
        .cdl
        .as_ref()
        .into_iter()
        .flat_map(|a| &a.bindings)
        .filter(|b| b.direction == "input" || b.direction == "output")
        .map(|b| b.property_id.clone())
        .collect();
    let mut authored = BTreeSet::new();
    for function in &doc.function_blocks {
        let iri = projection.source_iri(&function.id);
        index.function_name(&iri, &function.id, &function.class_iri);
        control.implementation.push(LayerResource {
            iri: iri.clone(),
            label: index.name(&iri),
            role: "Function implementation".into(),
        });
        if !generated.contains(&function.id) {
            let owner = projection.source_iri(&function.equipment);
            authored.insert(owner.clone());
            if let Some(parameters) = &function.parameters {
                for (key, value) in parameters {
                    control.added_context.push(context(
                        &format!("{iri}#{key}"),
                        &format!("{} / {key}", index.name(&iri)),
                        &iri,
                        serde_json::to_value(value).unwrap(),
                    ));
                }
            }
        }
        for binding in &function.bindings {
            let property_iri = projection.source_iri(&binding.property);
            let Some(property) = doc.properties.iter().find(|p| p.id == binding.property) else {
                continue;
            };
            let port = s223_model::resolved_control_port(
                &function.class_iri,
                function.parameters.as_ref(),
                &binding.port,
            );
            let input = port
                .as_ref()
                .is_ok_and(|p| p.direction == s223_model::ControlDirection::Input);
            // Real externally owned observations/commands survive even when the
            // executable artifact is unavailable. Generated intermediate signals do not count.
            if internal_properties.contains(&binding.property)
                || (!external.is_empty() && !external.contains(&property_iri))
            {
                continue;
            }
            if input && outputs.contains(binding.property.as_str()) {
                continue;
            }
            require(
                control,
                &property_iri,
                index.name(&property_iri),
                if input {
                    "required control input"
                } else {
                    "control output"
                },
            );
            read(
                control,
                index,
                &property_iri,
                if input {
                    "required control input"
                } else {
                    "control output"
                },
            );
            if input
                && property.value.is_none()
                && property.enumeration_value.is_none()
                && property
                    .external_references
                    .as_ref()
                    .is_none_or(|r| r.is_empty())
                && !index.is_observed(&property_iri)
            {
                missing(control,&property_iri,"Required control input has no Sensor observation or explicit value; add its observation or provide typed input frames");
            }
        }
        if let Some(class) = s223_model::control_catalog()
            .iter()
            .find(|c| c.class_iri == function.class_iri)
        {
            for port in &class.ports {
                let connected = function.bindings.iter().any(|b| b.port == port.name)
                    || doc.function_wires.iter().flatten().any(|w| {
                        w.from.function_id == function.id && w.from.port == port.name
                            || w.to.function_id == function.id && w.to.port == port.name
                    });
                if !connected
                    && (port.required || port.direction == s223_model::ControlDirection::Output)
                {
                    require(
                        control,
                        &iri,
                        index.name(&iri),
                        "Function connector requirement",
                    );
                    missing(
                        control,
                        &iri,
                        &format!(
                            "{} connector {} needs a Property binding or Function connection",
                            if port.direction == s223_model::ControlDirection::Input {
                                "Input"
                            } else {
                                "Output"
                            },
                            port.name
                        ),
                    );
                }
            }
        }
    }
    for owner in authored {
        control.added_context.push(context(
            &format!("{owner}#authored-program"),
            &format!("{} authored control", index.name(&owner)),
            &owner,
            serde_json::json!("Authored S231 program"),
        ));
    }
    for binding in doc.design_values.iter().flatten().filter(|b| {
        b.keys
            .iter()
            .any(|k| k.starts_with("http://data.ashrae.org/S231#"))
    }) {
        let iri = projection.source_iri(&binding.property);
        require(control, &iri, index.name(&iri), "sequence designer value");
        read(control, index, &iri, "sequence designer value");
        if doc
            .properties
            .iter()
            .find(|p| p.id == binding.property)
            .is_some_and(|p| p.value.as_ref().is_none_or(|v| v.trim().is_empty()))
        {
            control.designer_inputs.push(crate::DesignerInput {
                key: binding
                    .keys
                    .iter()
                    .find(|key| key.starts_with("http://data.ashrae.org/S231#"))
                    .cloned()
                    .unwrap_or_default(),
                label: index.name(&iri),
                owner: iri.clone(),
                source: "Control designer value associated with this model Property".into(),
            });
        }
    }
    diagnostics(control, &projection.control_diagnostics);
}

pub(super) fn guideline36(
    projection: Option<&pid_model::GraphProjection>,
    index: &mut ReadIndex,
) -> LayerManifest {
    let mut result = layer("guideline36", "Guideline 36");
    let Some(projection) = projection else {
        return result;
    };
    for source in projection
        .document
        .generated_controls
        .iter()
        .flatten()
        .filter(|s| !s.detached)
    {
        let owner = projection.source_iri(&source.owner);
        require(
            &mut result,
            &owner,
            index.name(&owner),
            "recognised sequence owner",
        );
        read(&mut result, index, &owner, "recognised sequence owner");
        for property in source.input_properties.values() {
            let iri = projection.source_iri(property);
            require(&mut result, &iri, index.name(&iri), "source sequence input");
            read(&mut result, index, &iri, "source sequence input");
        }
        if source.suspended == Some(true) {
            missing(&mut result,&owner,"Generated source sequence is suspended until its named model prerequisites are repaired");
            diagnostics(
                &mut result,
                &source.suspension_diagnostics.clone().unwrap_or_default(),
            );
        }
        result.added_context.push(context(
            &owner,
            &format!("{} source selection", index.name(&owner)),
            &source.source_hash,
            serde_json::json!({"sequences":source.sequence_ids,"sourceHash":source.source_hash}),
        ));
    }
    // Generated-control records are reconstructed from an unordered RDF graph.
    // Their owner keys define identity; query iteration must not reorder UI context.
    result.added_context.sort_by(|a, b| a.key.cmp(&b.key));
    result
}
