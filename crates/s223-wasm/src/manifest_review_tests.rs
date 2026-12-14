//! Review regressions for honest prerequisites, counted context and source identities.
use super::*;
use serde_json::{json, Value};
fn document() -> pid_model::ProjectDocument {
    pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap()
}
fn with_wrapper() -> pid_model::ProjectDocument {
    let mut doc = document();
    doc.brick_groups = Some(vec![pid_model::BrickGroup {
        id: "service-view".into(),
        name: "Service equipment view".into(),
        class_iri: "https://brickschema.org/schema/Brick#Equipment".into(),
        members: vec![pid_model::resource_iri(&doc, "fan")],
    }]);
    doc
}
fn artifacts(doc: &pid_model::ProjectDocument) -> Value {
    serde_json::from_str(&generate_artifacts(&serde_json::to_string(doc).unwrap())).unwrap()
}
fn layer<'a>(output: &'a Value, id: &str) -> &'a Value {
    output["layers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["id"] == id)
        .unwrap()
}
#[test]
fn sensor_deletion_exposes_real_control_and_simulation_requirements_without_behavior_marker() {
    let mut doc = document();
    let sensor = doc
        .sensors
        .iter()
        .find(|s| s.observes == "supply-temp")
        .unwrap()
        .clone();
    doc.sensors.retain(|s| s.id != sensor.id);
    doc.properties
        .iter_mut()
        .find(|p| p.id == "supply-temp")
        .unwrap()
        .behavior = None;
    let output = artifacts(&doc);
    let iri = pid_model::resource_iri(&doc, "supply-temp");
    for id in ["control", "simulation"] {
        let manifest = layer(&output, id);
        assert!(
            manifest["coverage"]["supported"].as_u64() < manifest["coverage"]["total"].as_u64(),
            "{id}: {manifest}"
        );
        assert!(
            manifest["coverage"]["missing"]
                .as_array()
                .unwrap()
                .iter()
                .any(|entry| entry["iri"] == iri),
            "{id}: {manifest}"
        );
    }
    assert!(!output["scene"].is_null());
    assert!(!output["brick"].is_null());
}
#[test]
fn coverage_targets_are_existing_model_subjects_and_count_requirements_not_error_rows() {
    let mut doc = document();
    doc.function_blocks[0].bindings.clear();
    let graph = pid_model::compile_layers(&doc).unwrap();
    let subjects = graph
        .store()
        .iter()
        .filter_map(Result::ok)
        .map(|q| q.subject.to_string().trim_matches(['<', '>']).to_owned())
        .collect::<std::collections::BTreeSet<_>>();
    let output = artifacts(&doc);
    for manifest in output["layers"].as_array().unwrap() {
        let required = manifest["coverage"]["required"].as_array().unwrap();
        assert_eq!(manifest["coverage"]["total"], required.len());
        for entry in manifest["coverage"]["missing"].as_array().unwrap() {
            assert!(subjects.contains(entry["iri"].as_str().unwrap()), "{entry}");
        }
    }
}
#[test]
fn control_point_counts_exclude_internal_function_implementations_and_wires() {
    let doc = document();
    let output = artifacts(&doc);
    let manifest = layer(&output, "control");
    let implementation = manifest["implementation"].as_array().unwrap();
    assert_eq!(implementation.len(), doc.function_blocks.len());
    let consumed = manifest["consumed"].as_array().unwrap();
    assert!(consumed
        .iter()
        .all(|r| r["role"] != "Function implementation"));
    assert!(manifest["addedContext"]
        .as_array()
        .unwrap()
        .iter()
        .all(|r| r["label"] != "Authored connector binding"
            && r["label"] != "Authored block connection"));
    let simulation = layer(&output, "simulation");
    assert!(simulation["consumed"]
        .as_array()
        .unwrap()
        .iter()
        .all(|r| r["iri"] != pid_model::resource_iri(&doc, "ahu-controller")));
    assert!(simulation["addedContext"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["key"] == "solverConstants"));
    assert!(simulation["addedContext"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["key"] == "network" && r["value"]["mixingDamper"].is_object()));
}
#[test]
fn missing_apar_model_design_values_are_not_claimed_as_complete_coverage() {
    let mut doc = document();
    doc.design_values = None;
    let output = artifacts(&doc);
    let manifest = layer(&output, "analytics");
    assert!(
        manifest["coverage"]["supported"].as_u64() < manifest["coverage"]["total"].as_u64(),
        "{manifest}"
    );
    assert!(manifest["coverage"]["missing"]
        .as_array()
        .unwrap()
        .iter()
        .any(|m| m["reason"]
            .as_str()
            .unwrap()
            .contains("minimumOutdoorFraction")));
}
#[test]
fn default_request_runs_the_authored_example_with_declared_model_keyed_adapter() {
    let mut request: Value =
        serde_json::from_str(include_str!("../../../examples/simulation-request.json")).unwrap();
    request["durationSeconds"] = json!(15);
    let output: Value = serde_json::from_str(&simulate_project(
        include_str!("../../../examples/apar-instrumented-ahu.json"),
        &request.to_string(),
    ))
    .unwrap();
    assert!(output["result"].is_object(), "{}", output["diagnostics"]);
    assert!(output["manifest"]["addedContext"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["key"] == "durationSeconds" && c["value"].as_f64() == Some(15.)));
    assert!(output["manifest"]["addedContext"]
        .as_array()
        .unwrap()
        .iter()
        .any(
            |c| c["key"] == "network" && c["value"]["mixingDamper"]["minimumOutdoorFraction"] == 0.
        ));
}
#[test]
fn removed_implementation_diagnostic_names_the_offending_function_and_its_layer() {
    let doc = document();
    let graph = pid_model::compile(&doc).unwrap();
    let function = &doc.function_blocks[0];
    let iri = pid_model::resource_iri(&doc, &function.id);
    for quad in graph.store().iter().filter_map(Result::ok).filter(|q| {
        q.subject.to_string() == format!("<{iri}>")
            && q.object.to_string() == format!("<{}>", function.class_iri)
    }) {
        graph.store().remove(&quad).unwrap();
    }
    let projection = pid_model::project_graph(&graph, None).unwrap();
    let diagnostic = projection
        .control_diagnostics
        .iter()
        .find(|d| d.code == "MissingFunctionImplementation")
        .unwrap();
    assert_eq!(diagnostic.layer.as_deref(), Some("control"));
    assert!(diagnostic.targets.contains(&iri));
}
#[test]
fn public_function_labels_and_plain_turtle_brick_context_remain_readable() {
    let doc = with_wrapper();
    let graph = pid_model::compile(&doc).unwrap();
    for function in &doc.function_blocks {
        let iri = pid_model::resource_iri(&doc, &function.id);
        let title = layer_resources::label(&graph, &iri);
        assert!(!title.starts_with("urn:"), "{title}");
    }
    let turtle = graph.to_turtle().unwrap();
    let plain = s223_rdf::Graph::new().unwrap();
    plain.load_turtle(&turtle).unwrap();
    let output = graph_api::empty(vec![]);
    let mut output = output;
    output.brick = Some(brick_view::generate_graph(&plain).unwrap());
    let manifest = layer_manifest::manifests(&plain, &output)
        .into_iter()
        .find(|l| l.id == "brick")
        .unwrap();
    assert_eq!(
        output
            .brick
            .as_ref()
            .unwrap()
            .containers
            .iter()
            .filter(|g| g.presentation_only)
            .count(),
        1
    );
    for wrapper in output
        .brick
        .as_ref()
        .unwrap()
        .containers
        .iter()
        .filter(|g| g.presentation_only)
    {
        assert!(manifest
            .added_context
            .iter()
            .any(|c| c.key == wrapper.source_id));
    }
}

