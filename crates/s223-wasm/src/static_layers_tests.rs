//! Actual projection counters and source-preservation witnesses for context-only edits.
use super::*;
use serde_json::Value;
fn sample() -> ProjectDocument {
    pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap()
}
fn compiled(document: &ProjectDocument) -> Graph {
    pid_model::compile_layers(document).unwrap()
}
fn artifacts(document: &ProjectDocument) -> Value {
    serde_json::from_str(&crate::generate_artifacts(
        &serde_json::to_string(document).unwrap(),
    ))
    .unwrap()
}
fn equal<T: serde::Serialize>(a: &T, b: &T) {
    assert_eq!(
        serde_json::to_value(a).unwrap(),
        serde_json::to_value(b).unwrap()
    );
}

#[test]
fn pi_parameter_changes_reuse_static_and_baseline_projections_but_current_control_changes() {
    clear();
    let original = sample();
    let before = artifacts(&original);
    let counts = evaluations();
    for layer in ["brick", "scene", "svg", "fdd", "cdl"] {
        assert!(
            !before[layer].is_null(),
            "{layer}: {}",
            before["diagnostics"]
        );
    }
    let mut changed = original.clone();
    changed
        .function_blocks
        .iter_mut()
        .find(|function| function.class_iri.ends_with(".PID"))
        .unwrap()
        .parameters
        .as_mut()
        .unwrap()
        .insert("k".into(), s223_model::ControlValue::Real(0.052));
    let after = artifacts(&changed);
    assert_eq!(evaluations(),counts,"PI values must not rerun Brick, P&ID or APAR binding projections, including the staged baseline");
    for layer in ["brick", "scene", "svg", "fdd"] {
        assert_eq!(
            after[layer], before[layer],
            "{layer} changed on parameter-only edit"
        );
    }
    assert_ne!(after["cdl"], before["cdl"]);
    assert!(
        after["cdl"]["cxfJson"].as_str().unwrap().contains("0.052"),
        "Current control context must never be cached with static projections"
    );
}

#[test]
fn model_label_and_topology_edits_invalidate_native_projection_results() {
    clear();
    let doc = sample();
    let original = compiled(&doc);
    let _ = generate(&original, None);
    let first = evaluations();
    let changed = original.clone();
    let name = changed
        .store()
        .iter()
        .map(Result::unwrap)
        .find(|quad| {
            quad.subject.to_string() == "<urn:pid:apar-instrumented-ahu:entity:supply-temp>"
                && quad.predicate.as_str() == "http://www.w3.org/2000/01/rdf-schema#label"
        })
        .unwrap();
    changed.store().remove(&name).unwrap();
    changed
        .add_literal(
            "urn:pid:apar-instrumented-ahu:entity:supply-temp",
            "http://www.w3.org/2000/01/rdf-schema#label",
            "Changed exact model measurement",
        )
        .unwrap();
    let renamed = generate(&changed, None);
    assert!(evaluations().iter().zip(first).all(|(new, old)| *new > old));
    assert!(renamed
        .scene
        .as_ref()
        .unwrap()
        .bindings
        .iter()
        .any(|binding| binding.label == "Changed exact model measurement"));
    equal(&renamed.brick, &brick_view::generate_graph(&changed).ok());
    equal(
        &renamed.scene,
        &s223_graphics::generate_graph(&changed, None).ok(),
    );
    equal(&renamed.fdd, &s223_fdd::generate_graph(&changed).ok());
    let previous = evaluations();
    let edge = changed
        .store()
        .iter()
        .map(Result::unwrap)
        .find(|quad| quad.predicate.as_str() == format!("{}connectsAt", s223_rdf::S223_NS))
        .unwrap();
    changed.store().remove(&edge).unwrap();
    let disconnected = generate(&changed, None);
    assert!(evaluations()
        .iter()
        .zip(previous)
        .all(|(new, old)| *new > old));
    equal(
        &disconnected.scene,
        &s223_graphics::generate_graph(&changed, None).ok(),
    );
    equal(
        &disconnected.brick,
        &brick_view::generate_graph(&changed).ok(),
    );
}

