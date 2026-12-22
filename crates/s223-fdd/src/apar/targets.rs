//! Source-linked per-sample minimums, separate from fixed commissioning context.
use super::{
    diag, AparInstance, AparParameter, AparParameters, BTreeMap, BTreeSet, Diagnostic, PointSeries,
    ONE,
};
const FLOW: &str = "http://qudt.org/vocab/unit/M3-PER-SEC";
const ROLES: [(AparParameter, &str); 3] = [
    (
        AparParameter::MinimumDamperPosition,
        "ahu-controller.minimumOutdoorDamperPosition",
    ),
    (
        AparParameter::MinimumOutdoorAirflow,
        "ahu-controller.minimumOutdoorAirflow",
    ),
    (AparParameter::SupplyAirflow, "ahu-controller.supplyAirflow"),
];
pub(super) fn bind(
    graph: &s223_rdf::Graph,
    instance: &mut AparInstance,
) -> Result<(), Vec<Diagnostic>> {
    for (parameter, role) in ROLES {
        let matches = super::binding::candidates(
            graph,
            &format!(
                "?p <{}runtimeParameterFor> {role:?}; <{}runtimeParameterOwner> <{}> .",
                pid_model::APP_NS,
                pid_model::APP_NS,
                instance.handler_id
            ),
        )?;
        if !matches.is_empty() {
            instance.uses_runtime_parameters = true;
        }
        if matches.len() == 1 {
            let property = matches.into_iter().next().unwrap();
            instance
                .parameter_bindings
                .insert(parameter, property.clone());
            let producer = matches!(
                graph.query(&format!(
                    "ASK {{ ?function a <{}Function>; <{}hasOutput> <{property}> }}",
                    s223_rdf::S223_NS,
                    s223_rdf::S223_NS
                )),
                Ok(s223_rdf::QueryResults::Boolean(true))
            );
            let observed_supply = parameter == AparParameter::SupplyAirflow
                && matches!(
                    graph.query(&format!(
                        "ASK {{ ?sensor a <{}Sensor>; <{}observes> <{property}> }}",
                        s223_rdf::S223_NS,
                        s223_rdf::S223_NS
                    )),
                    Ok(s223_rdf::QueryResults::Boolean(true))
                );
            if !producer && !observed_supply {
                instance.diagnostics.push(diag(
                    "AparMissingRuntimeTargetProducer",
                    format!("{parameter:?} requires its actual Function output or, for supply airflow, its observing Sensor"),
                    vec![instance.handler_id.clone(), property],
                ));
            }
        } else if matches.len() > 1 {
            instance.diagnostics.push(diag(
                "AparAmbiguousRuntimeTarget",
                format!("{parameter:?} has multiple source-linked Properties"),
                vec![instance.handler_id.clone()],
            ));
        }
    }
    if instance.uses_runtime_parameters {
        for (parameter, _) in ROLES {
            if !instance.parameter_bindings.contains_key(&parameter) {
                instance.diagnostics.push(diag("AparMissingRuntimeTarget",format!("Source-produced APAR context needs {parameter:?}; fixed overrides cannot replace a missing source target"),vec![instance.handler_id.clone()]));
            }
        }
    }
    Ok(())
}
pub(super) struct Targets {
    channels: BTreeMap<AparParameter, BTreeMap<i64, f64>>,
    dynamic: bool,
}
impl Targets {
    pub fn prepare(
        instance: &AparInstance,
        series: &[PointSeries],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Self {
        let mut result = Self {
            channels: BTreeMap::new(),
            dynamic: instance.uses_runtime_parameters || !instance.parameter_bindings.is_empty(),
        };
        for (parameter, property) in &instance.parameter_bindings {
            let inputs = series
                .iter()
                .filter(|input| input.property_id == *property)
                .collect::<Vec<_>>();
            let unit = if *parameter == AparParameter::MinimumDamperPosition {
                ONE
            } else {
                FLOW
            };
            let conversion = inputs
                .first()
                .and_then(|input| s223_model::qudt::conversion(&input.unit_iri, unit).ok());
            if inputs.len() != 1 || conversion.is_none() {
                diagnostics.push(diag("AparMissingOrIncompatibleRuntimeTargetSeries",format!("{parameter:?} requires one aligned source series in units compatible with {unit}; no fixed commissioning fallback was used"),vec![property.clone()]));
                continue;
            }
            let conversion = conversion.unwrap();
            let mut values = BTreeMap::new();
            let mut duplicate = BTreeSet::new();
            let mut seen = BTreeSet::new();
            for sample in &inputs[0].samples {
                if !seen.insert(sample.timestamp) {
                    duplicate.insert(sample.timestamp);
                }
                if let Ok(value) = conversion.apply(sample.value) {
                    if value >= 0.
                        && (*parameter != AparParameter::MinimumDamperPosition || value < 1.)
                    {
                        values.insert(sample.timestamp, value);
                    }
                }
            }
            for timestamp in duplicate {
                values.remove(&timestamp);
            }
            result.channels.insert(*parameter, values);
        }
        result
    }
    pub fn is_dynamic(&self) -> bool {
        self.dynamic
    }
    pub fn clear_fallbacks(&self, parameters: &mut AparParameters) {
        if self.dynamic {
            parameters.minimum_damper_position = None;
            parameters.minimum_outdoor_fraction = None;
        }
    }
    pub fn at(&self, time: i64, base: &AparParameters) -> AparParameters {
        let mut result = base.clone();
        if self.dynamic {
            let get = |parameter| {
                self.channels
                    .get(&parameter)
                    .and_then(|samples| samples.get(&time))
                    .copied()
            };
            result.minimum_damper_position = get(AparParameter::MinimumDamperPosition);
            result.minimum_outdoor_fraction = get(AparParameter::MinimumOutdoorAirflow)
                .zip(get(AparParameter::SupplyAirflow))
                .and_then(|(minimum, supply)| (supply > 0.).then_some(minimum / supply))
                .filter(|fraction| (0.0..=1.0).contains(fraction));
        }
        result
    }
    pub fn minimum_damper_reason(&self) -> &'static str {
        if self.dynamic {
            "Aligned source minimum-damper target is unavailable; operating mode and steady-mode timing cannot be established"
        } else {
            "Commissioned minimum damper position required"
        }
    }
    pub fn minimum_fraction_reason(&self) -> &'static str {
        if self.dynamic {
            "Aligned source minimum-outdoor-flow and positive actual supply-flow targets are required; no fixed fraction fallback was used"
        } else {
            "Commissioned minimum outdoor-air fraction is required"
        }
    }
}
