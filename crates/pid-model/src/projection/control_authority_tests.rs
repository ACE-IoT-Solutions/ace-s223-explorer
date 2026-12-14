use super::*;
fn reference() -> Graph {
    let project = parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap();
    let graph = compile(&project).unwrap();
    legacy_function_metadata(&graph, &project);
    graph
}
// Modern writers emit canonical S231 only. Explicitly construct retained historical
// records so these tests actually exercise contradictions, rather than editing a
// sole authoritative source and expecting it to disagree with absent metadata.
fn legacy_function_metadata(graph: &Graph, project: &ProjectDocument) {
    for function in &project.function_blocks {
        let iri = resource_iri(project, &function.id);
        graph
            .add_iri(
                &iri,
                &format!("{APP_NS}implementationClass"),
                &function.class_iri,
            )
            .unwrap();
        if let Some(parameters) = &function.parameters {
            graph
                .add_literal(
                    &iri,
                    &format!("{APP_NS}parameters"),
                    &serde_json::to_string(parameters).unwrap(),
                )
                .unwrap();
        }
    }
}
fn assert_rejected_control(graph: &Graph, code: &str) {
    let projection =
        project_graph(graph, None).expect("Bad control context retains the physical projection");
    assert!(!projection.document.equipment.is_empty());
    assert!(!projection.document.connections.is_empty());
    assert!(
        projection.document.function_blocks.is_empty(),
        "No executable controls may survive contradictory source facts"
    );
    assert!(
        projection
            .control_diagnostics
            .iter()
            .any(|d| d.code == code),
        "{:?}",
        projection.control_diagnostics
    );
}
fn replace_literal(graph: &Graph, subject: &str, predicate: &str, value: &str) {
    for quad in graph
        .store()
        .iter()
        .filter_map(Result::ok)
        .filter(|q| {
            q.subject.to_string() == format!("<{subject}>") && q.predicate.as_str() == predicate
        })
        .collect::<Vec<_>>()
    {
        graph.store().remove(&quad).unwrap();
    }
    graph
        .add_typed_literal(
            subject,
            predicate,
            value,
            "http://www.w3.org/2001/XMLSchema#double",
        )
        .unwrap();
}
fn conflict(graph: &Graph) {
    assert_rejected_control(graph, "ConflictingControlFacts");
}
#[test]
fn changed_standard_parameter_cannot_be_shadowed_by_stale_app_json() {
    let graph = reference();
    replace_literal(
        &graph,
        "urn:pid:reference-vav:cdl-parameter:cooling-loop:f_k",
        "http://data.ashrae.org/S231#value",
        "0.8",
    );
    conflict(&graph);
    let pure = graph.clone();
    for quad in pure.store().iter().collect::<Result<Vec<_>, _>>().unwrap() {
        if quad.predicate.as_str().starts_with(APP_NS) {
            pure.store().remove(&quad).unwrap();
        }
    }
    let projection = project_graph(&pure, None).unwrap();
    assert_eq!(
        projection.document.function_blocks[0]
            .parameters
            .as_ref()
            .unwrap()["k"],
        s223_model::ControlValue::Real(0.8)
    );
}
#[test]
fn legacy_alias_requires_the_actual_standard_compatibility_assignments() {
    let mut project = parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap();
    project.function_blocks[0].class_iri = s223_model::SUPPLY_AIR_CONTROL.into();
    project.function_blocks[0].parameters = None;
    let graph = compile(&project).unwrap();
    legacy_function_metadata(&graph, &project);
    assert!(project_graph(&graph, None)
        .unwrap()
        .control_diagnostics
        .is_empty());
    replace_literal(
        &graph,
        "urn:pid:reference-vav:cdl-parameter:cooling-loop:f_k",
        "http://data.ashrae.org/S231#value",
        "0.8",
    );
    conflict(&graph);
}
#[test]
fn changed_standard_connector_cannot_be_shadowed_by_editor_bindings() {
    let graph = reference();
    graph
        .add_iri(
            &format!(
                "urn:pid:reference-vav:cdl-port:cooling-loop:{}",
                s223_model::control_instance_name("u_m")
            ),
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#value",
            "urn:pid:reference-vav:entity:supply-temp-setpoint",
        )
        .unwrap();
    // A duplicate connector value is already contradictory even if the original
    // happens to sort before the added value in a query engine.
    assert_rejected_control(&graph, "InvalidStandardControl");
}
#[test]
fn deleted_standard_wire_cannot_be_recreated_from_stale_editor_metadata() {
    let project = parse(include_str!(
        "../../../../examples/sequence-heating-cooling.json"
    ))
    .unwrap();
    let graph = compile(&project).unwrap();
    for wire in project.function_wires.iter().flatten() {
        let subject = format!("urn:pid:{}:legacy-wire:{}", project.project.id, wire.id);
        for (predicate, object) in [
            (
                "http://www.w3.org/1999/02/22-rdf-syntax-ns#type".to_owned(),
                format!("{APP_NS}ControlWire"),
            ),
            (
                format!("{APP_NS}fromFunction"),
                resource_iri(&project, &wire.from.function_id),
            ),
            (
                format!("{APP_NS}toFunction"),
                resource_iri(&project, &wire.to.function_id),
            ),
            (
                format!("{APP_NS}boundProperty"),
                control_signal_iri(&project, wire),
            ),
        ] {
            graph.add_iri(&subject, &predicate, &object).unwrap();
        }
        graph
            .add_literal(&subject, &format!("{APP_NS}fromPort"), &wire.from.port)
            .unwrap();
        graph
            .add_literal(&subject, &format!("{APP_NS}toPort"), &wire.to.port)
            .unwrap();
    }
    assert!(project_graph(&graph, None)
        .unwrap()
        .control_diagnostics
        .is_empty());
    let edge = graph
        .store()
        .iter()
        .filter_map(Result::ok)
        .find(|q| q.predicate.as_str() == "http://data.ashrae.org/S231#isConnectedTo")
        .unwrap();
    graph.store().remove(&edge).unwrap();
    conflict(&graph);
}
