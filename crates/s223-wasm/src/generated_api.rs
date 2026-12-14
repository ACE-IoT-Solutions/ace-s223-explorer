use crate::semantic_messages::semantic_message;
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
    /// Per-layer source resources, context, coverage and failures.
    pub layers: Vec<crate::LayerManifest>,
    /// Joined source-IRI uses across all generated layers.
    pub lineage: Vec<crate::LineageEntry>,
    /// Pure S223 stage followed by measured context deltas.
    pub stages: Vec<crate::GenerationStage>,
}
/// Simulation result envelope.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SimulationEnvelope {
    /// Exact requirements and context for this submitted physical run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub manifest: Option<crate::LayerManifest>,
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
    /// Known injected physical faults; distinct from detected APAR alarms.
    pub injected_faults: Vec<crate::InjectedFault>,
}
fn project(
    input: &str,
) -> Result<(ProjectDocument, s223_rdf::Graph, Vec<Diagnostic>), Vec<Diagnostic>> {
    let document = pid_model::parse(input).map_err(|message| {
        vec![Diagnostic {
            layer: None,
            code: "InvalidProject".into(),
            severity: Severity::Error,
            message,
            targets: vec![],
        }]
    })?;
    let (document, diagnostics) = crate::project_refresh::refresh(document);
    let graph = pid_model::compile_layers(&document)?;
    Ok((document, graph, diagnostics))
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
    _document: &ProjectDocument,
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
            let focus = issue.focus.trim_start_matches('<').trim_end_matches('>');
            let mut targets = if focus.is_empty() {
                vec![]
            } else {
                vec![focus.to_string()]
            };
            targets.sort();
            targets.dedup();
            Diagnostic {
                layer: None,
                code: issue.code.clone(),
                severity,
                message: semantic_message(issue),
                targets,
            }
        })
        .collect::<Vec<_>>();
    if !report.complete {
        diagnostics.push(Diagnostic {
            layer: None,
            code: "SemanticIncomplete".into(),
            severity: Severity::Error,
            message: "Official semantic evaluation did not complete".into(),
            targets: vec![],
        });
    } else if !report.applicable {
        diagnostics.push(Diagnostic {layer: None,code:"NoApplicableShapes".into(),severity:Severity::Warning,message:"No supported typed S223 model was identified. Applicable imported constraints still ran; an empty report does not establish a building model.".into(),targets:vec![]});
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
        serde_json::json!({"code":issue.code,"severity":severity,"message":semantic_message(issue),"targets":[issue.focus.trim_start_matches('<').trim_end_matches('>')],"focus":issue.focus,"path":issue.path,"value":issue.value,"component":issue.component})
    }).collect::<Vec<_>>();
    if !report.complete {
        diagnostics.push(serde_json::json!({"code":"SemanticIncomplete","severity":"error","message":"Official semantic evaluation did not complete","targets":[]}));
    } else if !report.applicable {
        diagnostics.push(serde_json::json!({"code":"NoApplicableShapes","severity":"warning","message":"No supported typed S223 model was identified. Applicable imported constraints still ran; an empty report does not establish a building model.","targets":[]}));
    }
    diagnostics
}

fn encode(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("artifact serializes")
}

/// Generate graph-derived Brick, scene/SVG, FDD and CDL artifacts independently.
/// Artifact failures yield null for that artifact and focusable diagnostics; other artifacts remain
/// available. This function does not assert official ontology conformance.
#[wasm_bindgen]
pub fn generate_artifacts(input: &str) -> String {
    let (document, graph, refresh_diagnostics) = match project(input) {
        Ok(value) => value,
        Err(diagnostics) => return encode(&crate::graph_api::empty(diagnostics)),
    };
    let (graph, semantic) = match crate::prepared_model::prepare(&graph) {
        Ok(value) => value,
        Err(error) => return encode(&crate::graph_api::empty(vec![error])),
    };
    let mut output = crate::graph_api::artifacts(&graph, semantic, None);
    output.diagnostics.extend(refresh_diagnostics);
    for mut diagnostic in pid_model::validate(&document)
        .into_iter()
        .filter(|d| pid_model::control_context_error(&d.code))
    {
        for target in &mut diagnostic.targets {
            if document.function_blocks.iter().any(|f| f.id == *target)
                || document.properties.iter().any(|p| p.id == *target)
            {
                *target = pid_model::resource_iri(&document, target);
            }
        }
        if !output.diagnostics.contains(&diagnostic) {
            output.diagnostics.push(diagnostic);
        }
    }
    crate::project_refresh::qualify(&document, &mut output.diagnostics);
    encode(&output)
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
        Err(message) => return serde_json::json!({"result":null,"series":[],"diagnostics":[super::error(message)],"semantic":null,"semanticConformance":"incomplete","injectedFaults":[]}).to_string(),
    };
    let (document, refresh_diagnostics) = crate::project_refresh::refresh(document);
    if !refresh_diagnostics.is_empty() {
        return encode(&SimulationEnvelope {
            manifest: None,
            result: None,
            series: vec![],
            diagnostics: refresh_diagnostics,
            semantic: None,
            semantic_conformance: "incomplete".into(),
            injected_faults: vec![],
        });
    }
    match pid_model::compile_layers(&document).and_then(|graph| {
        graph.to_trig().map_err(|e| {
            vec![Diagnostic {
                layer: None,
                code: "RdfError".into(),
                severity: Severity::Error,
                message: e.to_string(),
                targets: vec![],
            }]
        })
    }) {
        Ok(dataset) => crate::graph_api::simulate_from_graph(&dataset, request_json),
        Err(diagnostics) => encode(&SimulationEnvelope {
            manifest: None,
            result: None,
            series: vec![],
            diagnostics,
            semantic: None,
            semantic_conformance: "incomplete".into(),
            injected_faults: vec![],
        }),
    }
}

pub(crate) use crate::trace_series::trace_series;