#[test]
fn presentation_wrapper_invalidates_brick_only_and_is_absent_from_pure_baseline() {
    clear();
    let original = sample();
    let graph = compiled(&original);
    let first = generate(&graph, None);
    let counts = evaluations();
    let change = pid_model::editor::apply_operation(&pid_model::editor::EditorRequest {
        document: original,
        operation: pid_model::editor::EditorOperation::WrapBrick {
            class: format!("{}System", brick_view::BRICK_NS),
            members: vec![pid_model::editor::EditorTarget {
                kind: pid_model::editor::EditorKind::Equipment,
                id: "ahu".into(),
                owner: None,
            }],
            name: Some("Optional presentation only".into()),
        },
    });
    assert!(change.applied, "{:?}", change.diagnostics);
    let wrapped = compiled(&change.document);
    let pure_before = crate::prepared_model::pure(&graph).unwrap();
    let pure_after = crate::prepared_model::pure(&wrapped).unwrap();
    assert!(
        pure_before.isomorphic(&pure_after),
        "Pure S223 must not include wrapper class, name or membership"
    );
    let after = generate(&wrapped, None);
    let evaluated = evaluations();
    assert_eq!(evaluated[0], counts[0] + 1);
    assert_eq!(&evaluated[1..], &counts[1..]);
    equal(&first.scene, &after.scene);
    equal(&first.fdd, &after.fdd);
    assert!(after
        .brick
        .unwrap()
        .entities
        .iter()
        .any(|entity| entity.label == "Optional presentation only"));
}

#[test]
fn exact_input_prepare_cache_preserves_blank_scope_and_returns_isolated_snapshots() {
    let source="@prefix s:<http://data.ashrae.org/standard223#>. <urn:cache:fan> a s:Fan;s:hasConnectionPoint _:in,_:out;s:hasOptionalConnectionPoint _:in,_:out. _:in a s:InletConnectionPoint;s:hasMedium s:Fluid-Air. _:out a s:OutletConnectionPoint;s:hasMedium s:Fluid-Air.";
    let (first, _) = crate::graph_api::prepare(source).unwrap();
    let snapshot = first.to_trig().unwrap();
    let parses = crate::graph_api::parses();
    let semantics = crate::prepared_model::evaluations();
    // Internal inference must enrich the same two blank interfaces, not create
    // a second disconnected blank-node copy by parsing the AF delta as new RDF.
    let blank_interfaces=first.store().iter().map(Result::unwrap).filter(|quad|quad.predicate.as_str()==TYPE&&matches!(&quad.object,RdfTerm::NamedNode(class) if class.as_str()==format!("{}InletConnectionPoint",s223_rdf::S223_NS)||class.as_str()==format!("{}OutletConnectionPoint",s223_rdf::S223_NS))).count();
    assert_eq!(blank_interfaces, 2);
    first
        .add_literal(
            "urn:cache:unrelated",
            "http://www.w3.org/2000/01/rdf-schema#label",
            "Caller mutation",
        )
        .unwrap();
    let (second, _) = crate::graph_api::prepare(source).unwrap();
    assert_eq!(second.to_trig().unwrap(), snapshot);
    assert_eq!(crate::graph_api::parses(), parses);
    assert_eq!(crate::prepared_model::evaluations(), semantics);
}

#[test]
fn exact_rdf_keys_preserve_literal_lexical_identity_and_scoped_blank_provenance() {
    let a = Graph::new().unwrap();
    let b = Graph::new().unwrap();
    a.load_turtle("<urn:p> <urn:value> \"01\"^^<http://www.w3.org/2001/XMLSchema#integer> .")
        .unwrap();
    b.load_turtle("<urn:p> <urn:value> \"1\"^^<http://www.w3.org/2001/XMLSchema#integer> .")
        .unwrap();
    assert_ne!(exact_key(&a).unwrap(), exact_key(&b).unwrap());
    let x = Graph::new().unwrap();
    let y = Graph::new().unwrap();
    x.load_turtle("_:same <urn:label> \"Same structure\" .")
        .unwrap();
    y.load_turtle("_:same <urn:label> \"Same structure\" .")
        .unwrap();
    assert!(x.isomorphic(&y));
    assert_ne!(
        exact_key(&x).unwrap(),
        exact_key(&y).unwrap(),
        "Independent blank scopes must never return cached old source identities"
    );
}

