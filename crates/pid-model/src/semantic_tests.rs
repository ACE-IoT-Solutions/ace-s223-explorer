use super::*;
fn fixture() -> ProjectDocument {
    parse(include_str!("../../../examples/single-duct-vav.json")).unwrap()
}

fn fixture_with_logical_system() -> ProjectDocument {
    let mut project = fixture();
    project.systems = Some(vec![System {
        id: "test-system".into(),
        name: "Test system".into(),
        members: vec!["mixing-box".into(), "fan".into()],
        boundary_connection_points: vec![],
        assembly_equipment_id: None,
        brick_class_iri: None,
        layout: None,
    }]);
    project
}

#[test]
fn system_only_ahu_hosts_control_and_owns_a_quantifiable_setpoint() {
    let project = parse(include_str!(
        "../../../examples/system-only-air-handler.json"
    ))
    .unwrap();
    assert!(!project
        .equipment
        .iter()
        .any(|equipment| equipment.template == "air-handling-unit"));
    assert!(validate(&project).is_empty(), "{:?}", validate(&project));
    let graph = compile(&project).unwrap();
    assert!(ask(&graph,"<urn:pid:system-only-air-handler:entity:ahu> a s223:System; s223:hasProperty <urn:pid:system-only-air-handler:entity:supply-temp-setpoint>"));
    assert!(!ask(
        &graph,
        "<urn:pid:system-only-air-handler:entity:ahu> app:assemblyEquipment ?aggregate"
    ));
    assert!(ask(&graph,"<urn:pid:system-only-air-handler:entity:ahu-controller> a s223:Controller; s223:executes <urn:pid:system-only-air-handler:entity:cooling-loop>. <urn:pid:system-only-air-handler:entity:ahu> s223:hasMember <urn:pid:system-only-air-handler:entity:ahu-controller>"));
    assert!(ask(&graph,"<urn:pid:system-only-air-handler:entity:supply-temp> a s223:QuantifiableObservableProperty. <urn:pid:system-only-air-handler:port:fan:air-out> s223:hasProperty <urn:pid:system-only-air-handler:entity:supply-temp>"));
    assert!(ask(&graph,"<urn:pid:system-only-air-handler:entity:ahu> s223:hasBoundaryConnectionPoint <urn:pid:system-only-air-handler:port:outdoor-air-damper:air-in>"));
}
fn ask(graph: &s223_rdf::Graph, clause: &str) -> bool {
    // These mixed semantic/application assertions explicitly inspect the application union.
    let union = graph.application_union().unwrap();
    matches!(union.query(&format!("PREFIX s223: <http://data.ashrae.org/standard223#> PREFIX app: <urn:ace:s223-portal:> PREFIX qudt: <http://qudt.org/schema/qudt/> ASK {{ {clause} }}")).unwrap(),s223_rdf::QueryResults::Boolean(true))
}
#[test]
fn control_binding_emits_canonical_standard_function_without_shadow_editor_metadata() {
    let graph = compile(&fixture()).unwrap();
    assert!(ask(&graph,"?function a s223:Function; a <http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.PID>; s223:hasInput <urn:pid:reference-vav:entity:supply-temp>; s223:hasOutput <urn:pid:reference-vav:entity:cooling-valve-command>"));
    assert!(!ask(&graph, "?function a s223:FunctionBlock"));
    assert!(!ask(
        &graph,
        "?function s223:hasImplementation ?implementation"
    ));
    assert!(!ask(&graph, "?function app:implementationClass ?shadow"));
    assert!(!ask(&graph, "?function app:hasBinding ?shadow"));
    assert!(ask(
        &graph,
        r#"?function <http://data.ashrae.org/S231#hasInput> ?input; <http://data.ashrae.org/S231#hasOutput> ?output. ?input <http://data.ashrae.org/S231#label> "u_m"; <http://www.w3.org/1999/02/22-rdf-syntax-ns#value> <urn:pid:reference-vav:entity:supply-temp>. ?output <http://data.ashrae.org/S231#label> "y"; <http://www.w3.org/1999/02/22-rdf-syntax-ns#value> <urn:pid:reference-vav:entity:cooling-valve-command>"#
    ));
}
#[test]
fn quantitative_properties_preserve_units_quantity_and_typed_value() {
    let graph = compile(&fixture()).unwrap();
    assert!(ask(&graph,"<urn:pid:reference-vav:entity:supply-temp> a s223:QuantifiableObservableProperty; qudt:hasUnit <http://qudt.org/vocab/unit/DEG_C>; qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>"));
    assert!(ask(&graph,"<urn:pid:reference-vav:entity:supply-temp-setpoint> s223:hasValue ?value. FILTER(datatype(?value)=<http://www.w3.org/2001/XMLSchema#double> && ?value=13)"));
}
#[test]
fn unsupported_implementations_missing_ports_and_nonfinite_values_are_errors() {
    let mut doc = fixture_with_logical_system();
    doc.function_blocks[0].class_iri = "https://example.org/Unsupported".into();
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "UnsupportedFunctionImplementation"));
    let mut doc = fixture_with_logical_system();
    // The retained private interface requires its command output; standard
    // elementary outputs may legitimately be unused in a larger block graph.
    doc.function_blocks[0].class_iri = s223_model::SUPPLY_AIR_CONTROL.into();
    doc.function_blocks[0].parameters = None;
    doc.function_blocks[0].bindings.retain(|b| b.port != "y");
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "MissingFunctionBinding"));
    let mut standard = fixture_with_logical_system();
    standard.function_blocks[0]
        .bindings
        .retain(|b| b.port != "u_m");
    assert!(validate(&standard)
        .iter()
        .any(|d| d.code == "MissingFunctionBinding"));
    let mut doc = fixture_with_logical_system();
    doc.properties[0].value = Some("NaN".into());
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "InvalidNumericValue"));
}

