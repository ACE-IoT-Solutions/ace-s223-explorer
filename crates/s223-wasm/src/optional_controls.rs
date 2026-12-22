use crate::CdlArtifact;
use pid_model::{Diagnostic, Severity};
pub(crate) fn generate(
    graph: &s223_rdf::Graph,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<CdlArtifact> {
    generate_mode(graph, diagnostics, true).0
}
pub(crate) fn generate_mode(
    graph: &s223_rdf::Graph,
    diagnostics: &mut Vec<Diagnostic>,
    exports: bool,
) -> (Option<CdlArtifact>, Option<String>) {
    // generate_graph performs projection and checks its diagnostics once.
    // Repeating that projection here made every workspace refresh pay twice.
    let has_functions = matches!(
        graph.query(&format!(
            "ASK {{ ?function a <{}Function> }}",
            s223_rdf::S223_NS
        )),
        Ok(s223_rdf::QueryResults::Boolean(true))
    );
    if !has_functions {
        diagnostics.push(Diagnostic{layer: None,code:"NoControlFunctions".into(),severity:Severity::Info,message:"No authored control Function is present; physical/semantic artifacts remain available".into(),targets:vec![]});
        return (None, None);
    }
    match if exports {
        s223_cdl::generate_graph(graph)
    } else {
        s223_cdl::metadata_graph(graph)
    } {
        Ok(control) => {
            let stamp = crate::stream_fingerprint::fingerprint(&control.document);
            (
                Some(CdlArtifact {
                    cxf_json: control.cxf_json,
                    modelica: control.modelica,
                    bindings: control.bindings,
                }),
                Some(stamp),
            )
        }
        Err(mut errors) => {
            diagnostics.append(&mut errors);
            (None, None)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_function_plants_retain_all_other_artifacts() {
        for input in [
            include_str!("../../../examples/chilled-water-plant.json"),
            include_str!("../../../examples/hot-water-plant.json"),
        ] {
            let output: serde_json::Value =
                serde_json::from_str(&crate::generate_artifacts(input)).unwrap();
            assert!(output["cdl"].is_null());
            for artifact in ["brick", "scene", "svg", "fdd"] {
                assert!(!output[artifact].is_null(), "{artifact}: {output}");
            }
            assert!(
                !output["diagnostics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["severity"] == "error"),
                "{output}"
            );
        }
    }
    #[test]
    fn present_unsupported_functions_keep_real_errors() {
        let graph = s223_rdf::Graph::new().unwrap();
        graph.load_turtle("@prefix s223:<http://data.ashrae.org/standard223#>. <urn:unknown> a s223:Function.").unwrap();
        let mut diagnostics = vec![];
        assert!(generate(&graph, &mut diagnostics).is_none());
        assert!(diagnostics.iter().any(|d| d.severity == Severity::Error));
    }
}
