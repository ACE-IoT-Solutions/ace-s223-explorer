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
    /// Full official semantic validation and inference report.
    pub semantic: Option<s223_shacl::SemanticReport>,
    /// Honest conformance profile for this generated graph.
    pub semantic_conformance: String,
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
    /// Full official semantic validation and inference report when validation ran.
    pub semantic: Option<s223_shacl::SemanticReport>,
    /// Honest conformance profile for the project graph.
    pub semantic_conformance: String,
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

pub(crate) fn conformance_label(report: &s223_shacl::SemanticReport) -> &'static str {
    if !report.complete {
        "incomplete"
    } else if !report.applicable {
        "no-applicable-shapes"
    } else if report.conforms {
        "official-shacl-conforms"
    } else {
        "official-shacl-nonconforming"
    }
}

pub(crate) fn semantic_diagnostics(
    document: &ProjectDocument,
    report: &s223_shacl::SemanticReport,
) -> Vec<Diagnostic> {
    let mut diagnostics = report
        .issues
        .iter()
        .map(|issue| {
            let severity = match issue
                .severity
                .rsplit(['#', '/'])
                .next()
                .unwrap_or(&issue.severity)
                .to_ascii_lowercase()
                .as_str()
            {
                "violation" | "error" => Severity::Error,
                "warning" => Severity::Warning,
                _ => Severity::Info,
            };
            let mut targets = Vec::new();
            localize_target(
                &format!("urn:pid:{}:entity:", document.project.id),
                &issue.focus,
                &mut targets,
            );
            localize_target(
                &format!("urn:pid:{}:port:", document.project.id),
                &issue.focus,
                &mut targets,
            );
            targets.sort();
            targets.dedup();
            Diagnostic {
                code: issue.code.clone(),
                severity,
                message: format!("{} [{}]", issue.message, issue.component),
                targets,
            }
        })
        .collect::<Vec<_>>();
    if !report.complete {
        diagnostics.push(Diagnostic {
            code: "SemanticIncomplete".into(),
            severity: Severity::Error,
            message: "Official semantic evaluation did not complete".into(),
            targets: vec![],
        });
    } else if !report.applicable {
        diagnostics.push(Diagnostic {code:"NoApplicableShapes".into(),severity:Severity::Warning,message:"No supported typed S223 model was identified. Applicable imported constraints still ran; an empty report does not establish a building model.".into(),targets:vec![]});
    }
    diagnostics
}

pub(crate) fn semantic_has_violations(report: &s223_shacl::SemanticReport) -> bool {
    report.issues.iter().any(|issue| {
        matches!(
            issue
                .severity
                .rsplit(['#', '/'])
                .next()
                .unwrap_or(&issue.severity)
                .to_ascii_lowercase()
                .as_str(),
            "violation" | "error"
        )
    })
}

/// Whether a completed applicable report contains no SHACL violation severity.
pub fn semantic_report_usable(report: &s223_shacl::SemanticReport) -> bool {
    report.complete && report.applicable && !semantic_has_violations(report)
}

/// Map official semantic issues to editor-local project diagnostics.
pub fn semantic_diagnostics_for_cli(
    document: &ProjectDocument,
    report: &s223_shacl::SemanticReport,
) -> Vec<Diagnostic> {
    semantic_diagnostics(document, report)
}

pub(crate) fn semantic_diagnostics_for_rdf(
    report: &s223_shacl::SemanticReport,
) -> Vec<serde_json::Value> {
    let mut diagnostics = report.issues.iter().map(|issue| {
        let severity = match issue.severity.rsplit(['#', '/']).next().unwrap_or(&issue.severity).to_ascii_lowercase().as_str() { "violation" | "error" => "error", "warning" => "warning", _ => "info" };
        serde_json::json!({"code":issue.code,"severity":severity,"message":issue.message,"targets":[],"focus":issue.focus,"path":issue.path,"value":issue.value,"component":issue.component})
    }).collect::<Vec<_>>();
    if !report.complete {
        diagnostics.push(serde_json::json!({"code":"SemanticIncomplete","severity":"error","message":"Official semantic evaluation did not complete","targets":[]}));
    } else if !report.applicable {
        diagnostics.push(serde_json::json!({"code":"NoApplicableShapes","severity":"warning","message":"No supported typed S223 model was identified. Applicable imported constraints still ran; an empty report does not establish a building model.","targets":[]}));
    }
    diagnostics
}

