//! Explicit source threshold channels change only the APAR rules that consume them.
use super::tests::{instance, parameters, series, values};
use super::*;
use crate::Sample;
fn fixture() -> (AparInstance, Vec<PointSeries>, AparParameters) {
    let mut instance = instance();
    instance.parameter_bindings = BTreeMap::from([
        (
            AparParameter::MinimumDamperPosition,
            "urn:target:damper".into(),
        ),
        (
            AparParameter::MinimumOutdoorAirflow,
            "urn:target:outdoor-flow".into(),
        ),
        (
            AparParameter::SupplyAirflow,
            "urn:measured:supply-flow".into(),
        ),
    ]);
    let mut values = values();
    values.extend([
        (Signal::Heating, 0.5),
        (Signal::Damper, 0.1),
        (Signal::Outdoor, 0.),
        (Signal::Return, 20.),
        (Signal::Mixed, 16.),
    ]);
    let mut series = series(&values, 180);
    for (property, value, unit) in [
        ("urn:target:damper", 0.1, ONE),
        (
            "urn:target:outdoor-flow",
            0.2,
            "http://qudt.org/vocab/unit/M3-PER-SEC",
        ),
        (
            "urn:measured:supply-flow",
            1.,
            "http://qudt.org/vocab/unit/M3-PER-SEC",
        ),
    ] {
        series.push(PointSeries {
            property_id: property.into(),
            unit_iri: unit.into(),
            samples: (0..=3)
                .map(|n| Sample {
                    timestamp: n * 60,
                    value,
                })
                .collect(),
        });
    }
    let mut parameters = parameters();
    // These supplied constants deliberately disagree: declared runtime bindings
    // must use the source samples rather than either stale commissioned value.
    parameters.minimum_damper_position = Some(0.8);
    parameters.minimum_outdoor_fraction = Some(0.8);
    (instance, series, parameters)
}
#[test]
fn actual_aligned_target_changes_drive_fraction_fault_without_commissioning_copies() {
    let (instance, mut series, parameters) = fixture();
    let healthy = evaluate_apar(&[instance.clone()], &series, &parameters);
    assert_eq!(healthy.results[1].mode, Some(1));
    assert_eq!(healthy.results[1].state, State::Healthy);
    let target = series
        .iter_mut()
        .find(|s| s.property_id == "urn:target:outdoor-flow")
        .unwrap();
    for sample in target
        .samples
        .iter_mut()
        .filter(|sample| sample.timestamp >= 60)
    {
        sample.value = 0.8;
    }
    let changed = evaluate_apar(&[instance], &series, &parameters);
    assert_eq!(changed.results[1].state, State::Fault);
    assert_eq!(changed.results[1].violation_seconds, 120);
    assert_eq!(changed.results[24].state, healthy.results[24].state);
}
#[test]
fn missing_or_zero_supply_target_is_unknown_only_for_the_fraction_rules() {
    let (instance, series, parameters) = fixture();
    let healthy = evaluate_apar(&[instance.clone()], &series, &parameters);
    for missing in [true, false] {
        let mut incomplete = series.clone();
        if missing {
            incomplete.retain(|s| s.property_id != "urn:measured:supply-flow");
        } else {
            for sample in &mut incomplete
                .iter_mut()
                .find(|s| s.property_id == "urn:measured:supply-flow")
                .unwrap()
                .samples
            {
                sample.value = 0.;
            }
        }
        let result = evaluate_apar(&[instance.clone()], &incomplete, &parameters);
        assert_eq!(result.results[1].state, State::Unknown);
        assert_eq!(result.results[1].applicability, Applicability::Unknown);
        assert!(result.results[1]
            .explanation
            .contains("source minimum-outdoor-flow"));
        for (actual, expected) in result
            .results
            .iter()
            .zip(&healthy.results)
            .filter(|(r, _)| ![2, 18].contains(&r.rule_number))
        {
            assert_eq!(actual, expected, "rule {}", actual.rule_number);
        }
    }
}
#[test]
fn missing_minimum_damper_target_keeps_the_published_steady_mode_gate_unknown() {
    let (instance, mut series, parameters) = fixture();
    series.retain(|s| s.property_id != "urn:target:damper");
    let result = evaluate_apar(&[instance], &series, &parameters);
    assert!(result
        .results
        .iter()
        .all(|r| r.state == State::Unknown && r.mode.is_none()));
    assert!(result
        .results
        .iter()
        .all(|r| r.explanation.contains("steady-mode timing")));
}

#[test]
fn declared_runtime_context_never_reverts_to_constants_when_all_bindings_are_unavailable() {
    let (mut instance, series, parameters) = fixture();
    instance.uses_runtime_parameters = true;
    instance.parameter_bindings.clear();
    let result = evaluate_apar(&[instance], &series, &parameters);
    assert!(result
        .results
        .iter()
        .all(|result| result.state == State::Unknown && result.mode.is_none()));
}
