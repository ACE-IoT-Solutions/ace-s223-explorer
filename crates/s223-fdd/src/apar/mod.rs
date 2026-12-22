//! NIST APAR: TN1924 Table2 expressions and IR7365 Appendix1 temporal algorithm.
use super::{diag, Deserialize, Diagnostic, PointSeries, Serialize, State, TS};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
mod binding;
mod catalog;
pub use catalog::{apar_catalog, AparDefinition};
mod expressions;
mod targets;
mod types;
pub use binding::generate_apar;

pub use types::*;
type Values = BTreeMap<Signal, f64>;
const C: &str = "http://qudt.org/vocab/unit/DEG_C";
const ONE: &str = "http://qudt.org/vocab/unit/UNITLESS";
/// Evaluate all28 APAR rules per instance; no interpolation or invented signal values.
/// Sampling gaps, unoccupied/fan-off periods and mode changes reset persistence.
#[must_use]
pub fn evaluate_apar(
    instances: &[AparInstance],
    series: &[PointSeries],
    p: &AparParameters,
) -> AparEvaluation {
    let mut out = AparEvaluation {
        results: vec![],
        diagnostics: vec![],
    };
    for instance in instances {
        let mut model_parameters = p.clone();
        for (key, target) in [
            (
                "minimumOutdoorFraction",
                &mut model_parameters.minimum_outdoor_fraction,
            ),
            (
                "minimumDamperPosition",
                &mut model_parameters.minimum_damper_position,
            ),
            (
                "coolingChangeoverC",
                &mut model_parameters.cooling_changeover_c,
            ),
        ] {
            if let Some(value) = instance.model_values.get(key) {
                *target = Some(
                    if key.ends_with('C') && value.unit == "http://qudt.org/vocab/unit/K" {
                        value.value - 273.15
                    } else {
                        value.value
                    },
                );
            }
        }
        let dynamic = targets::Targets::prepare(instance, series, &mut out.diagnostics);
        dynamic.clear_fallbacks(&mut model_parameters);
        let p = &model_parameters;
        let valid = parameters_valid(p);
        out.diagnostics.extend(instance.diagnostics.clone());
        if !valid {
            out.diagnostics.push(diag(
                "AparInvalidParameters",
                "Invalid APAR tolerances, delays, normalized fractions or sampling configuration"
                    .into(),
                vec![instance.id.clone()],
            ));
        }
        let mut channels = BTreeMap::<Signal, BTreeMap<i64, f64>>::new();
        for (signal, id) in &instance.bindings {
            let inputs = series
                .iter()
                .filter(|s| s.property_id == *id)
                .collect::<Vec<_>>();
            if inputs.len() != 1 {
                out.diagnostics.push(diag(
                    "AparMissingOrAmbiguousSeries",
                    format!("{signal:?} requires exactly one series for {id}"),
                    vec![id.clone()],
                ));
                continue;
            }
            let input = inputs[0];
            let unit = if temperature(*signal) { C } else { ONE };
            let Ok(conversion) = s223_model::qudt::conversion(&input.unit_iri, unit) else {
                out.diagnostics.push(diag(
                    "AparUnitMismatch",
                    format!("{signal:?} requires compatible units with {unit}"),
                    vec![id.clone()],
                ));
                continue;
            };
            let mut values = BTreeMap::new();
            let mut duplicates = BTreeSet::new();
            for sample in &input.samples {
                if values.contains_key(&sample.timestamp) {
                    duplicates.insert(sample.timestamp);
                }
                if let Ok(value) = conversion.apply(sample.value) {
                    if temperature(*signal) || (0.0..=1.0).contains(&value) {
                        values.insert(sample.timestamp, value);
                    }
                }
            }
            for time in duplicates {
                values.remove(&time);
            }
            channels.insert(*signal, values);
        }
        let times = channels
            .values()
            .flat_map(|c| c.keys().copied())
            .collect::<BTreeSet<_>>();
        let mut states = (1..=28)
            .map(|rule| AparResult {
                instance_id: instance.id.clone(),
                rule_number: rule,
                state: State::Unknown,
                applicability: Applicability::Unknown,
                prerequisite_reason: Some("No aligned finite observations".into()),
                mode: None,
                violation_seconds: 0,
                explanation: "No aligned finite observations".into(),
            })
            .collect::<Vec<_>>();
        for result in &mut states {
            let missing = expressions::required(result.rule_number)
                .iter()
                .chain(
                    [
                        Signal::Heating,
                        Signal::Cooling,
                        Signal::Damper,
                        Signal::Fan,
                        Signal::Occupied,
                    ]
                    .iter(),
                )
                .filter(|signal| !instance.bindings.contains_key(signal))
                .map(|signal| format!("{signal:?}"))
                .collect::<BTreeSet<_>>();
            if !missing.is_empty() {
                result.applicability = Applicability::NotApplicable;
                result.prerequisite_reason = Some(format!(
                    "Unavailable graph channels: {}",
                    missing
                        .into_iter()
                        .map(|signal| {
                            let ambiguous = instance.diagnostics.iter().any(|d| {
                                d.code == "AparAmbiguousSignal"
                                    && d.message.starts_with(&format!("{signal}:"))
                            });
                            format!(
                                "{signal} ({})",
                                if ambiguous {
                                    "ambiguous observations; choose one location"
                                } else {
                                    "missing observation or command"
                                }
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
                result.explanation = result.prerequisite_reason.clone().unwrap();
            }
        }
        let mut occupancy_start = None;
        let mut mode_start = None;
        let mut last_mode = None;
        let mut last_time = None;
        let mut violation = [None; 28];
        let mut averages = Values::new();
        let mut transitions = VecDeque::new();
        let mut coverage_start = None;
        for time in times {
            let effective = dynamic.at(time, p);
            let p = &effective;
            let gap = last_time.is_some_and(|last| time - last != p.sample_period_seconds);
            last_time = Some(time);
            let mut values = channels
                .iter()
                .filter_map(|(s, c)| c.get(&time).map(|v| (*s, *v)))
                .collect::<Values>();
            let running =
                values.get(&Signal::Occupied) == Some(&1.) && values.get(&Signal::Fan) == Some(&1.);
            let gate_signals = [Signal::Heating, Signal::Cooling, Signal::Damper]
                .iter()
                .all(|s| values.contains_key(s));
            if !valid || gap || !running || !gate_signals || p.minimum_damper_position.is_none() {
                occupancy_start = None;
                mode_start = None;
                last_mode = None;
                violation = [None; 28];
                averages.clear();
                transitions.clear();
                coverage_start = None;
                for result in &mut states {
                    result.state = State::Unknown;
                    result.mode = None;
                    result.violation_seconds = 0;
                    result.applicability = if !valid
                        || values.get(&Signal::Fan) == Some(&0.)
                        || values.get(&Signal::Occupied) == Some(&0.)
                        || [
                            Signal::Heating,
                            Signal::Cooling,
                            Signal::Damper,
                            Signal::Fan,
                            Signal::Occupied,
                        ]
                        .iter()
                        .any(|signal| !instance.bindings.contains_key(signal))
                        || (!dynamic.is_dynamic() && p.minimum_damper_position.is_none())
                    {
                        Applicability::NotApplicable
                    } else {
                        Applicability::Unknown
                    };
                    result.explanation=if !valid{"Invalid parameters"}else if gap{"Sampling gap resets temporal evidence"}else if !running{"Occupied and fan-running proof required"}else if !gate_signals{"Heating, cooling and mixing-damper command series required for mode classification"}else{dynamic.minimum_damper_reason()}.into();
                    result.prerequisite_reason = Some(result.explanation.clone());
                }
                continue;
            }
            let minimum = p.minimum_damper_position.unwrap();
            values.insert(
                Signal::Damper,
                (values[&Signal::Damper] - minimum) / (1. - minimum),
            );
            let occupied_since = *occupancy_start.get_or_insert(time);
            if time - occupied_since < p.occupancy_delay_seconds {
                for r in &mut states {
                    r.state = State::Unknown;
                    r.applicability = Applicability::Unknown;
                    r.explanation = "Occupancy/fan startup delay has not elapsed".into();
                    r.prerequisite_reason = Some(r.explanation.clone());
                }
                continue;
            }
            let mode = expressions::mode(&values, p);
            if last_mode != Some(mode) {
                if last_mode.is_some() {
                    transitions.push_back(time);
                }
                last_mode = Some(mode);
                mode_start = Some(time);
                averages.clear();
                violation = [None; 28];
            }
            let coverage = *coverage_start.get_or_insert(time);
            while transitions.front().is_some_and(|t| time - t > 3600) {
                transitions.pop_front();
            }
            averages.retain(|signal, _| values.contains_key(signal));
            for (signal, value) in &values {
                let previous = averages.entry(*signal).or_insert(*value);
                *previous = p.smoothing * value + (1. - p.smoothing) * *previous;
            }
            // Missing channels are not carried forward from an earlier sample.
            let smoothed = values
                .keys()
                .filter_map(|s| averages.get(s).map(|v| (*s, *v)))
                .collect::<Values>();
            for (index, result) in states.iter_mut().enumerate() {
                let rule = result.rule_number;
                result.mode = Some(mode);
                result.violation_seconds = 0;
                result.applicability = Applicability::Applicable;
                result.prerequisite_reason = None;
                let reason = if !expressions::applicable(rule, mode) {
                    Some("Rule does not apply in this operating mode")
                } else if rule != 28 && time - mode_start.unwrap() < p.mode_delay_seconds {
                    Some("Operating mode has not persisted through the steady-mode delay")
                } else {
                    None
                };
                let condition = reason
                    .is_none()
                    .then(|| expressions::expression(rule, &smoothed, p, transitions.len()))
                    .flatten();
                match condition {
                    None => {
                        violation[index] = None;
                        result.state = State::Unknown;
                        result.applicability = if dynamic.is_dynamic()
                            && reason.is_none()
                            && [2, 18].contains(&rule)
                            && p.minimum_outdoor_fraction.is_none()
                        {
                            Applicability::Unknown
                        } else if reason == Some("Rule does not apply in this operating mode")
                            || expressions::required(rule)
                                .iter()
                                .any(|signal| !instance.bindings.contains_key(signal))
                            || (reason.is_none()
                                && expressions::required(rule)
                                    .iter()
                                    .all(|signal| smoothed.contains_key(signal)))
                        {
                            Applicability::NotApplicable
                        } else {
                            Applicability::Unknown
                        };
                        result.explanation = if let Some(reason) = reason {
                            reason.into()
                        } else {
                            let missing = expressions::required(rule)
                                .iter()
                                .filter(|signal| !smoothed.contains_key(signal))
                                .map(|signal| format!("{signal:?}"))
                                .collect::<Vec<_>>();
                            if !missing.is_empty() {
                                format!("Missing aligned channels: {}", missing.join(", "))
                            } else if [2, 18].contains(&rule)
                                && p.minimum_outdoor_fraction.is_none()
                            {
                                dynamic.minimum_fraction_reason().into()
                            } else if [9, 15].contains(&rule) && p.cooling_changeover_c.is_none() {
                                "Commissioned economizer changeover temperature is required".into()
                            } else {
                                "Outdoor/return temperature separation is too small for reliable fraction inference".into()
                            }
                        };
                        result.prerequisite_reason = Some(result.explanation.clone());
                    }
                    Some(false) => {
                        violation[index] = None;
                        result.state = if rule == 28 && time - coverage < 3600 {
                            State::Unknown
                        } else {
                            State::Healthy
                        };
                        result.explanation=if result.state==State::Unknown{"A full rolling hour is required to establish a healthy transition count"}else{"Applicable expression is false"}.into();
                    }
                    Some(true) => {
                        let since = *violation[index].get_or_insert(time);
                        result.violation_seconds = time - since;
                        let delay = if rule == 28 { 0 } else { p.rule_delay_seconds };
                        result.state = if time - since >= delay {
                            State::Fault
                        } else {
                            State::Unknown
                        };
                        result.explanation = format!(
                            "TN1924 rule {rule}: condition persisted {}s; requires {delay}s",
                            time - since
                        );
                    }
                }
            }
        }
        out.results.extend(states);
    }
    out
}
fn temperature(s: Signal) -> bool {
    matches!(
        s,
        Signal::Supply | Signal::Setpoint | Signal::Mixed | Signal::Outdoor | Signal::Return
    )
}
fn parameters_valid(p: &AparParameters) -> bool {
    [
        p.heating_tolerance,
        p.cooling_tolerance,
        p.damper_tolerance,
        p.temperature_tolerance_c,
        p.fraction_tolerance,
        p.supply_fan_rise_c,
        p.return_fan_rise_c,
        p.minimum_temperature_difference_c,
        p.smoothing,
    ]
    .iter()
    .all(|x| x.is_finite() && *x >= 0.)
        && [p.heating_tolerance, p.cooling_tolerance, p.damper_tolerance]
            .iter()
            .all(|x| *x < 0.5)
        && p.smoothing > 0.
        && p.smoothing <= 1.
        && p.minimum_temperature_difference_c > 0.
        && p.sample_period_seconds > 0
        && [
            p.occupancy_delay_seconds,
            p.mode_delay_seconds,
            p.rule_delay_seconds,
        ]
        .iter()
        .all(|x| *x >= 0)
        && p.minimum_damper_position
            .is_none_or(|x| x.is_finite() && (0.0..1.0).contains(&x))
        && p.minimum_outdoor_fraction
            .is_none_or(|x| x.is_finite() && (0.0..=1.0).contains(&x))
        && p.cooling_changeover_c.is_none_or(f64::is_finite)
}
#[cfg(test)]
mod tests;

#[cfg(test)]
mod graph_tests;

mod actuation;
pub(crate) mod airflow;

#[cfg(test)]
mod dynamic_tests;
