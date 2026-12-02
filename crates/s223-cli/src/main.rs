//! Reproducible native entry point for project and RDF checks.
use std::{env, fs, process};

fn run() -> Result<bool, String> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    if !(arguments.len() == 2 || (arguments.len() == 3 && arguments[0] == "simulate-project")) {
        return Err("usage: s223-cli <validate-project|compile-project|generate-project|import-turtle|normalize-project|turtle-to-jsonld|jsonld-to-turtle|simulate-project> <file> [simulation-request-file]".into());
    }
    let input = fs::read_to_string(&arguments[1]).map_err(|error| error.to_string())?;
    match arguments[0].as_str() {
        "validate-project" => {
            let project = pid_model::parse(&input)?;
            let diagnostics = pid_model::validate(&project);
            println!(
                "{}",
                serde_json::to_string_pretty(&diagnostics).map_err(|e| e.to_string())?
            );
            Ok(!diagnostics
                .iter()
                .any(|d| d.severity == pid_model::Severity::Error))
        }
        "compile-project" => {
            let project = pid_model::parse(&input)?;
            let graph =
                pid_model::compile(&project).map_err(|d| serde_json::to_string(&d).unwrap())?;
            println!("{}", graph.to_turtle().map_err(|e| e.to_string())?);
            Ok(true)
        }
        "generate-project" => {
            let output = s223_wasm::generate_artifacts(&input);
            let value: serde_json::Value =
                serde_json::from_str(&output).map_err(|e| e.to_string())?;
            println!("{output}");
            Ok(!value["diagnostics"]
                .as_array()
                .is_some_and(|d| d.iter().any(|item| item["severity"] == "error")))
        }
        "simulate-project" => {
            let request = fs::read_to_string(&arguments[2]).map_err(|e| e.to_string())?;
            let output = s223_wasm::simulate_project(&input, &request);
            let value: serde_json::Value =
                serde_json::from_str(&output).map_err(|e| e.to_string())?;
            println!("{output}");
            Ok(!value["result"].is_null())
        }
        "import-turtle" => {
            let imported = pid_model::import_turtle(&input);
            println!(
                "{}",
                serde_json::to_string_pretty(&imported).map_err(|e| e.to_string())?
            );
            Ok(imported.turtle.is_some())
        }
        "normalize-project" => {
            println!("{}", pid_model::migrate(&input)?);
            Ok(true)
        }
        "turtle-to-jsonld" | "jsonld-to-turtle" => {
            let graph = s223_rdf::Graph::new().map_err(|e| e.to_string())?;
            let output = if arguments[0] == "turtle-to-jsonld" {
                graph.load_turtle(&input).and_then(|_| graph.to_jsonld())
            } else {
                graph.load_jsonld(&input).and_then(|_| graph.to_turtle())
            };
            println!("{}", output.map_err(|e| e.to_string())?);
            Ok(true)
        }
        _ => Err(format!("unknown command: {}", arguments[0])),
    }
}
fn main() {
    match run() {
        Ok(true) => {}
        Ok(false) => process::exit(1),
        Err(error) => {
            eprintln!("{error}");
            process::exit(2);
        }
    }
}
