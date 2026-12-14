//! Run the actual public model/plant/APAR pipeline without replacing controller blocks.
use std::{env, fs, process};
#[path = "../src/trace_series.rs"]
mod trace_series;
fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 3 {
        eprintln!("usage: closed-loop-apar project.json plant-request.json apar-parameters.json");
        process::exit(2)
    }
    let project = fs::read_to_string(&args[0]).expect("project");
    let request = fs::read_to_string(&args[1]).expect("physical request");
    let parameters = fs::read_to_string(&args[2]).expect("APAR parameters");
    if env::var_os("S223_DIRECT_PROJECT").is_some() {
        let document = pid_model::parse(&project).unwrap();
        let asserted = pid_model::compile(&document).unwrap();
        let report = s223_shacl::Engine::official()
            .unwrap()
            .validate_infer(&asserted)
            .unwrap();
        assert!(
            report.complete && report.applicable && report.conforms,
            "{:?}",
            report.issues
        );
        let graph = s223_rdf::Graph::new().unwrap();
        graph.load_turtle(&report.model_turtle).unwrap();
        let request = serde_json::from_str(&request).unwrap();
        let result = s223_plant_sim::simulate_validated(&document, &graph, request).unwrap();
        let instances = s223_fdd::generate_apar(&graph).unwrap();
        let series = trace_series::trace_series(&document, &result);
        let parameters = serde_json::from_str(&parameters).unwrap();
        let evaluation = s223_fdd::evaluate_apar(&instances, &series, &parameters);
        println!(
            "{}",
            serde_json::json!({"scope":"actual native ProjectDocument plant with official inferred graph, actual shared trace adapter and APAR evaluator","simulation":{"result":result,"series":series},"instances":instances,"evaluation":evaluation})
        );
        return;
    }
    let generated: serde_json::Value =
        serde_json::from_str(&s223_wasm::generate_artifacts(&project)).expect("artifacts");
    let simulation: serde_json::Value =
        serde_json::from_str(&s223_wasm::simulate_project(&project, &request)).expect("simulation");
    if simulation["result"].is_null() {
        println!("{}", simulation);
        process::exit(1)
    }
    let instances = generated["fdd"]["aparInstances"].to_string();
    let evaluation: serde_json::Value = serde_json::from_str(&s223_wasm::evaluate_apar(
        &instances,
        &simulation["series"].to_string(),
        &parameters,
    ))
    .expect("APAR");
    println!(
        "{}",
        serde_json::json!({"simulation":simulation,"instances":generated["fdd"]["aparInstances"],"evaluation":evaluation,"artifactDiagnostics":generated["diagnostics"]})
    );
}
