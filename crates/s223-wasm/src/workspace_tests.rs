//! Lazy native stage evidence must equal the original complete-generation contract.
use super::*;

#[test]
fn diagnostics_only_validation_matches_compile_without_export_roundtrips() {
    for source in [
        "",
        "{}",
        include_str!("../../../examples/single-duct-vav.json"),
        include_str!("../../../examples/guideline36-two-zone.json"),
    ] {
        let validation: serde_json::Value =
            serde_json::from_str(&validate_project(source)).unwrap();
        let compiled: serde_json::Value = serde_json::from_str(&compile_project(source)).unwrap();
        assert_eq!(validation, compiled["diagnostics"]);
    }
}

#[test]
fn additional_input_counts_exclude_supplied_defaults_and_follow_model_values() {
    let source = include_str!("../../../examples/guideline36-two-zone.json");
    let before: serde_json::Value = serde_json::from_str(&generate_artifacts(source)).unwrap();
    let layers = before["layers"].as_array().unwrap();
    let analytics = layers.iter().find(|l| l["id"] == "analytics").unwrap();
    assert_eq!(analytics["designerInputs"].as_array().unwrap().len(), 1);
    assert_eq!(analytics["designerInputs"][0]["key"], "coolingChangeoverC");
    for id in ["hmi", "brick", "simulation", "control"] {
        assert!(
            layers.iter().find(|l| l["id"] == id).unwrap()["designerInputs"]
                .as_array()
                .unwrap()
                .is_empty()
        );
    }
    let simulation = layers.iter().find(|l| l["id"] == "simulation").unwrap();
    assert_eq!(
        simulation["coverage"]["supported"],
        simulation["coverage"]["total"]
    );
    let mut document: serde_json::Value = serde_json::from_str(source).unwrap();
    document["properties"].as_array_mut().unwrap().push(serde_json::json!({"id":"training-changeover","owner":"ahu","name":"Cooling changeover temperature","quantityKind":"http://qudt.org/vocab/quantitykind/Temperature","unit":"http://qudt.org/vocab/unit/DEG_C","behavior":"value","value":"20"}));
    document["designValues"].as_array_mut().unwrap().push(serde_json::json!({"property":"training-changeover","keys":["urn:ace:s223-context:coolingChangeoverC"]}));
    let after: serde_json::Value =
        serde_json::from_str(&generate_artifacts(&document.to_string())).unwrap();
    assert!(after["layers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["id"] == "analytics")
        .unwrap()["designerInputs"]
        .as_array()
        .unwrap()
        .is_empty());
}
use serde_json::Value;
#[test]
fn lazy_workspace_current_layers_equal_complete_exports_and_native_stages_are_exact() {
    let project =
        pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap();
    let graph = pid_model::compile(&project).unwrap();
    let dataset = graph.to_trig().unwrap();
    let complete: Value = serde_json::from_str(&generate_from_graph(&dataset, "")).unwrap();
    let current: Value = serde_json::from_str(&generate_workspace_layers(&dataset, "")).unwrap();
    for key in [
        "brick",
        "scene",
        "svg",
        "fdd",
        "cdl",
        "layers",
        "lineage",
        "semantic",
        "diagnostics",
    ] {
        assert_eq!(
            current[key], complete[key],
            "Current {key} must not change when baseline evidence is deferred"
        );
    }
    assert_eq!(current["stages"], serde_json::json!([]));
    let staged: Value = serde_json::from_str(&generate_workspace_stages(&dataset)).unwrap();
    assert_eq!(staged["stages"], complete["stages"]);
    let mut changed = project.clone();
    changed.project.id = "another-workspace-model".into();
    let changed_dataset = pid_model::compile(&changed).unwrap().to_trig().unwrap();
    let other: Value = serde_json::from_str(&generate_workspace_stages(&changed_dataset)).unwrap();
    assert!(
        other["stages"][0]["layers"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|layer| layer["added"].as_array().unwrap())
            .any(|iri| iri
                .as_str()
                .unwrap()
                .starts_with("urn:pid:another-workspace-model:")),
        "A different dataset cannot inherit cached stages from the previous model"
    );
}

#[test]
fn requested_consumers_accumulate_without_evaluating_pending_views() {
    let project =
        pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap();
    let dataset = pid_model::compile(&project).unwrap().to_trig().unwrap();
    crate::static_layers::clear();
    let partial: Value =
        serde_json::from_str(&generate_workspace_layer(&dataset, "hmi", "")).unwrap();
    assert_eq!(crate::static_layers::evaluations(), [0, 1, 1]);
    assert!(partial["scene"].is_object());
    assert!(partial["fdd"].is_object());
    assert!(partial["cdl"].is_null());
    assert!(partial["brick"].is_null());
    for layer in partial["layers"].as_array().unwrap() {
        let ready = matches!(layer["id"].as_str().unwrap(), "hmi" | "analytics" | "rdf");
        assert_eq!(layer["pending"], !ready, "{}", layer["id"]);
        if !ready {
            assert_eq!(layer["coverage"]["required"], serde_json::json!([]));
            assert_eq!(layer["diagnostics"], serde_json::json!([]));
        }
    }
    let repeated: Value =
        serde_json::from_str(&generate_workspace_layer(&dataset, "hmi", "")).unwrap();
    assert_eq!(partial, repeated);
    assert_eq!(crate::static_layers::evaluations(), [0, 1, 1]);
    for layer in ["brick", "control", "simulation"] {
        generate_workspace_layer(&dataset, layer, "");
    }
    let accumulated: Value =
        serde_json::from_str(&generate_workspace_layers(&dataset, "")).unwrap();
    assert_eq!(crate::static_layers::evaluations(), [1, 1, 1]);
    let complete: Value = serde_json::from_str(&generate_from_graph(&dataset, "")).unwrap();
    for key in [
        "brick",
        "scene",
        "svg",
        "fdd",
        "cdl",
        "layers",
        "lineage",
        "semantic",
        "diagnostics",
    ] {
        assert_eq!(accumulated[key], complete[key], "accumulated {key}");
    }
    let mut changed = project;
    changed.project.id = "new-demand-driven-model".into();
    let changed_dataset = pid_model::compile(&changed).unwrap().to_trig().unwrap();
    let reset: Value =
        serde_json::from_str(&generate_workspace_layer(&changed_dataset, "rdf", "")).unwrap();
    assert!(reset["scene"].is_null());
    assert!(reset["layers"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["id"] != "rdf")
        .all(|l| l["pending"] == true));
    let unknown: Value =
        serde_json::from_str(&generate_workspace_layer(&dataset, "invented", "")).unwrap();
    assert_eq!(unknown["diagnostics"][0]["code"], "UnknownLayer");
}

#[test]
fn reverse_navigation_matches_full_generation_for_distinct_topologies_and_failures() {
    for source in [
        include_str!("../../../examples/single-duct-vav.json"),
        include_str!("../../../examples/branched-air-water.json"),
        include_str!("../../../examples/hot-water-plant.json"),
        include_str!("../../../examples/guideline36-two-zone.json"),
    ] {
        let project = pid_model::parse(source).unwrap();
        let dataset = pid_model::compile(&project).unwrap().to_trig().unwrap();
        for layer in ["control", "simulation", "brick", "hmi"] {
            generate_workspace_layer(&dataset, layer, "");
        }
        let accumulated: Value =
            serde_json::from_str(&generate_workspace_layers(&dataset, "")).unwrap();
        let full: Value = serde_json::from_str(&generate_from_graph(&dataset, "")).unwrap();
        for key in [
            "brick",
            "scene",
            "svg",
            "fdd",
            "cdl",
            "layers",
            "lineage",
            "diagnostics",
        ] {
            assert_eq!(accumulated[key], full[key], "{}: {key}", project.project.id);
        }
    }
    let dataset =
        "@prefix s223:<http://data.ashrae.org/standard223#>. <urn:unknown> a s223:Function.";
    generate_workspace_layer(dataset, "control", "");
    generate_workspace_layer(dataset, "hmi", "");
    let accumulated: Value = serde_json::from_str(&generate_workspace_layers(dataset, "")).unwrap();
    let full: Value = serde_json::from_str(&generate_from_graph(dataset, "")).unwrap();
    for key in ["layers", "lineage", "diagnostics"] {
        assert_eq!(accumulated[key], full[key], "unsupported Function: {key}");
    }
}

#[test]
fn manifest_summaries_cover_unopened_views_without_shipping_rendered_artifacts() {
    let mut project =
        pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap();
    let dataset = pid_model::compile(&project).unwrap().to_trig().unwrap();
    generate_workspace_layer(&dataset, "hmi", "");
    let before: Value = serde_json::from_str(&workspace_manifests(&dataset)).unwrap();
    assert!(before.get("svg").is_none() && before.get("cdl").is_none());
    assert!(before["layers"]
        .as_array()
        .unwrap()
        .iter()
        .all(|l| l["pending"] == false));
    let active: Value =
        serde_json::from_str(&generate_workspace_layer(&dataset, "hmi", "")).unwrap();
    assert!(
        active["layers"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["id"] == "control" && l["pending"] == true),
        "summary must not force unopened views into foreground exports"
    );
    let repeat: Value = serde_json::from_str(&workspace_manifests(&dataset)).unwrap();
    assert_eq!(before["fingerprints"], repeat["fingerprints"]);
    let function = project
        .function_blocks
        .iter_mut()
        .find(|f| f.class_iri.ends_with(".PID"))
        .unwrap();
    function
        .parameters
        .as_mut()
        .unwrap()
        .insert("k".into(), s223_model::ControlValue::Real(0.123));
    let changed = pid_model::compile(&project).unwrap().to_trig().unwrap();
    let after: Value = serde_json::from_str(&workspace_manifests(&changed)).unwrap();
    assert_ne!(
        before["fingerprints"]["control"],
        after["fingerprints"]["control"]
    );
    assert_ne!(
        before["fingerprints"]["simulation"],
        after["fingerprints"]["simulation"]
    );
    for id in ["hmi", "brick", "analytics"] {
        assert_eq!(
            before["fingerprints"][id], after["fingerprints"][id],
            "{id}"
        );
    }
}
