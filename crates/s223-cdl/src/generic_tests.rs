use super::*;
use s223_model::ControlValue;
use std::collections::BTreeMap;
const CORE: &str = "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.";
fn function(
    id: &str,
    class: &str,
    parameters: &[(&str, ControlValue)],
    bindings: Vec<pid_model::Binding>,
) -> pid_model::FunctionBlock {
    pid_model::FunctionBlock {
        id: id.into(),
        equipment: "ahu".into(),
        class_iri: format!("{CORE}{class}"),
        parameters: Some(
            parameters
                .iter()
                .map(|(k, v)| ((*k).to_string(), v.clone()))
                .collect(),
        ),
        bindings,
        layout: None,
    }
}
fn wire(id: &str, from: &str, out: &str, to: &str, input: &str) -> pid_model::FunctionWire {
    pid_model::FunctionWire {
        id: id.into(),
        from: pid_model::ControlEndpoint {
            function_id: from.into(),
            port: out.into(),
        },
        to: pid_model::ControlEndpoint {
            function_id: to.into(),
            port: input.into(),
        },
        property: None,
    }
}
fn arithmetic() -> ProjectDocument {
    let mut p = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let mut result = p
        .properties
        .iter()
        .find(|p| p.id == "cooling-valve-command")
        .unwrap()
        .clone();
    result.id = "result".into();
    result.owner = "ahu".into();
    p.properties.push(result);
    p.function_blocks = vec![
        function(
            "two",
            "Reals.Sources.Constant",
            &[("k", ControlValue::Real(2.))],
            vec![],
        ),
        function(
            "three",
            "Reals.Sources.Constant",
            &[("k", ControlValue::Real(3.))],
            vec![],
        ),
        function("sum", "Reals.Add", &[], vec![]),
        function(
            "scale",
            "Reals.MultiplyByParameter",
            &[("k", ControlValue::Real(4.))],
            vec![pid_model::Binding {
                port: "y".into(),
                property: "result".into(),
            }],
        ),
    ];
    p.function_wires = Some(vec![
        wire("a", "two", "y", "sum", "u1"),
        wire("b", "three", "y", "sum", "u2"),
        wire("c", "sum", "y", "scale", "u"),
    ]);
    p
}
fn execute(document: &Document, port: &str) -> cdl_exec::Scalar {
    let program = cdl_exec::Program::compile(
        document,
        &cdl_blocks::Registry::new(document.library.clone()),
    )
    .unwrap();
    let mut state = program.instantiate();
    state.step(1.).unwrap();
    state.output(port).unwrap()
}
#[test]
fn a_user_wired_graph_executes_from_the_same_cxf_and_rdf_without_source_json() {
    let project = arithmetic();
    let graph = pid_model::compile(&project).unwrap();
    let artifact = generate(&graph, &project).unwrap();
    let read = cxf::from_json(&artifact.cxf_json, &cxf::core_library()).unwrap();
    assert!(artifact.document==read,"Independent core-reader must recover the identical typed graph, including parameters and connectors");
    assert_eq!(execute(&read, "f_scale_y"), cdl_exec::Scalar::Real(20.));
    let projected = generate_graph(&graph).unwrap();
    let projection = pid_model::project_graph(&graph, None).unwrap();
    let mut expected = artifact.document.clone();
    expected.root.meta.description = Some(
        artifact
            .bindings
            .iter()
            .map(|b| {
                format!(
                    "{} => {}.{} ({})",
                    projection.source_iri(&b.property_id),
                    projection.source_iri(&b.function_id),
                    b.port_name,
                    b.direction
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
    );
    let lines = |text: &str| {
        let mut lines = text.lines().map(str::to_owned).collect::<Vec<_>>();
        lines.sort();
        lines
    };
    assert_eq!(
        lines(projected.document.root.meta.description.as_deref().unwrap()),
        lines(expected.root.meta.description.as_deref().unwrap())
    );
    // Source relation order is presentation; all exact source relationships above and the entire typed program below must agree.
    expected.root.meta.description = projected.document.root.meta.description.clone();
    assert_eq!(projected.document, expected);
    assert_eq!(projected.cxf_json, cxf::to_json(&expected).unwrap());
    assert_eq!(
        execute(&projected.document, "f_scale_y"),
        cdl_exec::Scalar::Real(20.)
    );
    assert!(artifact.modelica.contains("package S223Generated"));
    assert!(!artifact.cxf_json.contains("editor.LimPID"));
    let signal =
        pid_model::control_signal_iri(&project, &project.function_wires.as_ref().unwrap()[0]);
    assert!(graph_asks(&graph,&format!("<urn:pid:reference-vav:entity:two> <{}hasOutput> <{signal}>. <urn:pid:reference-vav:entity:sum> <{}hasInput> <{signal}>",s223_rdf::S223_NS,s223_rdf::S223_NS)));
}
#[test]
fn boolean_blocks_use_boolean_properties_and_preserve_types_through_wires() {
    let mut project = arithmetic();
    project.properties.push(serde_json::from_value(serde_json::json!({"id":"logical-result","name":"Logical result","owner":"ahu","quantityKind":"","unit":"","enumerationKind":"Binary-Logical","value":null})).unwrap());
    project.function_blocks = vec![
        function(
            "off",
            "Logical.Sources.Constant",
            &[("k", ControlValue::Boolean(false))],
            vec![],
        ),
        function(
            "invert",
            "Logical.Not",
            &[],
            vec![pid_model::Binding {
                port: "y".into(),
                property: "logical-result".into(),
            }],
        ),
    ];
    project.function_wires = Some(vec![wire("logical-wire", "off", "y", "invert", "u")]);
    let graph = pid_model::compile(&project).unwrap();
    let artifact = generate(&graph, &project).unwrap();
    assert_eq!(
        execute(&artifact.document, "f_invert_y"),
        cdl_exec::Scalar::Boolean(true)
    );
    let mut invalid = project.clone();
    invalid.function_blocks[1].bindings[0].property = "result".into();
    let graph = pid_model::compile(&invalid).unwrap();
    assert!(generate(&graph, &invalid)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "ControlPropertyTypeMismatch"));
}
#[test]
fn duplicate_drivers_bad_types_parameters_and_unpublished_families_fail_explicitly() {
    let mut p = arithmetic();
    p.function_wires
        .as_mut()
        .unwrap()
        .push(wire("duplicate", "three", "y", "sum", "u1"));
    assert!(pid_model::validate(&p)
        .iter()
        .any(|d| d.code == "InvalidControlWire"));
    let mut p = arithmetic();
    p.function_blocks[0].parameters =
        Some(BTreeMap::from([("k".into(), ControlValue::Boolean(false))]));
    assert!(pid_model::validate(&p)
        .iter()
        .any(|d| d.code == "InvalidControlParameter"));
    let classes = s223_model::control_catalog();
    assert!(classes
        .iter()
        .any(|c| c.class_iri.ends_with("Reals.PIDWithReset") && c.executable));
    assert!(classes
        .iter()
        .any(|c| c.class_iri.ends_with("Reals.PID") && c.executable));
}

#[test]
fn every_published_elementary_interface_has_a_registered_runtime() {
    let classes = s223_model::control_catalog();
    let standard = classes
        .iter()
        .filter(|c| c.class_iri.starts_with("http://data.ashrae.org/S231#"))
        .collect::<Vec<_>>();
    assert_eq!(standard.len(), 132);
    assert!(
        standard.iter().all(|c| c.executable),
        "All published elementary classes must be available"
    );
}

#[test]
fn indexed_array_elements_and_whole_array_wires_preserve_order_and_shape() {
    let mut project = arithmetic();
    project.function_blocks = vec![
        function(
            "one",
            "Reals.Sources.Constant",
            &[("k", ControlValue::Real(1.))],
            vec![],
        ),
        function(
            "four",
            "Reals.Sources.Constant",
            &[("k", ControlValue::Real(4.))],
            vec![],
        ),
        function(
            "two",
            "Reals.Sources.Constant",
            &[("k", ControlValue::Real(2.))],
            vec![],
        ),
        function(
            "max",
            "Reals.MultiMax",
            &[("nin", ControlValue::Integer(3))],
            vec![pid_model::Binding {
                port: "y".into(),
                property: "result".into(),
            }],
        ),
    ];
    project.function_wires = Some(vec![
        wire("a", "one", "y", "max", "u[1]"),
        wire("b", "four", "y", "max", "u[2]"),
        wire("c", "two", "y", "max", "u[3]"),
    ]);
    let graph = pid_model::compile(&project).unwrap();
    let artifact = generate(&graph, &project).unwrap();
    assert_eq!(
        execute(&artifact.document, "f_max_y"),
        cdl_exec::Scalar::Real(4.)
    );
    assert!(artifact.modelica.contains("f_max.u[2]"));
    let parsed = cxf::from_json(&artifact.cxf_json, &cxf::core_library()).unwrap();
    assert_eq!(execute(&parsed, "f_max_y"), cdl_exec::Scalar::Real(4.));
    assert!(generate_graph(&graph).is_ok());
    project.function_blocks = vec![
        function(
            "three",
            "Reals.Sources.Constant",
            &[("k", ControlValue::Real(3.))],
            vec![],
        ),
        function(
            "replicate",
            "Routing.RealScalarReplicator",
            &[("nout", ControlValue::Integer(3))],
            vec![],
        ),
        function(
            "sum",
            "Reals.MultiSum",
            &[("nin", ControlValue::Integer(3))],
            vec![pid_model::Binding {
                port: "y".into(),
                property: "result".into(),
            }],
        ),
    ];
    project.function_wires = Some(vec![
        wire("scalar", "three", "y", "replicate", "u"),
        wire("vector", "replicate", "y", "sum", "u"),
    ]);
    let graph = pid_model::compile(&project).unwrap();
    let artifact = generate(&graph, &project).unwrap();
    assert_eq!(
        execute(&artifact.document, "f_sum_y"),
        cdl_exec::Scalar::Real(9.)
    );
    let mut invalid = project.clone();
    invalid
        .function_wires
        .as_mut()
        .unwrap()
        .push(wire("overlap", "three", "y", "sum", "u[1]"));
    assert!(pid_model::validate(&invalid)
        .iter()
        .any(|d| d.code == "InvalidControlWire"));
    let mut mismatch = project;
    mismatch.function_blocks[2].parameters =
        Some(BTreeMap::from([("nin".into(), ControlValue::Integer(2))]));
    assert!(pid_model::validate(&mismatch)
        .iter()
        .any(|d| d.code == "InvalidControlWire"));
}

#[test]
fn published_enum_supplement_enables_typed_controller_selection_without_local_members() {
    let pid = s223_model::control_catalog()
        .into_iter()
        .find(|c| c.class_iri.ends_with("Reals.PID"))
        .unwrap();
    let parameter = pid
        .parameters
        .iter()
        .find(|p| p.name == "controllerType")
        .unwrap();
    assert_eq!(parameter.enumeration_members, vec!["P", "PI", "PD", "PID"]);
}

#[test]
fn typed_simulator_reads_the_exported_cxf_and_emits_internal_signal_values() {
    let project = arithmetic();
    let graph = pid_model::compile(&project).unwrap();
    let request = ControlRunRequest {
        timestep_seconds: 1,
        steps: 3,
        inputs: BTreeMap::new(),
    };
    let result = run_controls_graph(&graph, &request).unwrap();
    assert_eq!(result.samples.len(), 3);
    assert_eq!(result.samples[2].time_seconds, 3.);
    assert_eq!(
        result.samples[2].values[&pid_model::project_graph(&graph, None)
            .unwrap()
            .source_iri("result")],
        ControlValue::Real(20.)
    );
    assert!(result.samples[2]
        .values
        .iter()
        .any(|(id, value)| id.contains("control-signal:sum") && *value == ControlValue::Real(5.)));
}
#[test]
fn typed_array_inputs_and_matrix_parameters_execute_without_losing_rank_or_order() {
    let mut project = arithmetic();
    let mut property = project
        .properties
        .iter()
        .find(|p| p.id == "result")
        .unwrap()
        .clone();
    property.id = "vector-input".into();
    project.properties.push(property);
    project.function_blocks = vec![function(
        "matrix",
        "Reals.MatrixGain",
        &[(
            "K",
            ControlValue::Array(vec![
                ControlValue::Array(vec![ControlValue::Real(1.), ControlValue::Real(2.)]),
                ControlValue::Array(vec![ControlValue::Real(3.), ControlValue::Real(4.)]),
            ]),
        )],
        vec![
            pid_model::Binding {
                port: "u".into(),
                property: "vector-input".into(),
            },
            pid_model::Binding {
                port: "y".into(),
                property: "result".into(),
            },
        ],
    )];
    project.function_wires = None;
    let graph = pid_model::compile(&project).unwrap();
    let frame = ControlValue::Array(vec![ControlValue::Real(5.), ControlValue::Real(6.)]);
    let mut request = ControlRunRequest {
        timestep_seconds: 1,
        steps: 2,
        inputs: BTreeMap::from([("vector-input".into(), vec![frame.clone(), frame])]),
    };
    let result = run_controls_graph(&graph, &request).unwrap();
    assert_eq!(
        result.dimensions[&pid_model::project_graph(&graph, None)
            .unwrap()
            .source_iri("result")],
        vec![2]
    );
    assert_eq!(
        result.samples[1].values[&pid_model::project_graph(&graph, None)
            .unwrap()
            .source_iri("result")],
        ControlValue::Array(vec![ControlValue::Real(17.), ControlValue::Real(39.)])
    );
    request.inputs.get_mut("vector-input").unwrap()[0] =
        ControlValue::Array(vec![ControlValue::Real(5.)]);
    assert!(run_controls_graph(&graph, &request)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "ControlInputShape"));
}
