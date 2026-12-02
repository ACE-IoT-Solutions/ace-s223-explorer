//! Educational fault rules bound to compiled semantic property identifiers.
#![deny(missing_docs)]
use pid_model::{Diagnostic, Severity};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
/// Timestamped sample in a declared unit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Sample {
    #[doc = "Unix time in seconds."]
    #[ts(type = "number")]
    pub timestamp: i64,
    #[doc = "Numeric value."]
    pub value: f64,
}
/// Time series for one semantic property.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PointSeries {
    #[doc = "Semantic property resource id."]
    pub property_id: String,
    #[doc = "QUDT unit IRI."]
    pub unit_iri: String,
    #[doc = "Chronologically ordered observations."]
    pub samples: Vec<Sample>,
}
/// Comparison used by a threshold rule.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Comparison {
    #[doc = "Greater-than threshold."]
    Above,
    #[doc = "Less-than threshold."]
    Below,
}
/// Topology-bound threshold rule evaluated over a trailing time window.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    #[doc = "Stable rule identifier."]
    pub id: String,
    #[doc = "Required property id."]
    pub property_id: String,
    #[doc = "Required physical unit IRI."]
    pub unit_iri: String,
    #[doc = "Evaluate only samples within this many seconds of latest sample."]
    #[ts(type = "number")]
    pub window_seconds: i64,
    #[doc = "At least this many usable samples are required."]
    pub minimum_samples: usize,
    #[doc = "Comparator."]
    pub comparison: Comparison,
    #[doc = "Fault threshold."]
    pub threshold: f64,
    #[doc = "Rule title."]
    pub title: String,
}
/// Evaluation state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum State {
    #[doc = "No fault condition met."]
    Healthy,
    #[doc = "Fault condition met."]
    Fault,
    #[doc = "Insufficient or absent series."]
    Unknown,
}
/// Explained result for a rule.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RuleResult {
    #[doc = "Rule identifier."]
    pub rule_id: String,
    #[doc = "Human-facing label."]
    pub title: String,
    #[doc = "State."]
    pub state: State,
    #[doc = "Number of usable window samples."]
    pub sample_count: usize,
    #[doc = "Explanation."]
    pub explanation: String,
}
/// Rule outcomes and prerequisite/data diagnostics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Evaluation {
    #[doc = "One outcome per supplied rule."]
    pub results: Vec<RuleResult>,
    #[doc = "Missing series, unit mismatch, or invalid windows."]
    pub diagnostics: Vec<Diagnostic>,
}
/// Evaluate rules over matched series; timestamps outside the trailing window are ignored.
pub fn evaluate(rules: &[Rule], series: &[PointSeries]) -> Evaluation {
    let mut results = Vec::new();
    let mut diagnostics = Vec::new();
    for rule in rules {
        let Some(input) = series.iter().find(|s| s.property_id == rule.property_id) else {
            diagnostics.push(diag(
                "MissingPointSeries",
                format!("{} requires property {}", rule.title, rule.property_id),
                vec![local_id(&rule.property_id)],
            ));
            results.push(result(rule, State::Unknown, 0, "No matching time series"));
            continue;
        };
        if input.unit_iri != rule.unit_iri {
            diagnostics.push(diag(
                "UnitMismatch",
                format!(
                    "Rule requires {}, series declares {}",
                    rule.unit_iri, input.unit_iri
                ),
                vec![local_id(&rule.property_id)],
            ));
            results.push(result(
                rule,
                State::Unknown,
                0,
                "Unit mismatch prevents comparison",
            ));
            continue;
        }
        if rule.window_seconds <= 0 || rule.minimum_samples == 0 || !rule.threshold.is_finite() {
            diagnostics.push(diag(
                "InvalidRuleWindow",
                "Window and sample count must be positive and threshold finite".into(),
                vec![rule.id.clone()],
            ));
            results.push(result(
                rule,
                State::Unknown,
                0,
                "Invalid rule configuration",
            ));
            continue;
        }
        let latest = input.samples.iter().map(|s| s.timestamp).max();
        let samples: Vec<f64> = latest
            .map(|end| {
                input
                    .samples
                    .iter()
                    .filter(|s| {
                        s.timestamp >= end.saturating_sub(rule.window_seconds)
                            && s.timestamp <= end
                            && s.value.is_finite()
                    })
                    .map(|s| s.value)
                    .collect()
            })
            .unwrap_or_default();
        if samples.len() < rule.minimum_samples {
            diagnostics.push(diag(
                "InsufficientSamples",
                format!(
                    "Need {} finite samples in {}s window; found {}",
                    rule.minimum_samples,
                    rule.window_seconds,
                    samples.len()
                ),
                vec![local_id(&rule.property_id)],
            ));
            results.push(result(
                rule,
                State::Unknown,
                samples.len(),
                "Insufficient finite samples in evaluation window",
            ));
            continue;
        }
        let avg = samples
            .iter()
            .map(|v| v / samples.len() as f64)
            .sum::<f64>();
        if !avg.is_finite() {
            diagnostics.push(diag(
                "InvalidSeriesMean",
                "Series mean exceeds numeric range".into(),
                vec![local_id(&rule.property_id)],
            ));
            results.push(result(
                rule,
                State::Unknown,
                samples.len(),
                "Numeric range prevents comparison",
            ));
            continue;
        }
        let fault = match rule.comparison {
            Comparison::Above => avg > rule.threshold,
            Comparison::Below => avg < rule.threshold,
        };
        let state = if fault { State::Fault } else { State::Healthy };
        results.push(result(
            rule,
            state,
            samples.len(),
            format!(
                "Window mean {avg} {} threshold {}",
                if fault { "crossed" } else { "did not cross" },
                rule.threshold
            ),
        ));
    }
    Evaluation {
        results,
        diagnostics,
    }
}
fn result(
    r: &Rule,
    state: State,
    sample_count: usize,
    explanation: impl Into<String>,
) -> RuleResult {
    RuleResult {
        rule_id: r.id.clone(),
        title: r.title.clone(),
        state,
        sample_count,
        explanation: explanation.into(),
    }
}
fn local_id(resource: &str) -> String {
    resource.rsplit(':').next().unwrap_or(resource).to_string()
}
fn diag(code: &str, message: String, targets: Vec<String>) -> Diagnostic {
    Diagnostic {
        code: code.into(),
        severity: Severity::Warning,
        message,
        targets,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn rule() -> Rule {
        Rule {
            id: "high-temp".into(),
            property_id: "urn:p".into(),
            unit_iri: "K".into(),
            window_seconds: 60,
            minimum_samples: 2,
            comparison: Comparison::Above,
            threshold: 300.0,
            title: "High temperature".into(),
        }
    }
    fn input(values: &[f64]) -> PointSeries {
        PointSeries {
            property_id: "urn:p".into(),
            unit_iri: "K".into(),
            samples: values
                .iter()
                .enumerate()
                .map(|(i, v)| Sample {
                    timestamp: i as i64 * 10,
                    value: *v,
                })
                .collect(),
        }
    }
    #[test]
    fn distinguishes_healthy_fault_and_missing() {
        assert_eq!(
            evaluate(&[rule()], &[input(&[290., 291.])]).results[0].state,
            State::Healthy
        );
        assert_eq!(
            evaluate(&[rule()], &[input(&[310., 311.])]).results[0].state,
            State::Fault
        );
        let missing = evaluate(&[rule()], &[]);
        assert_eq!(missing.results[0].state, State::Unknown);
        assert_eq!(missing.diagnostics[0].code, "MissingPointSeries");
    }
    #[test]
    fn windows_and_units_are_checked() {
        let mut s = input(&[301.]);
        let e = evaluate(&[rule()], &[s.clone()]);
        assert_eq!(e.results[0].state, State::Unknown);
        s.unit_iri = "F".into();
        assert_eq!(
            evaluate(&[rule()], &[s]).diagnostics[0].code,
            "UnitMismatch"
        );
    }
}

/// Topology-derived educational rules and prerequisite diagnostics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RuleSet {
    /// Rules selected by graph topology and property metadata.
    pub rules: Vec<Rule>,
    /// Prerequisites not satisfied by the supplied model.
    pub diagnostics: Vec<Diagnostic>,
}
/// Select the chilled-coil low supply-air temperature example when its graph prerequisites exist.
/// The 8 °C threshold is an instructional example, not a commissioned alarm setpoint.
pub fn generate(
    graph: &s223_rdf::Graph,
    project: &pid_model::ProjectDocument,
) -> Result<RuleSet, Vec<Diagnostic>> {
    let ns = s223_rdf::S223_NS;
    let ask = |pattern: &str| -> Result<bool, Vec<Diagnostic>> {
        match graph
            .query(&format!("ASK {{ {pattern} }}"))
            .map_err(|e| vec![diag("FddQueryFailed", e.to_string(), vec![])])?
        {
            s223_rdf::QueryResults::Boolean(value) => Ok(value),
            _ => Err(vec![diag(
                "FddQueryFailed",
                "Expected ASK result".into(),
                vec![],
            )]),
        }
    };
    let has_coil = ask(&format!("?coil a <{ns}Coil> ."))?;
    let system = format!("?ahu a <{ns}System>; <{ns}hasBoundaryConnectionPoint> ?supply . ?supply <{app}airBoundaryRole> 'supply-air' . FILTER NOT EXISTS {{ ?ahu <{app}sourceProject> ?source }}", app=pid_model::APP_NS);
    let handler = format!("{{ ?ahu a <{ns}AirHandlingUnit> }} UNION {{ {system} }}");
    let has_ahu = ask(&handler)?;
    let link = format!("(<{ns}hasConnectionPoint>/((^<{ns}mapsTo>|<{ns}mapsTo>)*)/^<{ns}connectsAt>/<{ns}connectsAt>/((^<{ns}mapsTo>|<{ns}mapsTo>)*)/^<{ns}hasConnectionPoint>)");
    let members = format!("{{ ?ahu a <{ns}AirHandlingUnit>; <{ns}contains>+ ?coil, ?component }} UNION {{ {system} ?ahu <{ns}hasMember>+ ?coil, ?component }}");
    let connected_query =
        format!("ASK {{ {{ {members} }} ?coil a <{ns}Coil> . ?coil {link}+ ?component . }}");
    let connected = matches!(
        graph.query(&connected_query),
        Ok(s223_rdf::QueryResults::Boolean(true))
    );
    let mut diagnostics = Vec::new();
    if !has_ahu {
        diagnostics.push(diag(
            "FddMissingAirHandlingUnit",
            "Template requires an air handling unit or a System with a declared supply-air boundary".into(),
            vec![],
        ));
    }
    if !has_coil {
        diagnostics.push(diag(
            "FddMissingCoil",
            "Low supply-air temperature template requires a coil".into(),
            vec![],
        ));
    }
    if has_ahu && has_coil && !connected {
        diagnostics.push(diag(
            "FddDisconnectedCoil",
            "Coil has no graph connection to another air-handler member through mapped ports"
                .into(),
            project
                .equipment
                .iter()
                .filter(|node| {
                    node.template == "air-handling-unit" || node.template == "water-coil"
                })
                .map(|node| node.id.clone())
                .collect(),
        ));
    }
    let mut rules = Vec::new();
    if has_ahu && has_coil && connected {
        for sensor in &project.sensors {
            let Some(property) = project.properties.iter().find(|p| p.id == sensor.observes) else {
                continue;
            };
            if property.quantity_kind != "http://qudt.org/vocab/quantitykind/Temperature"
                || property.unit != "http://qudt.org/vocab/unit/DEG_C"
            {
                continue;
            }
            let sid = format!("urn:pid:{}:entity:{}", project.project.id, sensor.equipment);
            let pid = format!("urn:pid:{}:entity:{}", project.project.id, property.id);
            let observation = format!("<{sid}> a <{ns}TemperatureSensor>; <{ns}observes> <{pid}>; <{ns}hasObservationLocation> ?location . <{pid}> <http://qudt.org/schema/qudt/hasUnit> <http://qudt.org/vocab/unit/DEG_C>; <http://qudt.org/schema/qudt/hasQuantityKind> <http://qudt.org/vocab/quantitykind/Temperature> . ?coil a <{ns}Coil> .");
            let graph_property = ask(&format!("{observation} {{ ?location a <{ns}AirHandlingUnit>; <{ns}hasProperty> <{pid}>; <{ns}contains>+ ?coil }} UNION {{ {observation} {system} ?ahu <{ns}hasMember>+ ?coil, ?location . ?location <{ns}hasProperty> <{pid}> . ?function <{app}hostedBy> ?ahu; <{app}implementationClass> <urn:ace:s223-cdl:SupplyAirTemperatureControl>; <{app}hasBinding> ?binding . ?binding <{app}portName> 'u_m'; <{app}boundProperty> <{pid}> . ?coil {link}+ ?location }}", app=pid_model::APP_NS))?;
            if graph_property {
                rules.push(Rule {
                    id: "coil-low-supply-air-temperature".into(),
                    property_id: pid,
                    unit_iri: property.unit.clone(),
                    window_seconds: 300,
                    minimum_samples: 3,
                    comparison: Comparison::Below,
                    threshold: 8.0,
                    title: "Low supply-air temperature (example)".into(),
                });
                break;
            }
        }
    }
    if has_ahu && has_coil && connected && rules.is_empty() {
        diagnostics.push(diag(
            "FddMissingTemperatureObservation",
            "Template requires a physical sensor observing an air-handler supply property at its physical measurement location in degrees Celsius".into(),
            project.sensors.iter().flat_map(|sensor|[sensor.equipment.clone(),sensor.observes.clone()]).collect(),
        ));
    }
    Ok(RuleSet { rules, diagnostics })
}

#[cfg(test)]
mod edge_tests;
#[cfg(test)]
mod topology_tests;
