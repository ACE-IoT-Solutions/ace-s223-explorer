use pid_model::{Diagnostic, ProjectDocument, Severity};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wasm_bindgen::prelude::*;

/// Browser CDL exports and explicit source-property connector bindings.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CdlArtifact {
    /// Compacted CXF JSON-LD text.
    pub cxf_json: String,
    /// Modelica block source text.
    pub modelica: String,
    /// Source property mappings to control connectors.
    pub bindings: Vec<s223_cdl::PropertyBinding>,
}
/// Independent graph-derived artifacts and aggregate generation failures.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedArtifacts {
    /// Failures; successful artifacts may also contain prerequisite diagnostics.
    pub diagnostics: Vec<Diagnostic>,
    /// Derived Brick class projection.
    pub brick: Option<brick_view::BrickArtifact>,
    /// Generated scene and point bindings.
    pub scene: Option<s223_graphics::Scene>,
    /// Safely escaped SVG rendering.
    pub svg: Option<String>,
    /// Bound fault-rule templates.
    pub fdd: Option<s223_fdd::RuleSet>,
    /// Executable control exports.
    pub cdl: Option<CdlArtifact>,
}
/// Simulation result envelope.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SimulationEnvelope {
    /// Property-bound trace data ready for generated graphics and FDD evaluation.
    pub series: Vec<s223_fdd::PointSeries>,
    /// Physical trace, absent on invalid topology/input.
    pub result: Option<s223_plant_sim::SimulationResult>,
    /// Focusable failures.
    pub diagnostics: Vec<Diagnostic>,
}
fn project(input: &str) -> Result<(ProjectDocument, s223_rdf::Graph), Vec<Diagnostic>> {
    let document = pid_model::parse(input).map_err(|message| {
        vec![Diagnostic {
            code: "InvalidProject".into(),
            severity: Severity::Error,
            message,
            targets: vec![],
        }]
    })?;
    let graph = pid_model::compile(&document)?;
    Ok((document, graph))
}
fn artifact<T>(value: Result<T, Vec<Diagnostic>>, diagnostics: &mut Vec<Diagnostic>) -> Option<T> {
    match value {
        Ok(value) => Some(value),
        Err(errors) => {
            diagnostics.extend(errors);
            None
        }
    }
}
fn local_targets(document: &ProjectDocument, diagnostics: &mut [Diagnostic]) {
    let entity = format!("urn:pid:{}:entity:", document.project.id);
    let port = format!("urn:pid:{}:port:", document.project.id);
    for diagnostic in diagnostics {
        for target in &mut diagnostic.targets {
            if let Some(local) = target.strip_prefix(&entity) {
                *target = local.to_string();
            } else if let Some(local) = target.strip_prefix(&port) {
                *target = local.split(':').next().unwrap_or(local).to_string();
            }
        }
        diagnostic.targets.sort();
        diagnostic.targets.dedup();
    }
}
fn encode(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("artifact serializes")
}

/// Generate graph-derived Brick, scene/SVG, FDD and CDL artifacts independently.
/// Artifact failures yield null for that artifact and focusable diagnostics; other artifacts remain
/// available. This function does not assert official ontology conformance.
#[wasm_bindgen]
pub fn generate_artifacts(input: &str) -> String {
    let (document, graph) = match project(input) {
        Ok(value) => value,
        Err(diagnostics) => {
            return encode(&GeneratedArtifacts {
                diagnostics,
                brick: None,
                scene: None,
                svg: None,
                fdd: None,
                cdl: None,
            })
        }
    };
    let mut diagnostics = Vec::new();
    let mut brick = artifact(brick_view::generate(&graph, &document), &mut diagnostics);
    let mut scene = artifact(s223_graphics::generate(&graph, &document), &mut diagnostics);
    let svg = scene.as_ref().map(s223_graphics::to_svg);
    let mut fdd = artifact(s223_fdd::generate(&graph, &document), &mut diagnostics);
    let cdl = artifact(s223_cdl::generate(&graph, &document), &mut diagnostics).map(|control| {
        CdlArtifact {
            cxf_json: control.cxf_json,
            modelica: control.modelica,
            bindings: control.bindings,
        }
    });
    local_targets(&document, &mut diagnostics);
    if let Some(artifact) = &mut brick {
        local_targets(&document, &mut artifact.diagnostics);
    }
    if let Some(artifact) = &mut scene {
        local_targets(&document, &mut artifact.diagnostics);
    }
    if let Some(artifact) = &mut fdd {
        local_targets(&document, &mut artifact.diagnostics);
    }
    encode(&GeneratedArtifacts {
        diagnostics,
        brick,
        scene,
        svg,
        fdd,
        cdl,
    })
}

