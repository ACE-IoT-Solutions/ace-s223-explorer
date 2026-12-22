//! Reproducible native entry point for project and RDF checks.
use std::{env, fs, process};

fn run() -> Result<bool, String> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    let valid = match arguments.first().map(String::as_str) {
        Some(
            "simulate-project"
            | "simulate-graph"
            | "simulate-controls"
            | "simulate-controls-graph"
            | "simulate-thermal-graph",
        ) => arguments.len() == 3,
        Some("generate-brick") => (2..=3).contains(&arguments.len()),
        _ => arguments.len() == 2,
    };
    if !valid {
        return Err("usage: s223-cli <validate-project|validate-turtle|compile-project|compile-asserted|compile-dataset|generate-project|generate-graph|generate-brick|simulate-graph|simulate-controls|simulate-controls-graph|import-turtle|normalize-project|turtle-to-jsonld|jsonld-to-turtle|simulate-project> <file> [simulation-request-file]".into());
    }
    let input = fs::read_to_string(&arguments[1]).map_err(|error| error.to_string())?;
    match arguments[0].as_str() {
        "validate-project" => {
            // Use the identical layer-aware preparation boundary as browser
            // compilation; named S231/application context is not foreign RDF.
            let output: serde_json::Value =
                serde_json::from_str(&s223_wasm::compile_project(&input))
                    .map_err(|e| e.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&output["diagnostics"]).map_err(|e| e.to_string())?
            );
            Ok(output["semantic"]["conforms"] == true
                && output["semantic"]["complete"] == true
                && output["semantic"]["applicable"] == true
                && !output["diagnostics"]
                    .as_array()
                    .is_some_and(|items| items.iter().any(|d| d["severity"] == "error")))
        }
        "validate-turtle" => {
            let graph = match s223_rdf::Graph::new()
                .and_then(|graph| graph.load_turtle(&input).map(|_| graph))
            {
                Ok(graph) => graph,
                Err(error) => {
                    println!(
                        "{}",
                        serde_json::json!({"diagnostics":[{"code":"InvalidTurtle","severity":"error","message":error.to_string(),"targets":[]}],"semantic":null,"semanticConformance":"incomplete"})
                    );
                    return Ok(false);
                }
            };
            let report = s223_shacl::Engine::official()
                .and_then(|engine| engine.validate_infer(&graph))
                .map_err(|e| e.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(report.conforms && report.complete && report.applicable)
        }
        "compile-asserted" | "compile-dataset" => {
            let project = pid_model::parse(&input)?;
            let graph =
                pid_model::compile(&project).map_err(|d| serde_json::to_string(&d).unwrap())?;
            if arguments[0] == "compile-asserted" {
                println!("{}", graph.to_turtle().map_err(|e| e.to_string())?);
            } else {
                println!("{}", graph.to_trig().map_err(|e| e.to_string())?);
            }
            Ok(true)
        }
        "compile-project" => {
            let output: serde_json::Value =
                serde_json::from_str(&s223_wasm::compile_project(&input))
                    .map_err(|e| e.to_string())?;
            if let Some(turtle) = output["turtle"].as_str() {
                println!("{turtle}");
                Ok(true)
            } else {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&output).map_err(|e| e.to_string())?
                );
                Ok(false)
            }
        }
        "generate-brick" => {
            let turtle = s223_wasm::export_brick(&input)?;
            if let Some(destination) = arguments.get(2) {
                fs::write(destination, turtle).map_err(|e| e.to_string())?;
            } else {
                println!("{turtle}");
            }
            Ok(true)
        }
        "generate-graph" => {
            let output = s223_wasm::generate_from_graph(&input, "");
            let value: serde_json::Value =
                serde_json::from_str(&output).map_err(|e| e.to_string())?;
            println!("{output}");
            Ok(value["semantic"]["complete"] == true
                && value["semantic"]["applicable"] == true
                && !value["diagnostics"]
                    .as_array()
                    .is_some_and(|items| items.iter().any(|item| item["severity"] == "error")))
        }
        "simulate-thermal-graph" | "simulate-graph" => {
            let request = fs::read_to_string(&arguments[2]).map_err(|e| e.to_string())?;
            let output = if arguments[0] == "simulate-thermal-graph" {
                s223_wasm::simulate_thermal_from_graph(&input, &request)
            } else {
                s223_wasm::simulate_from_graph(&input, &request)
            };
            let value: serde_json::Value =
                serde_json::from_str(&output).map_err(|e| e.to_string())?;
            println!("{output}");
            Ok(!value["result"].is_null())
        }
        "generate-project" => {
            let output = s223_wasm::generate_artifacts(&input);
            let value: serde_json::Value =
                serde_json::from_str(&output).map_err(|e| e.to_string())?;
            println!("{output}");
            Ok(value["semantic"]["complete"] == true
                && value["semantic"]["applicable"] == true
                && !value["diagnostics"]
                    .as_array()
                    .is_some_and(|d| d.iter().any(|item| item["severity"] == "error")))
        }
        "simulate-controls" | "simulate-controls-graph" => {
            let request = fs::read_to_string(&arguments[2]).map_err(|e| e.to_string())?;
            let output = if arguments[0] == "simulate-controls" {
                s223_wasm::simulate_controls_project(&input, &request)
            } else {
                s223_wasm::simulate_controls_from_graph(&input, &request)
            };
            let value: serde_json::Value =
                serde_json::from_str(&output).map_err(|e| e.to_string())?;
            println!("{output}");
            Ok(!value["result"].is_null())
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
            let imported: serde_json::Value =
                serde_json::from_str(&s223_wasm::import_turtle(&input))
                    .map_err(|e| e.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&imported).map_err(|e| e.to_string())?
            );
            Ok(imported["turtle"].is_string())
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
                convert_jsonld_to_turtle(&graph, &input)
            };
            println!("{}", output.map_err(|e| e.to_string())?);
            Ok(true)
        }
        _ => Err(format!("unknown command: {}", arguments[0])),
    }
}
fn convert_jsonld_to_turtle(
    graph: &s223_rdf::Graph,
    input: &str,
) -> Result<String, s223_rdf::RdfError> {
    graph.load_jsonld(input)?;
    let quads = graph
        .store()
        .iter()
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| s223_rdf::RdfError::Operation(error.to_string()))?;
    if quads.iter().any(|quad| !quad.graph_name.is_default_graph()) {
        return Err(s223_rdf::RdfError::Operation(
            "jsonld-to-turtle refuses named graphs because Turtle would drop dataset graph names"
                .into(),
        ));
    }
    graph.to_turtle()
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jsonld_named_graph_conversion_rejects_dataset_loss() {
        let graph = s223_rdf::Graph::new().unwrap();
        let input = r#"{"@id":"urn:g","@graph":[{"@id":"urn:s","urn:p":{"@id":"urn:o"}}]}"#;
        let error = convert_jsonld_to_turtle(&graph, input).unwrap_err();
        assert!(error.to_string().contains("named graphs"));
    }
}
