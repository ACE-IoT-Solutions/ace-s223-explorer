use super::*;
use cdl_model::*;
fn document() -> Document {
    let mut class = BlockClass::new("https://example.org/Test", BlockKind::Composite);
    class
        .inputs
        .push(Connector::new("u", Direction::Input, DataType::Real));
    class
        .outputs
        .push(Connector::new("y", Direction::Output, DataType::Real));
    class.body.as_mut().unwrap().connections.push(Connection {
        a: Endpoint::boundary("u"),
        b: Endpoint::boundary("y"),
        meta: Meta::default(),
    });
    let mut library = Library::default();
    library.classes.insert(class.id.clone(), class);
    Document {
        library,
        root: Instance::new("root", "https://example.org/Test"),
    }
}
#[test]
fn emits_connected_composite() {
    let result = to_modelica(&document()).unwrap();
    assert!(result.contains("connect(u, y);"));
    assert!(result.contains("end Test;"));
    assert!(result.contains("package S223Generated"));
    assert!(result.contains("uses(Buildings(version=\"15.0.0\"))"));
    assert!(result.contains("Buildings.Controls.OBC.CDL.Interfaces.RealInput u"));
}
#[test]
fn emits_standard_classes_and_native_cdl_connectors() {
    let standard_id =
        "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Logical.Sources.Constant";
    let mut elementary = BlockClass::new(standard_id, BlockKind::Elementary);
    elementary
        .outputs
        .push(Connector::new("y", Direction::Output, DataType::Boolean));
    let root_id = "urn:ace:s223-cdl:GeneratedControl";
    let mut root = BlockClass::new(root_id, BlockKind::Composite);
    root.outputs.push(Connector::new(
        "enable",
        Direction::Output,
        DataType::Boolean,
    ));
    root.body
        .as_mut()
        .unwrap()
        .instances
        .push(Instance::new("enabled", standard_id));
    root.body.as_mut().unwrap().connections.push(Connection {
        a: Endpoint::child("enabled", "y"),
        b: Endpoint::boundary("enable"),
        meta: Meta::default(),
    });
    let mut library = Library::default();
    library.classes.insert(elementary.id.clone(), elementary);
    library.classes.insert(root.id.clone(), root);
    let doc = Document {
        library,
        root: Instance::new("root", root_id),
    };
    let result = to_modelica(&doc).unwrap();
    assert!(result.contains("Buildings.Controls.OBC.CDL.Logical.Sources.Constant enabled;"));
    assert!(result.contains("Buildings.Controls.OBC.CDL.Interfaces.BooleanOutput enable;"));
    assert!(result.contains("connect(enabled.y, enable);"));
}
#[test]
fn emits_declared_enums_and_qname_parameter_literals() {
    let mut class = BlockClass::new("urn:local:ModeBlock", BlockKind::Composite);
    let enum_id: ClassId = "urn:local:Mode".into();
    class.parameters.push(ParameterDecl {
        name: "mode".into(),
        data_type: DataType::Enumeration(enum_id.clone()),
        default: Some(Value::Enum("Heating".into())),
        units: Units::default(),
        min: None,
        max: None,
        dimensions: vec![],
        meta: Meta::default(),
    });
    let mut library = Library::default();
    library.enumerations.insert(
        enum_id.clone(),
        Enumeration {
            id: enum_id,
            members: vec!["Heating".into(), "Cooling".into()],
            meta: Meta::default(),
        },
    );
    library.classes.insert(class.id.clone(), class);
    let doc = Document {
        library,
        root: Instance::new("root", "urn:local:ModeBlock"),
    };
    let result = to_modelica(&doc).unwrap();
    assert!(result.contains("type Mode = enumeration(Heating, Cooling);"));
    assert!(result.contains("parameter Mode mode = Mode.Heating;"));
}
#[test]
fn resolves_same_enum_member_from_assignment_parameter_type() {
    let a: ClassId = "urn:local:A".into();
    let b: ClassId = "urn:local:B".into();
    let mut child = BlockClass::new("urn:local:Child", BlockKind::Composite);
    child.parameters.push(ParameterDecl {
        name: "mode".into(),
        data_type: DataType::Enumeration(b.clone()),
        default: None,
        units: Units::default(),
        min: None,
        max: None,
        dimensions: vec![],
        meta: Meta::default(),
    });
    let mut instance = Instance::new("child", child.id.clone());
    instance.assignments.push(Assignment {
        name: "mode".into(),
        value: Value::Enum("On".into()),
        meta: Meta::default(),
    });
    let mut root = BlockClass::new("urn:local:Root", BlockKind::Composite);
    root.body.as_mut().unwrap().instances.push(instance);
    let mut lib = Library::default();
    lib.enumerations.insert(
        a.clone(),
        Enumeration {
            id: a,
            members: vec!["On".into()],
            meta: Meta::default(),
        },
    );
    lib.enumerations.insert(
        b.clone(),
        Enumeration {
            id: b,
            members: vec!["On".into()],
            meta: Meta::default(),
        },
    );
    lib.classes.insert(child.id.clone(), child);
    lib.classes.insert(root.id.clone(), root);
    let doc = Document {
        library: lib,
        root: Instance::new("root", "urn:local:Root"),
    };
    let result = to_modelica(&doc).unwrap();
    assert!(result.contains("mode = B.On"));
    assert!(literal(
        &Value::Enum("On".into()),
        &doc.library,
        Some(&DataType::Enumeration("urn:local:Missing".into()))
    )
    .is_err());
}
#[test]
fn emits_vector_parameters_connectors_and_indexed_endpoints() {
    let mut root = BlockClass::new("urn:local:Vector", BlockKind::Composite);
    let mut input = Connector::new("values", Direction::Input, DataType::Real);
    input.dimensions = vec![Dimension::Size(2)];
    root.inputs.push(input);
    root.outputs
        .push(Connector::new("y", Direction::Output, DataType::Real));
    root.parameters.push(ParameterDecl {
        name: "weights".into(),
        data_type: DataType::Real,
        default: Some(Value::Array(vec![Value::Real(1.0), Value::Real(2.0)])),
        units: Units::default(),
        min: None,
        max: None,
        dimensions: vec![Dimension::Size(2)],
        meta: Meta::default(),
    });
    root.body.as_mut().unwrap().connections.push(Connection {
        a: Endpoint::boundary("values[1]"),
        b: Endpoint::boundary("y"),
        meta: Meta::default(),
    });
    let mut lib = Library::default();
    lib.classes.insert(root.id.clone(), root);
    let doc = Document {
        library: lib,
        root: Instance::new("root", "urn:local:Vector"),
    };
    let result = to_modelica(&doc).unwrap();
    assert!(result.contains("parameter Real weights[2] = {1.0, 2.0};"));
    assert!(result.contains("RealInput values[2];"));
    assert!(result.contains("connect(values[1], y);"));
}
#[test]
fn rejects_private_elementary_substitutions() {
    assert!(
        class_name("https://ace-iot-solutions.github.io/ace-cdl-explorer/cxf#editor.LimPID")
            .is_err()
    );
    assert!(elementary_class_name("https://example.org/Unsafe.Elementary").is_err());
}
#[test]
fn rejects_injection_and_unsupported_literals() {
    assert!(identifier("x); end Test;").is_err());
    assert!(literal(&Value::Expr("1+2".into()), &Library::default(), None).is_ok());
    assert!(literal(
        &Value::Expr("1; end Test".into()),
        &Library::default(),
        None
    )
    .is_err());
    assert!(literal(&Value::Real(f64::NAN), &Library::default(), None).is_err());
    assert_eq!(
        literal(&Value::String("a\"\nb".into()), &Library::default(), None).unwrap(),
        "\"a\\\"\\nb\""
    );
}

