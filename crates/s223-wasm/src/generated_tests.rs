#[test]
fn reference_generates_artifacts_and_fdd_evaluation_without_domain_logic_in_js() {
    let fixture = include_str!("../../../examples/single-duct-vav.json");
    let output: serde_json::Value =
        serde_json::from_str(&super::generate_artifacts(fixture)).unwrap();
    assert!(
        output["scene"]["symbols"]
            .as_array()
            .is_some_and(|a| !a.is_empty()),
        "{output}"
    );
    assert_eq!(output["scene"]["lines"].as_array().unwrap().len(), 11);
    assert!(output["svg"].as_str().unwrap().contains("<svg"));
    assert!(output["brick"]["entities"]
        .as_array()
        .is_some_and(|a| !a.is_empty()));
    assert_eq!(output["fdd"]["rules"].as_array().unwrap().len(), 1);
    assert!(
        output["cdl"]["cxfJson"].is_string(),
        "{}",
        output["diagnostics"]
    );
    assert!(output["cdl"]["modelica"].is_string());
    let rules = output["fdd"]["rules"].to_string();
    let missing: serde_json::Value =
        serde_json::from_str(&super::evaluate_fdd(&rules, "[]")).unwrap();
    assert_eq!(missing["results"][0]["state"], "unknown");
    let rule = &output["fdd"]["rules"][0];
    let series = serde_json::json!([{"propertyId":rule["propertyId"],"unitIri":rule["unitIri"],"samples":[{"timestamp":0,"value":2},{"timestamp":30,"value":3},{"timestamp":60,"value":4}]}]);
    let fault: serde_json::Value =
        serde_json::from_str(&super::evaluate_fdd(&rules, &series.to_string())).unwrap();
    assert_eq!(fault["results"][0]["state"], "fault");
}

#[test]
fn invalid_project_never_emits_any_generated_artifact() {
    let result: serde_json::Value = serde_json::from_str(&super::generate_artifacts("{")).unwrap();
    for name in ["brick", "scene", "svg", "fdd", "cdl"] {
        assert!(result[name].is_null());
    }
    assert!(!result["diagnostics"].as_array().unwrap().is_empty());
}

#[test]
fn inferred_project_export_recovers_only_after_full_closure_match() {
    let source = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let asserted = pid_model::compile(&source).unwrap();
    let report = s223_shacl::Engine::official()
        .unwrap()
        .validate_infer(&asserted)
        .unwrap();
    assert!(report.complete && report.applicable);
    let imported: serde_json::Value =
        serde_json::from_str(&super::import_turtle(&report.model_turtle)).unwrap();
    assert!(imported["project"].is_object(), "{imported}");
    assert!(
        imported["diagnostics"].as_array().unwrap().is_empty(),
        "{imported}"
    );
    assert!(super::same_rdf_graph(
        imported["semantic"]["modelTurtle"].as_str().unwrap(),
        &report.model_turtle
    ));
}
