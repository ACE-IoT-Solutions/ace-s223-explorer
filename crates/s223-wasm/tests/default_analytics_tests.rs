//! Canonical default analytics must be evaluated from the actual physical trajectory.
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[test]
fn canonical_default_apar_uses_actual_four_hour_physics() {
    let document = include_str!("../../../examples/guideline36-two-zone.json");
    let request = include_str!("../../../examples/guideline36-two-zone-plant-request.json");
    let compiled: Value = serde_json::from_str(&s223_wasm::compile_project(document)).unwrap();
    let dataset = compiled["dataset"]
        .as_str()
        .expect("actual compiled default dataset");
    let artifacts: Value =
        serde_json::from_str(&s223_wasm::generate_workspace_layers(dataset, "")).unwrap();
    let simulated: Value =
        serde_json::from_str(&s223_wasm::simulate_from_graph(dataset, request)).unwrap();
    assert!(
        simulated["result"].is_object(),
        "{}",
        simulated["diagnostics"]
    );
    let samples = simulated["result"]["samples"].as_array().unwrap();
    assert_eq!(samples.last().unwrap()["timeSeconds"], 14400.0);
    assert!(!simulated["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .any(|d| d["severity"] == "error"));
    let instances = &artifacts["fdd"]["aparInstances"];
    assert!(
        !instances.as_array().unwrap().is_empty(),
        "default graph should bind a real AHU instance"
    );
    let context: Value = serde_json::from_str(&s223_wasm::default_layer_context(
        dataset,
        Some(simulated["series"].to_string()),
    ))
    .unwrap();
    let evaluation: Value = serde_json::from_str(&s223_wasm::evaluate_apar_from_graph(
        dataset,
        &instances.to_string(),
        &simulated["series"].to_string(),
        &context["aparParameters"].to_string(),
    ))
    .unwrap();
    let mut stale = instances.clone();
    for instance in stale.as_array_mut().unwrap() {
        instance["parameterBindings"] = json!({});
        instance["usesRuntimeParameters"] = json!(false);
        instance["bindings"]["supply"] = json!("urn:stale:fake-temperature");
        instance["modelValues"]["minimumOutdoorFraction"] = json!({"iri":"urn:stale:copy","label":"stale copy","value":0.2,"unit":"http://qudt.org/vocab/unit/UNITLESS"});
    }
    let restored: Value = serde_json::from_str(&s223_wasm::evaluate_apar_from_graph(
        dataset,
        &stale.to_string(),
        &simulated["series"].to_string(),
        &context["aparParameters"].to_string(),
    ))
    .unwrap();
    assert_eq!(
        restored, evaluation,
        "Fresh RDF bindings must replace stale client parameter maps and numeric copies"
    );
    // All three thresholds come from this actual source controller/physical run,
    // not copied commissioning fractions or caller-supplied synthetic values.
    for instance in instances.as_array().unwrap() {
        let bindings = instance["parameterBindings"].as_object().unwrap();
        assert_eq!(bindings.len(), 3, "{instance}");
        for property in bindings.values() {
            assert!(
                simulated["series"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|series| series["propertyId"] == *property
                        && series["samples"].as_array().unwrap().len() == samples.len()),
                "{property}"
            );
            assert!(artifacts["lineage"]
                .as_array()
                .unwrap()
                .iter()
                .any(|entry| entry["iri"] == *property
                    && entry["uses"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|usage| usage["layer"] == "analytics")));
        }
        let supply = bindings["supplyAirflow"].as_str().unwrap();
        let mut missing = simulated["series"].as_array().unwrap().clone();
        missing.retain(|series| series["propertyId"] != supply);
        let incomplete: Value = serde_json::from_str(&s223_wasm::evaluate_apar_from_graph(
            dataset,
            &instances.to_string(),
            &serde_json::to_string(&missing).unwrap(),
            &context["aparParameters"].to_string(),
        ))
        .unwrap();
        for (actual, original) in incomplete["results"]
            .as_array()
            .unwrap()
            .iter()
            .zip(evaluation["results"].as_array().unwrap())
            .filter(|(result, _)| ![2, 18].contains(&result["ruleNumber"].as_u64().unwrap()))
        {
            assert_eq!(
                actual, original,
                "Missing flow target must not erase unrelated APAR rules"
            );
        }
        assert!(incomplete["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|diagnostic| diagnostic["targets"]
                .as_array()
                .unwrap()
                .iter()
                .any(|target| target == supply)));
    }
    let results = evaluation["results"].as_array().unwrap();
    let mut counts = BTreeMap::<String, usize>::new();
    for result in results {
        *counts
            .entry(result["applicability"].as_str().unwrap().into())
            .or_default() += 1;
    }
    let result_count = results.len();
    let input_ids = instances
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|instance| {
            ["bindings", "parameterBindings"]
                .into_iter()
                .flat_map(move |key| {
                    instance[key]
                        .as_object()
                        .unwrap()
                        .values()
                        .filter_map(Value::as_str)
                })
        })
        .collect::<std::collections::BTreeSet<_>>();
    let input_series = simulated["series"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|series| input_ids.contains(series["propertyId"].as_str().unwrap()))
        .collect::<Vec<_>>();
    let receipt = json!({
        "model":"examples/guideline36-two-zone.json",
        "request":"examples/guideline36-two-zone-plant-request.json",
        "runtime":"actual native public WASM-boundary library APIs",
        "syntheticSeries":false,"manualPointBindings":false,
        "durationSeconds":samples.last().unwrap()["timeSeconds"],
        "sampleCount":samples.len(),"seriesCount":simulated["series"].as_array().unwrap().len(),
        "semantic":compiled["semantic"],
        "aparInstances":instances,"nativeAnalyticsContext":context["aparParameters"],
        "aparInputSeries":input_series,
        "applicabilityCounts":counts,
        "evaluation":evaluation,
        "simulationDiagnostics":simulated["diagnostics"]
    });
    if let Ok(path) = std::env::var("S223_DEFAULT_ANALYTICS_RECEIPT") {
        std::fs::write(
            path,
            format!("{}\n", serde_json::to_string_pretty(&receipt).unwrap()),
        )
        .unwrap();
    }
    println!(
        "Canonical default APAR applicability: {}",
        receipt["applicabilityCounts"]
    );
    assert_eq!(result_count, 28 * instances.as_array().unwrap().len());
    assert!(
        receipt["applicabilityCounts"]["applicable"]
            .as_u64()
            .unwrap_or(0)
            > 0,
        "Canonical default must execute applicable APAR rules from actual physical evidence"
    );
    assert_eq!(compiled["semantic"]["conforms"], true);
    assert_eq!(compiled["semantic"]["complete"], true);
    assert_eq!(compiled["semantic"]["applicable"], true);
    assert!(compiled["semantic"]["issues"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(instances
        .as_array()
        .unwrap()
        .iter()
        .all(|instance| instance["diagnostics"].as_array().unwrap().is_empty()));

    // A cold start requires central heat even when the full source controller
    // closes its outdoor damper. Keep hardware, source and ventilation design
    // unchanged; declare cold initial/return temperatures as run boundaries.
    let mut cold_request: Value = serde_json::from_str(request).unwrap();
    cold_request["outdoorAirC"] = json!(-40.);
    cold_request["initialSupplyAirC"] = json!(5.);
    cold_request["returnAirC"] = json!(5.);
    let cold: Value = serde_json::from_str(&s223_wasm::simulate_from_graph(
        dataset,
        &cold_request.to_string(),
    ))
    .unwrap();
    assert!(cold["result"].is_object(), "{}", cold["diagnostics"]);
    let cold_result = &cold["result"];
    let heating_command = "urn:pid:guideline36-two-zone:entity:heating-valve-command";
    let peak_heating = cold_result["samples"]
        .as_array()
        .unwrap()
        .iter()
        .map(|sample| sample["propertyValues"][heating_command].as_f64().unwrap())
        .fold(0., f64::max);
    // Source tuning and coil capacity determine the necessary valve fraction;
    // actual delivered heat below is the physical acceptance criterion.
    assert!(
        peak_heating > 0.,
        "Full source AHU controller must command its actual heating valve during a cold start"
    );
    let main_coil = cold_result["nodeBalances"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| {
            node["medium"] == "air" && node["nodeId"].as_str().unwrap().ends_with(":heating-coil")
        })
        .unwrap();
    assert!(
        main_coil["couplingHeatJ"].as_f64().unwrap() > 1e6,
        "Actual AHU hot-water coil must heat the air"
    );
    assert!(
        cold_result["combinedEnergyBalanceResidualJ"]
            .as_f64()
            .unwrap()
            .abs()
            < 1e-3
    );
    let cold_receipt = json!({"requestDelta":{"outdoorAirC":-40.,"initialSupplyAirC":5.,"returnAirC":5.},"ventilationDesignUnchanged":true,"peakHeatingCommand":peak_heating,"actualCoilBalance":main_coil,"combinedEnergyBalanceResidualJ":cold_result["combinedEnergyBalanceResidualJ"],"last":cold_result["samples"].as_array().unwrap().last()});
    if let Ok(path) = std::env::var("S223_DEFAULT_ANALYTICS_RECEIPT") {
        std::fs::write(
            format!("{path}.cold.json"),
            format!("{}\n", serde_json::to_string_pretty(&cold_receipt).unwrap()),
        )
        .unwrap();
    }
}