#[test]
fn lowering_preserves_shared_connector_units_and_does_not_invent_boundary_equations() {
    let mut doc = document();
    let id = doc.root.class.clone();
    let class = doc.library.classes.get_mut(&id).unwrap();
    for port in class.inputs.iter_mut().chain(&mut class.outputs) {
        port.units = Units {
            unit: Some("http://qudt.org/vocab/unit/DEG_C".into()),
            quantity_kind: Some("http://qudt.org/vocab/quantitykind/Temperature".into()),
            ..Default::default()
        };
    }
    let before = doc.clone();
    let output = to_modelica(&doc).unwrap();
    assert_eq!(doc, before);
    assert!(output.contains("unit=\"degC\""));
    assert!(!output.contains("273.15"));
    assert!(output.contains("connect(u, y)"));
    assert!(output.rfind("annotation(uses(").unwrap() > output.rfind("end Test;").unwrap());
    let class = doc.library.classes.get_mut(&id).unwrap();
    for port in class.inputs.iter_mut().chain(&mut class.outputs) {
        port.units.quantity_kind =
            Some("http://qudt.org/vocab/quantitykind/TemperatureDifference".into());
        port.units.unit = Some("http://qudt.org/vocab/unit/DEG_F".into());
    }
    let output = to_modelica(&doc).unwrap();
    assert!(!output.contains("273.15"));
    assert!(!output.contains("255.372"));
    assert!(!output.contains("0.555555"));
    assert!(output.contains("unit=\"degF\""));
    assert!(output.contains("connect(u, y)"));
    assert!(output.contains("quantity=\"TemperatureDifference\""));
}
#[test]
fn unknown_temperature_context_is_not_given_a_guessed_absolute_shift() {
    let mut doc = document();
    let class = doc.library.classes.get_mut(&doc.root.class).unwrap();
    for port in class.inputs.iter_mut().chain(&mut class.outputs) {
        port.units.unit = Some("http://qudt.org/vocab/unit/DEG_C".into());
    }
    let output = to_modelica(&doc).unwrap();
    assert!(!output.contains("273.15"));
    assert!(output.contains("unit=\"degC\""));
    assert!(output.contains("connect(u, y)"));
}

