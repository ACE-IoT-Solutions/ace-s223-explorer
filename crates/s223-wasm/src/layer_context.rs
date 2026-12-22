//! Typed designer forms and execution inputs derived from one prepared RDF model.
use crate::{InjectedFault, LayerContext};
use pid_model::Diagnostic;
use serde::Serialize;
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;
/// Declared educational physical defaults, also exposed in the reads/adds manifest.
pub(crate) fn physical_defaults() -> s223_plant_sim::SimulationRequest {
    serde_json::from_str(include_str!("../../../examples/simulation-request.json"))
        .expect("checked physical defaults")
}
/// The running example's supplied sidecar is context, never inferred model fact.
pub(crate) fn physical_defaults_for(
    document: &pid_model::ProjectDocument,
) -> s223_plant_sim::SimulationRequest {
    if document.project.id == "guideline36-two-zone" {
        serde_json::from_str(include_str!(
            "../../../examples/guideline36-two-zone-plant-request.json"
        ))
        .expect("checked two-zone assumptions")
    } else {
        physical_defaults()
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DefaultLayerContext {
    control_request: s223_cdl::ControlRunRequest,
    simulation_request: s223_plant_sim::SimulationRequest,
    apar_parameters: s223_fdd::AparParameters,
    added_context: Vec<LayerContext>,
    model_values: BTreeMap<String, pid_model::NumericDesignValue>,
    diagnostics: Vec<Diagnostic>,
}
/// Build explicit context forms, seeding control inputs from actual model values/physical samples.
/// A missing input stays missing; this function never guesses values from resource names.
#[wasm_bindgen]
pub fn default_layer_context(dataset: &str, series_json: Option<String>) -> String {
    let (graph, _) = match crate::graph_api::prepare(dataset) {
        Ok(value) => value,
        Err(d) => return serde_json::json!({"diagnostics":[d]}).to_string(),
    };
    let projection = match pid_model::project_graph(&graph, None) {
        Ok(value) => value,
        Err(d) => return serde_json::json!({"diagnostics":d}).to_string(),
    };
    let request = crate::simulation_context::for_projection(
        &projection,
        physical_defaults_for(&projection.document),
    );
    let series: Vec<s223_fdd::PointSeries> = series_json
        .as_deref()
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_default();
    let samples = if series.is_empty() {
        let mut preview = request.clone();
        preview.duration_seconds = preview.timestep_seconds;
        s223_plant_sim::simulate_graph(&graph, preview).ok()
    } else {
        None
    };
    let mut inputs = BTreeMap::new();
    let mut diagnostics = vec![];
    let names = crate::layer_resources::ReadIndex::new(&graph);
    if let Ok(cdl) = s223_cdl::generate_graph(&graph) {
        for binding in cdl.bindings.iter().filter(|b| b.direction == "input") {
            let id = projection.model_id(&binding.property_id);
            let property = projection.document.properties.iter().find(|p| p.id == id);
            let sample = samples.as_ref().and_then(|r| r.samples.first());
            let typed = sample
                .and_then(|s| {
                    s.typed_control_values
                        .get(&binding.property_id)
                        .or_else(|| s.typed_control_values.get(&id))
                })
                .cloned();
            let actual_number = series
                .iter()
                .find(|s| s.property_id == binding.property_id)
                .and_then(|s| s.samples.last())
                .map(|s| s.value);
            let number = actual_number.or_else(|| {
                sample
                    .and_then(|s| {
                        s.property_values
                            .get(&binding.property_id)
                            .or_else(|| s.property_values.get(&id))
                    })
                    .copied()
            });
            let connector = cdl
                .document
                .library
                .classes
                .get(&cdl.document.root.class)
                .and_then(|root| {
                    root.inputs
                        .iter()
                        .find(|port| port.name == binding.cdl_port)
                });
            let convert = |value: f64| {
                connector.and_then(|port| match port.data_type {
                    cdl_model::DataType::Boolean if value == 0. || value == 1. => {
                        Some(s223_model::ControlValue::Boolean(value == 1.))
                    }
                    cdl_model::DataType::Integer
                        if value.is_finite()
                            && value.fract() == 0.
                            && value >= i64::MIN as f64
                            && value < i64::MAX as f64 =>
                    {
                        Some(s223_model::ControlValue::Integer(value as i64))
                    }
                    cdl_model::DataType::Real if value.is_finite() => {
                        Some(s223_model::ControlValue::Real(value))
                    }
                    _ => None,
                })
            };
            let value = if let Some(value) = actual_number {
                convert(value)
            } else {
                typed.or_else(|| number.and_then(convert)).or_else(|| {
                    property.and_then(|p| {
                        if let Some(value) = p.value.as_ref().and_then(|s| s.parse::<f64>().ok()) {
                            return convert(value);
                        }
                        p.enumeration_value.as_deref().and_then(|s| {
                            match s.rsplit(['#', ':']).next().unwrap_or(s) {
                                "EnumerationKind-true" | "True" | "Logical-True" => {
                                    Some(s223_model::ControlValue::Boolean(true))
                                }
                                "EnumerationKind-false" | "False" | "Logical-False" => {
                                    Some(s223_model::ControlValue::Boolean(false))
                                }
                                _ => None,
                            }
                        })
                    })
                })
            };
            if let Some(value) = value {
                inputs.insert(binding.property_id.clone(), vec![value]);
            } else {
                diagnostics.push(Diagnostic {
                    layer: None,
                    code: "ControlInputContextRequired".into(),
                    severity: pid_model::Severity::Warning,
                    message: format!(
                        "Supply a typed input for {} or run the connected plant",
                        names.name(&binding.property_id)
                    ),
                    targets: vec![binding.property_id.clone()],
                });
            }
        }
    }
    let mut model_values = BTreeMap::new();
    for key in [
        "minimumOutdoorFraction",
        "minimumDamperPosition",
        "coolingChangeoverC",
        "hotWaterSupplyC",
    ] {
        match pid_model::model_design_value(&graph, None, &format!("urn:ace:s223-context:{key}")) {
            Ok(Some(value)) => {
                model_values.insert(key.into(), value);
            }
            Ok(None) => {}
            Err(mut errors) => diagnostics.append(&mut errors),
        }
    }
    let mut base_parameters = s223_fdd::AparParameters::default();
    let alpha = 1.
        - (1. - base_parameters.smoothing)
            .powf(request.timestep_seconds / base_parameters.sample_period_seconds as f64);
    base_parameters.sample_period_seconds = request.timestep_seconds.round() as i64;
    base_parameters.smoothing = alpha;
    let apar_parameters = match apar_model_values(&graph, None, base_parameters) {
        Ok(parameters) => parameters,
        Err(mut errors) => {
            diagnostics.append(&mut errors);
            s223_fdd::AparParameters::default()
        }
    };
    let context = serde_json::to_value(&request)
        .unwrap()
        .as_object()
        .unwrap()
        .iter()
        .map(|(key, value)| LayerContext {
            key: key.clone(),
            label: crate::context_labels::label(key),
            source: "Declared educational physical default; editable independently of the model"
                .into(),
            value: value.clone(),
        })
        .collect();
    serde_json::to_string(&DefaultLayerContext {
        control_request: s223_cdl::ControlRunRequest {
            timestep_seconds: 1,
            steps: 1,
            inputs,
        },
        simulation_request: request,
        apar_parameters,
        added_context: context,
        model_values,
        diagnostics,
    })
    .unwrap()
}
/// Join actual artifact bindings and optional physical series for one original RDF IRI.
/// Input may be GeneratedArtifacts or {artifacts, simulation}; no semantic re-evaluation occurs.
#[wasm_bindgen]
pub fn lineage(input: &str, iri: &str) -> String {
    let input: serde_json::Value = match serde_json::from_str(input) {
        Ok(v) => v,
        Err(_) => return "null".into(),
    };
    let artifacts = input.get("artifacts").unwrap_or(&input);
    let mut entry = artifacts["lineage"]
        .as_array()
        .and_then(|entries| entries.iter().find(|e| e["iri"] == iri))
        .cloned();
    if let Some(simulation) = input.get("simulation") {
        if simulation["series"]
            .as_array()
            .is_some_and(|items| items.iter().any(|s| s["propertyId"] == iri))
        {
            let entry =
                entry.get_or_insert_with(|| serde_json::json!({"iri":iri,"label":iri,"uses":[]}));
            entry["uses"].as_array_mut().unwrap().push(serde_json::json!({"layer":"simulation","role":"sampled physical series","target":iri}));
        }
    }
    entry
        .map(|e| e.to_string())
        .unwrap_or_else(|| "null".into())
}
/// Exact affected Property identities for known sensor-bias injections.
pub(crate) fn faults(
    graph: &s223_rdf::Graph,
    request: &s223_plant_sim::SimulationRequest,
) -> Vec<InjectedFault> {
    let Some(faults) = request
        .faults
        .as_ref()
        .or_else(|| request.network.as_ref().and_then(|p| p.faults.as_ref()))
    else {
        return vec![];
    };
    let Ok(projection) = pid_model::project_graph(graph, None) else {
        return vec![];
    };
    faults
        .temperature_sensor_bias_c
        .iter()
        .filter(|(_, bias)| **bias != 0.)
        .map(|(id, bias)| InjectedFault {
            iri: projection.source_iri(id),
            kind: "temperatureSensorBiasC".into(),
            description: format!(
                "Known physical sensor bias {bias} °C; analytics detection is reported separately"
            ),
        })
        .collect()
}
/// Apply shared S223 design values for one actual handler; explicit context remains for the rest.
pub(crate) fn apar_model_values(
    graph: &s223_rdf::Graph,
    owner: Option<&str>,
    mut parameters: s223_fdd::AparParameters,
) -> Result<s223_fdd::AparParameters, Vec<Diagnostic>> {
    for (key, target) in [
        (
            "minimumOutdoorFraction",
            &mut parameters.minimum_outdoor_fraction,
        ),
        (
            "minimumDamperPosition",
            &mut parameters.minimum_damper_position,
        ),
        ("coolingChangeoverC", &mut parameters.cooling_changeover_c),
    ] {
        if let Some(value) =
            pid_model::model_design_value(graph, owner, &format!("urn:ace:s223-context:{key}"))?
        {
            let number = if key.ends_with('C') && value.unit == "http://qudt.org/vocab/unit/K" {
                value.value - 273.15
            } else {
                value.value
            };
            *target = Some(number);
        }
    }
    Ok(parameters)
}
/// Read shared model-owned analytics inputs for one selected AHU without running simulation.
/// Returned parameterValues contain only model-derived fields, already in evaluator units.
#[wasm_bindgen]
pub fn layer_model_values(dataset: &str, owner_iri: &str) -> String {
    let (graph, _) = match crate::graph_api::prepare(dataset) {
        Ok(v) => v,
        Err(d) => {
            return serde_json::json!({"modelValues":{},"parameterValues":{},"diagnostics":[d]})
                .to_string()
        }
    };
    let mut model_values = BTreeMap::new();
    let mut parameter_values = BTreeMap::new();
    let mut diagnostics = vec![];
    for key in [
        "minimumOutdoorFraction",
        "minimumDamperPosition",
        "coolingChangeoverC",
        "hotWaterSupplyC",
    ] {
        match pid_model::model_design_value(
            &graph,
            Some(owner_iri),
            &format!("urn:ace:s223-context:{key}"),
        ) {
            Ok(Some(value)) => {
                let number = if key.ends_with('C') && value.unit == "http://qudt.org/vocab/unit/K" {
                    value.value - 273.15
                } else {
                    value.value
                };
                parameter_values.insert(key, number);
                model_values.insert(key, value);
            }
            Ok(None) => {}
            Err(mut errors) => diagnostics.append(&mut errors),
        }
    }
    serde_json::json!({"modelValues":model_values,"parameterValues":parameter_values,"diagnostics":diagnostics}).to_string()
}