#[test]
fn static_cache_is_bounded_and_evicts_old_exact_inputs() {
    clear();
    let base = compiled(&sample());
    generate(&base, None);
    for n in 0..LIMIT {
        let graph = base.clone();
        graph
            .add_literal(
                "urn:cache:version",
                "http://www.w3.org/2000/01/rdf-schema#label",
                &n.to_string(),
            )
            .unwrap();
        generate(&graph, None);
    }
    let before = evaluations();
    generate(&base, None);
    assert!(evaluations()
        .iter()
        .zip(before)
        .all(|(new, old)| *new > old));
}

#[test]
fn generation_stages_show_pure_model_then_separate_actual_context_deltas() {
    let output = artifacts(&sample());
    let stages = output["stages"].as_array().unwrap();
    assert_eq!(stages[0]["id"], "s223");
    assert_eq!(stages[0]["addedContext"], serde_json::json!([]));
    let mut ids = std::collections::BTreeSet::new();
    for stage in &stages[1..] {
        let id = stage["id"].as_str().unwrap();
        assert!(id.starts_with("context-"));
        assert!(ids.insert(id));
        assert_ne!(id, "context");
    }
    for id in ["context-analytics", "context-simulation", "context-control"] {
        assert!(ids.contains(id), "{id}: {stages:?}");
    }
    let pure = &stages[0];
    assert!(pure["layers"].as_array().unwrap().iter().any(
        |layer| layer["layer"] == "hmi" && layer["coverage"]["supported"].as_u64().unwrap() > 0
    ));
}

#[test]
fn changing_model_parameter_association_refreshes_only_analytics_binding_and_reuses_closure() {
    clear();
    let mut project = sample();
    let mut replacement = project
        .properties
        .iter()
        .find(|p| p.id == "minimum-outdoor-design-value")
        .unwrap()
        .clone();
    replacement.id = "replacement-minimum-outdoor".into();
    replacement.value = Some("0.35".into());
    project.properties.push(replacement);
    let before = artifacts(&project);
    let counters = evaluations();
    let closures = crate::prepared_model::evaluations();
    let key = "urn:ace:s223-context:minimumOutdoorFraction";
    for binding in project.design_values.iter_mut().flatten() {
        binding.keys.retain(|old| old != key);
    }
    project
        .design_values
        .as_mut()
        .unwrap()
        .push(pid_model::DesignValueBinding {
            property: "replacement-minimum-outdoor".into(),
            keys: vec![key.into()],
        });
    let after = artifacts(&project);
    let changed = evaluations();
    assert_eq!(
        changed[0], counters[0],
        "Analytics role associations do not alter Brick geometry"
    );
    assert_eq!(
        changed[1], counters[1],
        "Analytics role associations do not alter engineering geometry"
    );
    assert_eq!(
        changed[2],
        counters[2] + 1,
        "Actual APAR/G36 binding must not be served from an old context association"
    );
    assert_eq!(
        crate::prepared_model::evaluations(),
        closures,
        "Association-only edits reuse official pure-model closure"
    );
    assert_eq!(
        before["fdd"]["aparInstances"][0]["modelValues"]["minimumOutdoorFraction"]["value"],
        0.2
    );
    assert_eq!(
        after["fdd"]["aparInstances"][0]["modelValues"]["minimumOutdoorFraction"]["value"],
        0.35
    );
}

#[test]
fn compiled_inferred_dataset_reuses_exact_closure_with_correct_asserted_provenance() {
    let project = sample();
    let compiled: Value = serde_json::from_str(&crate::compile_project(
        &serde_json::to_string(&project).unwrap(),
    ))
    .unwrap();
    let before = crate::prepared_model::evaluations();
    let (graph, report) = crate::graph_api::prepare(compiled["dataset"].as_str().unwrap()).unwrap();
    assert_eq!(
        crate::prepared_model::evaluations(),
        before,
        "A compiled closure must not trigger a second141904-triple semantic pass"
    );
    let asserted = Graph::new().unwrap();
    asserted
        .load_trig_snapshot(&report.asserted_turtle)
        .unwrap();
    assert_eq!(exact_key(&asserted).unwrap(),exact_key(&crate::prepared_model::pure(&graph).unwrap()).unwrap(),"Report assertions must describe the actual saturated input, not its earlier authoring subset");
    assert!(report.inferred_turtle.trim().is_empty());
}