fn localize_target(prefix: &str, target: &str, targets: &mut Vec<String>) {
    let target = target
        .strip_prefix('<')
        .and_then(|value| value.strip_suffix('>'))
        .unwrap_or(target);
    if let Some(local) = target.strip_prefix(prefix) {
        targets.push(if prefix.contains(":port:") {
            local.split(':').next().unwrap_or(local).to_string()
        } else {
            local.to_string()
        });
    }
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
                semantic: None,
                semantic_conformance: "incomplete".into(),
                brick: None,
                scene: None,
                svg: None,
                fdd: None,
                cdl: None,
            })
        }
    };
    let semantic =
        match s223_shacl::Engine::official().and_then(|engine| engine.validate_infer(&graph)) {
            Ok(report) => report,
            Err(error) => {
                return encode(&GeneratedArtifacts {
                    diagnostics: vec![Diagnostic {
                        code: "SemanticEngineFailure".into(),
                        severity: Severity::Error,
                        message: error.to_string(),
                        targets: vec![],
                    }],
                    semantic: None,
                    semantic_conformance: "incomplete".into(),
                    brick: None,
                    scene: None,
                    svg: None,
                    fdd: None,
                    cdl: None,
                })
            }
        };
    let semantic_diagnostics = semantic_diagnostics(&document, &semantic);
    if !semantic_report_usable(&semantic)
        || semantic_diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error)
    {
        return encode(&GeneratedArtifacts {
            diagnostics: semantic_diagnostics,
            semantic_conformance: conformance_label(&semantic).into(),
            semantic: Some(semantic),
            brick: None,
            scene: None,
            svg: None,
            fdd: None,
            cdl: None,
        });
    }
    let graph = match s223_rdf::Graph::new()
        .and_then(|graph| graph.load_turtle(&semantic.model_turtle).map(|_| graph))
    {
        Ok(graph) => graph,
        Err(error) => {
            return encode(&GeneratedArtifacts {
                diagnostics: vec![Diagnostic {
                    code: "InferredGraphParseFailure".into(),
                    severity: Severity::Error,
                    message: error.to_string(),
                    targets: vec![],
                }],
                semantic_conformance: conformance_label(&semantic).into(),
                semantic: Some(semantic),
                brick: None,
                scene: None,
                svg: None,
                fdd: None,
                cdl: None,
            })
        }
    };
    let mut diagnostics = semantic_diagnostics;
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
        semantic_conformance: conformance_label(&semantic).into(),
        semantic: Some(semantic),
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
            return serde_json::json!({"result":null,"series":[],"diagnostics":[super::error(message)],"semantic":null,"semanticConformance":"incomplete"})
                .to_string()
        }
    };
    let asserted_graph = match pid_model::compile(&document) {
        Ok(graph) => graph,
        Err(diagnostics) => {
            return encode(&SimulationEnvelope {
                result: None,
                series: vec![],
                diagnostics,
                semantic: None,
                semantic_conformance: "incomplete".into(),
            })
        }
    };
    let semantic = match s223_shacl::Engine::official()
        .and_then(|engine| engine.validate_infer(&asserted_graph))
    {
        Ok(report) => report,
        Err(error) => {
            return encode(&SimulationEnvelope {
                result: None,
                series: vec![],
                diagnostics: vec![Diagnostic {
                    code: "SemanticEngineFailure".into(),
                    severity: Severity::Error,
                    message: error.to_string(),
                    targets: vec![],
                }],
                semantic: None,
                semantic_conformance: "incomplete".into(),
            })
        }
    };
    let semantic_errors = semantic_diagnostics(&document, &semantic);
    if !semantic_report_usable(&semantic)
        || semantic_errors
            .iter()
            .any(|item| item.severity == Severity::Error)
    {
        return encode(&SimulationEnvelope {
            result: None,
            series: vec![],
            diagnostics: semantic_errors,
            semantic_conformance: conformance_label(&semantic).into(),
            semantic: Some(semantic),
        });
    }
    let inferred_graph = match s223_rdf::Graph::new()
        .and_then(|graph| graph.load_turtle(&semantic.model_turtle).map(|_| graph))
    {
        Ok(graph) => graph,
        Err(error) => {
            return encode(&SimulationEnvelope {
                result: None,
                series: vec![],
                diagnostics: vec![Diagnostic {
                    code: "InferredGraphParseFailure".into(),
                    severity: Severity::Error,
                    message: error.to_string(),
                    targets: vec![],
                }],
                semantic_conformance: conformance_label(&semantic).into(),
                semantic: Some(semantic),
            })
        }
    };
    let request = match serde_json::from_str::<s223_plant_sim::SimulationRequest>(request_json) {
        Ok(request) => request,
        Err(message) => {
            let status = conformance_label(&semantic);
            return serde_json::json!({"result":null,"series":[],"diagnostics":[super::error(message.to_string())],"semantic":semantic,"semanticConformance":status}).to_string();
        }
    };
    match s223_plant_sim::simulate_validated(&document, &inferred_graph, request) {
        Ok(result) => {
            let series = trace_series(&document, &result);
            encode(&SimulationEnvelope {
                result: Some(result),
                diagnostics: vec![],
                series,
                semantic_conformance: conformance_label(&semantic).into(),
                semantic: Some(semantic),
            })
        }
        Err(diagnostics) => encode(&SimulationEnvelope {
            result: None,
            diagnostics,
            series: vec![],
            semantic_conformance: conformance_label(&semantic).into(),
            semantic: Some(semantic),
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
