use super::*;
use crate::Sample;
pub(super) fn parameters() -> AparParameters {
    AparParameters {
        occupancy_delay_seconds: 0,
        mode_delay_seconds: 0,
        rule_delay_seconds: 120,
        smoothing: 1.,
        minimum_damper_position: Some(0.),
        minimum_outdoor_fraction: Some(0.2),
        cooling_changeover_c: Some(20.),
        ..Default::default()
    }
}
pub(super) fn values() -> Values {
    use Signal::*;
    BTreeMap::from([
        (Supply, 18.),
        (Setpoint, 18.),
        (Mixed, 17.),
        (Outdoor, 10.),
        (Return, 22.),
        (Heating, 0.),
        (Cooling, 0.),
        (Damper, 0.),
        (Occupied, 1.),
        (Fan, 1.),
    ])
}
pub(super) fn instance() -> AparInstance {
    AparInstance {
        uses_runtime_parameters: false,
        parameter_bindings: BTreeMap::new(),
        model_values: BTreeMap::new(),
        id: "test".into(),
        handler_id: "ahu".into(),
        location_id: "fan:out".into(),
        bindings: values().keys().map(|s| (*s, format!("{s:?}"))).collect(),
        diagnostics: vec![],
    }
}
pub(super) fn series(v: &Values, seconds: i64) -> Vec<PointSeries> {
    v.iter()
        .map(|(s, value)| PointSeries {
            property_id: format!("{s:?}"),
            unit_iri: if temperature(*s) { C } else { ONE }.into(),
            samples: (0..=seconds / 60)
                .map(|i| Sample {
                    timestamp: i * 60,
                    value: *value,
                })
                .collect(),
        })
        .collect()
}
fn state(rule: u8, v: &Values) -> State {
    evaluate_apar(&[instance()], &series(v, 180), &parameters()).results[(rule - 1) as usize]
        .state
        .clone()
}
#[test]
fn all_27_numerical_expressions_have_independent_fault_healthy_and_missing_witnesses() {
    use Signal::*;
    // Each tuple is a Table2 expression witness, not a generated copy of its formula.
    let cases: Vec<(u8, Vec<(Signal, f64)>, Signal, f64, f64)> = vec![
        (1, vec![(Heating, 0.5)], Supply, 10., 20.),
        (
            2,
            vec![(Heating, 0.5), (Outdoor, 0.), (Return, 20.)],
            Mixed,
            0.,
            16.,
        ),
        (3, vec![(Heating, 1.)], Supply, 10., 18.),
        (4, vec![], Heating, 1., 0.5),
        (5, vec![(Damper, 0.5)], Outdoor, 25., 10.),
        (6, vec![(Damper, 0.5)], Supply, 30., 18.),
        (7, vec![(Damper, 0.5)], Supply, 30., 18.),
        (8, vec![(Cooling, 0.5), (Damper, 1.)], Outdoor, 0., 20.),
        (9, vec![(Cooling, 0.5), (Damper, 1.)], Outdoor, 30., 10.),
        (
            10,
            vec![(Cooling, 0.5), (Damper, 1.), (Mixed, 20.)],
            Outdoor,
            10.,
            20.,
        ),
        (11, vec![(Cooling, 0.5), (Damper, 1.)], Supply, 30., 18.),
        (12, vec![(Cooling, 0.5), (Damper, 1.)], Supply, 30., 18.),
        (13, vec![(Cooling, 1.), (Damper, 1.)], Supply, 30., 18.),
        (14, vec![(Damper, 1.)], Cooling, 1., 0.5),
        (15, vec![(Cooling, 0.5)], Outdoor, 10., 30.),
        (16, vec![(Cooling, 0.5)], Supply, 30., 18.),
        (17, vec![(Cooling, 0.5)], Supply, 30., 18.),
        (
            18,
            vec![(Cooling, 0.5), (Outdoor, 0.), (Return, 20.)],
            Mixed,
            0.,
            16.,
        ),
        (19, vec![(Cooling, 1.)], Supply, 30., 18.),
        (20, vec![], Cooling, 1., 0.5),
        (21, vec![(Heating, 0.5), (Cooling, 0.5)], Damper, 0.5, 0.),
        (22, vec![(Damper, 0.5), (Cooling, 0.5)], Heating, 0.5, 0.),
        (23, vec![(Heating, 0.5), (Cooling, 0.5)], Damper, 0.5, 0.),
        (24, vec![(Heating, 0.5), (Cooling, 0.5)], Damper, 0.5, 0.),
        (25, vec![], Supply, 30., 18.),
        (26, vec![], Mixed, 0., 15.),
        (27, vec![], Mixed, 40., 15.),
    ];
    for (rule, base, signal, fault, healthy) in cases {
        let mut v = values();
        for (s, x) in base {
            v.insert(s, x);
        }
        v.insert(signal, fault);
        assert_eq!(state(rule, &v), State::Fault, "rule{rule} fault");
        v.insert(signal, healthy);
        assert_eq!(state(rule, &v), State::Healthy, "rule{rule} healthy");
        let mut missing = series(&v, 180);
        let needed = expressions::required(rule)[0];
        missing.retain(|s| s.property_id != format!("{needed:?}"));
        assert_eq!(
            evaluate_apar(&[instance()], &missing, &parameters()).results[(rule - 1) as usize]
                .state,
            State::Unknown,
            "rule{rule} missing"
        );
    }
}
#[test]
fn real_persistence_resets_on_recovery_gap_fan_off_and_mode_change() {
    use Signal::*;
    let mut v = values();
    v.insert(Cooling, 0.5);
    v.insert(Supply, 30.);
    let mut inputs = series(&v, 180);
    assert_eq!(
        evaluate_apar(&[instance()], &series(&v, 60), &parameters()).results[24].state,
        State::Unknown
    );
    assert_eq!(state(25, &v), State::Fault);
    inputs
        .iter_mut()
        .find(|s| s.property_id == "Supply")
        .unwrap()
        .samples[2]
        .value = 18.;
    assert_eq!(
        evaluate_apar(&[instance()], &inputs, &parameters()).results[24].state,
        State::Unknown
    );
    for s in &mut inputs {
        s.samples.retain(|x| x.timestamp != 120);
    }
    assert_eq!(
        evaluate_apar(&[instance()], &inputs, &parameters()).results[24].state,
        State::Unknown
    );
    v.insert(Fan, 0.);
    assert_eq!(state(25, &v), State::Unknown);
    let mut inputs = series(&values(), 180);
    inputs
        .iter_mut()
        .find(|s| s.property_id == "Supply")
        .unwrap()
        .samples
        .iter_mut()
        .for_each(|s| s.value = 30.);
    inputs
        .iter_mut()
        .find(|s| s.property_id == "Cooling")
        .unwrap()
        .samples[3]
        .value = 0.5;
    assert_eq!(
        evaluate_apar(&[instance()], &inputs, &parameters()).results[24].state,
        State::Unknown
    );
}
#[test]
fn rule28_counts_actual_transitions_and_requires_hour_for_healthy() {
    let mut inputs = series(&values(), 3600);
    for s in inputs.iter_mut().filter(|s| s.property_id == "Cooling") {
        for x in &mut s.samples {
            x.value = if (x.timestamp / 60) % 2 == 0 { 0.5 } else { 0. };
        }
    }
    assert_eq!(
        evaluate_apar(&[instance()], &inputs, &parameters()).results[27].state,
        State::Fault
    );
    assert_eq!(
        evaluate_apar(&[instance()], &series(&values(), 3600), &parameters()).results[27].state,
        State::Healthy
    );
    let missing = inputs
        .into_iter()
        .filter(|s| s.property_id != "Cooling")
        .collect::<Vec<_>>();
    assert_eq!(
        evaluate_apar(&[instance()], &missing, &parameters()).results[27].state,
        State::Unknown
    );
}