#[test]
fn typed_model_reads_compiled_equipment_properties_functions_and_system_members() {
    let graph = compile(&fixture()).unwrap();
    let view = s223_model::read_model(&graph).unwrap();
    assert_eq!(view.equipment.len(), 12);
    assert_eq!(view.other_connectables.len(), 2);
    assert_eq!(view.connections.len(), 11);
    assert_eq!(view.properties.len(), 3);
    assert_eq!(view.functions.len(), 1);
    assert_eq!(view.systems.len(), 1); // The project-level air-boundary System remains implicit.
    assert!(ask(&graph,"<urn:pid:reference-vav:entity:ahu> s223:contains <urn:pid:reference-vav:entity:mixing-box>, <urn:pid:reference-vav:entity:coil>, <urn:pid:reference-vav:entity:fan>, <urn:pid:reference-vav:entity:sensor>"));
}

#[test]
fn physical_aggregate_legacy_fixture_keeps_ahu_inlets_mixer_and_zone_connections() {
    let project = parse(include_str!(
        "../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    let graph = compile(&project).unwrap();
    assert!(ask(&graph,"<urn:pid:physical-air-handler-legacy:entity:ahu> s223:hasConnectionPoint ?outside,?return,?supply. ?outside a s223:InletConnectionPoint; s223:hasRole s223:Role-OutdoorAirIntake. ?return a s223:InletConnectionPoint; s223:hasRole s223:Role-Return. ?supply a s223:OutletConnectionPoint; s223:hasRole s223:Role-Supply"));
    assert!(ask(&graph,"<urn:pid:physical-air-handler-legacy:port:outdoor-air-damper:air-in> s223:mapsTo <urn:pid:physical-air-handler-legacy:port:ahu:outdoor-air-in>"));
    assert!(ask(&graph,"<urn:pid:physical-air-handler-legacy:entity:ahu> s223:contains <urn:pid:physical-air-handler-legacy:entity:fan>. <urn:pid:physical-air-handler-legacy:entity:mixing-box> a s223:Junction. <urn:pid:physical-air-handler-legacy:entity:zone-1> s223:encloses <urn:pid:physical-air-handler-legacy:entity:zone-air-space>"));
    assert!(ask(&graph,"<urn:pid:physical-air-handler-legacy:entity:ahu-system> a s223:System; s223:hasMember <urn:pid:physical-air-handler-legacy:entity:ahu>; s223:hasBoundaryConnectionPoint <urn:pid:physical-air-handler-legacy:port:ahu:outdoor-air-in>; app:assemblyEquipment <urn:pid:physical-air-handler-legacy:entity:ahu>"));
}

#[test]
fn default_single_and_branched_examples_keep_physical_ahu_topology_and_branch_measurements() {
    let single = compile(&fixture()).unwrap();
    assert!(ask(&single, "<urn:pid:reference-vav:entity:ahu> a s223:AirHandlingUnit; s223:contains <urn:pid:reference-vav:entity:mixing-box>, <urn:pid:reference-vav:entity:filter>, <urn:pid:reference-vav:entity:coil>, <urn:pid:reference-vav:entity:fan>, <urn:pid:reference-vav:entity:valve>, <urn:pid:reference-vav:entity:sensor>"));
    assert!(ask(&single, "<urn:pid:reference-vav:port:ahu:supply-air-out> s223:hasProperty <urn:pid:reference-vav:entity:supply-temp>. <urn:pid:reference-vav:entity:ahu> s223:hasConnectionPoint <urn:pid:reference-vav:port:ahu:supply-air-out>, <urn:pid:reference-vav:port:ahu:chilled-water-in>, <urn:pid:reference-vav:port:ahu:chilled-water-out>. <urn:pid:reference-vav:port:valve:water-in> s223:mapsTo <urn:pid:reference-vav:port:ahu:chilled-water-in>. <urn:pid:reference-vav:port:fan:air-out> s223:mapsTo <urn:pid:reference-vav:port:ahu:supply-air-out>"));
    assert!(ask(&single, "<urn:pid:reference-vav:entity:sensor> s223:hasObservationLocation <urn:pid:reference-vav:port:ahu:supply-air-out>"));

    let branched = parse(include_str!("../../../examples/branched-air-water.json")).unwrap();
    assert!(validate(&branched).is_empty(), "{:?}", validate(&branched));
    let graph = compile(&branched).unwrap();
    assert!(ask(&graph, "<urn:pid:branched-air-water:entity:ahu> s223:contains <urn:pid:branched-air-water:entity:air-split>, <urn:pid:branched-air-water:entity:air-merge>, <urn:pid:branched-air-water:entity:coil-2>, <urn:pid:branched-air-water:entity:fan-2>, <urn:pid:branched-air-water:entity:sensor-2>"));
    assert!(ask(&graph, "<urn:pid:branched-air-water:entity:sensor> s223:hasObservationLocation <urn:pid:branched-air-water:port:fan:air-out>. <urn:pid:branched-air-water:entity:sensor-2> s223:hasObservationLocation <urn:pid:branched-air-water:port:fan-2:air-out>"));
    assert!(ask(&graph, "<urn:pid:branched-air-water:port:fan:air-out> s223:hasProperty <urn:pid:branched-air-water:entity:supply-temp>. <urn:pid:branched-air-water:port:fan-2:air-out> s223:hasProperty <urn:pid:branched-air-water:entity:branch-2-temp>"));
    assert!(ask(&graph, "<urn:pid:branched-air-water:entity:ahu-controller> a s223:Controller; s223:executes <urn:pid:branched-air-water:entity:cooling-loop>, <urn:pid:branched-air-water:entity:cooling-loop-2>"));
}

#[test]
fn systems_reject_unknown_members_cycles_and_nonmember_boundary_ports() {
    let mut doc = fixture_with_logical_system();
    let system = &mut doc.systems.as_mut().unwrap()[0];
    system.members.push("missing-member".into());
    system.boundary_connection_points.push(Endpoint {
        equipment: "missing".into(),
        port: "outside-in".into(),
    });
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "MissingSystemMember"));
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "InvalidSystemBoundaryConnectionPoint"));

    let mut doc = fixture_with_logical_system();
    doc.systems.as_mut().unwrap()[0]
        .members
        .push("zone-air-space".into());
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "InvalidSystemMemberType"));

    let mut doc = fixture_with_logical_system();
    doc.systems.as_mut().unwrap()[0].id = "fan".into();
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "InvalidOrDuplicateId"));

    let mut doc = fixture_with_logical_system();
    doc.systems.as_mut().unwrap()[0]
        .members
        .push("nested".into());
    doc.systems.as_mut().unwrap().push(System {
        id: "nested".into(),
        name: "Nested".into(),
        members: vec!["test-system".into()],
        boundary_connection_points: vec![],
        assembly_equipment_id: None,
        brick_class_iri: None,
        layout: None,
    });
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "CyclicSystemMembership"));
}