#[test]
fn flow_boundary_preserves_litres_per_second_without_implicit_rescaling() {
    let mut source = document();
    for port in &mut source
        .library
        .classes
        .get_mut("https://example.org/Test")
        .unwrap()
        .inputs
    {
        port.units.unit = Some("http://qudt.org/vocab/unit/L-PER-SEC".into());
        port.units.quantity_kind = Some("http://qudt.org/vocab/quantitykind/VolumeFlowRate".into());
    }
    let modelica = to_modelica(&source).unwrap();
    assert!(modelica.contains("quantity=\"VolumeFlowRate\", unit=\"l/s\""));
    assert!(modelica.contains("connect(u, y)"));
}

#[test]
fn integer_count_connectors_retain_quantity_without_invalid_real_unit_modifiers() {
    let mut source = document();
    let class = source
        .library
        .classes
        .get_mut("https://example.org/Test")
        .unwrap();
    for port in class.inputs.iter_mut().chain(&mut class.outputs) {
        port.data_type = DataType::Integer;
        port.units.unit = Some("http://qudt.org/vocab/unit/UNITLESS".into());
        port.units.display_unit = Some("http://qudt.org/vocab/unit/UNITLESS".into());
        port.units.quantity_kind = Some("http://qudt.org/vocab/quantitykind/Dimensionless".into());
    }
    let modelica = to_modelica(&source).unwrap();
    assert!(modelica.contains("IntegerInput u(quantity=\"Dimensionless\")"));
    assert!(modelica.contains("IntegerOutput y(quantity=\"Dimensionless\")"));
    assert!(modelica.contains("connect(u, y)"));
    assert!(!modelica.contains("unit="));
    assert!(!modelica.contains("displayUnit="));
}
#[test]
fn non_real_physical_units_fail_instead_of_being_silently_erased() {
    let mut source = document();
    source
        .library
        .classes
        .get_mut("https://example.org/Test")
        .unwrap()
        .outputs[0]
        .data_type = DataType::Integer;
    let port = &mut source
        .library
        .classes
        .get_mut("https://example.org/Test")
        .unwrap()
        .inputs[0];
    port.data_type = DataType::Integer;
    port.units.unit = Some("http://qudt.org/vocab/unit/PA".into());
    assert!(to_modelica(&source)
        .unwrap_err()
        .0
        .contains("non-Real declaration u has a physical unit"));
}
