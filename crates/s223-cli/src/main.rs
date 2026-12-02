//! Reproducible native entry point for project and RDF checks.
use std::{env, fs, process};

fn run() -> Result<bool, String> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    if !(arguments.len() == 2 || (arguments.len() == 3 && arguments[0] == "simulate-project")) {
        return Err("usage: s223-cli <validate-project|validate-turtle|compile-project|generate-project|import-turtle|normalize-project|turtle-to-jsonld|jsonld-to-turtle|simulate-project> <file> [simulation-request-file]".into());
    }
    let input = fs::read_to_string(&arguments[1]).map_err(|error| error.to_string())?;
    match arguments[0].as_str() {
        "validate-project" => {
            let project = match pid_model::parse(&input) {
                Ok(project) => project,
                Err(message) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&[pid_model::Diagnostic {
                            code: "InvalidProject".into(),
                            severity: pid_model::Severity::Error,
                            message,
                            targets: vec![]
                        }])
                        .map_err(|e| e.to_string())?
                    );
                    return Ok(false);
                }
            };
            let graph = match pid_model::compile(&project) {
                Ok(graph) => graph,
                Err(diagnostics) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&diagnostics).map_err(|e| e.to_string())?
                    );
                    return Ok(false);
                }
            };
            let report = s223_shacl::Engine::official()
                .and_then(|engine| engine.validate_infer(&graph))
                .map_err(|e| e.to_string())?;
            let mut diagnostics = pid_model::validate(&project);
            diagnostics.extend(s223_wasm::semantic_diagnostics_for_cli(&project, &report));
            println!(
                "{}",
                serde_json::to_string_pretty(&diagnostics).map_err(|e| e.to_string())?
            );
            Ok(report.conforms
                && report.complete
                && report.applicable
                && !diagnostics
                    .iter()
                    .any(|d| d.severity == pid_model::Severity::Error))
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
        "compile-project" => {
            let project = pid_model::parse(&input)?;
            let graph =
                pid_model::compile(&project).map_err(|d| serde_json::to_string(&d).unwrap())?;
            let report = s223_shacl::Engine::official()
                .and_then(|engine| engine.validate_infer(&graph))
                .map_err(|e| e.to_string())?;
            if !s223_wasm::semantic_report_usable(&report) {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
                );
                return Ok(false);
            }
            println!("{}", report.model_turtle);
            Ok(true)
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