#[test]
fn system_boundary_can_belong_to_a_transitive_equipment_member() {
    let mut doc = fixture_with_logical_system();
    doc.equipment
        .iter_mut()
        .find(|e| e.id == "fan")
        .unwrap()
        .contained_in = None;
    doc.connections
        .retain(|c| c.from.equipment != "fan" || c.from.port != "air-out");
    doc.equipment
        .iter_mut()
        .find(|e| e.id == "fan")
        .unwrap()
        .ports
        .iter_mut()
        .find(|p| p.id == "air-out")
        .unwrap()
        .maps_to = None;
    doc.systems.as_mut().unwrap().push(System {
        id: "outer-system".into(),
        name: "Outer system".into(),
        members: vec!["test-system".into()],
        boundary_connection_points: vec![Endpoint {
            equipment: "fan".into(),
            port: "air-out".into(),
        }],
        assembly_equipment_id: None,
        brick_class_iri: None,
        layout: None,
    });
    assert!(
        validate(&doc)
            .iter()
            .all(|diagnostic| diagnostic.severity != Severity::Error),
        "{:?}",
        validate(&doc)
    );
    let graph = compile(&doc).unwrap();
    assert!(ask(&graph, "<urn:pid:reference-vav:entity:outer-system> s223:hasMember <urn:pid:reference-vav:entity:test-system>; s223:hasBoundaryConnectionPoint <urn:pid:reference-vav:port:fan:air-out>"));
}

