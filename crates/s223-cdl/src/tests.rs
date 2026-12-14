use super::*;

fn fixture() -> (ProjectDocument, s223_rdf::Graph) {
    let project = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let graph = pid_model::compile(&project).unwrap();
    (project, graph)
}

#[test]
fn generated_document_roundtrips_and_lowers_to_supported_modelica() {
    let (mut project, _) = fixture();
    // Explicit legacy compatibility witness; primary examples author the standard PID.
    project.function_blocks[0].class_iri = s223_model::SUPPLY_AIR_CONTROL.into();
    project.function_blocks[0].parameters = None;
    let graph = pid_model::compile(&project).unwrap();
    let artifacts = generate(&graph, &project).unwrap();
    let read = cxf::from_json(&artifacts.cxf_json, &artifacts.document.library).unwrap();
    assert_eq!(read, artifacts.document);
    let implementation = artifacts
        .document
        .library
        .classes
        .get(s223_model::SUPPLY_AIR_CONTROL)
        .unwrap();
    assert_eq!(
        implementation
            .inputs
            .iter()
            .map(|port| port.name.as_str())
            .collect::<Vec<_>>(),
        vec!["u_m", "u_s"]
    );
    assert_eq!(
        implementation
            .outputs
            .iter()
            .map(|port| port.name.as_str())
            .collect::<Vec<_>>(),
        vec!["y"]
    );
    assert_eq!(
        implementation.inputs[0].units.unit.as_deref(),
        Some("http://qudt.org/vocab/unit/DEG_C")
    );
    assert_eq!(
        implementation.inputs[0].units.quantity_kind.as_deref(),
        Some("http://qudt.org/vocab/quantitykind/Temperature")
    );
    let pid = &implementation.body.as_ref().unwrap().instances[0];
    assert_eq!(pid.name, "pid");
    assert_eq!(
        pid.class.0,
        "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.PID"
    );
    assert_eq!(pid.assignments.len(), 7);
    let body = implementation.body.as_ref().unwrap();
    assert_eq!(
        body.instances.len(),
        1,
        "Published PID needs no synthetic reset interface"
    );
    assert!(!body
        .connections
        .iter()
        .any(|wire| wire.a.connector == "trigger" || wire.b.connector == "trigger"));
    let root = artifacts
        .document
        .library
        .classes
        .get("urn:ace:s223-cdl:GeneratedControl")
        .unwrap();
    assert_eq!(
        root.inputs
            .iter()
            .map(|port| port.name.as_str())
            .collect::<Vec<_>>(),
        vec!["f_cooling_2dloop_u_m", "f_cooling_2dloop_u_s"]
    );
    assert_eq!(
        root.outputs
            .iter()
            .map(|port| port.name.as_str())
            .collect::<Vec<_>>(),
        vec!["f_cooling_2dloop_y"]
    );
    assert!(root
        .body
        .as_ref()
        .unwrap()
        .instances
        .iter()
        .any(
            |instance| instance.class.0 == s223_model::SUPPLY_AIR_CONTROL
                && instance.name == s223_model::control_instance_name("cooling-loop")
        ));
    assert!(artifacts
        .cxf_json
        .contains("urn:ace:s223-cdl:SupplyAirTemperatureControl"));
    assert!(artifacts
        .modelica
        .contains("block SupplyAirTemperatureControl"));
    assert!(artifacts.modelica.contains("connect(u_s, pid.u_s);"));
    assert!(artifacts.modelica.contains(&format!(
        "SupplyAirTemperatureControl {};",
        s223_model::control_instance_name("cooling-loop")
    )));
    assert!(artifacts.modelica.contains(&format!(
        "connect({}_u_m",
        s223_model::control_instance_name("cooling-loop")
    )));
    assert_eq!(artifacts.bindings.len(), 3);
}