/// Evaluate caller-provided bound fault rules against timestamped property series.
#[wasm_bindgen]
pub fn evaluate_fdd(rules_json: &str, series_json: &str) -> String {
    let rules = serde_json::from_str::<Vec<s223_fdd::Rule>>(rules_json);
    let series = serde_json::from_str::<Vec<s223_fdd::PointSeries>>(series_json);
    match (rules, series) {
        (Ok(rules), Ok(series)) => encode(&s223_fdd::evaluate(&rules, &series)),
        (rules, series) => serde_json::json!({"results":[],"diagnostics":[{"code":"InvalidFddInput","severity":"error","message":format!("rules: {:?}; series: {:?}",rules.err(),series.err()),"targets":[]}]}).to_string(),
    }
}

/// Run the supported graph-derived plant and its published CDL controller.
#[wasm_bindgen]
pub fn simulate_project(input: &str, request_json: &str) -> String {
    let document = match pid_model::parse(input) {
        Ok(document) => document,
        Err(message) => {
            return serde_json::json!({"result":null,"series":[],"diagnostics":[super::error(message)]})
                .to_string()
        }
    };
    let request = match serde_json::from_str::<s223_plant_sim::SimulationRequest>(request_json) {
        Ok(request) => request,
        Err(message) => return serde_json::json!({"result":null,"series":[],"diagnostics":[super::error(message.to_string())]}).to_string(),
    };
    match s223_plant_sim::simulate(&document, request) {
        Ok(result) => {
            let series = trace_series(&document, &result);
            encode(&SimulationEnvelope {
                result: Some(result),
                diagnostics: vec![],
                series,
            })
        }
        Err(diagnostics) => encode(&SimulationEnvelope {
            result: None,
            diagnostics,
            series: vec![],
        }),
    }
}

fn trace_series(
    document: &ProjectDocument,
    result: &s223_plant_sim::SimulationResult,
) -> Vec<s223_fdd::PointSeries> {
    let Some(function) = document.function_blocks.first() else {
        return vec![];
    };
    let mut series = Vec::new();
    for binding in &function.bindings {
        let Some(property) = document
            .properties
            .iter()
            .find(|property| property.id == binding.property)
        else {
            continue;
        };
        let setpoint = property
            .value
            .as_deref()
            .and_then(|value| value.parse::<f64>().ok());
        let samples = result
            .samples
            .iter()
            .filter_map(|sample| {
                let value = match binding.port.as_str() {
                    "u_m" => Some(sample.supply_air_c),
                    "y" => Some(sample.cooling_command),
                    "u_s" => setpoint,
                    _ => None,
                }?;
                Some(s223_fdd::Sample {
                    timestamp: sample.time_seconds.round() as i64,
                    value,
                })
            })
            .collect();
        series.push(s223_fdd::PointSeries {
            property_id: format!("urn:pid:{}:entity:{}", document.project.id, property.id),
            unit_iri: property.unit.clone(),
            samples,
        });
    }
    series.sort_by(|a, b| a.property_id.cmp(&b.property_id));
    series
}
