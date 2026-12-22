use crate::{GeneratedArtifacts, SimulationEnvelope};
use pid_model::{Diagnostic, ProjectDocument, Severity};
use s223_rdf::Graph;
use wasm_bindgen::prelude::*;
fn diagnostic(code: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        layer: None,
        code: code.into(),
        severity: Severity::Error,
        message: message.into(),
        targets: vec![],
    }
}
thread_local! {
    static PREPARED_INPUTS: std::cell::RefCell<std::collections::VecDeque<(String, Graph, s223_shacl::SemanticReport)>> = const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
    static PARSES: std::cell::Cell<u64> = const {std::cell::Cell::new(0)};
}
/// Exact unchanged input strings preserve their legitimate parsed blank-node
/// scope. Every cached graph is cloned before returning; layer-context callers
/// cannot mutate the retained snapshot or reuse an unrelated document's scope.
pub(crate) fn prepare(input: &str) -> Result<(Graph, s223_shacl::SemanticReport), Diagnostic> {
    if let Some(snapshot) = crate::retained_dataset::prepared(input)? {
        return Ok(snapshot);
    }
    let found = PREPARED_INPUTS.with(|cache| -> Result<_, Diagnostic> {
        let cache = cache.try_borrow().map_err(|_| {
            diagnostic(
                "PreparationCacheBusy",
                "Dataset preparation cache is already in use",
            )
        })?;
        Ok(cache
            .iter()
            .find(|(text, _, _)| text == input)
            .map(|(_, graph, report)| (graph.clone(), report.clone())))
    })?;
    if let Some(found) = found {
        return Ok(found);
    }
    let graph = Graph::new().map_err(|e| diagnostic("RdfError", e.to_string()))?;
    graph
        .load_trig(input)
        .map_err(|e| diagnostic("InvalidRdf", e.to_string()))?;
    PARSES.with(|count| count.set(count.get().saturating_add(1)));
    let (graph, report) = crate::prepared_model::prepare(&graph)?;
    PREPARED_INPUTS.with(|cache| -> Result<(), Diagnostic> {
        let mut cache = cache.try_borrow_mut().map_err(|_| {
            diagnostic(
                "PreparationCacheBusy",
                "Dataset preparation cache is already in use",
            )
        })?;
        cache.push_back((input.into(), graph.clone(), report.clone()));
        while cache.len() > 3 {
            cache.pop_front();
        }
        Ok(())
    })?;
    Ok((graph, report))
}
pub(crate) fn forget_prepared(input: &str) -> Result<(), String> {
    PREPARED_INPUTS.with(|cache| {
        cache
            .try_borrow_mut()
            .map_err(|_| "Dataset preparation cache is busy".to_string())?
            .retain(|(source, _, _)| source != input);
        Ok(())
    })
}
#[cfg(test)]
pub(crate) fn parses() -> u64 {
    PARSES.with(std::cell::Cell::get)
}
pub(crate) fn empty(diagnostics: Vec<Diagnostic>) -> GeneratedArtifacts {
    GeneratedArtifacts {
        layers: vec![],
        lineage: vec![],
        stages: vec![],
        diagnostics,
        semantic: None,
        semantic_conformance: "incomplete".into(),
        brick: None,
        scene: None,
        svg: None,
        fdd: None,
        cdl: None,
    }
}
pub(crate) fn artifacts(
    graph: &Graph,
    semantic: s223_shacl::SemanticReport,
    hints: Option<&ProjectDocument>,
) -> GeneratedArtifacts {
    artifacts_profile(graph, semantic, hints, true)
}
pub(crate) fn artifacts_profile(
    graph: &Graph,
    semantic: s223_shacl::SemanticReport,
    hints: Option<&ProjectDocument>,
    include_stages: bool,
) -> GeneratedArtifacts {
    let mut diagnostics = semantic
        .issues
        .iter()
        .map(|i| Diagnostic {
            layer: None,
            code: i.code.clone(),
            severity: match i.severity.rsplit('#').next() {
                Some("Warning") => Severity::Warning,
                Some("Info") => Severity::Info,
                _ => Severity::Error,
            },
            message: i.message.clone(),
            targets: vec![i.focus.clone()],
        })
        .collect::<Vec<_>>();
    // Only static projections are cached. Control always reads the current
    // dataset, including the current S231 parameters and bindings.
    let static_layers = crate::static_layers::generate(graph, hints);
    diagnostics.extend(static_layers.diagnostics);
    let (brick, scene, svg, fdd) = (
        static_layers.brick,
        static_layers.scene,
        static_layers.svg,
        static_layers.fdd,
    );
    let cdl = crate::optional_controls::generate(graph, &mut diagnostics);
    let output = GeneratedArtifacts {
        diagnostics,
        semantic_conformance: crate::generated_api::conformance_label(&semantic).into(),
        semantic: Some(semantic),
        brick,
        scene,
        svg,
        fdd,
        cdl,
        layers: vec![],
        lineage: vec![],
        stages: vec![],
    };
    if include_stages {
        crate::layer_manifest::complete(graph, output)
    } else {
        crate::layer_stages::current(graph, output)
    }
}
/// Generate artifacts from standalone inferred S223, retaining semantic findings.
/// The optional JSON hint document supplies coordinates/routes only; sourceProject is ignored.
#[wasm_bindgen]
pub fn generate_from_graph(input: &str, layout_hints_json: &str) -> String {
    let hints = if layout_hints_json.trim().is_empty() {
        None
    } else {
        match pid_model::parse(layout_hints_json) {
            Ok(v) => Some(v),
            Err(e) => {
                return serde_json::to_string(&empty(vec![diagnostic("InvalidLayoutHints", e)]))
                    .unwrap()
            }
        }
    };
    let output = match prepare(input) {
        Ok((g, s)) => artifacts(&g, s, hints.as_ref()),
        Err(d) => empty(vec![d]),
    };
    serde_json::to_string(&output).expect("graph artifacts serialize")
}
fn primary_diagnostic(errors: Vec<Diagnostic>, operation: &str) -> Diagnostic {
    errors.into_iter().next().unwrap_or_else(|| {
        diagnostic(
            "MissingFailureDiagnostic",
            format!("{operation} failed without a diagnostic"),
        )
    })
}
fn simulation_failure(error: &Diagnostic) -> String {
    serde_json::json!({"manifest":null,"injectedFaults":[],"series":[],"result":null,"diagnostics":[error],"semantic":null,"semanticConformance":"incomplete"}).to_string()
}
/// Simulate topology and controls from an inferred S223 dataset, without editor source JSON.
#[wasm_bindgen]
pub fn simulate_from_graph(input: &str, request_json: &str) -> String {
    let failure = |error| simulation_failure(&error);
    let (graph, semantic) = match prepare(input) {
        Ok(v) => v,
        Err(d) => return failure(d),
    };
    let status = crate::generated_api::conformance_label(&semantic).to_owned();
    if !crate::semantic_report_usable(&semantic) {
        return serde_json::to_string(&SimulationEnvelope {
            manifest: None,
            injected_faults: vec![],
            series: vec![],
            result: None,
            diagnostics: vec![diagnostic(
                "SemanticPrerequisite",
                "Simulation requires a complete applicable graph without violation findings",
            )],
            semantic: Some(semantic),
            semantic_conformance: status,
        })
        .unwrap();
    }
    let projection = match pid_model::project_graph(&graph, None) {
        Ok(p) => p,
        Err(d) => return failure(primary_diagnostic(d, "Graph projection")),
    };
    let request: s223_plant_sim::SimulationRequest = match serde_json::from_str(request_json) {
        Ok(v) => v,
        Err(e) => return failure(diagnostic("InvalidSimulationRequest", e.to_string())),
    };
    if !projection.control_diagnostics.is_empty() {
        return serde_json::json!({"series":[],"result":null,"diagnostics":projection.control_diagnostics,"semantic":semantic,"semanticConformance":status,"injectedFaults":[]}).to_string();
    }
    let request = crate::simulation_context::for_projection(&projection, request);
    let manifest = crate::layer_simulation::actual(&graph, &projection, &request);
    let injected_faults = crate::layer_context::faults(&graph, &request);
    let request = match request.for_projection(&projection) {
        Ok(request) => request,
        Err(errors) => return failure(primary_diagnostic(errors, "Simulation assumptions")),
    };
    let mut observer = crate::simulation_progress::observer(&projection, request.duration_seconds);
    let mut output = match s223_plant_sim::simulate_validated_with_progress(
        &projection.document,
        &projection.graph,
        request,
        &mut observer,
    ) {
        Ok(mut result) => {
            let series = crate::generated_api::trace_series(&projection.document, &result);
            result.restore_source_ids(&projection);
            SimulationEnvelope {
                manifest: None,
                injected_faults,
                series,
                diagnostics: result.diagnostics.clone(),
                result: Some(result),
                semantic: Some(semantic),
                semantic_conformance: status,
            }
        }
        Err(mut d) => {
            for diagnostic in &mut d {
                for target in &mut diagnostic.targets {
                    *target = projection.source_iri(target);
                }
            }
            SimulationEnvelope {
                manifest: None,
                injected_faults: vec![],
                series: vec![],
                result: None,
                diagnostics: d,
                semantic: Some(semantic),
                semantic_conformance: status,
            }
        }
    };
    output.manifest = Some(manifest);
    if let Some(manifest) = output.manifest.as_mut() {
        crate::layer_manifest::diagnostics(manifest, &output.diagnostics);
        crate::layer_requirements::finish(&graph, manifest);
    }
    simulation_json(&projection, &output)
}

