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
    assert!(output["fdd"]["rules"].as_array().unwrap().is_empty());
    assert_eq!(output["fdd"]["aparInstances"].as_array().unwrap().len(), 1);
    assert!(
        output["cdl"]["cxfJson"].is_string(),
        "{}",
        output["diagnostics"]
    );
    assert!(output["cdl"]["modelica"].is_string());
    let instances = output["fdd"]["aparInstances"].to_string();
    let result: serde_json::Value =
        serde_json::from_str(&super::evaluate_apar(&instances, "[]", "{}")).unwrap();
    assert_eq!(result["results"].as_array().unwrap().len(), 28);
    assert!(result["results"]
        .as_array()
        .unwrap()
        .iter()
        .all(|r| r["applicability"] != "applicable"));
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
    let inferred = s223_rdf::Graph::new().unwrap();
    inferred.load_turtle(&report.model_turtle).unwrap();
    inferred.copy_named_from(&asserted).unwrap();
    let imported: serde_json::Value =
        serde_json::from_str(&super::import_turtle(&inferred.to_trig().unwrap())).unwrap();
    assert!(imported["project"].is_object(), "{imported}");
    assert!(
        imported["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .all(|diagnostic| diagnostic["severity"] == "info"),
        "{imported}"
    );
    assert!(super::same_rdf_graph(
        imported["semantic"]["modelTurtle"].as_str().unwrap(),
        &report.model_turtle
    ));
}

#[test]
fn wasm_import_plain_export_and_published_a2_are_editable_and_preserve_rdf() {
    let source = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let plain = pid_model::compile(&source).unwrap().to_turtle().unwrap();
    let foreign = format!("{plain}\nGRAPH <urn:foreign:graph> {{ <urn:foreign:s> <urn:foreign:p> [ <urn:foreign:q> \"preserved\" ] }}");
    for input in [
        plain,
        include_str!("../../../verification/corpus/open223-g36-A-2.ttl").to_string(),
        foreign,
    ] {
        let output: serde_json::Value =
            serde_json::from_str(&super::import_turtle(&input)).unwrap();
        assert!(output["project"].is_object(), "{}", output["diagnostics"]);
        assert!(!output["project"]["rdfSource"].is_null());
        let doc: pid_model::ProjectDocument =
            serde_json::from_value(output["project"].clone()).unwrap();
        let compiled = pid_model::compile(&doc).unwrap();
        let original = s223_rdf::Graph::new().unwrap();
        original.load_trig(&input).unwrap();
        assert!(super::same_import_dataset(&compiled, &original));
        if input.contains("urn:foreign:graph") {
            assert!(
                output["dataset"]
                    .as_str()
                    .is_some_and(|s| s.contains("urn:foreign:graph")),
                "{output}"
            );
        } else {
            assert_eq!(output["semantic"]["complete"], true, "{output}");
        }
    }
}

#[test]
fn wasm_import_conflicting_retained_scalar_is_readonly_with_complete_dataset() {
    let source = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let plain = pid_model::compile(&source).unwrap().to_turtle().unwrap();
    let input=format!("{plain}\n<urn:pid:reference-vav:port:fan:air-in> <http://data.ashrae.org/standard223#hasMedium> <http://data.ashrae.org/standard223#Fluid-Water> .");
    let output: serde_json::Value = serde_json::from_str(&super::import_turtle(&input)).unwrap();
    assert!(output["project"].is_null());
    assert!(output["dataset"].is_string());
    assert!(output["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .any(|d| d["code"] == "RdfEditingUnavailable"
            && d["message"]
                .as_str()
                .is_some_and(|m| m.contains("Multiple hasMedium"))));
}

#[test]
fn compiled_editable_trig_restores_exact_authoring_document_not_a_reprojected_layout() {
    let mut source =
        pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    source.equipment[0].layout = pid_model::Point { x: 80.0, y: 30.0 };
    source.equipment[0].roles = None;
    source.equipment[0].ports[0].is_boundary = Some(true);
    let source = pid_model::parse(&pid_model::stable_json(&source).unwrap()).unwrap();
    let exported: serde_json::Value = serde_json::from_str(&super::compile_project(
        &serde_json::to_string(&source).unwrap(),
    ))
    .unwrap();
    let dataset = exported["dataset"]
        .as_str()
        .unwrap_or_else(|| panic!("{}", exported["diagnostics"]));
    let imported: serde_json::Value = serde_json::from_str(&super::import_turtle(dataset)).unwrap();
    let restored: pid_model::ProjectDocument = serde_json::from_value(imported["project"].clone())
        .unwrap_or_else(|e| panic!("{e}: {}", imported["diagnostics"]));
    assert_eq!(restored, source);
    assert!(
        imported["diagnostics"].as_array().unwrap().is_empty(),
        "{}",
        imported["diagnostics"]
    );
}
