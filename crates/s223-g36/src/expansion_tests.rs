use super::*;
use cdl_exec::Scalar;
use cdl_model::DataType;
use pid_model::ProjectDocument;
use std::collections::BTreeMap;
fn project() -> ProjectDocument {
    serde_json::from_value(serde_json::json!({"schema":"pid-project-v1","project":{"id":"g36-parity","name":"Imported sequence parity"},"equipment":[{"id":"controller","name":"Actual controller","template":"controller","layout":{"x":0,"y":0},"ports":[],"brickContainer":null}],"connections":[],"zones":[],"properties":[],"sensors":[],"functionBlocks":[],"brickContainers":[]})).unwrap()
}
fn property(
    id: &str,
    name: &str,
    kind: &DataType,
    unit: &str,
    quantity: &str,
) -> pid_model::Property {
    let boolean = *kind == DataType::Boolean;
    serde_json::from_value(serde_json::json!({"id":id,"owner":"controller","name":name,"quantityKind":if boolean{""}else{quantity},"unit":if boolean{""}else{unit},"enumerationKind":if boolean{Some("Binary-Logical")}else{None},"enumerationValue":if boolean{Some("Logical-False")}else{None},"value":null,"behavior":"value"})).unwrap()
}
fn scalar(v: &s223_model::ControlValue) -> Scalar {
    match v {
        s223_model::ControlValue::Real(v) => Scalar::Real(*v),
        s223_model::ControlValue::Integer(v) => Scalar::Integer(*v),
        s223_model::ControlValue::Boolean(v) => Scalar::Boolean(*v),
        _ => panic!("scalar"),
    }
}
#[test]
fn source_composite_and_flattened_s223_graph_agree_through_celsius_and_litre_per_second_model_units(
) {
    for sequence in [
        "supply-temperature",
        "vav-reheat",
        "supply-fan",
        "trim-respond",
        "ahu-controller",
    ] {
        let values = if sequence == "ahu-controller" {
            BTreeMap::from([
                ("VUncDesOutAir_flow".into(), 0.03),
                ("VDesTotOutAir_flow".into(), 0.03),
            ])
        } else {
            BTreeMap::new()
        };
        let source = source_document(sequence, &values).unwrap();
        let class = &source.library.classes[&source.root.class];
        let mut doc = project();
        let mut boundaries = BTreeMap::new();
        for port in class.inputs.iter().chain(&class.outputs) {
            let id = format!("p-{}", port.name);
            let mut unit = port
                .units
                .unit
                .clone()
                .unwrap_or_else(|| "http://qudt.org/vocab/unit/UNITLESS".into());
            let kind = port
                .units
                .quantity_kind
                .clone()
                .unwrap_or_else(|| "http://qudt.org/vocab/quantitykind/Dimensionless".into());
            if unit == "http://qudt.org/vocab/unit/K" {
                unit = "http://qudt.org/vocab/unit/DEG_C".into();
            }
            if unit == "http://qudt.org/vocab/unit/M3-PER-SEC" {
                unit = "http://qudt.org/vocab/unit/L-PER-SEC".into();
            }
            doc.properties.push(property(
                &id,
                &format!("Model {}", port.name),
                &port.data_type,
                &unit,
                &kind,
            ));
            boundaries.insert(port.name.clone(), id);
        }
        let bridges = source_unit_bridges(
            &source,
            &doc,
            "g36-test",
            "controller",
            "controller",
            &boundaries,
        )
        .unwrap();
        let mut expansion = expand_document(
            &source,
            "g36-test",
            "controller",
            "controller",
            &bridges.boundaries,
        )
        .unwrap();
        if sequence == "supply-fan" {
            crate::source_traces::pressure_setpoint(&mut expansion, "g36-test", "controller", "")
                .unwrap();
        }
        if sequence == "ahu-controller" {
            crate::source_traces::observe_connector(
                &source,
                &mut expansion,
                &format!("{}.ecoCon.yOutDam_min", source.root.name),
                "g36-test.minimumOutdoorDamperPosition",
                "controller",
            )
            .unwrap();
        }
        doc.function_blocks.extend(bridges.functions);
        doc.function_blocks.extend(expansion.functions);
        doc.function_wires = Some(bridges.wires.into_iter().chain(expansion.wires).collect());
        doc.properties.extend(bridges.properties);
        doc.properties.extend(expansion.properties);
        let validation = pid_model::validate(&doc);
        assert!(
            !validation
                .iter()
                .any(|d| d.severity == pid_model::Severity::Error),
            "{validation:?}"
        );
        let graph = pid_model::compile(&doc).unwrap();
        let execution = execution_document(&source).unwrap();
        let imported_program = cdl_exec::Program::compile(
            &execution,
            &cdl_blocks::Registry::new(execution.library.clone()),
        )
        .unwrap();
        let mut imported = imported_program.instantiate();
        let mut request = s223_cdl::ControlRunRequest {
            steps: 1800,
            timestep_seconds: 1,
            inputs: BTreeMap::new(),
        };
        let mut expected = BTreeMap::<String, Vec<f64>>::new();
        for tick in 0..1800 {
            for input in &class.inputs {
                let value = match input.data_type {
                    DataType::Boolean => s223_model::ControlValue::Boolean(!matches!(
                        input.name.as_str(),
                        "u1Win" | "uHeaOff"
                    )),
                    DataType::Integer => {
                        s223_model::ControlValue::Integer(match input.name.as_str() {
                            "uOpeMod" | "uAhuOpeMod" => 1,
                            "uZonTemResReq" | "uZonPreResReq" => {
                                if tick < 900 {
                                    0
                                } else {
                                    5
                                }
                            }
                            _ => 0,
                        })
                    }
                    _ => s223_model::ControlValue::Real(match input.name.as_str() {
                        "TOut" => 289.15 + (tick as f64 / 600.).sin() * 3.,
                        "TZon" => 298.15 + (tick as f64 / 600.).sin(),
                        "TCooSet" => 297.15,
                        "THeaSet" => 293.15,
                        "TDis" | "TSup" | "TSupSet" => 286.15,
                        "TAirSup" => {
                            if tick < 900 {
                                289.55
                            } else {
                                273.15
                            }
                        }
                        "TAirMix" => 290.15,
                        "VSumZonPri_flow" => 0.4,
                        "VSumAdjPopBreZon_flow" => 0.018,
                        "VSumAdjAreBreZon_flow" => 0.012,
                        "uOutAirFra_max" => 0.2,
                        "VAirOut_flow" => 0.08,
                        "VDis_flow" => 1.2,
                        "ppmCO2Set" => 1000.,
                        "ppmCO2" => 700.,
                        _ => 0.,
                    }),
                };
                imported.set_input(&input.name, scalar(&value)).unwrap();
                let property = doc
                    .properties
                    .iter()
                    .find(|p| p.id == boundaries[&input.name])
                    .unwrap();
                let converted = if let s223_model::ControlValue::Real(v) = value {
                    let from = input.units.unit.as_deref().unwrap_or(&property.unit);
                    s223_model::ControlValue::Real(
                        s223_model::qudt::convert_quantity(
                            v,
                            &property.quantity_kind,
                            from,
                            &property.unit,
                        )
                        .unwrap(),
                    )
                } else {
                    value
                };
                request
                    .inputs
                    .entry(pid_model::resource_iri(&doc, &property.id))
                    .or_default()
                    .push(converted);
            }
            imported.step(1.).unwrap();
            if sequence == "supply-fan" {
                let value = match imported
                    .get(
                        &imported_program
                            .trace(&execution_trace(
                                &execution,
                                &format!("{}.firOrdHol.y", source.root.name),
                            ))
                            .unwrap(),
                    )
                    .unwrap()
                {
                    Scalar::Real(v) => v,
                    _ => panic!("Pressure Real"),
                };
                expected
                    .entry(pid_model::resource_iri(
                        &doc,
                        "g36-test.ductStaticPressureSetpoint",
                    ))
                    .or_default()
                    .push(value);
            }

            if sequence == "ahu-controller" {
                let path = execution_trace(
                    &execution,
                    &format!("{}.ecoCon.yOutDam_min", source.root.name),
                );
                let value = match imported
                    .get(&imported_program.trace(&path).unwrap())
                    .unwrap()
                {
                    Scalar::Real(value) => value,
                    _ => panic!("Source minimum damper output must be Real"),
                };
                expected
                    .entry(pid_model::resource_iri(
                        &doc,
                        "g36-test.minimumOutdoorDamperPosition",
                    ))
                    .or_default()
                    .push(value);
            }
            for output in &class.outputs {
                let value = match imported.output(&output.name).unwrap() {
                    Scalar::Real(v) => v,
                    Scalar::Integer(v) => v as f64,
                    Scalar::Boolean(v) => {
                        if v {
                            1.
                        } else {
                            0.
                        }
                    }
                };
                let property = doc
                    .properties
                    .iter()
                    .find(|p| p.id == boundaries[&output.name])
                    .unwrap();
                let converted = if output.data_type == DataType::Real {
                    s223_model::qudt::convert_quantity(
                        value,
                        &property.quantity_kind,
                        output.units.unit.as_deref().unwrap_or(&property.unit),
                        &property.unit,
                    )
                    .unwrap()
                } else {
                    value
                };
                expected
                    .entry(pid_model::resource_iri(&doc, &property.id))
                    .or_default()
                    .push(converted);
            }
        }
        let result = s223_cdl::run_controls_graph(&graph, &request).unwrap();
        assert_eq!(result.samples.len(), 1800);
        for (property, expected) in expected {
            for (index, expected) in expected.into_iter().enumerate() {
                let actual = &result.samples[index].values[&property];
                let actual = match actual {
                    s223_model::ControlValue::Real(v) => *v,
                    s223_model::ControlValue::Integer(v) => *v as f64,
                    s223_model::ControlValue::Boolean(v) => {
                        if *v {
                            1.
                        } else {
                            0.
                        }
                    }
                    _ => panic!("scalar"),
                };
                assert!(
                    (actual - expected).abs() < 1e-7,
                    "{sequence} {property} step{index}: {actual} != {expected}"
                );
            }
        }
    }
}
