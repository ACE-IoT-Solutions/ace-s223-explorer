//! Runtime role metadata is an analytics binding input, independent of physical presentation.
use super::*;
fn set_role(graph: &s223_rdf::Graph, property: &str, owner: &str) {
    graph.load_trig(&format!(r#"<{}metadata> {{ <{property}> <{}runtimeParameterFor> "ahu-controller.minimumOutdoorDamperPosition"; <{}runtimeParameterOwner> <{owner}>. }}"#,pid_model::APP_NS,pid_model::APP_NS,pid_model::APP_NS)).unwrap();
}
#[test]
fn runtime_role_swap_and_removal_invalidate_only_analytics_binding_cache() {
    let doc =
        pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap();
    let graph = pid_model::compile(&doc).unwrap();
    let owner = pid_model::resource_iri(&doc, "ahu");
    let first = pid_model::resource_iri(&doc, "minimum-outdoor-design-value");
    let second = pid_model::resource_iri(&doc, "outdoor-damper-command");
    static_layers::clear();
    let base = static_layers::generate(&graph, None);
    assert!(base.fdd.unwrap().apar_instances[0]
        .parameter_bindings
        .is_empty());
    assert_eq!(static_layers::evaluations(), [1, 1, 1]);
    set_role(&graph, &first, &owner);
    let changed = static_layers::generate(&graph, None);
    assert_eq!(
        changed.fdd.unwrap().apar_instances[0].parameter_bindings
            [&s223_fdd::AparParameter::MinimumDamperPosition],
        first
    );
    assert_eq!(static_layers::evaluations(), [1, 1, 2]);
    for quad in graph.store().iter().filter_map(Result::ok).filter(|q| {
        q.subject.to_string() == format!("<{first}>")
            && q.predicate
                .as_str()
                .starts_with(&format!("{}runtimeParameter", pid_model::APP_NS))
    }) {
        graph.store().remove(&quad).unwrap();
    }
    set_role(&graph, &second, &owner);
    let swapped = static_layers::generate(&graph, None);
    assert_eq!(
        swapped.fdd.unwrap().apar_instances[0].parameter_bindings
            [&s223_fdd::AparParameter::MinimumDamperPosition],
        second
    );
    assert_eq!(static_layers::evaluations(), [1, 1, 3]);
    for quad in graph.store().iter().filter_map(Result::ok).filter(|q| {
        q.predicate
            .as_str()
            .starts_with(&format!("{}runtimeParameter", pid_model::APP_NS))
    }) {
        graph.store().remove(&quad).unwrap();
    }
    assert!(static_layers::generate(&graph, None)
        .fdd
        .unwrap()
        .apar_instances[0]
        .parameter_bindings
        .is_empty());
    assert_eq!(static_layers::evaluations(), [1, 1, 3]); // Exact original input reuses its own cached result.
}
