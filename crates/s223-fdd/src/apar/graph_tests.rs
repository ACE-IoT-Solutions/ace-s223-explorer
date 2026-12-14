use super::*;
fn graph(input: &str) -> s223_rdf::Graph {
    let document = pid_model::parse(input).unwrap();
    let graph = pid_model::compile(&document).unwrap();
    pid_model::project_graph(&graph, None).unwrap().graph
}
#[test]
fn graph_matching_preserves_each_exact_outlet_and_never_invents_missing_commands() {
    let reference = generate_apar(&graph(include_str!(
        "../../../../examples/single-duct-vav.json"
    )))
    .unwrap();
    assert_eq!(reference.len(), 1);
    let instance = &reference[0];
    assert_eq!(
        instance.location_id,
        "urn:pid:reference-vav:port:ahu:supply-air-out"
    );
    assert_eq!(
        instance.bindings[&Signal::Supply],
        "urn:pid:reference-vav:entity:supply-temp"
    );
    assert!(instance.bindings.contains_key(&Signal::Cooling));
    assert!(!instance.bindings.contains_key(&Signal::Heating));
    assert!(instance
        .diagnostics
        .iter()
        .any(|d| d.code == "AparMissingSignal"));
    let branches = generate_apar(&graph(include_str!(
        "../../../../examples/branched-air-water.json"
    )))
    .unwrap();
    assert_eq!(branches.len(), 2);
    assert_eq!(
        branches
            .iter()
            .map(|i| i.location_id.clone())
            .collect::<BTreeSet<_>>()
            .len(),
        2
    );
}
#[test]
fn economizer_temperatures_are_matched_by_observed_roles_and_mixing_topology() {
    let instances = generate_apar(&graph(include_str!(
        "../../../../examples/economizer-dual-path.json"
    )))
    .unwrap();
    assert_eq!(instances.len(), 1);
    let b = &instances[0].bindings;
    for (signal, name) in [
        (Signal::Outdoor, "outdoor-temperature"),
        (Signal::Return, "return-temperature"),
        (Signal::Mixed, "mixed-temperature"),
    ] {
        assert!(
            b[&signal].ends_with(&format!(":entity:{name}")),
            "{signal:?}"
        );
    }
}
#[test]
fn container_only_supply_observation_is_not_a_measurement_point() {
    let mut document =
        pid_model::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap();
    document.sensors[0].observation_location = Some("ahu".into());
    document
        .properties
        .iter_mut()
        .find(|p| p.id == "supply-temp")
        .unwrap()
        .owner = "ahu".into();
    let graph = pid_model::compile(&document).unwrap();
    let projection = pid_model::project_graph(&graph, None).unwrap();
    let instances = generate_apar(&projection.graph).unwrap();
    assert_eq!(instances.len(), 1);
    assert!(!instances[0].bindings.contains_key(&Signal::Supply));
    assert!(instances[0]
        .diagnostics
        .iter()
        .any(|d| d.code == "AparMissingSignal" && d.message.contains("Supply")));
}

#[test]
fn missing_supply_sensor_preserves_a_topology_instance_and_explicit_inapplicability() {
    let mut document =
        pid_model::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap();
    document.sensors.clear();
    let graph = pid_model::compile(&document).unwrap();
    let projection = pid_model::project_graph(&graph, None).unwrap();
    let instances = generate_apar(&projection.graph).unwrap();
    assert_eq!(instances.len(), 1);
    assert!(!instances[0].bindings.contains_key(&Signal::Supply));
    let evaluation = evaluate_apar(&instances, &[], &AparParameters::default());
    assert_eq!(
        evaluation.results[24].applicability,
        Applicability::NotApplicable
    );
    assert!(evaluation.results[24]
        .prerequisite_reason
        .as_ref()
        .unwrap()
        .contains("Supply"));
}

#[test]
fn standard_pid_sequence_binds_actual_heating_and_cooling_valves_without_app_graph() {
    let document = pid_model::parse(include_str!(
        "../../../../examples/sequence-heating-cooling.json"
    ))
    .unwrap();
    let asserted = pid_model::compile(&document).unwrap();
    let pure = s223_rdf::Graph::new().unwrap();
    pure.load_turtle(&asserted.to_turtle().unwrap()).unwrap();
    let graph = pid_model::project_graph(&pure, None).unwrap().graph;
    let instances = generate_apar(&graph).unwrap();
    assert_eq!(instances.len(), 1, "{instances:?}");
    assert_eq!(
        instances[0].bindings[&Signal::Heating],
        pid_model::resource_iri(&document, "heating-valve-command")
    );
    assert_eq!(
        instances[0].bindings[&Signal::Cooling],
        pid_model::resource_iri(&document, "cooling-valve-command")
    );
}

#[test]
fn external_valve_commands_bind_by_actual_air_branch_without_a_producer_function() {
    let mut document =
        pid_model::parse(include_str!("../../../../examples/branched-air-water.json")).unwrap();
    document.function_blocks.clear();
    let asserted = pid_model::compile(&document).unwrap();
    let pure = s223_rdf::Graph::new().unwrap();
    pure.load_turtle(&asserted.to_turtle().unwrap()).unwrap();
    let projected = pid_model::project_graph(&pure, None).unwrap().graph;
    let instances = generate_apar(&projected).unwrap();
    assert_eq!(instances.len(), 2);
    let commands = instances
        .iter()
        .map(|instance| {
            instance
                .bindings
                .get(&Signal::Cooling)
                .unwrap_or_else(|| panic!("{instance:?}"))
                .clone()
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(
        commands.len(),
        2,
        "The water loop must not cross-bind air branches"
    );
    for instance in instances {
        let suffix = if instance.location_id.contains("fan-2") {
            "valve-2-command"
        } else {
            "cooling-valve-command"
        };
        assert!(
            instance.bindings[&Signal::Cooling].ends_with(&format!(":entity:{suffix}")),
            "{instance:?}"
        );
    }
}
