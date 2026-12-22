use super::{invoke_retained_dataset, release_dataset, retain_dataset, Registry, REGISTRY};
use serde_json::{json, Value};

fn reset() {
    REGISTRY.with(|registry| *registry.borrow_mut() = Registry::default());
}
fn retain(source: &str) -> String {
    let result: Value =
        serde_json::from_str(&retain_dataset(source, "native-tests").unwrap()).unwrap();
    result["handle"].as_str().unwrap().to_owned()
}
fn dataset() -> String {
    let project = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    pid_model::compile(&project).unwrap().to_trig().unwrap()
}
#[test]
fn retained_operations_equal_stateless_results_without_reparsing() {
    reset();
    let source = dataset();
    let handle = retain(&source);
    // Evict the original text from the legacy three-entry parse cache. The
    // retained snapshot must survive unrelated stateless operations.
    for n in 0..4 {
        crate::graph_api::prepare(&format!("<urn:unrelated:{n}> <urn:p> <urn:o> .")).unwrap();
    }
    let parses = crate::graph_api::parses();
    let mut request: Value =
        serde_json::from_str(include_str!("../../../examples/simulation-request.json")).unwrap();
    request["durationSeconds"] = json!(300);
    let request = request.to_string();
    for (operation, args, expected) in [
        (
            "generate_workspace_layer",
            json!(["hmi", ""]),
            crate::generate_workspace_layer(&source, "hmi", ""),
        ),
        (
            "workspace_manifests",
            json!([]),
            crate::workspace_manifests(&source),
        ),
        (
            "inspect_guideline36",
            json!([]),
            crate::inspect_guideline36(&source),
        ),
        (
            "simulate_from_graph",
            json!([request]),
            crate::graph_api::simulate_from_graph(&source, &request),
        ),
    ] {
        let actual: Value = serde_json::from_str(
            &invoke_retained_dataset(&handle, operation, &args.to_string()).unwrap(),
        )
        .unwrap();
        assert_eq!(
            actual,
            serde_json::from_str::<Value>(&expected).unwrap(),
            "{operation}"
        );
        if operation == "simulate_from_graph" {
            assert!(actual["result"]["samples"].as_array().unwrap().len() > 1);
        }
    }
    assert_eq!(crate::graph_api::parses(), parses);
    release_dataset(&handle).unwrap();
}
#[test]
fn capacity_release_and_worker_session_fences_preserve_live_handles() {
    reset();
    let source = "<urn:s> <urn:p> \"one\" .";
    let a = retain(source);
    let b = retain(source);
    let c = retain(source);
    assert_ne!(a, b);
    assert!(retain_dataset(source, "native-tests")
        .unwrap_err()
        .contains("DatasetRegistryFull"));
    assert!(invoke_retained_dataset(&a, "inspect_guideline36", "[]").is_ok());
    release_dataset(&b).unwrap();
    let d = retain(source);
    assert_ne!(d, b);
    assert!(invoke_retained_dataset(&b, "inspect_guideline36", "[]")
        .unwrap_err()
        .contains("UnknownDatasetHandle"));
    assert!(
        invoke_retained_dataset("another-worker:1", "inspect_guideline36", "[]")
            .unwrap_err()
            .contains("UnknownDatasetHandle")
    );
    assert!(retain_dataset(source, "another-worker")
        .unwrap_err()
        .contains("DatasetSessionMismatch"));
    for handle in [a, c, d] {
        release_dataset(&handle).unwrap();
    }
}
#[test]
fn malformed_calls_and_mutated_copies_cannot_damage_the_retained_snapshot() {
    reset();
    let expected = crate::generate_workspace_layer("not RDF", "hmi", "");
    let invalid = retain("not RDF");
    let actual =
        invoke_retained_dataset(&invalid, "generate_workspace_layer", r#"["hmi",""]"#).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&actual).unwrap(),
        serde_json::from_str::<Value>(&expected).unwrap()
    );
    release_dataset(&invalid).unwrap();
    assert!(retain_dataset("", "bad:session").is_err());
    let source = "<urn:s> <urn:p> \"01\"^^<http://www.w3.org/2001/XMLSchema#integer> .";
    let handle = retain(source);
    let (copy, _) = crate::graph_api::prepare(source).unwrap();
    let before = copy.store().fingerprint().unwrap();
    copy.add_iri("urn:s", "urn:extra", "urn:value").unwrap();
    assert_eq!(
        crate::graph_api::prepare(source)
            .unwrap()
            .0
            .store()
            .fingerprint()
            .unwrap(),
        before
    );
    for (operation, args) in [
        ("inspect_guideline36", "not JSON"),
        ("inspect_guideline36", "[1]"),
        ("inspect_guideline36", "[\"extra\"]"),
        ("compile_project", "[]"),
    ] {
        assert!(invoke_retained_dataset(&handle, operation, args).is_err());
    }
    assert!(release_dataset("native-tests:01").is_err());
    release_dataset(&handle).unwrap();
    assert!(release_dataset(&handle).is_err());
}

#[test]
fn busy_registry_and_exhausted_ids_return_errors_without_reusing_handles() {
    reset();
    REGISTRY.with(|registry| {
        let _guard = registry.borrow_mut();
        assert!(retain_dataset("", "native-tests").is_err());
        assert!(release_dataset("native-tests:1").is_err());
        assert!(invoke_retained_dataset("native-tests:1", "inspect_guideline36", "[]").is_err());
        assert!(super::prepared("").is_err());
    });
    REGISTRY.with(|registry| registry.borrow_mut().sequence = u64::MAX);
    assert!(retain_dataset("<urn:s> <urn:p> <urn:o> .", "native-tests")
        .unwrap_err()
        .contains("DatasetHandleExhausted"));
    assert!(REGISTRY.with(|registry| registry.borrow().entries.is_empty()));
    reset();
}
