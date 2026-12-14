//! Fifth-pass regression witnesses against real graph generation and semantic evaluation.
use super::*;
use serde_json::{json, Value};
fn sample() -> pid_model::ProjectDocument {
    pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap()
}
#[test]
fn unbound_control_retains_compiled_model_and_independent_layers() {
    let mut model = sample();
    let function = model
        .function_blocks
        .iter_mut()
        .find(|f| f.class_iri.ends_with(".PID"))
        .unwrap();
    let id = function.id.clone();
    function.bindings.retain(|b| b.port != "u_m");
    if let Some(wires) = &mut model.function_wires {
        wires.retain(|w| w.to.function_id != id || w.to.port != "u_m");
    }
    let input = serde_json::to_string(&model).unwrap();
    let compiled: Value = serde_json::from_str(&compile_project(&input)).unwrap();
    assert!(compiled["dataset"].is_string(), "{compiled}");
    let function_iri = pid_model::resource_iri(&model, &id);
    assert!(
        compiled["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["targets"]
                .as_array()
                .is_some_and(|ts| ts.iter().any(|t| t == &function_iri))),
        "Compile diagnostics must join the same full RDF Function IRI: {compiled}"
    );
    let generated: Value = serde_json::from_str(&generate_from_graph(
        compiled["dataset"].as_str().unwrap(),
        "",
    ))
    .unwrap();
    for layer in ["scene", "svg", "brick", "fdd"] {
        assert!(!generated[layer].is_null(), "{layer}: {generated}");
    }
    assert!(generated["cdl"].is_null());
    let control = generated["layers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["id"] == "control")
        .unwrap();
    assert!(!control["coverage"]["missing"]
        .as_array()
        .unwrap()
        .is_empty());
}
#[test]
fn control_parameter_edit_reuses_official_semantic_closure() {
    let model = sample();
    let first = pid_model::compile(&model).unwrap();
    graph_api::prepare(&first.to_trig().unwrap()).unwrap();
    let before = prepared_model::evaluations();
    let mut edited = model.clone();
    let function = edited
        .function_blocks
        .iter_mut()
        .find(|f| f.class_iri.ends_with(".PID"))
        .unwrap();
    function
        .parameters
        .as_mut()
        .unwrap()
        .insert("k".into(), s223_model::ControlValue::Real(0.052));
    let second = pid_model::compile(&edited).unwrap();
    let (prepared, _) = graph_api::prepare(&second.to_trig().unwrap()).unwrap();
    assert_eq!(
        prepared_model::evaluations(),
        before,
        "Context edits must not re-execute ontology closure"
    );
    let actual = s223_cdl::generate_graph(&prepared).unwrap();
    assert!(
        actual.cxf_json.contains("0.052"),
        "Cache must never return old parameters"
    );
}
#[test]
fn one_original_property_joins_actual_five_layer_uses_and_exports() {
    let input = serde_json::to_string(&sample()).unwrap();
    let output: Value = serde_json::from_str(&generate_artifacts(&input)).unwrap();
    let iri = "urn:pid:apar-instrumented-ahu:entity:supply-temp";
    let entry = output["lineage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["iri"] == iri)
        .unwrap();
    for layer in ["hmi", "brick", "analytics", "simulation", "control"] {
        assert!(
            entry["uses"]
                .as_array()
                .unwrap()
                .iter()
                .any(|u| u["layer"] == layer),
            "{layer}: {entry}"
        );
    }
    let setpoint_iri = "urn:pid:apar-instrumented-ahu:entity:supply-temp-setpoint";
    let setpoint_lineage = output["lineage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["iri"] == setpoint_iri)
        .unwrap();
    assert!(setpoint_lineage["uses"]
        .as_array()
        .unwrap()
        .iter()
        .any(|usage| usage["layer"] == "simulation"
            && usage["target"] == iri
            && usage["role"] == "linked setpoint trend Property"));
    let actual_control = output["cdl"]["bindings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|binding| binding["propertyId"] == iri)
        .unwrap();
    assert!(
        entry["uses"]
            .as_array()
            .unwrap()
            .iter()
            .any(|usage| usage["layer"] == "control"
                && usage["target"] == actual_control["functionId"]),
        "Lineage must identify the actual consuming Function, not only list the layer"
    );
    assert!(output["cdl"]["cxfJson"].as_str().unwrap().contains(iri));
    assert!(output["cdl"]["modelica"].as_str().unwrap().contains(iri));
    assert!(output["cdl"]["bindings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|b| b["direction"] == "internal-input"));
    let joined: Value = serde_json::from_str(&lineage(
        &json!({"artifacts":output,"simulation":{"series":[{"propertyId":iri}]}}).to_string(),
        iri,
    ))
    .unwrap();
    assert!(joined["uses"]
        .as_array()
        .unwrap()
        .iter()
        .any(|u| u["role"] == "sampled physical series"));
}
#[test]
fn actual_series_seeds_declared_boolean_control_frames_and_preserves_false() {
    let graph = pid_model::compile(&sample()).unwrap();
    let artifact = s223_cdl::generate_graph(&graph).unwrap();
    let root = artifact
        .document
        .library
        .classes
        .get(&artifact.document.root.class)
        .unwrap();
    let binding = artifact
        .bindings
        .iter()
        .find(|b| {
            b.direction == "input"
                && root
                    .inputs
                    .iter()
                    .any(|p| p.name == b.cdl_port && p.data_type == cdl_model::DataType::Boolean)
        })
        .unwrap();
    let mut request: s223_plant_sim::SimulationRequest = serde_json::from_str(include_str!(
        "../../../examples/apar-instrumented-ahu-request.json"
    ))
    .unwrap();
    request.duration_seconds = 60.;
    let physical = s223_plant_sim::simulate_graph(&graph, request).unwrap();
    let mut series = trace_series::trace_series(&sample(), &physical);
    let boolean = series
        .iter_mut()
        .find(|s| s.property_id == binding.property_id)
        .unwrap();
    boolean.samples.last_mut().unwrap().value = 0.;
    let context: Value = serde_json::from_str(&default_layer_context(
        &graph.to_trig().unwrap(),
        Some(serde_json::to_string(&series).unwrap()),
    ))
    .unwrap();
    assert_eq!(
        context["controlRequest"]["inputs"][&binding.property_id][0],
        json!({"type":"boolean","value":false})
    );
    let frames: s223_cdl::ControlRunRequest =
        serde_json::from_value(context["controlRequest"].clone()).unwrap();
    s223_cdl::run_controls_graph(&graph, &frames)
        .expect("Native default frames must match the real declared connector types");
}

#[test]
fn control_coverage_recognizes_observed_properties_separate_from_sensor_readings() {
    let mut document = sample();
    let mut reading = document
        .properties
        .iter()
        .find(|p| p.id == "supply-temp")
        .unwrap()
        .clone();
    reading.id = "sat-reading".into();
    reading.owner = "sensor".into();
    reading.unit = "http://qudt.org/vocab/unit/K".into();
    reading.behavior = None;
    reading.setpoint = None;
    reading.deadband = None;
    document.properties.push(reading);
    document
        .sensors
        .iter_mut()
        .find(|s| s.observes == "supply-temp")
        .unwrap()
        .property = "sat-reading".into();
    let output: Value = serde_json::from_str(&generate_artifacts(
        &serde_json::to_string(&document).unwrap(),
    ))
    .unwrap();
    assert_eq!(
        output["semanticConformance"], "official-shacl-conforms",
        "{}",
        output["semantic"]["issues"]
    );
    let iri = pid_model::resource_iri(&document, "supply-temp");
    assert!(output["cdl"]["bindings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|b| b["propertyId"] == iri));
    let control = output["layers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["id"] == "control")
        .unwrap();
    assert!(!control["coverage"]["missing"].as_array().unwrap().iter().any(|m| m["iri"] == iri && m["reason"].as_str().unwrap().contains("Unobserved")), "The Sensor observes the physical Property even when its reading has another identity: {control}");
    let simulation = output["layers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["id"] == "simulation")
        .unwrap();
    for id in ["supply-temp", "sat-reading"] {
        let source = pid_model::resource_iri(&document, id);
        assert!(simulation["consumed"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["iri"] == source));
        let joined = output["lineage"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["iri"] == source)
            .unwrap();
        assert!(joined["uses"]
            .as_array()
            .unwrap()
            .iter()
            .any(|u| u["layer"] == "simulation"
                && u["target"] == pid_model::resource_iri(&document, "sensor")));
    }
}

#[test]
fn function_produced_observable_is_not_a_missing_external_measurement() {
    let mut document: Value =
        serde_json::from_str(include_str!("../../../examples/sequence-fan-pressure.json")).unwrap();
    document["properties"].as_array_mut().unwrap().push(json!({
        "id":"calculated-fan-demand", "owner":"ahu-controller", "name":"Calculated fan demand before slew limiting",
        "quantityKind":"http://qudt.org/vocab/quantitykind/DimensionlessRatio",
        "unit":"http://qudt.org/vocab/unit/UNITLESS", "behavior":"observable"
    }));
    let functions = document["functionBlocks"].as_array_mut().unwrap();
    for (id, port) in [("pressure-pi", "y"), ("fan-slew", "u")] {
        functions.iter_mut().find(|f| f["id"] == id).unwrap()["bindings"]
            .as_array_mut()
            .unwrap()
            .push(json!({"port":port,"property":"calculated-fan-demand"}));
    }
    document["functionWires"]
        .as_array_mut()
        .unwrap()
        .retain(|wire| {
            !(wire["from"]["functionId"] == "pressure-pi" && wire["to"]["functionId"] == "fan-slew")
        });
    let output: Value = serde_json::from_str(&generate_artifacts(&document.to_string())).unwrap();
    // Official ontology warns that an ObservableProperty is usually sensor-referred;
    // retain that finding while the actual Function producer supplies this value.
    let report: s223_shacl::SemanticReport =
        serde_json::from_value(output["semantic"].clone()).unwrap();
    assert!(semantic_report_usable(&report), "{:?}", report.issues);
    let iri = "urn:pid:sequence-fan-pressure:entity:calculated-fan-demand";
    let bindings = output["cdl"]["bindings"].as_array().unwrap();
    assert!(bindings
        .iter()
        .any(|b| b["propertyId"] == iri && b["direction"] == "output"));
    assert!(!bindings
        .iter()
        .any(|b| b["propertyId"] == iri && b["direction"] == "input"));
    let consumer = "urn:pid:sequence-fan-pressure:entity:fan-slew";
    assert!(bindings.iter().any(|b| b["propertyId"] == iri
        && b["functionId"] == consumer
        && b["portName"] == "u"
        && b["direction"] == "internal-input"));
    let joined = output["lineage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["iri"] == iri)
        .unwrap();
    assert!(joined["uses"]
        .as_array()
        .unwrap()
        .iter()
        .any(|usage| usage["layer"] == "control" && usage["target"] == consumer));
    let control = output["layers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|layer| layer["id"] == "control")
        .unwrap();
    let display = control["implementation"]
        .as_array()
        .unwrap()
        .iter()
        .find(|resource| resource["iri"] == consumer)
        .unwrap();
    assert!(
        !display["label"].as_str().unwrap().starts_with("urn:"),
        "{display}"
    );
    assert_ne!(display["label"], "fan-slew");
    assert!(joined["uses"]
        .as_array()
        .unwrap()
        .iter()
        .any(|usage| usage["target"] == consumer && usage["role"] == "Internal input · u"));
    assert!(
        !control["coverage"]["missing"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["iri"] == iri && m["reason"].as_str().unwrap().contains("Unobserved")),
        "{control}"
    );
}

#[test]
fn suspended_generation_is_a_named_control_coverage_gap_without_blanking_other_layers() {
    use pid_model::editor::{
        apply_operation, EditorKind, EditorOperation, EditorRequest, EditorTarget,
    };
    let document =
        pid_model::parse(include_str!("../../../examples/guideline36-two-zone.json")).unwrap();
    let deleted = apply_operation(&EditorRequest {
        document,
        operation: EditorOperation::Delete {
            target: EditorTarget {
                kind: EditorKind::Equipment,
                id: "sensor".into(),
                owner: None,
            },
            cascade: true,
        },
    });
    assert!(deleted.applied, "{:?}", deleted.diagnostics);
    let compiled: Value = serde_json::from_str(&compile_project(
        &serde_json::to_string(&deleted.document).unwrap(),
    ))
    .unwrap();
    let output: Value = serde_json::from_str(&generate_workspace_layers(
        compiled["dataset"].as_str().unwrap(),
        "",
    ))
    .unwrap();
    for key in ["scene", "svg", "brick", "fdd"] {
        assert!(!output[key].is_null(), "{key}");
    }
    let control = output["layers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|layer| layer["id"] == "control")
        .unwrap();
    assert!(
        control["coverage"]["supported"].as_u64().unwrap()
            < control["coverage"]["total"].as_u64().unwrap()
    );
    assert!(
        control["coverage"]["missing"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["iri"] == "urn:pid:guideline36-two-zone:entity:ahu"),
        "{control}"
    );
    assert!(control["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .any(|entry| entry["code"].as_str().unwrap().starts_with("Guideline36")));
}
