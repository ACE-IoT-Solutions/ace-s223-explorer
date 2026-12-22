use super::*;
fn reference_graph() -> s223_rdf::Graph {
    let doc = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    pid_model::compile(&doc).unwrap()
}
#[test]
fn simulation_packaging_matches_legacy_for_identity_and_imported_resource_maps() {
    let mut projection = pid_model::project_graph(&reference_graph(), None).unwrap();
    for (internal, source) in &mut projection.resources {
        *source = internal.clone();
    }
    let iri = projection.resources.keys().next().unwrap().clone();
    let output = SimulationEnvelope {
        manifest: None,
        series: vec![s223_fdd::PointSeries {
            property_id: iri.clone(),
            unit_iri: "urn:unit".into(),
            samples: vec![s223_fdd::Sample {
                timestamp: 0,
                value: -0.0,
            }],
        }],
        result: None,
        diagnostics: vec![pid_model::Diagnostic {
            layer: None,
            code: "SourceTest".into(),
            severity: pid_model::Severity::Warning,
            message: format!("Source <{iri}>"),
            targets: vec![iri.clone()],
        }],
        semantic: None,
        semantic_conformance: "not-evaluated".into(),
        injected_faults: vec![crate::InjectedFault {
            iri: iri.clone(),
            kind: "test".into(),
            description: format!("At {iri}"),
        }],
    };
    for imported in [false, true] {
        if imported {
            projection
                .resources
                .insert(iri.clone(), "https://example.org/imported/reading".into());
        }
        let mut legacy = serde_json::to_value(&output).unwrap();
        projection.restore_json(&mut legacy);
        let legacy: SimulationEnvelope = serde_json::from_value(legacy).unwrap();
        let actual: serde_json::Value =
            serde_json::from_str(&graph_api::simulation_json(&projection, &output)).unwrap();
        assert_eq!(actual, serde_json::to_value(legacy).unwrap());
        assert_eq!(
            actual["series"][0]["samples"][0]["value"]
                .as_f64()
                .unwrap()
                .to_bits(),
            (-0.0_f64).to_bits()
        );
    }
}
#[test]
fn removing_embedded_project_does_not_change_any_generated_domain_artifact() {
    let graph = reference_graph();
    let before: serde_json::Value =
        serde_json::from_str(&generate_from_graph(&graph.to_trig().unwrap(), "")).unwrap();
    for quad in graph.store().iter().collect::<Result<Vec<_>, _>>().unwrap() {
        if quad.predicate.as_str() == format!("{}sourceProject", pid_model::APP_NS) {
            graph.store().remove(&quad).unwrap();
        }
    }
    let after: serde_json::Value =
        serde_json::from_str(&generate_from_graph(&graph.to_trig().unwrap(), "")).unwrap();
    for artifact in ["scene", "svg", "brick", "fdd", "cdl"] {
        assert!(
            !after[artifact].is_null(),
            "{artifact}: {}",
            after["diagnostics"]
        );
        assert_eq!(before[artifact], after[artifact], "{artifact}");
    }
    assert!(after["fdd"]["rules"].as_array().unwrap().is_empty());
    assert_eq!(after["fdd"]["aparInstances"].as_array().unwrap().len(), 1);
    assert!(after["scene"]["bindings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|b| b["locationId"] == "urn:pid:reference-vav:port:ahu:supply-air-out"));
}
#[test]
fn every_published_model_generates_a_graphic_with_original_identifiers_and_retained_findings() {
    for input in [
        include_str!("../../../verification/corpus/open223-g36-A-1.ttl"),
        include_str!("../../../verification/corpus/open223-g36-A-2.ttl"),
        include_str!("../../../verification/corpus/open223-g36-A-11.ttl"),
    ] {
        let output: serde_json::Value =
            serde_json::from_str(&generate_from_graph(input, "")).unwrap();
        assert_eq!(
            output["semantic"]["complete"], true,
            "{}",
            output["diagnostics"]
        );
        assert!(output["scene"].is_object(), "{}", output["diagnostics"]);
        assert!(!output["scene"]["symbols"].as_array().unwrap().is_empty());
        assert!(!output["scene"]["lines"].as_array().unwrap().is_empty());
        assert!(output["svg"].as_str().unwrap().starts_with("<svg"));
        assert!(output["semantic"]["issues"].as_array().unwrap().len() > 0);
        assert!(output["scene"]["symbols"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| !s["id"].as_str().unwrap().starts_with("urn:pid:imported:")));
    }
}
#[test]
fn standalone_graph_closes_the_same_physical_loop_without_source_json() {
    let graph = reference_graph();
    for quad in graph.store().iter().collect::<Result<Vec<_>, _>>().unwrap() {
        if quad.predicate.as_str() == format!("{}sourceProject", pid_model::APP_NS) {
            graph.store().remove(&quad).unwrap();
        }
    }
    let output: serde_json::Value = serde_json::from_str(&simulate_from_graph(
        &graph.to_trig().unwrap(),
        include_str!("../../../examples/simulation-request.json"),
    ))
    .unwrap();
    assert!(output["result"].is_object(), "{}", output["diagnostics"]);
    assert!(
        output["result"]["combinedEnergyBalanceResidualJ"]
            .as_f64()
            .unwrap()
            .abs()
            < 1e-4
    );
    assert!(output["series"]
        .as_array()
        .unwrap()
        .iter()
        .any(|s| s["propertyId"] == "urn:pid:reference-vav:entity:supply-temp"));
    assert!(output["result"]["propertyMetadata"]
        .as_array()
        .unwrap()
        .iter()
        .any(
            |p| p["propertyId"] == "urn:pid:reference-vav:entity:supply-temp"
                && p["ownerId"] == "urn:pid:reference-vav:port:ahu:supply-air-out"
        ));
}