#[test]
fn stage_snapshots_end_at_exact_manifest_coverage_without_misattributing_control_to_brick() {
    let output = artifacts(&with_wrapper());
    let last = output["stages"].as_array().unwrap().last().unwrap();
    for manifest in output["layers"].as_array().unwrap() {
        let delta = last["layers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["layer"] == manifest["id"])
            .unwrap();
        assert_eq!(
            delta["coverage"], manifest["coverage"],
            "{}",
            manifest["id"]
        );
    }
    for stage in output["stages"].as_array().unwrap() {
        if stage["id"] == "context-brick" {
            assert!(stage["addedContext"]
                .as_array()
                .unwrap()
                .iter()
                .all(|c| c["label"] == "Presentation container"));
            assert!(stage["artifacts"]["brick"].is_object());
        }
    }
    assert!(output["stages"][0]["artifacts"]["hmi"]["svg"].is_string());
}
#[test]
fn external_binding_reifications_are_not_emitted_and_corrupt_legacy_copies_are_rejected() {
    let doc = document();
    let graph = pid_model::compile(&doc).unwrap();
    let rdf = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
    let ns = s223_rdf::S223_NS;
    assert!(!graph
        .store()
        .iter()
        .filter_map(Result::ok)
        .any(|q| q.predicate.as_str() == format!("{rdf}predicate")
            && [format!("<{ns}hasInput>"), format!("<{ns}hasOutput>")]
                .contains(&q.object.to_string())));
    let function = doc
        .function_blocks
        .iter()
        .find(|f| !f.bindings.is_empty())
        .unwrap();
    let binding = &function.bindings[0];
    let iri = pid_model::resource_iri(&doc, &function.id);
    let connector = format!(
        "urn:pid:{}:cdl-port:{}:{}",
        doc.project.id,
        function.id,
        s223_model::control_instance_name(&binding.port)
    );
    for (predicate, object) in [
        ("type", format!("{rdf}Statement")),
        ("subject", iri),
        ("predicate", format!("{ns}hasInput")),
        ("object", "urn:wrong-property".into()),
        ("value", connector),
    ] {
        graph
            .add_iri("urn:legacy-binding", &format!("{rdf}{predicate}"), &object)
            .unwrap();
    }
    let projection = pid_model::project_graph(&graph, None).unwrap();
    assert!(projection
        .control_diagnostics
        .iter()
        .any(|d| d.code == "ConflictingControlFacts" && d.message.contains("Legacy binding")));
}