#[test]
fn omitted_systems_keep_legacy_document_and_graph_behavior() {
    let mut doc = parse(include_str!(
        "../../../examples/physical-air-handler-legacy.json"
    ))
    .unwrap();
    doc.systems = None;
    let json = stable_json(&doc).unwrap();
    assert!(!json.contains("\"systems\""));
    let graph = compile(&doc).unwrap();
    assert!(!ask(
        &graph,
        "<urn:pid:reference-vav:entity:ahu> a s223:System"
    ));
}

#[test]
fn migration_retains_repairable_semantic_errors_but_compilation_does_not() {
    let mut project = fixture();
    project.connections[0].from.equipment = "missing".into();
    let source = stable_json(&project).unwrap();
    let migrated = migrate_project(&source);
    assert!(migrated.document.is_some());
    assert!(migrated
        .diagnostics
        .iter()
        .any(|d| d.code == "MissingEndpoint"));
    assert!(compile(&project).is_err());
}

#[test]
fn observation_descriptor_keeps_sensor_at_exact_supply_port_location() {
    let graph = compile(&fixture()).unwrap();
    assert!(ask(&graph,"<urn:pid:reference-vav:entity:sensor> a s223:TemperatureSensor; s223:observes <urn:pid:reference-vav:entity:supply-temp>; s223:hasObservationLocation <urn:pid:reference-vav:port:ahu:supply-air-out>"));
    assert!(ask(&graph,"<urn:pid:reference-vav:entity:sat-sensor> a app:ObservationBinding; app:sensorEquipment <urn:pid:reference-vav:entity:sensor>"));
    assert!(!ask(
        &graph,
        "<urn:pid:reference-vav:entity:sat-sensor> a s223:Sensor"
    ));
    assert!(ask(&graph,"<urn:pid:reference-vav:port:ahu:supply-air-out> s223:hasProperty <urn:pid:reference-vav:entity:supply-temp>"));
    assert_eq!(s223_model::read_model(&graph).unwrap().sensors.len(), 1);
}

#[test]
fn single_duct_terminal_has_actual_internal_damper_and_valid_port_mapping() {
    let graph = compile(&fixture()).unwrap();
    assert!(ask(&graph,"<urn:pid:reference-vav:entity:vav> a s223:SingleDuctTerminal; s223:contains <urn:pid:reference-vav:entity:vav-damper>. <urn:pid:reference-vav:entity:vav-damper> a s223:Damper. <urn:pid:reference-vav:port:vav-damper:air-in> s223:mapsTo <urn:pid:reference-vav:port:vav:air-in>"));
}

