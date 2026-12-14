use super::*;
use s223_model::ControlValue;
use std::collections::BTreeMap;
const CORE: &str = "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.";
fn function(
    id: &str,
    class: &str,
    parameters: serde_json::Value,
    bindings: serde_json::Value,
) -> pid_model::FunctionBlock {
    serde_json::from_value(serde_json::json!({"id":id,"equipment":"ahu","classIri":format!("{CORE}{class}"),"parameters":parameters,"bindings":bindings})).unwrap()
}
#[test]
fn normalized_temperature_boundary_witness_preserves_scalar_array_and_delta_execution() {
    let mut project =
        pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    for (id, kind, unit) in [
        ("raised-temperature", "Temperature", "DEG_C"),
        ("temperature-pair", "Temperature", "DEG_C"),
        ("raised-mean", "Temperature", "DEG_C"),
        ("temperature-delta", "TemperatureDifference", "DEG_F"),
        ("doubled-delta", "TemperatureDifference", "DEG_F"),
    ] {
        project.properties.push(serde_json::from_value(serde_json::json!({"id":id,"owner":"ahu","name":id,"quantityKind":format!("http://qudt.org/vocab/quantitykind/{kind}"),"unit":format!("http://qudt.org/vocab/unit/{unit}")})).unwrap());
    }
    project.function_blocks = vec![
        function(
            "shift",
            "Reals.AddParameter",
            serde_json::json!({"p":{"type":"real","value":3.5}}),
            serde_json::json!([{"port":"u","property":"supply-temp"},{"port":"y","property":"raised-temperature"}]),
        ),
        function(
            "delta",
            "Reals.MultiplyByParameter",
            serde_json::json!({"k":{"type":"real","value":2.}}),
            serde_json::json!([{"port":"u","property":"temperature-delta"},{"port":"y","property":"doubled-delta"}]),
        ),
        function(
            "mean",
            "Reals.MultiSum",
            serde_json::json!({"nin":{"type":"integer","value":2},"k":{"type":"array","value":[{"type":"real","value":0.5},{"type":"real","value":0.5}]}}),
            serde_json::json!([{"port":"u","property":"temperature-pair"}]),
        ),
        function(
            "mean-raised",
            "Reals.AddParameter",
            serde_json::json!({"p":{"type":"real","value":3.5}}),
            serde_json::json!([{"port":"y","property":"raised-mean"}]),
        ),
    ];
    project.function_wires=Some(vec![serde_json::from_value(serde_json::json!({"id":"mean-wire","from":{"functionId":"mean","port":"y"},"to":{"functionId":"mean-raised","port":"u"}})).unwrap()]);
    let graph = pid_model::compile(&project).unwrap();
    let artifact = generate_graph(&graph).unwrap();
    let parsed = cxf::from_json(&artifact.cxf_json, s223_model::control_library()).unwrap();
    assert_eq!(artifact.document, parsed);
    let request = ControlRunRequest {
        timestep_seconds: 1,
        steps: 2,
        inputs: BTreeMap::from([
            ("supply-temp".into(), vec![ControlValue::Real(20.); 2]),
            ("temperature-delta".into(), vec![ControlValue::Real(18.); 2]),
            (
                "temperature-pair".into(),
                vec![
                    ControlValue::Array(vec![ControlValue::Real(20.), ControlValue::Real(25.)]);
                    2
                ],
            ),
        ]),
    };
    let result = run_controls_graph(&graph, &request).unwrap();
    let values = &result.samples.last().unwrap().values;
    let projection = pid_model::project_graph(&graph, None).unwrap();
    assert_eq!(
        values[&projection.source_iri("raised-temperature")],
        ControlValue::Real(23.5)
    );
    assert_eq!(
        values[&projection.source_iri("doubled-delta")],
        ControlValue::Real(36.)
    );
    assert_eq!(
        values[&projection.source_iri("raised-mean")],
        ControlValue::Real(26.)
    );
    let si_input = BTreeMap::from([
        ("supply-temp", serde_json::json!(293.15)),
        ("temperature-delta", serde_json::json!(10.)),
        ("temperature-pair", serde_json::json!([293.15, 298.15])),
    ]);
    let si_output = BTreeMap::from([
        ("raised-temperature", 296.65),
        ("doubled-delta", 20.),
        ("raised-mean", 299.15),
    ]);
    let inputs = artifact
        .bindings
        .iter()
        .filter(|b| b.direction == "input")
        .map(|b| {
            (
                b.cdl_port.clone(),
                si_input[projection.model_id(&b.property_id).as_str()].clone(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let outputs = artifact
        .bindings
        .iter()
        .filter(|b| b.direction == "output")
        .map(|b| {
            (
                b.cdl_port.clone(),
                si_output[projection.model_id(&b.property_id).as_str()],
            )
        })
        .collect::<BTreeMap<_, _>>();
    let root = &artifact.document.library.classes[&artifact.document.root.class];
    for port in root.inputs.iter().chain(&root.outputs) {
        assert_eq!(
            port.units.unit.as_deref(),
            Some("http://qudt.org/vocab/unit/K")
        );
    }
    // Exercise the actual public SI CXF ports directly, independently of the
    // semantic Property-unit conversion performed by run_controls_graph.
    let registry = cdl_blocks::Registry::new(parsed.library.clone());
    let program = cdl_exec::Program::compile(&parsed, &registry).unwrap();
    let mut state = program.instantiate();
    for (name, value) in &inputs {
        let handle = program.input(name).unwrap();
        let values = if let Some(values) = value.as_array() {
            values
                .iter()
                .map(|v| cdl_exec::Scalar::Real(v.as_f64().unwrap()))
                .collect::<Vec<_>>()
        } else {
            vec![cdl_exec::Scalar::Real(value.as_f64().unwrap())]
        };
        state.set_values(&handle, &values).unwrap();
    }
    state.step(1.).unwrap();
    for (name, expected) in &outputs {
        let actual = state.get_values(&program.output(name).unwrap()).unwrap();
        let cdl_exec::Scalar::Real(actual) = actual[0] else {
            panic!("Real SI output required")
        };
        assert!(
            (actual - expected).abs() < 1e-10,
            "{name}: {actual} vs {expected}"
        );
    }
    let root_equations = artifact
        .modelica
        .split("block GeneratedControl")
        .nth(1)
        .unwrap()
        .split("equation\n")
        .nth(1)
        .unwrap()
        .split("end GeneratedControl")
        .next()
        .unwrap();
    assert!(
        root_equations
            .lines()
            .filter(|line| !line.trim().is_empty())
            .all(|line| line.trim().starts_with("connect(")),
        "All root connections must use the shared explicit adapters: {root_equations}"
    );
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/a21-modelica-unit-witness");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("model.mo"), &artifact.modelica).unwrap();
    std::fs::write(folder.join("witness.json"),serde_json::to_string_pretty(&serde_json::json!({"className":"S223Generated.GeneratedControl","nativeRequest":request,"nativeResult":result,"siInputs":inputs,"siExpectedOutputs":outputs,"bindings":artifact.bindings,"meaning":"Manual physical-unit normalization:20 C +3.5 K =296.65 K; mean20/25 C +3.5 K =299.15 K; double18 F difference =20 K difference"})).unwrap()).unwrap();
}
