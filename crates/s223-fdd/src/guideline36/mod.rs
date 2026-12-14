//! Independent G36 AHU AFDD; NIST APAR remains a separate rule family.
use crate::{Applicability, PointSeries, State};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
mod binding;
mod expressions;
mod types;
pub use types::{Evaluation, Instance, Parameters, PointWindow, ResultRow};
const SOURCE: &str =
    "ASHRAE Guideline 36-2021, Addendum p (2024), §5.16.14 / Table5.16.14.7 (multi-zone AHU)";
fn diag(code: &str, message: String, targets: Vec<String>) -> pid_model::Diagnostic {
    pid_model::Diagnostic {
        layer: Some("analytics".into()),
        code: code.into(),
        severity: pid_model::Severity::Warning,
        message,
        targets,
    }
}
/// Bind G36 AHU conditions to the same physical Properties used by APAR.
pub fn generate(graph: &s223_rdf::Graph) -> Result<Vec<Instance>, Vec<pid_model::Diagnostic>> {
    binding::generate(graph)
}
pub(crate) fn projected(
    projection: &pid_model::GraphProjection,
) -> Result<Vec<Instance>, Vec<pid_model::Diagnostic>> {
    binding::projected(projection)
}
fn unit(role: &str) -> &'static str {
    match role {
        "ductPressure" | "ductPressureSetpoint" => "http://qudt.org/vocab/unit/PA",
        "minimumOutdoorAirflow" | "supplyAirflow" => "http://qudt.org/vocab/unit/M3-PER-SEC",
        "supply" | "mixed" | "return" | "outdoor" | "setpoint" | "coolingEntering"
        | "coolingLeaving" | "heatingEntering" | "heatingLeaving" => {
            "http://qudt.org/vocab/unit/DEG_C"
        }
        _ => "http://qudt.org/vocab/unit/UNITLESS",
    }
}
fn valid(p: &Parameters) -> bool {
    [
        p.supply_error_c,
        p.return_error_c,
        p.mixed_error_c,
        p.outdoor_error_c,
        p.fan_rise_c,
        p.pressure_error_pa,
        p.fan_speed_error,
        p.minimum_temperature_difference_c,
        p.airflow_error,
        p.cooling_entering_error_c,
        p.cooling_leaving_error_c,
        p.heating_entering_error_c,
        p.heating_leaving_error_c,
    ]
    .iter()
    .all(|x| x.is_finite() && *x >= 0.)
        && p.fan_speed_error < 1.
        && p.airflow_error <= 1.
        && p.cooling_sensor_fan_correction_c.is_finite()
        && p.heating_sensor_fan_correction_c.is_finite()
        && p.sampling_seconds > 0
        && p.averaging_seconds >= p.sampling_seconds
        && p.mode_delay_seconds >= 0
        && p.alarm_delay_seconds >= 0
        && p.test_mode_duration_seconds > 0
        && p.test_mode_duration_seconds <= 7200
        && p.point_windows
            .values()
            .all(|w| w.sampling_seconds > 0 && w.averaging_seconds >= w.sampling_seconds)
        && p.suppressed_conditions.iter().all(|n| (1..=15).contains(n))
}
fn measured(role: &str) -> bool {
    matches!(
        role,
        "supply"
            | "mixed"
            | "return"
            | "outdoor"
            | "ductPressure"
            | "coolingEntering"
            | "coolingLeaving"
            | "heatingEntering"
            | "heatingLeaving"
    )
}
fn value(
    role: &str,
    channels: &BTreeMap<String, BTreeMap<i64, f64>>,
    time: i64,
    p: &Parameters,
) -> Option<f64> {
    let channel = channels.get(role)?;
    let sampling = p
        .point_windows
        .get(role)
        .map(|w| w.sampling_seconds)
        .unwrap_or(p.sampling_seconds);
    let (latest, last) = channel.range(..=time).next_back()?;
    if time - latest >= sampling {
        return None;
    }
    if !measured(role) {
        return Some(*last);
    }
    let window = p
        .point_windows
        .get(role)
        .map(|w| w.averaging_seconds)
        .unwrap_or(p.averaging_seconds);
    let start = time - window;
    let mut samples = vec![];
    let mut previous = None;
    for (at, v) in channel.range(start..=time) {
        if previous.is_none_or(|old| at - old >= sampling) {
            samples.push((*at, *v));
            previous = Some(*at);
        }
    }
    if samples.first().is_none_or(|(at, _)| *at > start + sampling)
        || samples.last().is_none_or(|(at, _)| time - at >= sampling)
        || samples
            .windows(2)
            .any(|pair| pair[1].0 - pair[0].0 > sampling)
    {
        return None;
    }
    Some(samples.iter().map(|(_, v)| v).sum::<f64>() / samples.len() as f64)
}
fn mode(v: &BTreeMap<String, f64>, configuration: &str) -> Option<u8> {
    let h = *v.get("heating")?;
    let c = *v.get("cooling")?;
    let d = *v.get("damper")?;
    let minimum = *v.get("minimumDamperPosition")?;
    if [h, c, d, minimum].iter().any(|v| !(0. ..=1.).contains(v)) {
        return None;
    }
    let minimum = if configuration == "separateMinimumDamper" {
        0.
    } else {
        minimum
    };
    if h > 0. && c == 0. && (d - minimum).abs() < 1e-6 {
        Some(1)
    } else if h == 0. && c == 0. && d > minimum && d < 1. {
        Some(2)
    } else if h == 0. && c > 0. && d >= 1. - 1e-6 {
        Some(3)
    } else if h == 0. && c > 0. && (d - minimum).abs() < 1e-6 {
        Some(4)
    } else {
        Some(5)
    }
}
/// Evaluate the cited15 conditions with actual units, rolling averages, mode gates and persistence.
/// Gaps and missing/ambiguous channels break persistence; no interpolation or zeros are invented.
pub fn evaluate(instances: &[Instance], series: &[PointSeries], p: &Parameters) -> Evaluation {
    let mut out=Evaluation{parameters:p.clone(),source:SOURCE.into(),relationship:"G36 AHU AFDD and NIST APAR share physical point bindings but have separate numbering, mode tables, uncertainties and persistence; neither result substitutes for the other.".into(),instances:instances.to_vec(),results:vec![],diagnostics:vec![]};
    let parameters_valid = valid(p);
    if !parameters_valid {
        out.diagnostics.push(diag(
            "Guideline36Parameters",
            "Invalid G36 AFDD uncertainty, sampling, delay or suppression context".into(),
            vec![],
        ));
    }
    for instance in instances {
        out.diagnostics.extend(instance.diagnostics.clone());
        let mut channels = BTreeMap::new();
        for (role, iri) in &instance.bindings {
            let matches: Vec<_> = series.iter().filter(|s| s.property_id == *iri).collect();
            if matches.len() != 1 {
                continue;
            }
            let input = matches[0];
            let Ok(conversion) = s223_model::qudt::conversion(&input.unit_iri, unit(role)) else {
                out.diagnostics.push(diag(
                    "Guideline36UnitMismatch",
                    format!("{role}: units incompatible with {}", unit(role)),
                    vec![iri.clone()],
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
                    if value.is_finite() {
                        values.insert(sample.timestamp, value);
                    }
                }
            }
            for at in duplicates {
                values.remove(&at);
            }
            channels.insert(role.clone(), values);
        }
        let times: BTreeSet<_> = channels.values().flat_map(|v| v.keys().copied()).collect();
        let mut last_time = None;
        let mut last_mode = None;
        let mut mode_since = None;
        let mut last_group_modes = None;
        let mut transitions = VecDeque::new();
        let mut begins = [None; 15];
        let mut rows: Vec<_> = (1..=15)
            .map(|n| ResultRow {
                handler_id: instance.handler_id.clone(),
                condition_number: n,
                label: expressions::label(n).into(),
                applicability: Applicability::Unknown,
                state: State::Unknown,
                explanation: "No usable samples".into(),
                missing: vec![],
                violation_seconds: 0,
            })
            .collect();
        let mut known_mode_since = None;
        for time in times {
            if !parameters_valid {
                break;
            }
            if last_time.is_some_and(|last| time - last < p.sampling_seconds) {
                continue;
            }
            let gap = last_time.is_some_and(|last| time - last > p.sampling_seconds);
            if gap {
                begins = [None; 15];
                mode_since = None;
                last_mode = None;
                last_group_modes = None;
                transitions.clear();
                known_mode_since = None;
            }
            last_time = Some(time);
            let mut values = BTreeMap::new();
            for role in channels.keys() {
                if let Some(value) = value(role, &channels, time, p) {
                    values.insert(role.clone(), value);
                }
            }
            for (key, value) in &instance.model_values {
                if key != "minimumOutdoorFraction" && !instance.bindings.contains_key(key) {
                    values.entry(key.clone()).or_insert(*value);
                }
            }
            if let (Some(required), Some(supply)) = (
                values.get("minimumOutdoorAirflow").copied(),
                values.get("supplyAirflow").copied(),
            ) {
                // A volumetric requirement has no defined fraction when actual
                // supply flow is zero. Keep that condition's evidence missing.
                if required >= 0. && supply > 0. {
                    let fraction = required / supply;
                    if fraction.is_finite() && (0.0..=1.0).contains(&fraction) {
                        values.insert("minimumOutdoorFraction".into(), fraction);
                    }
                }
            }
            if let (Some(mixed), Some(ret), Some(outdoor)) = (
                values.get("mixed"),
                values.get("return"),
                values.get("outdoor"),
            ) {
                if (outdoor - ret).abs() > f64::EPSILON {
                    let fraction = (mixed - ret) / (outdoor - ret);
                    if (0. ..=1.).contains(&fraction) {
                        values.entry("outdoorFraction".into()).or_insert(fraction);
                    }
                }
            }
            let current_mode = if values.get("fan") != Some(&1.)
                || !matches!(
                    instance.configuration.as_str(),
                    "commonOutdoorDamper" | "separateMinimumDamper"
                ) {
                None
            } else {
                mode(&values, &instance.configuration)
            };
            if current_mode.is_none() {
                known_mode_since = None;
                transitions.clear();
            } else if known_mode_since.is_none() {
                known_mode_since = Some(time);
            }
            if current_mode != last_mode {
                if last_mode.is_some() && current_mode.is_some() {
                    transitions.push_back(time);
                }
                last_mode = current_mode;
            }
            while transitions.front().is_some_and(|at| time - at > 3600) {
                transitions.pop_front();
            }
            if known_mode_since.is_some_and(|start| time - start >= 3600) && !gap {
                values.insert("operatingStateChanges".into(), transitions.len() as f64);
            }
            let group_roles: BTreeSet<_> = instance
                .bindings
                .keys()
                .chain(instance.model_values.keys())
                .filter(|role| role.starts_with("zoneGroupMode:"))
                .collect();
            let group_modes: Option<Vec<f64>> = if group_roles.is_empty() {
                None
            } else {
                group_roles
                    .iter()
                    .map(|role| {
                        values
                            .get(*role)
                            .copied()
                            .filter(|value| value.is_finite() && value.fract() == 0.)
                    })
                    .collect()
            };
            if group_modes.is_none() || values.get("fan") != Some(&1.) {
                mode_since = None;
                last_group_modes = None;
            } else if group_modes != last_group_modes || mode_since.is_none() {
                mode_since = Some(time);
                last_group_modes = group_modes;
            }
            let test_mode = p.test_mode_started_at.is_some_and(|start| {
                time >= start && time.saturating_sub(start) < p.test_mode_duration_seconds
            });
            let ready = values.get("fan") == Some(&1.)
                && mode_since
                    .is_some_and(|since| test_mode || time - since >= p.mode_delay_seconds);
            for row in &mut rows {
                let n = row.condition_number;
                let index = (n - 1) as usize;
                row.missing = expressions::required(n)
                    .iter()
                    .filter(|key| !values.contains_key(**key))
                    .map(|key| key.to_string())
                    .collect();
                row.violation_seconds = 0;
                row.state = State::Unknown;
                row.applicability = Applicability::Unknown;
                if (n == 14 && instance.model_values.get("coolingCoilPresent") == Some(&0.))
                    || (n == 15 && instance.model_values.get("heatingCoilPresent") == Some(&0.))
                {
                    begins[index] = None;
                    row.applicability = Applicability::NotApplicable;
                    row.explanation = "Associated coil is absent from this AHU".into();
                    continue;
                }
                if p.suppressed_conditions.contains(&n) {
                    begins[index] = None;
                    row.applicability = Applicability::NotApplicable;
                    row.explanation = "Suppressed by operator context".into();
                    continue;
                }
                if values.get("fan") == Some(&0.) {
                    begins[index] = None;
                    row.applicability = Applicability::NotApplicable;
                    row.explanation = "Supply fan is off".into();
                    continue;
                }
                if let Some(os) = current_mode {
                    if !expressions::modes(n).contains(&os) {
                        begins[index] = None;
                        row.applicability = Applicability::NotApplicable;
                        row.explanation = format!("Condition excluded in operating state {os}");
                        continue;
                    }
                } else if n > 4 {
                    begins[index] = None;
                    row.explanation =
                        "Operating-state proof missing or unsupported configuration".into();
                    continue;
                }
                // FC1–4 apply to every operating state. Missing valve/damper
                // channels cannot change FC1–3 applicability; FC4 independently
                // requires a complete, known state-change history.
                if last_group_modes.is_none() {
                    row.missing.push("zoneGroupMode".into());
                }
                if !row.missing.is_empty() {
                    begins[index] = None;
                    row.explanation = format!(
                        "Required point evidence missing: {}",
                        row.missing.join(", ")
                    );
                    continue;
                }
                if !ready {
                    begins[index] = None;
                    row.explanation = "Fan proof or post-state-change delay not satisfied".into();
                    continue;
                }
                row.applicability = Applicability::Applicable;
                match expressions::violation(n, &values, p) {
                    Some(true) => {
                        let begin = *begins[index].get_or_insert(time);
                        row.violation_seconds = time - begin;
                        row.state = if test_mode || row.violation_seconds >= p.alarm_delay_seconds {
                            State::Fault
                        } else {
                            State::Healthy
                        };
                        row.explanation = if row.state == State::Fault {
                            "Condition persisted through alarm delay".into()
                        } else {
                            "Condition present; alarm delay pending".into()
                        };
                    }
                    Some(false) => {
                        begins[index] = None;
                        row.state = State::Healthy;
                        row.explanation = "Condition not present".into();
                    }
                    None => {
                        begins[index] = None;
                        row.explanation = "Nonfinite or unavailable point evidence".into();
                    }
                }
            }
        }
        out.results.extend(rows);
    }
    out
}
#[cfg(test)]
mod tests;
