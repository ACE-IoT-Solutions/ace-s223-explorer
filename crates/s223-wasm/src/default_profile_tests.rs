//! Explicit performance probe of the actual generated default, not a reduced fixture.
use super::*;
#[test]
#[ignore = "manual full-default stage profiling"]
fn profile_generated_default_stages() {
    let start = std::time::Instant::now();
    let document =
        pid_model::parse(include_str!("../../../examples/guideline36-two-zone.json")).unwrap();
    eprintln!("parse_ms={}", start.elapsed().as_millis());
    let start = std::time::Instant::now();
    let (document, _) = project_refresh::refresh(document);
    eprintln!("refresh_ms={}", start.elapsed().as_millis());
    let start = std::time::Instant::now();
    let validated = pid_model::validate(&document);
    eprintln!(
        "validate_ms={} diagnostics={}",
        start.elapsed().as_millis(),
        validated.len()
    );
    let start = std::time::Instant::now();
    let graph = pid_model::compile_layers(&document).unwrap();
    eprintln!(
        "compile_layers_ms={} quads={}",
        start.elapsed().as_millis(),
        graph.store().iter().count()
    );
    let start = std::time::Instant::now();
    let pure = prepared_model::pure(&graph).unwrap();
    eprintln!(
        "pure_ms={} quads={}",
        start.elapsed().as_millis(),
        pure.store().iter().count()
    );
    let start = std::time::Instant::now();
    let engine = s223_shacl::Engine::official().unwrap();
    eprintln!("engine_load_ms={}", start.elapsed().as_millis());
    let start = std::time::Instant::now();
    let report = engine.validate_infer(&pure).unwrap();
    eprintln!(
        "semantic_ms={} issues={}",
        start.elapsed().as_millis(),
        report.issues.len()
    );
    std::fs::write(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../verification/fifth-pass/g36/default-semantic-issues.json"),
        serde_json::to_string_pretty(&report.issues).unwrap(),
    )
    .unwrap();
}

#[test]
#[ignore = "manual full-default artifact stage profiling"]
fn profile_generated_artifact_stages() {
    let project = include_str!("../../../examples/guideline36-two-zone.json");
    let compiled: serde_json::Value = serde_json::from_str(&compile_project(project)).unwrap();
    let start = std::time::Instant::now();
    let (graph, report) = graph_api::prepare(compiled["dataset"].as_str().unwrap()).unwrap();
    eprintln!("artifact_prepare_ms={}", start.elapsed().as_millis());
    let mut output = graph_api::empty(vec![]);
    output.semantic = Some(report);
    output.semantic_conformance = "official-shacl-conforms".into();
    let start = std::time::Instant::now();
    output.brick = Some(brick_view::generate_graph(&graph).unwrap());
    eprintln!("artifact_brick_ms={}", start.elapsed().as_millis());
    let start = std::time::Instant::now();
    output.scene = Some(s223_graphics::generate_graph(&graph, None).unwrap());
    eprintln!("artifact_scene_ms={}", start.elapsed().as_millis());
    let start = std::time::Instant::now();
    output.fdd = Some(s223_fdd::generate_graph(&graph).unwrap());
    eprintln!("artifact_fdd_ms={}", start.elapsed().as_millis());
    let start = std::time::Instant::now();
    let control = s223_cdl::generate_graph(&graph).unwrap();
    eprintln!("artifact_control_ms={}", start.elapsed().as_millis());
    output.cdl = Some(CdlArtifact {
        cxf_json: control.cxf_json,
        modelica: control.modelica,
        bindings: control.bindings,
    });
    let start = std::time::Instant::now();
    output.layers = layer_manifest::manifests(&graph, &output);
    eprintln!("artifact_manifests_ms={}", start.elapsed().as_millis());
    let start = std::time::Instant::now();
    let output = layer_manifest::complete(&graph, output);
    eprintln!(
        "artifact_stages_ms={} stages={}",
        start.elapsed().as_millis(),
        output.stages.len()
    );
}