#[test]
fn junction_medium_follows_ports_and_rejects_cross_fluid_mix() {
    let mut project = fixture();
    project
        .connections
        .retain(|edge| edge.from.equipment != "mixing-box" && edge.to.equipment != "mixing-box");
    let junction = project
        .equipment
        .iter_mut()
        .find(|node| node.id == "mixing-box")
        .unwrap();
    for port in &mut junction.ports {
        port.medium = "water".into();
    }
    let graph = compile(&project).unwrap();
    assert!(ask(
        &graph,
        "<urn:pid:reference-vav:entity:mixing-box> s223:hasMedium s223:Fluid-Water"
    ));
    assert!(!ask(
        &graph,
        "<urn:pid:reference-vav:entity:mixing-box> s223:hasMedium s223:Fluid-Air"
    ));
    project
        .equipment
        .iter_mut()
        .find(|node| node.id == "mixing-box")
        .unwrap()
        .ports[0]
        .medium = "air".into();
    assert!(compile(&project)
        .err()
        .unwrap()
        .iter()
        .any(|diagnostic| diagnostic.code == "InvalidJunctionMedium"
            && diagnostic.targets == vec!["mixing-box".to_owned()]));
}

#[test]
fn interior_alias_is_never_a_system_boundary_even_when_only_outer_port_connects() {
    let mut project = parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    assert!(endpoint_connected(&project, "ahu", "supply-air-out"));
    assert!(!endpoint_connected(&project, "fan", "air-out"));
    let fan = project.equipment.iter().find(|e| e.id == "fan").unwrap();
    assert_eq!(fan.contained_in.as_deref(), Some("ahu"));
    assert!(fan
        .ports
        .iter()
        .find(|p| p.id == "air-out")
        .unwrap()
        .maps_to
        .is_some());
    project.systems = Some(vec![System {
        id: "interior-boundary".into(),
        name: "Interior boundary".into(),
        members: vec!["fan".into()],
        boundary_connection_points: vec![Endpoint {
            equipment: "fan".into(),
            port: "air-out".into(),
        }],
        assembly_equipment_id: None,
        brick_class_iri: None,
        layout: None,
    }]);
    let rejected = |project: &ProjectDocument| {
        validate(project).iter().any(|d| {
            d.code == "InvalidSystemBoundaryConnectionPoint"
                && d.targets.contains(&"interior-boundary".into())
        })
    };
    assert!(rejected(&project));
    project.connections.clear();
    assert!(
        rejected(&project),
        "Dangling interior ports remain physically interior"
    );
}

#[test]
fn property_aspects_use_pinned_values_and_survive_graph_projection() {
    let mut project = parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let mut status = project.properties[0].clone();
    status.id = "fan-status".into();
    status.name = "Supply fan status".into();
    status.owner = "fan".into();
    status.quantity_kind = "http://qudt.org/vocab/quantitykind/DimensionlessRatio".into();
    status.unit = "http://qudt.org/vocab/unit/UNITLESS".into();
    status.value = None;
    status.setpoint = None;
    status.deadband = None;
    status.behavior = Some("observable".into());
    status.aspects = Some(vec!["Aspect-OperatingStatus".into()]);
    project.properties.push(status);
    let graph = compile(&project).unwrap();
    assert!(ask(
        &graph,
        "<urn:pid:reference-vav:entity:fan-status> s223:hasAspect s223:Aspect-OperatingStatus"
    ));
    let projection = project_graph(&graph, None).unwrap();
    assert_eq!(
        projection
            .document
            .properties
            .iter()
            .find(|p| p.id == "fan-status")
            .unwrap()
            .aspects
            .as_ref()
            .unwrap(),
        &vec![format!("{}Aspect-OperatingStatus", s223_rdf::S223_NS)]
    );
    project.properties.last_mut().unwrap().aspects = Some(vec!["Aspect-Invented".into()]);
    assert!(validate(&project)
        .iter()
        .any(|d| d.code == "InvalidPropertyAspect"));
}
