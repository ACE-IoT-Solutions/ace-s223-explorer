//! Behavioral fixtures for separate G36 alarms, physical units and temporal gates.
use super::*;
fn fixture() -> (Instance, Vec<PointSeries>) {
    let bindings = [
        "fan",
        "heating",
        "cooling",
        "damper",
        "ductPressure",
        "ductPressureSetpoint",
        "fanSpeed",
        "supply",
        "setpoint",
        "mixed",
        "return",
        "outdoor",
    ];
    let instance = Instance {
        id: "urn:test:ahu:g36".into(),
        handler_id: "urn:test:ahu".into(),
        bindings: bindings
            .iter()
            .map(|role| (role.to_string(), format!("urn:test:property:{role}")))
            .collect(),
        model_values: BTreeMap::from([
            ("minimumDamperPosition".into(), 0.2),
            ("zoneGroupMode:served".into(), 1.),
        ]),
        configuration: "commonOutdoorDamper".into(),
        diagnostics: vec![],
    };
    let series = bindings
        .iter()
        .map(|role| PointSeries {
            property_id: format!("urn:test:property:{role}"),
            unit_iri: unit(role).into(),
            samples: (0..=70)
                .map(|i| crate::Sample {
                    timestamp: i * 60,
                    value: match *role {
                        "fan" => 1.,
                        "heating" => 0.,
                        "cooling" => 1.,
                        "damper" => 0.2,
                        "ductPressure" => 75.,
                        "ductPressureSetpoint" => 200.,
                        "fanSpeed" => 0.95,
                        "supply" => 30.,
                        "setpoint" => 13.,
                        "mixed" => 25.,
                        "return" => 24.,
                        "outdoor" => 30.,
                        _ => unreachable!(),
                    },
                })
                .collect(),
        })
        .collect();
    (instance, series)
}
fn row(output: &Evaluation, number: u8) -> &ResultRow {
    output
        .results
        .iter()
        .find(|r| r.condition_number == number)
        .unwrap()
}
#[test]
fn genuine_low_pressure_and_full_cooling_alarms_have_independent_numbering_and_si_conversion() {
    let (instance, series) = fixture();
    let p = Parameters::default();
    let result = evaluate(&[instance.clone()], &series, &p);
    assert_eq!(result.results.len(), 15);
    assert_eq!(row(&result, 1).state, State::Fault);
    assert_eq!(row(&result, 13).state, State::Fault);
    assert_eq!(row(&result, 7).applicability, Applicability::NotApplicable);
    let mut alternate = series.clone();
    for channel in &mut alternate {
        if channel.unit_iri.ends_with("/PA") {
            channel.unit_iri = "http://qudt.org/vocab/unit/KiloPA".into();
            for s in &mut channel.samples {
                s.value /= 1000.;
            }
        }
        if channel.unit_iri.ends_with("/DEG_C") {
            channel.unit_iri = "http://qudt.org/vocab/unit/K".into();
            for s in &mut channel.samples {
                s.value += 273.15;
            }
        }
    }
    let converted = evaluate(&[instance], &alternate, &p);
    for (a, b) in result.results.iter().zip(&converted.results) {
        assert_eq!(a.state, b.state);
        assert_eq!(a.violation_seconds, b.violation_seconds);
    }
}
#[test]
fn missing_data_gaps_suppression_and_fan_off_never_create_healthy_evidence() {
    let (instance, mut series) = fixture();
    let mut p = Parameters::default();
    p.suppressed_conditions = vec![13];
    for channel in &mut series {
        if channel.property_id.ends_with(":ductPressure") {
            channel.samples.retain(|s| s.timestamp < 3600);
        }
    }
    let result = evaluate(&[instance.clone()], &series, &p);
    assert_eq!(row(&result, 1).state, State::Unknown);
    assert!(row(&result, 1).missing.contains(&"ductPressure".into()));
    assert_eq!(row(&result, 13).applicability, Applicability::NotApplicable);
    assert_eq!(row(&result, 1).violation_seconds, 0);
    for channel in &mut series {
        if channel.property_id.ends_with(":fan") {
            for s in &mut channel.samples {
                s.value = 0.;
            }
        }
    }
    let off = evaluate(&[instance], &series, &p);
    assert!(off
        .results
        .iter()
        .all(|r| r.applicability == Applicability::NotApplicable));
}
#[test]
fn alarm_delay_starts_after_mode_stability_and_condition_recovery_clears_it() {
    let (instance, mut series) = fixture();
    let p = Parameters::default();
    let short: Vec<_> = series
        .iter()
        .cloned()
        .map(|mut c| {
            c.samples.retain(|s| s.timestamp <= 3540);
            c
        })
        .collect();
    let pending = evaluate(&[instance.clone()], &short, &p);
    assert_eq!(row(&pending, 1).state, State::Healthy);
    assert!(row(&pending, 1).violation_seconds < p.alarm_delay_seconds);
    for c in &mut series {
        if c.property_id.ends_with(":ductPressure") {
            for s in c.samples.iter_mut().filter(|s| s.timestamp >= 3600) {
                s.value = 200.;
            }
        }
    }
    let recovered = evaluate(&[instance], &series, &p);
    assert_eq!(row(&recovered, 1).state, State::Healthy);
    assert_eq!(row(&recovered, 1).violation_seconds, 0);
}
#[test]
fn state_change_count_requires_a_full_contiguous_hour() {
    let (instance, mut series) = fixture();
    let mut p = Parameters::default();
    p.mode_delay_seconds = 0;
    p.alarm_delay_seconds = 0;
    p.averaging_seconds = 60;
    for c in &mut series {
        for s in &mut c.samples {
            if c.property_id.ends_with(":cooling") {
                s.value = if (s.timestamp / 300) % 2 == 0 { 1. } else { 0. };
            }
            if c.property_id.ends_with(":damper") {
                s.value = if (s.timestamp / 300) % 2 == 0 {
                    0.2
                } else {
                    0.5
                };
            }
        }
    }
    let result = evaluate(&[instance.clone()], &series, &p);
    assert_eq!(row(&result, 4).state, State::Fault);
    for c in &mut series {
        c.samples
            .retain(|s| s.timestamp < 3000 || s.timestamp > 3600);
    }
    let gap = evaluate(&[instance], &series, &p);
    assert_eq!(row(&gap, 4).state, State::Unknown);
    assert!(row(&gap, 4)
        .missing
        .contains(&"operatingStateChanges".into()));
}
#[test]
fn graph_derived_g36_and_apar_share_original_property_identities_after_label_changes() {
    let mut project = pid_model::parse(include_str!(
        "../../../../examples/apar-instrumented-ahu.json"
    ))
    .unwrap();
    let graph = pid_model::compile(&project).unwrap();
    let report = s223_shacl::Engine::official()
        .unwrap()
        .validate_infer(&graph)
        .unwrap();
    graph.load_trig_snapshot(&report.inferred_turtle).unwrap();
    let apar = crate::generate_graph(&graph).unwrap().apar_instances;
    let before = generate(&graph).unwrap();
    assert!(!before.is_empty());
    for instance in &before {
        let matched = apar
            .iter()
            .find(|a| a.handler_id == instance.handler_id)
            .unwrap();
        for (signal, iri) in &matched.bindings {
            let role = serde_json::to_value(signal)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned();
            assert_eq!(instance.bindings.get(&role), Some(iri));
        }
    }
    for p in &mut project.properties {
        p.name = "Unrelated renamed display label".into();
    }
    for e in &mut project.equipment {
        e.name = "Equipment label is not a role".into();
    }
    let renamed = pid_model::compile(&project).unwrap();
    let report = s223_shacl::Engine::official()
        .unwrap()
        .validate_infer(&renamed)
        .unwrap();
    renamed.load_trig_snapshot(&report.inferred_turtle).unwrap();
    let after = generate(&renamed).unwrap();
    for (a, b) in before.iter().zip(&after) {
        assert_eq!(a.bindings, b.bindings);
    }
}
#[test]
fn zone_group_mode_changes_gate_delay_but_ahu_operating_state_changes_do_not() {
    let (mut instance, mut series) = fixture();
    let mut p = Parameters::default();
    p.averaging_seconds = 60;
    p.mode_delay_seconds = 120;
    p.alarm_delay_seconds = 0;
    for c in &mut series {
        c.samples.retain(|s| s.timestamp <= 180);
        for sample in &mut c.samples {
            if sample.timestamp == 180 && c.property_id.ends_with(":damper") {
                sample.value = 1.;
            }
        }
    }
    let stable_group = evaluate(&[instance.clone()], &series, &p);
    assert_eq!(row(&stable_group, 1).state, State::Fault);
    let iri = "urn:test:property:groupMode".to_string();
    instance
        .bindings
        .insert("zoneGroupMode:served".into(), iri.clone());
    series.push(PointSeries {
        property_id: iri,
        unit_iri: "http://qudt.org/vocab/unit/UNITLESS".into(),
        samples: (0..=3)
            .map(|i| crate::Sample {
                timestamp: i * 60,
                value: if i == 3 { 2. } else { 1. },
            })
            .collect(),
    });
    let changed_group = evaluate(&[instance], &series, &p);
    assert_eq!(row(&changed_group, 1).state, State::Unknown);
    assert_eq!(row(&changed_group, 1).violation_seconds, 0);
}
#[test]
fn commissioning_test_mode_expires_and_signed_cooling_fan_correction_is_explicit() {
    let (instance, series) = fixture();
    let mut p = Parameters::default();
    p.averaging_seconds = 60;
    p.test_mode_started_at = Some(0);
    p.test_mode_duration_seconds = 120;
    let limited = |end| {
        series
            .iter()
            .cloned()
            .map(|mut c| {
                c.samples.retain(|s| s.timestamp <= end);
                c
            })
            .collect::<Vec<_>>()
    };
    let active = evaluate(&[instance.clone()], &limited(60), &p);
    assert_eq!(row(&active, 1).state, State::Fault);
    let expired = evaluate(&[instance], &limited(180), &p);
    assert_eq!(row(&expired, 1).state, State::Unknown);
    // A downstream sensor includes fan heat. Addendum p subtracts that heat
    // from the inactive cooling-coil threshold; a dedicated pair uses zero.
    let v = BTreeMap::from([
        ("coolingEntering".into(), 20.),
        ("coolingLeaving".into(), 17.5),
    ]);
    assert_eq!(expressions::violation(14, &v, &p), Some(false));
    p.cooling_sensor_fan_correction_c = -1.;
    assert_eq!(expressions::violation(14, &v, &p), Some(true));
}

#[test]
fn all_state_pressure_test_does_not_require_unrelated_damper_proof_or_invent_state_history() {
    let (mut instance, series) = fixture();
    for role in ["heating", "cooling", "damper"] {
        instance.bindings.remove(role);
    }
    let actual = evaluate(&[instance], &series, &Parameters::default());
    assert_eq!(row(&actual, 1).applicability, Applicability::Applicable);
    assert_eq!(row(&actual, 1).state, State::Fault);
    assert_eq!(row(&actual, 4).state, State::Unknown);
    assert!(row(&actual, 4)
        .missing
        .contains(&"operatingStateChanges".into()));
    assert_eq!(row(&actual, 13).state, State::Unknown);
}
