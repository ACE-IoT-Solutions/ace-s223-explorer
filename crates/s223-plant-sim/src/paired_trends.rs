//! Setpoint comparisons come from semantic relationships, independent of control implementation.
use crate::{Diagnostic, Graph, ProjectDocument, Sample};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

/// One actual timestamp with explicit gaps rather than invented zero values.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PairedTrendSample {
    /// Time since simulation start, seconds.
    pub time_seconds: f64,
    /// Actual measurement in the common trend unit; null denotes unavailable evidence.
    pub measured: Option<f64>,
    /// Actual linked setpoint in the common trend unit; null denotes unavailable evidence.
    pub setpoint: Option<f64>,
}
/// A measurement and its explicit S223 hasSetpoint relation in a common native-converted unit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PairedTrend {
    /// Exact measured Property identity, restored to the source IRI at graph API boundaries.
    pub measured_property: String,
    /// Exact Property selected by hasSetpoint, never inferred from CDL ports or labels.
    pub setpoint_property: String,
    /// Authored human-readable measured Property label.
    pub measured_label: String,
    /// Authored human-readable setpoint Property label.
    pub setpoint_label: String,
    /// Common unit IRI (the measured Property's declared unit).
    pub unit: String,
    /// Pinned QUDT unit label, when available.
    pub unit_label: Option<String>,
    /// All simulation timestamps, preserving missing evidence as null.
    pub samples: Vec<PairedTrendSample>,
}
fn diagnostic(message: &str, targets: Vec<String>) -> Diagnostic {
    Diagnostic {
        layer: Some("simulation".into()),
        code: "PairedTrendUnavailable".into(),
        severity: pid_model::Severity::Warning,
        message: message.into(),
        targets,
    }
}
pub(crate) fn derive(
    project: &ProjectDocument,
    graph: &Graph,
    samples: &[Sample],
) -> (Vec<PairedTrend>, Vec<Diagnostic>) {
    let mut output = Vec::new();
    let mut diagnostics = Vec::new();
    let Ok(s223_rdf::QueryResults::Solutions(rows)) = graph.query(
        "SELECT DISTINCT ?measured ?setpoint WHERE { ?measured <http://data.ashrae.org/standard223#hasSetpoint> ?setpoint }") else {
        return (output, vec![diagnostic("Setpoint relationships could not be queried", vec![])]);
    };
    let mut relations = BTreeMap::<String, BTreeSet<String>>::new();
    for row in rows.flatten() {
        if let (
            Some(s223_rdf::RdfTerm::NamedNode(measured)),
            Some(s223_rdf::RdfTerm::NamedNode(setpoint)),
        ) = (row.get(0), row.get(1))
        {
            relations
                .entry(measured.as_str().into())
                .or_default()
                .insert(setpoint.as_str().into());
        }
    }
    let properties: BTreeMap<_, _> = project
        .properties
        .iter()
        .map(|p| (pid_model::resource_iri(project, &p.id), p))
        .collect();
    for (measured_iri, setpoints) in relations {
        if setpoints.len() != 1 {
            diagnostics.push(diagnostic(
                "Measurement has multiple setpoint relationships; choose one unambiguous setpoint",
                vec![measured_iri],
            ));
            continue;
        }
        let setpoint_iri = setpoints.into_iter().next().unwrap();
        let (Some(measured), Some(setpoint)) =
            (properties.get(&measured_iri), properties.get(&setpoint_iri))
        else {
            diagnostics.push(diagnostic(
                "Setpoint relationship references an unavailable quantitative Property",
                vec![measured_iri, setpoint_iri],
            ));
            continue;
        };
        let compatible_kind =
            s223_model::qudt::quantity_kinds_compatible(
                &measured.quantity_kind,
                &setpoint.quantity_kind,
            ) && s223_model::qudt::is_temperature_difference(&measured.quantity_kind)
                == s223_model::qudt::is_temperature_difference(&setpoint.quantity_kind);
        if !compatible_kind
            || s223_model::qudt::convert_quantity(
                0.,
                &measured.quantity_kind,
                &setpoint.unit,
                &measured.unit,
            )
            .is_err()
        {
            diagnostics.push(diagnostic(
                "Measurement and setpoint units are incompatible or unavailable",
                vec![measured.id.clone(), setpoint.id.clone()],
            ));
            continue;
        }
        let constant = setpoint
            .value
            .as_ref()
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|v| v.is_finite());
        let paired: Vec<PairedTrendSample> = samples
            .iter()
            .map(|sample| PairedTrendSample {
                time_seconds: sample.time_seconds,
                measured: sample
                    .property_values
                    .get(&measured.id)
                    .copied()
                    .filter(|v| v.is_finite()),
                setpoint: sample
                    .property_values
                    .get(&setpoint.id)
                    .copied()
                    .or(constant)
                    .filter(|v| v.is_finite())
                    .and_then(|v| {
                        s223_model::qudt::convert_quantity(
                            v,
                            &measured.quantity_kind,
                            &setpoint.unit,
                            &measured.unit,
                        )
                        .ok()
                    })
                    .filter(|v| v.is_finite()),
            })
            .collect();
        if paired
            .iter()
            .any(|s| s.measured.is_none() || s.setpoint.is_none())
        {
            diagnostics.push(diagnostic("Paired trend samples contain missing measured or setpoint evidence; gaps remain null", vec![measured.id.clone(), setpoint.id.clone()]));
        }
        output.push(PairedTrend {
            measured_property: measured.id.clone(),
            setpoint_property: setpoint.id.clone(),
            measured_label: measured.name.clone(),
            setpoint_label: setpoint.name.clone(),
            unit: measured.unit.clone(),
            unit_label: s223_model::qudt::unit_label(&measured.unit).map(str::to_owned),
            samples: paired,
        });
    }
    (output, diagnostics)
}
