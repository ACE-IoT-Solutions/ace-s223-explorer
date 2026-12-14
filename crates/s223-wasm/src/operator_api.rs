//! Browser entry point for graph-derived operator readings and alarm annotations.
use serde::Deserialize;
use ts_rs::TS;
use wasm_bindgen::prelude::*;

/// Operator view selection and exact APAR result context.
#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WasmOperatorOptions {
    /// Zero-based sample index, or latest when absent.
    pub sample_index: Option<usize>,
    /// Current time on the same clock as the supplied samples.
    #[ts(type = "number | null")]
    pub current_time_seconds: Option<i64>,
    /// Maximum accepted age on that sample clock.
    #[ts(type = "number | null")]
    pub stale_after_seconds: Option<i64>,
    #[serde(default)]
    /// Exact graph-derived APAR applicability records.
    pub apar_instances: Vec<s223_fdd::AparInstance>,
    /// Native APAR evaluator result for these instances.
    pub apar_evaluation: Option<s223_fdd::AparEvaluation>,
    /// Known physical injections, separate from an analytics finding.
    #[serde(default)]
    #[ts(optional)]
    pub injected_faults: Option<Vec<crate::InjectedFault>>,
}

/// Render a native Scene with exact Property-bound telemetry and APAR handler context.
#[wasm_bindgen]
pub fn render_operator(scene_json: &str, series_json: &str, options_json: &str) -> String {
    let scene = serde_json::from_str::<s223_graphics::Scene>(scene_json);
    let series = serde_json::from_str::<Vec<s223_fdd::PointSeries>>(series_json);
    let options = serde_json::from_str::<WasmOperatorOptions>(options_json);
    let (Ok(scene), Ok(series), Ok(options)) = (scene, series, options) else {
        return serde_json::json!({
            "svg":"", "width":0,"height":0,"spatialSvg":"","spatialWidth":0,"spatialHeight":0, "readings":[], "diagnostics":[{
                "code":"InvalidOperatorInput", "severity":"error",
                "message":"Scene, series, or operator options JSON is invalid", "targets":[]
            }]
        })
        .to_string();
    };
    let render_series = series
        .iter()
        .map(|series| s223_graphics::OperatorSeries {
            property_id: series.property_id.clone(),
            unit_iri: series.unit_iri.clone(),
            samples: series
                .samples
                .iter()
                .map(|sample| s223_graphics::OperatorSample {
                    timestamp: sample.timestamp,
                    value: sample.value,
                })
                .collect(),
        })
        .collect::<Vec<_>>();
    let mut alarms = Vec::new();
    if let Some(evaluation) = &options.apar_evaluation {
        for result in &evaluation.results {
            if result.state != s223_fdd::State::Fault
                || result.applicability != s223_fdd::Applicability::Applicable
            {
                continue;
            }
            let Some(instance) = options
                .apar_instances
                .iter()
                .find(|instance| instance.id == result.instance_id)
            else {
                continue;
            };
            alarms.push(s223_graphics::AlarmAnnotation {
                handler_id: instance.handler_id.clone(),
                rule_number: Some(result.rule_number),
                fault_state: "fault".into(),
            });
        }
    }
    let render_options = s223_graphics::OperatorOptions {
        sample_index: options.sample_index,
        current_time_seconds: options.current_time_seconds,
        stale_after_seconds: options.stale_after_seconds,
        alarms,
    };
    let fault_ids = options
        .injected_faults
        .iter()
        .flatten()
        .map(|f| f.iri.clone())
        .collect::<Vec<_>>();
    let mut output = s223_graphics::render_operator_with_faults(
        &scene,
        &render_series,
        &render_options,
        &fault_ids,
    );
    if let Some(evaluation) = options.apar_evaluation {
        output.diagnostics.extend(evaluation.diagnostics);
    }
    serde_json::to_string(&output).expect("operator output serializes")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn operator_wire_api_rejects_bad_json_and_unknown_options() {
        for input in ["not JSON", "{}"] {
            let output: serde_json::Value =
                serde_json::from_str(&render_operator(input, "[]", "{}")).unwrap();
            assert_eq!(output["diagnostics"][0]["code"], "InvalidOperatorInput");
        }
        let scene = json!({"width":100,"height":100,"groups":[],"symbols":[],"lines":[],"bindings":[],"diagnostics":[]});
        let output: serde_json::Value = serde_json::from_str(&render_operator(
            &scene.to_string(),
            "[]",
            r#"{"quantityKinds":{}}"#,
        ))
        .unwrap();
        assert_eq!(output["diagnostics"][0]["code"], "InvalidOperatorInput");
    }
    #[test]
    fn operator_alarm_uses_exact_applicable_handler_not_input_property() {
        let scene = json!({"width":200,"height":150,"groups":[],"symbols":[{"id":"urn:handler","kind":"Fan","label":"AHU","x":20,"y":20}],"lines":[],"bindings":[{"propertyId":"urn:sat","symbolId":"urn:handler","locationId":null,"label":"SAT","unitIri":"http://qudt.org/vocab/unit/DEG_C","quantityKind":"http://qudt.org/vocab/quantitykind/Temperature"}],"diagnostics":[]});
        let instance = json!({"id":"urn:apar","handlerId":"urn:handler","locationId":"urn:cp","bindings":{},"diagnostics":[]});
        let mut options = json!({"aparInstances":[instance],"aparEvaluation":{"results":[{"instanceId":"urn:apar","ruleNumber":27,"state":"fault","applicability":"applicable","prerequisiteReason":null,"mode":1,"violationSeconds":180,"explanation":"Persisted fault"}],"diagnostics":[]}});
        let output: serde_json::Value = serde_json::from_str(&render_operator(
            &scene.to_string(),
            "[]",
            &options.to_string(),
        ))
        .unwrap();
        assert!(output["svg"]
            .as_str()
            .unwrap()
            .contains("data-handler-id=\"urn:handler\""));
        assert_eq!(output["readings"][0]["quality"], "missing");
        assert!(output["readings"][0]["faultState"].is_null());
        options["aparEvaluation"]["results"][0]["instanceId"] = json!("urn:other");
        let output: serde_json::Value = serde_json::from_str(&render_operator(
            &scene.to_string(),
            "[]",
            &options.to_string(),
        ))
        .unwrap();
        assert!(!output["svg"]
            .as_str()
            .unwrap()
            .contains("operator-apar-fault"));
    }
}