#[test]
fn graph_binding_drift_is_rejected() {
    let (project, graph) = fixture();
    graph
        .add_literal(
            "urn:pid:reference-vav:binding:cooling-loop:u_m",
            "urn:ace:s223-portal:portName",
            "temperature",
        )
        .unwrap();
    let errors = generate(&graph, &project).unwrap_err();
    assert!(errors.iter().any(|d| d.code == "FunctionBindingMismatch"));
}

#[test]
fn incompatible_binding_units_are_rejected_even_when_graph_is_authoritative() {
    let (project, graph) = fixture();
    graph
        .add_iri(
            "urn:pid:reference-vav:entity:supply-temp",
            "http://qudt.org/schema/qudt/hasUnit",
            "http://qudt.org/vocab/unit/DEG_F",
        )
        .unwrap();
    let errors = generate(&graph, &project).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|d| d.code == "UnsupportedFunctionUnits"
                && d.targets.contains(&"supply-temp".into()))
    );
}

#[test]
fn hotter_measurement_increases_cooling_output() {
    let (project, graph) = fixture();
    let artifacts = generate(&graph, &project).unwrap();
    let registry = cdl_blocks::Registry::new(artifacts.document.library.clone());
    let program = cdl_exec::Program::compile(&artifacts.document, &registry).unwrap();
    let mut hot = program.instantiate();
    hot.set_input(
        &format!("{}_u_s", s223_model::control_instance_name("cooling-loop")),
        cdl_exec::Scalar::Real(13.0),
    )
    .unwrap();
    hot.set_input(
        &format!("{}_u_m", s223_model::control_instance_name("cooling-loop")),
        cdl_exec::Scalar::Real(24.0),
    )
    .unwrap();
    hot.step(15.0).unwrap();
    let hot_output = hot
        .output(&format!(
            "{}_y",
            s223_model::control_instance_name("cooling-loop")
        ))
        .unwrap();
    let mut cool = program.instantiate();
    cool.set_input(
        &format!("{}_u_s", s223_model::control_instance_name("cooling-loop")),
        cdl_exec::Scalar::Real(13.0),
    )
    .unwrap();
    cool.set_input(
        &format!("{}_u_m", s223_model::control_instance_name("cooling-loop")),
        cdl_exec::Scalar::Real(10.0),
    )
    .unwrap();
    cool.step(15.0).unwrap();
    let cool_output = cool
        .output(&format!(
            "{}_y",
            s223_model::control_instance_name("cooling-loop")
        ))
        .unwrap();
    assert!(
        matches!((hot_output, cool_output), (cdl_exec::Scalar::Real(hot), cdl_exec::Scalar::Real(cool)) if hot > cool)
    );
}

#[test]
fn logical_system_contains_a_controller_host_without_becoming_physical_equipment() {
    let project = pid_model::parse(include_str!(
        "../../../examples/system-only-air-handler.json"
    ))
    .unwrap();
    let graph = pid_model::compile(&project).unwrap();
    let artifacts = generate(&graph, &project).unwrap();
    let function = &project.function_blocks[0];
    let host = pid_model::resource_iri(&project, &function.equipment);
    let function_id = pid_model::resource_iri(&project, &function.id);
    assert!(graph_asks(&graph,&format!("<{host}> a <http://data.ashrae.org/standard223#Controller>; <http://data.ashrae.org/standard223#executes> <{function_id}>")));
    assert!(!graph_asks(
        &graph,
        &format!(
            "<{}> a <http://data.ashrae.org/standard223#Equipment>",
            pid_model::resource_iri(&project, "ahu")
        )
    ));
    assert_eq!(artifacts.bindings.len(), 3);

    graph
        .add_iri(
            &function_id,
            "urn:ace:s223-portal:hostedBy",
            &pid_model::resource_iri(&project, "fan"),
        )
        .unwrap();
    assert!(generate(&graph, &project)
        .unwrap_err()
        .iter()
        .any(|diagnostic| diagnostic.code == "FunctionNotInGraph"));
}
