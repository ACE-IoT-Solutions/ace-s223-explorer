use pid_model::editor::{apply_operation, EditorOperation, EditorRequest};
use s223_plant_sim::{simulate, SimulationRequest};
fn reference() -> pid_model::ProjectDocument {
    pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap()
}
fn request() -> SimulationRequest {
    serde_json::from_str(include_str!("../../../examples/simulation-request.json")).unwrap()
}
fn authored(target: &str, signal: &str) -> (pid_model::ProjectDocument, String, String) {
    let doc = reference();
    let result = apply_operation(&EditorRequest {
        document: doc,
        operation: EditorOperation::Actuator {
            target: target.into(),
            signal: signal.into(),
            point: None,
        },
    });
    assert!(result.applied, "{:?}", result.diagnostics);
    let actuator = result.created.unwrap().id;
    let property = result
        .document
        .properties
        .iter()
        .find(|p| p.owner == actuator)
        .unwrap()
        .id
        .clone();
    (result.document, actuator, property)
}
#[test]
fn actual_owned_actuator_command_drives_its_explicit_valve_without_rehoming() {
    let baseline = simulate(&reference(), request()).unwrap();
    let (mut project, actuator, command) = authored("valve", "modulating");
    project.function_blocks[0]
        .bindings
        .iter_mut()
        .find(|b| b.port == "y")
        .unwrap()
        .property = command.clone();
    let result = simulate(&project, request()).unwrap();
    let standard = s223_rdf::Graph::new().unwrap();
    standard
        .load_turtle(&pid_model::compile(&project).unwrap().to_turtle().unwrap())
        .unwrap();
    let projection = pid_model::project_graph(&standard, None).unwrap();
    let mut expected_source = result.clone();
    expected_source.restore_source_ids(&projection);
    assert_eq!(
        s223_plant_sim::simulate_graph(&standard, request()).unwrap(),
        expected_source,
        "Actuator target and owned command identity must survive application graph deletion"
    );
    assert_eq!(
        project
            .properties
            .iter()
            .find(|p| p.id == "cooling-valve-command")
            .unwrap()
            .owner,
        "valve"
    );
    assert_eq!(
        project
            .properties
            .iter()
            .find(|p| p.id == command)
            .unwrap()
            .owner,
        actuator
    );
    assert_eq!(result.samples.len(), baseline.samples.len());
    for (a, b) in result.samples.iter().zip(&baseline.samples) {
        assert_eq!(a.supply_air_c, b.supply_air_c);
        assert_eq!(a.actual_valve_positions, b.actual_valve_positions);
        assert_eq!(
            a.property_values[&command],
            b.property_values["cooling-valve-command"]
        );
        assert_eq!(a.controller_commands, b.controller_commands);
    }
    assert_eq!(
        result.combined_energy_balance_residual_j,
        baseline.combined_energy_balance_residual_j
    );
    assert!(result
        .property_metadata
        .iter()
        .any(|p| p.property_id == command && p.owner_id == actuator));
}
#[test]
fn unsupported_target_binary_and_nonratio_commands_fail_by_actual_identity() {
    let (mut project, actuator, command) = authored("coil", "modulating");
    project.function_blocks[0]
        .bindings
        .iter_mut()
        .find(|b| b.port == "y")
        .unwrap()
        .property = command.clone();
    let errors = simulate(&project, request()).unwrap_err();
    assert!(
        errors.iter().any(|d| d.code == "UnsupportedActuatorPhysics"
            && d.targets.contains(&actuator)
            && d.targets.contains(&command)),
        "{errors:?}"
    );
    let (mut project, actuator, command) = authored("valve", "binary");
    let f = &mut project.function_blocks[0];
    f.class_iri =
        "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Logical.Sources.Constant".into();
    f.parameters = Some(std::collections::BTreeMap::from([(
        "k".into(),
        s223_model::ControlValue::Boolean(true),
    )]));
    f.bindings = vec![pid_model::Binding {
        port: "y".into(),
        property: command.clone(),
    }];
    let errors = simulate(&project, request()).unwrap_err();
    assert!(
        errors.iter().any(|d| d.code == "UnsupportedActuatorPhysics"
            && d.targets.contains(&actuator)
            && d.targets.contains(&command)),
        "{errors:?}"
    );
    let (mut project, _, command) = authored("valve", "modulating");
    let property = project
        .properties
        .iter_mut()
        .find(|p| p.id == command)
        .unwrap();
    property.quantity_kind = "http://qudt.org/vocab/quantitykind/Pressure".into();
    property.unit = "http://qudt.org/vocab/unit/PA".into();
    project.function_blocks[0]
        .bindings
        .iter_mut()
        .find(|b| b.port == "y")
        .unwrap()
        .property = command;
    let errors = simulate(&project, request()).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|d| d.code == "UnsupportedActuatorPhysics"),
        "{errors:?}"
    );
}