#[test]
fn rule28_uses_cited_default_startup_and_rolling_hour_without_steady_mode_delay() {
    let mut inputs = series(&values(), 14400);
    for channel in inputs
        .iter_mut()
        .filter(|series| series.property_id == "Cooling")
    {
        for sample in &mut channel.samples {
            sample.value = if (sample.timestamp / 60) % 2 == 0 {
                0.5
            } else {
                0.
            };
        }
    }
    let parameters = AparParameters {
        minimum_damper_position: Some(0.),
        ..Default::default()
    };
    let result = evaluate_apar(&[instance()], &inputs, &parameters);
    assert_eq!(result.results[27].state, State::Fault);
    assert_eq!(result.results[27].applicability, Applicability::Applicable);
    assert_eq!(parameters.occupancy_delay_seconds, 5400);
    assert_eq!(parameters.rule_delay_seconds, 3600);
    assert_eq!(parameters.maximum_transitions_per_hour, 7);
}
#[test]
fn affine_temperature_units_preserve_conditions_and_invalid_units_are_unknown() {
    let mut v = values();
    v.insert(Signal::Supply, 30.);
    let mut inputs = series(&v, 180);
    for input in inputs.iter_mut().filter(|s| s.property_id == "Supply") {
        input.unit_iri = "http://qudt.org/vocab/unit/DEG_F".into();
        for sample in &mut input.samples {
            sample.value = 86.;
        }
    }
    assert_eq!(
        evaluate_apar(&[instance()], &inputs, &parameters()).results[24].state,
        State::Fault
    );
    inputs[0].unit_iri = "unknown".into();
    assert!(evaluate_apar(&[instance()], &inputs, &parameters())
        .diagnostics
        .iter()
        .any(|d| d.code == "AparUnitMismatch"));
}

#[test]
fn known_mode_or_absent_graph_sensor_differs_from_missing_bound_data() {
    let base = values();
    let inputs = series(&base, 180);
    let model = instance();
    let evaluation = evaluate_apar(&[model.clone()], &inputs, &parameters());
    assert_eq!(
        evaluation.results[0].applicability,
        Applicability::NotApplicable
    );
    let mut without_sensor = model.clone();
    without_sensor.bindings.remove(&Signal::Supply);
    let missing = inputs
        .iter()
        .filter(|s| s.property_id != "Supply")
        .cloned()
        .collect::<Vec<_>>();
    let unavailable = evaluate_apar(&[without_sensor], &missing, &parameters());
    assert_eq!(
        unavailable.results[24].applicability,
        Applicability::NotApplicable
    );
    assert!(unavailable.results[24]
        .prerequisite_reason
        .as_ref()
        .unwrap()
        .contains("Supply"));
    let data_missing = evaluate_apar(&[model], &missing, &parameters());
    assert_eq!(
        data_missing.results[24].applicability,
        Applicability::Unknown
    );
    assert_eq!(data_missing.results[24].state, State::Unknown);
}