/// Identity projections already expose source IRIs. Avoid materializing and
/// deserializing the complete physical trace just to perform no substitutions.
/// Imported resource mappings retain the original restoration path.
pub(crate) fn simulation_json(
    projection: &pid_model::GraphProjection,
    output: &SimulationEnvelope,
) -> String {
    let result = if projection
        .resources
        .iter()
        .all(|(internal, source)| internal == source)
    {
        serde_json::to_string(output)
    } else {
        serde_json::to_value(output).and_then(|mut value| {
            projection.restore_json(&mut value);
            serde_json::from_value::<SimulationEnvelope>(value)
                .and_then(|restored| serde_json::to_string(&restored))
        })
    };
    result.unwrap_or_else(|error| {
        simulation_failure(&diagnostic("SimulationSerialization", error.to_string()))
    })
}

/// Export graph-derived Brick RDF after complete, applicable evaluation without violations.
/// Warning/Info findings and the exact all-severity conformance result remain reported.
#[wasm_bindgen]
pub fn export_brick(input: &str) -> Result<String, String> {
    let (graph, report) = prepare(input).map_err(|d| serde_json::to_string(&d).unwrap())?;
    if !report.complete
        || !report.applicable
        || report
            .issues
            .iter()
            .any(|i| i.severity == "http://www.w3.org/ns/shacl#Violation")
    {
        return Err("Brick export requires complete, applicable S223 evaluation without violations; inspect the semantic report".into());
    }
    let artifact =
        brick_view::generate_graph(&graph).map_err(|d| serde_json::to_string(&d).unwrap())?;
    if artifact
        .diagnostics
        .iter()
        .any(|d| d.severity == Severity::Error)
    {
        return Err(serde_json::to_string(&artifact.diagnostics).unwrap());
    }
    Ok(artifact.turtle)
}
