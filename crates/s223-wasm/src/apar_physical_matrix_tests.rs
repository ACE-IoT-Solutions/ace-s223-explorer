//! Real closed-loop faults under unchanged authored controllers and exact APAR expectations.
use serde_json::Value;
#[test]
fn physical_rule_matrix_runs_real_controllers_with_exact_faults_and_explicit_limits() {
    let cases: Value = serde_json::from_str(include_str!(
        "../../../verification/fixtures/fourth-closed-loop-cases.json"
    ))
    .unwrap();
    let parameters = include_str!("../../../examples/apar-instrumented-ahu-parameters.json");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut summary = vec![];
    let mut prepared = std::collections::BTreeMap::new();
    let engine = s223_shacl::Engine::official().unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let project = std::fs::read_to_string(
            root.join(format!("{}.json", case["project"].as_str().unwrap())),
        )
        .unwrap();
        let authored: Value = serde_json::from_str(&project).unwrap();
        assert!(
            authored["functionBlocks"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["classIri"].as_str().unwrap().ends_with(".PID")),
            "{id}: actual PIDs required"
        );
        let mut request: Value = serde_json::from_str(
            &std::fs::read_to_string(
                root.join(format!("{}.json", case["request"].as_str().unwrap())),
            )
            .unwrap(),
        )
        .unwrap();
        for (key, value) in case["overrides"].as_object().unwrap() {
            request[key] = value.clone()
        }
        // Fault scenarios may change physical faults/occupancy only; weather
        // scenarios are explicitly named independent healthy operating cases.
        if !id.starts_with("healthy-") {
            assert!(
                case["overrides"]
                    .as_object()
                    .unwrap()
                    .keys()
                    .all(|key| ["faults", "occupied"].contains(&key.as_str())),
                "{id}: no per-fault plant/environment tuning"
            );
        }
        if !prepared.contains_key(case["project"].as_str().unwrap()) {
            let document = pid_model::parse(&project).unwrap();
            let asserted = pid_model::compile(&document).unwrap();
            let report = engine.validate_infer(&asserted).unwrap();
            assert!(
                report.complete && report.applicable && report.conforms,
                "{id}: {:?}",
                report.issues
            );
            let graph = s223_rdf::Graph::new().unwrap();
            graph.load_turtle(&report.model_turtle).unwrap();
            graph.copy_named_from(&asserted).unwrap();
            let instances = s223_fdd::generate_graph(&graph).unwrap().apar_instances;
            prepared.insert(
                case["project"].as_str().unwrap().to_owned(),
                (document, graph, instances),
            );
        }
        let (document, graph, instances) = &prepared[case["project"].as_str().unwrap()];
        assert_eq!(instances.len(), 1, "{id}");
        assert_eq!(instances[0].bindings.len(), 10, "{id}");
        // Plant stepping prepares/exports/reads the actual CXF controller graph;
        // geometry/Brick rendering is independently tested and is not needed here.
        let result = s223_plant_sim::simulate_validated(
            document,
            graph,
            serde_json::from_value(request.clone()).unwrap(),
        )
        .unwrap();
        assert!(
            result.combined_energy_balance_residual_j.abs() < 1e-3,
            "{id}"
        );
        let series = crate::trace_series::trace_series(document, &result);
        let evaluation = serde_json::to_value(s223_fdd::evaluate_apar(
            instances,
            &series,
            &serde_json::from_str(parameters).unwrap(),
        ))
        .unwrap();
        let simulation = serde_json::json!({"result":result,"series":series});
        let results = evaluation["results"].as_array().unwrap();
        assert_eq!(results.len(), 28, "{id}");
        let mut faults = results
            .iter()
            .filter(|r| r["state"] == "fault")
            .map(|r| r["ruleNumber"].as_u64().unwrap())
            .collect::<Vec<_>>();
        faults.sort();
        assert_eq!(
            serde_json::to_value(&faults).unwrap(),
            case["expectedFaultRules"],
            "{id}: unexpected extra or missing APAR fault"
        );
        assert!(
            results.iter().all(|r| r["mode"] == case["expectedMode"]),
            "{id}: mode mismatch"
        );
        if case["expectedMode"].is_null() {
            assert!(
                results
                    .iter()
                    .all(|r| r["applicability"] == "notApplicable"),
                "{id}"
            )
        }
        if id == "fan-failed" || id == "unoccupied" {
            for sample in simulation["result"]["samples"].as_array().unwrap() {
                assert_eq!(
                    sample["typedControlValues"]["fan-running-proof"]["value"], false,
                    "{id}: actual fan proof"
                );
                assert!(
                    sample["edgeMassFlowsKgS"]["c4"].as_f64().unwrap().abs() < 1e-9,
                    "{id}: actual airflow"
                );
                assert_eq!(
                    sample["propertyValues"]["cooling-valve-command"], 0.,
                    "{id}: disabled command"
                );
            }
        }
        if id == "supply-sensor-low" {
            let last = simulation["result"]["samples"]
                .as_array()
                .unwrap()
                .last()
                .unwrap();
            assert!(
                (last["supplyAirC"].as_f64().unwrap()
                    - last["propertyValues"]["supply-temp"].as_f64().unwrap()
                    - 3.)
                    .abs()
                    < 1e-9
            );
        }
        summary.push(serde_json::json!({"id":id,"faults":faults,"mode":case["expectedMode"],"scope":case["scope"]}));
    }
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/fourth-apar-closed-loop");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("matrix.json"),
        serde_json::to_string_pretty(&summary).unwrap(),
    )
    .unwrap();
}

#[test]
fn logical_system_plain_rdf_and_project_have_one_exact_apar_instance() {
    let source = include_str!("../../../examples/system-only-air-handler.json");
    let project = pid_model::parse(source).unwrap();
    let graph = pid_model::compile(&project).unwrap();
    let authored: Value = serde_json::from_str(&super::generate_artifacts(source)).unwrap();
    let plain: Value =
        serde_json::from_str(&super::generate_from_graph(&graph.to_turtle().unwrap(), "")).unwrap();
    assert_eq!(
        authored["fdd"]["aparInstances"].as_array().unwrap().len(),
        1
    );
    assert_eq!(
        authored["fdd"]["aparInstances"],
        plain["fdd"]["aparInstances"]
    );
}
