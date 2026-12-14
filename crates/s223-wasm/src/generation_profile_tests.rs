//! Isolated sixth-review generation profiling; never writes historical fifth-pass receipts.
use super::*;
use std::time::Instant;
fn phase<T>(name: &str, run: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = run();
    eprintln!("GENERATION_PHASE {name} {}us", start.elapsed().as_micros());
    result
}
#[test]
#[ignore = "manual frozen-model sixth-pass generation profile"]
fn frozen_generation_profile() {
    let path = std::env::var("S223_PROFILE_DOCUMENT").expect("explicit frozen input path");
    let document = std::fs::read_to_string(path).unwrap();
    let compiled: serde_json::Value = phase("compile_project", || {
        serde_json::from_str(&compile_project(&document)).unwrap()
    });
    let (graph, report) = phase("prepare", || {
        graph_api::prepare(compiled["dataset"].as_str().unwrap()).unwrap()
    });
    let mut output = graph_api::empty(vec![]);
    output.semantic_conformance = generated_api::conformance_label(&report).into();
    output.semantic = Some(report);
    output.brick = phase("brick", || {
        Some(brick_view::generate_graph(&graph).unwrap())
    });
    output.scene = phase("scene", || {
        Some(s223_graphics::generate_graph(&graph, None).unwrap())
    });
    output.svg = phase("svg", || output.scene.as_ref().map(s223_graphics::to_svg));
    output.fdd = phase("fdd", || Some(s223_fdd::generate_graph(&graph).unwrap()));
    output.cdl = phase("cdl", || {
        crate::optional_controls::generate(&graph, &mut output.diagnostics)
    });
    let (layers, consumers) = phase("manifests", || layer_manifest::build(&graph, &output));
    output.layers = layers;
    output.lineage = phase("lineage", || {
        layer_lineage::joined(&output.layers, &output, &consumers)
    });
    let projection = pid_model::project_graph(&graph, None).unwrap();
    phase("control_manifest_alone", || {
        let mut layer = layer_manifest::layer("control", "Control");
        let mut index = layer_resources::ReadIndex::new(&graph);
        layer_control::apply(&graph, &projection, &output, &mut layer, &mut index);
    });
    phase("simulation_manifest_alone", || {
        let mut layer = layer_manifest::layer("simulation", "Simulation");
        let mut index = layer_resources::ReadIndex::new(&graph);
        layer_simulation::apply(&projection, &mut layer, &mut index, &mut vec![]);
    });
    if let Ok(path) = std::env::var("S223_PROFILE_OUTPUT") {
        std::fs::write(path, serde_json::to_string(&output).unwrap()).unwrap();
    }
}

#[test]
#[ignore = "manual isolated compile-stage performance review"]
fn compile_stage_profile() {
    let path = std::env::var("S223_PROFILE_DOCUMENT").expect("explicit frozen input path");
    let text = std::fs::read_to_string(path).unwrap();
    let document = phase("parse", || pid_model::parse(&text).unwrap());
    let (document, refresh) = phase("refresh", || project_refresh::refresh(document));
    let graph = phase("compile_layers", || {
        pid_model::compile_layers(&document).unwrap()
    });
    let (graph, report) = phase("semantic_prepare", || {
        prepared_model::prepare(&graph).unwrap()
    });
    let mut diagnostics = phase("validate_document_again", || pid_model::validate(&document));
    diagnostics.extend(refresh);
    diagnostics.extend(phase("semantic_diagnostics", || {
        generated_api::semantic_diagnostics(&document, &report)
    }));
    phase("qualify", || {
        project_refresh::qualify(&document, &mut diagnostics)
    });
    let dataset = phase("serialize_dataset", || graph.to_trig().unwrap());
    let turtle = phase("serialize_turtle", || graph.to_turtle().unwrap());
    let output = phase("serialize_envelope", || {
        serde_json::json!({"document":document,"diagnostics":diagnostics,"dataset":dataset,"turtle":turtle,"semantic":report}).to_string()
    });
    if let Ok(path) = std::env::var("S223_PROFILE_OUTPUT") {
        std::fs::write(path, output).unwrap();
    }
}
