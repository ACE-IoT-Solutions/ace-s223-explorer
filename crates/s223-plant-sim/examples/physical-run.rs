//! Native physical-model probe independent of browser, CLI envelopes and SHACL runners.
use std::{env, fs, process};
fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 2 {
        eprintln!("usage: physical-run project.json request.json");
        process::exit(2)
    }
    let project = pid_model::parse(&fs::read_to_string(&args[0]).expect("project input"))
        .expect("typed project");
    let request: s223_plant_sim::SimulationRequest =
        serde_json::from_str(&fs::read_to_string(&args[1]).expect("request input"))
            .expect("typed request");
    match s223_plant_sim::simulate(&project, request) {
        Ok(result) => println!("{}", serde_json::to_string(&result).unwrap()),
        Err(diagnostics) => {
            println!("{}", serde_json::to_string(&diagnostics).unwrap());
            process::exit(1)
        }
    }
}
