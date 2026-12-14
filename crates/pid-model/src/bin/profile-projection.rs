//! Reproducible cold native RDF projection probe; input is never modified.
use std::{env, fs, time::Instant};
fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let text = fs::read_to_string(&args[0]).unwrap();
    let document = pid_model::parse(&text).unwrap();
    let graph = pid_model::compile_layers(&document).unwrap();
    let start = Instant::now();
    let result = pid_model::project_graph(&graph, None).unwrap();
    let cold = start.elapsed().as_micros();
    let start = Instant::now();
    let second = pid_model::project_graph(&graph, None).unwrap();
    let warm = start.elapsed().as_micros();
    assert_eq!(result.document, second.document);
    println!(
        "{}",
        serde_json::json!({"nativeColdProjectionMicroseconds":cold,"nativeCachedProjectionMicroseconds":warm,"inputQuads":graph.store().iter().count(),"functions":result.document.function_blocks.len(),"properties":result.document.properties.len()})
    );
    if let Some(output) = args.get(1) {
        let mut quads = result
            .graph
            .store()
            .iter()
            .map(|q| q.unwrap().to_string())
            .collect::<Vec<_>>();
        quads.sort();
        fs::write(output,serde_json::to_string(&serde_json::json!({"document":result.document,"resources":result.resources,"diagnostics":result.diagnostics,"controlDiagnostics":result.control_diagnostics,"quads":quads})).unwrap()).unwrap();
    }
}
