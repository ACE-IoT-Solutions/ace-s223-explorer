//! Educational fault rules bound to compiled semantic property identifiers.
#![deny(missing_docs)]
use pid_model::{Diagnostic, Severity};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
mod apar;
/// Guideline36 AHU analytics, with a source and numbering distinct from APAR.
pub mod guideline36;
pub use apar::{
    apar_catalog, evaluate_apar, generate_apar, AparDefinition, AparEvaluation, AparInstance,
    AparParameter, AparParameters, AparResult, Applicability, Signal,
};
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
#[must_use]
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
        let converted;
        let input = if input.unit_iri == rule.unit_iri {
            input
        } else {
            let conversion = s223_model::qudt::conversion(&input.unit_iri, &rule.unit_iri);
            match conversion {
                Ok(conversion) => {
                    let samples = input
                        .samples
                        .iter()
                        .map(|sample| {
                            conversion.apply(sample.value).map(|value| Sample {
                                timestamp: sample.timestamp,
                                value,
                            })
                        })
                        .collect::<Result<Vec<_>, _>>();
                    match samples {
                        Ok(samples) => {
                            converted = PointSeries {
                                property_id: input.property_id.clone(),
                                unit_iri: rule.unit_iri.clone(),
                                samples,
                            };
                            &converted
                        }
                        Err(message) => {
                            diagnostics.push(diag(
                                "UnitMismatch",
                                message,
                                vec![local_id(&rule.property_id)],
                            ));
                            results.push(result(
                                rule,
                                State::Unknown,
                                0,
                                "Unit conversion is not applicable",
                            ));
                            continue;
                        }
                    }
                }
                Err(message) => {
                    diagnostics.push(diag(
                        "UnitMismatch",
                        message,
                        vec![local_id(&rule.property_id)],
                    ));
                    results.push(result(
                        rule,
                        State::Unknown,
                        0,
                        "Incompatible or unknown units prevent comparison",
                    ));
                    continue;
                }
            }
        };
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
        layer: Some("analytics".into()),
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
    /// Graph-matched APAR instances, including explicit unavailable channels.
    #[serde(default)]
    pub apar_instances: Vec<AparInstance>,
    /// Independently numbered Guideline36 AHU conditions bound to the same model.
    #[serde(default)]
    pub guideline36_instances: Vec<guideline36::Instance>,
}
/// Bind supported fault rules from inferred S223 without an editor document.
pub fn generate_graph(graph: &s223_rdf::Graph) -> Result<RuleSet, Vec<Diagnostic>> {
    generate_profile(graph, false)
}
/// Explicit instructional opt-in; never included automatically in production APAR artifacts.
/// The eight-degree threshold is a teaching example, not a commissioned alarm.
pub fn generate_instructional_graph(graph: &s223_rdf::Graph) -> Result<RuleSet, Vec<Diagnostic>> {
    generate_profile(graph, true)
}
fn generate_profile(
    graph: &s223_rdf::Graph,
    instructional: bool,
) -> Result<RuleSet, Vec<Diagnostic>> {
    let projection = pid_model::project_graph(graph, None)?;
    let mut output = if instructional {
        bind_supply_point(&projection.graph)?
    } else {
        RuleSet {
            rules: vec![],
            diagnostics: vec![],
            apar_instances: generate_apar(&projection.graph)?,
            guideline36_instances: guideline36::projected(&projection)?,
        }
    };
    output.diagnostics.extend(projection.diagnostics.clone());
    let mut value = serde_json::to_value(output)
        .map_err(|e| vec![diag("FddSerialization", e.to_string(), vec![])])?;
    projection.restore_json(&mut value);
    serde_json::from_value(value).map_err(|e| vec![diag("FddSerialization", e.to_string(), vec![])])
}
/// Compatibility project entry point for graph-derived APAR; no fixed alarm is invented.
pub fn generate(
    graph: &s223_rdf::Graph,
    _project: &pid_model::ProjectDocument,
) -> Result<RuleSet, Vec<Diagnostic>> {
    generate_graph(graph)
}
fn bind_supply_point(graph: &s223_rdf::Graph) -> Result<RuleSet, Vec<Diagnostic>> {
    let query = format!(
        r"PREFIX s223:<{ns}> PREFIX qudt:<http://qudt.org/schema/qudt/>
SELECT DISTINCT ?property ?unit WHERE {{
 ?sensor s223:observes ?property; s223:hasObservationLocation ?location .
 ?property qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>;
           qudt:hasUnit ?unit .
 ?coil a s223:CoolingCoil; s223:hasConnectionPoint ?coilOut .
 ?coilOut a s223:OutletConnectionPoint; s223:hasMedium s223:Fluid-Air .
 ?connection s223:connectsAt ?coilOut, ?fanIn .
 ?fan a s223:Fan; s223:hasConnectionPoint ?fanIn, ?fanOut .
 ?fanIn a s223:InletConnectionPoint; s223:hasMedium s223:Fluid-Air .
 ?fanOut a s223:OutletConnectionPoint; s223:hasMedium s223:Fluid-Air; s223:mapsTo* ?location .
 ?location (s223:mapsTo|^s223:mapsTo)* ?classified . ?classified s223:hasRole s223:Role-Supply .
 {{ ?handler a s223:AirHandlingUnit; s223:contains+ ?coil, ?fan }} UNION
 {{ ?handler a s223:System; s223:hasMember+ ?coil, ?fan . FILTER NOT EXISTS {{ ?handler <{app}projectRoot> true }} }}
}} ORDER BY ?property",
        ns = s223_rdf::S223_NS,
        app = pid_model::APP_NS
    );
    let result = graph
        .query(&query)
        .map_err(|e| vec![diag("FddQueryFailed", e.to_string(), vec![])])?;
    let s223_rdf::QueryResults::Solutions(rows) = result else {
        return Err(vec![diag(
            "FddQueryFailed",
            "Expected graph pattern rows".into(),
            vec![],
        )]);
    };
    let mut rules = vec![];
    for row in rows {
        let row = row.map_err(|e| vec![diag("FddQueryFailed", e.to_string(), vec![])])?;
        let Some(s223_rdf::RdfTerm::NamedNode(property)) = row.get(0) else {
            continue;
        };
        let Some(s223_rdf::RdfTerm::NamedNode(unit)) = row.get(1) else {
            continue;
        };
        if s223_model::qudt::conversion(unit.as_str(), "http://qudt.org/vocab/unit/DEG_C").is_err()
        {
            continue;
        }
        let property_id = property.as_str().to_owned();
        let id = if property_id.ends_with(":entity:supply-temp") {
            "coil-low-supply-air-temperature".into()
        } else {
            format!("coil-low-supply-air-temperature:{property_id}")
        };
        rules.push(Rule {
            id,
            property_id,
            unit_iri: "http://qudt.org/vocab/unit/DEG_C".into(),
            window_seconds: 300,
            minimum_samples: 3,
            comparison: Comparison::Below,
            threshold: 8.0,
            title: "Low supply-air temperature (instructional example)".into(),
        });
    }
    let mut diagnostics = vec![];
    if rules.is_empty() {
        diagnostics.push(diag("FddMissingSupplyObservation","Instructional rule requires a classified supply outlet measurement downstream of a connected cooling coil and fan; an AHU container location alone does not qualify".into(),vec![]));
        let ask = |pattern: &str| {
            matches!(
                graph.query(&format!(
                    "PREFIX s223:<{}> ASK {{ {pattern} }}",
                    s223_rdf::S223_NS
                )),
                Ok(s223_rdf::QueryResults::Boolean(true))
            )
        };
        if !ask("?coil a s223:Coil") {diagnostics.push(diag("FddMissingCoil","Rule requires a modeled coil".into(),vec![]));}
        else if !ask("?coil a s223:Coil; s223:hasConnectionPoint ?out . ?out a s223:OutletConnectionPoint . ?connection s223:connectsAt ?out, ?input . ?fan a s223:Fan; s223:hasConnectionPoint ?input . ?input a s223:InletConnectionPoint") {diagnostics.push(diag("FddDisconnectedCoil","No directed coil-to-fan path matches the rule prerequisite".into(),vec![]));}
        else {diagnostics.push(diag("FddMissingTemperatureObservation","No classified supply measurement point with compatible temperature units matches the connected coil/fan".into(),vec![]));}
    }
    Ok(RuleSet {
        rules,
        diagnostics,
        apar_instances: generate_apar(graph)?,
        guideline36_instances: guideline36::generate(graph)?,
    })
}

#[cfg(test)]
mod edge_tests;
#[cfg(test)]
mod topology_tests;
