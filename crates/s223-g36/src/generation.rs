//! Install a mechanically expanded source sequence as ordinary S223 Function facts.
use crate::*;
use pid_model::{Diagnostic, GeneratedControlSource, ProjectDocument, Severity};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;
/// Atomic generation/detach response shared by native CLI and WASM.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct G36GenerationResult {
    /// Replacement project, absent when required model facts are missing.
    pub document: Option<ProjectDocument>,
    /// Exact prerequisite or generation failures.
    pub diagnostics: Vec<Diagnostic>,
    /// Current graph-derived configurations.
    pub inspection: Option<G36Inspection>,
    /// Imported sequences installed by this operation.
    pub sequence_ids: Vec<String>,
}
fn diagnostic(code: &str, message: impl Into<String>, targets: Vec<String>) -> Diagnostic {
    Diagnostic {
        layer: Some("guideline36".into()),
        code: code.into(),
        severity: Severity::Error,
        message: message.into(),
        targets,
    }
}
fn failure(message: impl Into<String>, owner: &str) -> G36GenerationResult {
    G36GenerationResult {
        document: None,
        diagnostics: vec![diagnostic(
            "Guideline36Generation",
            message,
            vec![owner.into()],
        )],
        inspection: None,
        sequence_ids: vec![],
    }
}
pub(crate) fn owner_key(document: &ProjectDocument, owner: &str) -> Option<String> {
    document
        .equipment
        .iter()
        .map(|e| &e.id)
        .chain(document.systems.iter().flatten().map(|s| &s.id))
        .find(|id| id.as_str() == owner || pid_model::resource_iri(document, id) == owner)
        .cloned()
}
fn property_key(document: &ProjectDocument, iri: &str) -> Option<String> {
    document
        .properties
        .iter()
        .find(|p| p.id == iri || pid_model::resource_iri(document, &p.id) == iri)
        .map(|p| p.id.clone())
}
pub(crate) fn remove(document: &mut ProjectDocument, source: &GeneratedControlSource) {
    document
        .function_blocks
        .retain(|f| !source.function_ids.contains(&f.id));
    document
        .properties
        .retain(|p| !source.property_ids.contains(&p.id));
    if let Some(values) = &mut document.design_values {
        values.retain(|binding| !source.property_ids.contains(&binding.property));
    }
    for property in &mut document.properties {
        if property
            .setpoint
            .as_ref()
            .is_some_and(|id| source.property_ids.contains(id))
        {
            property.setpoint = None;
        }
    }
    if let Some(wires) = &mut document.function_wires {
        wires.retain(|w| {
            !source.wire_ids.contains(&w.id)
                && !source.function_ids.contains(&w.from.function_id)
                && !source.function_ids.contains(&w.to.function_id)
        });
    }
}
pub(super) fn physical(document: &ProjectDocument) -> Result<s223_rdf::Graph, String> {
    let mut physical = document.clone();
    for source in document.generated_controls.iter().flatten() {
        physical
            .properties
            .retain(|p| !source.property_ids.contains(&p.id));
        if let Some(values) = &mut physical.design_values {
            values.retain(|binding| !source.property_ids.contains(&binding.property));
        }
        for property in &mut physical.properties {
            if property
                .setpoint
                .as_ref()
                .is_some_and(|id| source.property_ids.contains(id))
            {
                property.setpoint = None;
            }
        }
    }
    physical.generated_controls = None;
    physical.function_blocks.clear();
    physical.function_wires = None;
    let graph =
        pid_model::compile_layers(&physical).map_err(|e| format!("Model compilation: {e:?}"))?;
    Ok(graph)
}
pub(crate) fn fingerprint(document: &ProjectDocument) -> String {
    let mut model = document.clone();
    for source in document.generated_controls.iter().flatten() {
        remove(&mut model, source);
    }
    model.generated_controls = None;
    if let Some(bindings) = &mut model.design_values {
        for binding in bindings.iter_mut() {
            binding.keys.sort();
        }
        bindings.sort_by(|a, b| (&a.property, &a.keys).cmp(&(&b.property, &b.keys)));
    }
    if let Some(wires) = &mut model.function_wires {
        wires.sort_by(|a, b| a.id.cmp(&b.id));
    }
    let mut value: serde_json::Value =
        serde_json::from_str(&pid_model::stable_json(&model).unwrap()).unwrap();
    fn strip(value: &mut serde_json::Value) {
        match value {
            serde_json::Value::Object(map) => {
                map.remove("layout");
                for value in map.values_mut() {
                    strip(value);
                }
            }
            serde_json::Value::Array(values) => {
                for value in values {
                    strip(value)
                }
            }
            _ => {}
        }
    }
    strip(&mut value);
    let mut hash = 0xcbf29ce484222325u64;
    for byte in serde_json::to_vec(&value).unwrap() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    // Changing the host expansion policy must invalidate persisted generated
    // records even when the pinned Buildings source and model facts are equal.
    format!("g36-expansion-v3:{hash:016x}")
}
/// Inspect a project without requiring authored control or embedded sourceProject RDF.
pub fn inspect_project(document: &ProjectDocument) -> Result<G36Inspection, String> {
    let mut inspection = recognize_graph(&physical(document)?)?;
    crate::requests::expose_requests(document, &mut inspection);
    Ok(inspection)
}
/// Generate one recognised owner from source composites, preserving unrelated authored control.
pub fn generate_owner_project(
    document: &ProjectDocument,
    owner: &str,
    designer_values: &BTreeMap<String, f64>,
) -> G36GenerationResult {
    match generate(document, owner, designer_values) {
        Ok(result) => result,
        Err(message) => failure(message, owner),
    }
}
fn generate(
    document: &ProjectDocument,
    owner: &str,
    designer_values: &BTreeMap<String, f64>,
) -> Result<G36GenerationResult, String> {
    let owner_key =
        owner_key(document, owner).ok_or("Selected Equipment/System is absent from the model")?;
    let owner = pid_model::resource_iri(document, &owner_key);
    let graph = physical(document)?;
    let inspection = recognize_graph(&graph)?;
    let configuration = inspection
        .configurations
        .iter()
        .find(|c| c.id == owner)
        .ok_or("No Guideline36 configuration matches this equipment")?;
    let mut diagnostics: Vec<_> = configuration
        .reasons
        .iter()
        .map(|r| diagnostic("Guideline36Configuration", r, vec![owner.clone()]))
        .collect();
    for point in &configuration.required_points {
        if let Some(reason) = &point.missing_reason {
            if !crate::request_aggregation::aggregated(&point.port) {
                diagnostics.push(diagnostic(
                    "Guideline36MissingPoint",
                    format!("{}: {reason}", point.label),
                    vec![point.location_iri.clone()],
                ));
            }
        }
    }
    if !diagnostics.is_empty() {
        return Ok(G36GenerationResult {
            document: None,
            diagnostics,
            inspection: Some(inspection),
            sequence_ids: vec![],
        });
    }
    let mut next = document.clone();
    let previous: Vec<_> = next
        .generated_controls
        .iter()
        .flatten()
        .filter(|s| s.owner == owner)
        .cloned()
        .collect();
    if previous.iter().any(|s| s.detached) {
        return Err("This source sequence was detached for authored editing; retain it or explicitly remove that authored control before regenerating".into());
    }
    for source in &previous {
        remove(&mut next, source);
    }
    if let Some(sources) = &mut next.generated_controls {
        sources.retain(|s| s.owner != owner);
    }
    let host = next
        .equipment
        .iter()
        .find(|e| e.contained_in.as_deref() == Some(&owner_key) && e.template == "controller")
        .map(|e| e.id.clone())
        .unwrap_or_else(|| owner_key.clone());
    crate::designer::persist(&mut next, &owner_key, configuration, designer_values)?;
    let refreshed_graph = physical(&next)?;
    let mut record = GeneratedControlSource {
        owner: owner.clone(),
        sequence_ids: configuration.sequence_ids.clone(),
        source_hash: include_str!("../../../data/g36/source-pin.sha256")
            .trim()
            .into(),
        input_properties: BTreeMap::new(),
        output_properties: BTreeMap::new(),
        function_ids: vec![],
        property_ids: vec![],
        wire_ids: vec![],
        model_fingerprint: String::new(),
        detached: false,
        suspended: None,
        suspension_diagnostics: None,
    };
    for sequence in &configuration.sequence_ids {
        let mut values = crate::source::source_declared_defaults(sequence)?;
        for value in &configuration.design_values {
            let Some((_, name)) = value.key.rsplit_once('#') else {
                continue;
            };
            if sequence_parameter_key(sequence, name).ok().as_ref() != Some(&value.key) {
                continue;
            }
            let resolved = crate::model_parameter(&refreshed_graph, &owner, sequence, name)?;
            if let Some((_, number)) = resolved {
                values.insert(name.into(), number);
            } else if !values.contains_key(name) {
                return Err(format!("{}: supply an explicit designer value; validation-model fixture values are not model design data", value.label));
            }
        }
        let source =
            crate::configurations::document(&refreshed_graph, configuration, sequence, &values)?;
        let mut boundaries = BTreeMap::new();
        for point in configuration
            .required_points
            .iter()
            .filter(|p| p.sequence_id == *sequence)
        {
            if let Some(property) = point
                .property_iri
                .as_ref()
                .and_then(|p| property_key(&next, p))
            {
                boundaries.insert(point.port.clone(), property);
            }
        }
        let namespace = format!("g36.{owner_key}.{sequence}");
        for port in [
            "uZonTemResReq",
            "uZonPreResReq",
            "VSumAdjPopBreZon_flow",
            "VSumAdjAreBreZon_flow",
            "VSumZonPri_flow",
            "uOutAirFra_max",
        ] {
            if configuration
                .required_points
                .iter()
                .any(|p| p.sequence_id == *sequence && p.port == port)
                && !boundaries.contains_key(port)
            {
                let property = crate::request_aggregation::aggregate(
                    &mut next,
                    configuration,
                    port,
                    &namespace,
                    &host,
                    &owner_key,
                    &mut record,
                )?;
                boundaries.insert(port.into(), property);
            }
        }
        // Only conflicting producers block generation; unrelated authored AHU loops remain authored.
        for point in configuration
            .required_points
            .iter()
            .filter(|p| p.sequence_id == *sequence && p.direction == "output")
        {
            if let Some(property) = boundaries.get(&point.port) {
                for function in &next.function_blocks {
                    if function.bindings.iter().any(|b| {
                        b.property == *property
                            && s223_model::function_interface(&function.class_iri)
                                .is_some_and(|i| i.outputs.contains(&b.port))
                    }) {
                        return Err(format!("{} already has an authored producer {}; remove or rebind that producer explicitly",point.label,function.id));
                    }
                }
            }
        }
        let bridges =
            source_unit_bridges(&source, &next, &namespace, &host, &owner_key, &boundaries)?;
        let mut expansion =
            expand_document(&source, &namespace, &host, &owner_key, &bridges.boundaries)?;
        if matches!(sequence.as_str(), "supply-fan" | "ahu-controller") {
            let property = crate::source_traces::pressure_setpoint(
                &mut expansion,
                &namespace,
                &owner_key,
                if sequence == "ahu-controller" {
                    "conSupFan."
                } else {
                    ""
                },
            )?;
            record.output_properties.insert(
                format!("{sequence}.ductStaticPressureSetpoint"),
                pid_model::resource_iri(&next, &property),
            );
            if let Some(measured) = configuration
                .required_points
                .iter()
                .find(|p| p.sequence_id == *sequence && p.port == "dpDuc")
                .and_then(|p| p.property_iri.as_ref())
                .and_then(|iri| property_key(&next, iri))
            {
                if let Some(point) = next.properties.iter_mut().find(|p| p.id == measured) {
                    point.setpoint = Some(property.clone());
                }
            }
        }
        if sequence == "ahu-controller" {
            crate::source_traces::ventilation_targets(
                &mut next,
                &source,
                &mut expansion,
                &namespace,
                &owner_key,
                &mut record,
            )?;
        }
        for (port, property) in &expansion.boundary_properties {
            if source.library.classes[&source.root.class]
                .inputs
                .iter()
                .any(|p| p.name == *port)
            {
                record.input_properties.insert(
                    format!("{sequence}.{port}"),
                    pid_model::resource_iri(&next, property),
                );
            }
            if source.library.classes[&source.root.class]
                .outputs
                .iter()
                .any(|p| p.name == *port)
            {
                record.output_properties.insert(
                    format!("{sequence}.{port}"),
                    pid_model::resource_iri(&next, property),
                );
            }
        }
        record.function_ids.extend(
            bridges
                .functions
                .iter()
                .chain(&expansion.functions)
                .map(|f| f.id.clone()),
        );
        record.property_ids.extend(
            bridges
                .properties
                .iter()
                .chain(&expansion.properties)
                .map(|p| p.id.clone()),
        );
        record.wire_ids.extend(
            bridges
                .wires
                .iter()
                .chain(&expansion.wires)
                .map(|w| w.id.clone()),
        );
        next.function_blocks.extend(bridges.functions);
        next.function_blocks.extend(expansion.functions);
        next.properties.extend(bridges.properties);
        next.properties.extend(expansion.properties);
        next.function_wires
            .get_or_insert_with(Vec::new)
            .extend(bridges.wires.into_iter().chain(expansion.wires));
    }
    let invalid: Vec<_> = pid_model::validate(&next)
        .into_iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    if !invalid.is_empty() {
        return Ok(G36GenerationResult {
            document: None,
            diagnostics: invalid,
            inspection: Some(inspection),
            sequence_ids: vec![],
        });
    }
    let sequence_ids = record.sequence_ids.clone();
    next.generated_controls
        .get_or_insert_with(Vec::new)
        .push(record);
    let current = fingerprint(&next);
    let previous_fingerprint = fingerprint(document);
    for source in next
        .generated_controls
        .iter_mut()
        .flatten()
        .filter(|s| !s.detached)
    {
        if source.owner == owner || source.model_fingerprint == previous_fingerprint {
            source.model_fingerprint = current.clone();
        }
    }
    Ok(G36GenerationResult {
        document: Some(next),
        diagnostics: vec![],
        inspection: Some(inspection),
        sequence_ids,
    })
}
/// Explicitly detach a generated owner; its elementary Functions become ordinary authored controls.
pub fn detach_owner_project(document: &ProjectDocument, owner: &str) -> G36GenerationResult {
    let Some(key) = owner_key(document, owner) else {
        return failure("Selected equipment is absent", owner);
    };
    let iri = pid_model::resource_iri(document, &key);
    let mut next = document.clone();
    let mut found = false;
    for source in next.generated_controls.iter_mut().flatten() {
        if source.owner == iri {
            source.detached = true;
            found = true;
        }
    }
    if !found {
        return failure("No generated sequence belongs to this owner", owner);
    }
    G36GenerationResult {
        document: Some(next),
        diagnostics: vec![],
        inspection: inspect_project(document).ok(),
        sequence_ids: vec![],
    }
}
