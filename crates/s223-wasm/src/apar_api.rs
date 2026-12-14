use wasm_bindgen::prelude::*;
/// Evaluate graph-bound APAR instances using explicit normalized series and cited parameters.
#[wasm_bindgen]
pub fn evaluate_apar(instances_json: &str, series_json: &str, parameters_json: &str) -> String {
    let instances = serde_json::from_str::<Vec<s223_fdd::AparInstance>>(instances_json);
    let series = serde_json::from_str::<Vec<s223_fdd::PointSeries>>(series_json);
    let parameters = serde_json::from_str::<s223_fdd::AparParameters>(parameters_json);
    match(instances,series,parameters){
        (Ok(instances),Ok(series),Ok(parameters))=>serde_json::to_string(&s223_fdd::evaluate_apar(&instances,&series,&parameters)).expect("APAR evaluation serializes"),
        (instances,series,parameters)=>serde_json::json!({"results":[],"diagnostics":[{"code":"InvalidAparInput","severity":"error","message":format!("instances:{:?}; series:{:?}; parameters:{:?}",instances.err(),series.err(),parameters.err()),"targets":[]}]}).to_string()
    }
}

/// Return the28 sourced APAR expressions, mode applicability and required signals.
#[wasm_bindgen]
pub fn apar_catalog() -> String {
    serde_json::to_string(&s223_fdd::apar_catalog()).expect("APAR catalog serializes")
}

/// Evaluate each graph-bound AHU using its own shared model design values and explicit analytics context.
/// Context changes reuse the prepared model; they do not rerun semantic inference.
#[wasm_bindgen]
pub fn evaluate_apar_from_graph(
    dataset: &str,
    instances_json: &str,
    series_json: &str,
    parameters_json: &str,
) -> String {
    let fail = |diagnostics: Vec<pid_model::Diagnostic>| {
        serde_json::json!({"results":[],"diagnostics":diagnostics}).to_string()
    };
    let (graph, _) = match crate::graph_api::prepare(dataset) {
        Ok(v) => v,
        Err(d) => return fail(vec![d]),
    };
    let instances = match serde_json::from_str::<Vec<s223_fdd::AparInstance>>(instances_json) {
        Ok(v) => v,
        Err(_) => return evaluate_apar(instances_json, series_json, parameters_json),
    };
    let series = match serde_json::from_str::<Vec<s223_fdd::PointSeries>>(series_json) {
        Ok(v) => v,
        Err(_) => return evaluate_apar(instances_json, series_json, parameters_json),
    };
    let parameters = match serde_json::from_str::<s223_fdd::AparParameters>(parameters_json) {
        Ok(v) => v,
        Err(_) => return evaluate_apar(instances_json, series_json, parameters_json),
    };
    let projection = match pid_model::project_graph(&graph, None) {
        Ok(projection) => projection,
        Err(errors) => return fail(errors),
    };
    let native = match s223_fdd::generate_apar(&projection.graph) {
        Ok(native) => native,
        Err(errors) => return fail(errors),
    };
    let mut native = serde_json::to_value(native).expect("native APAR instance serialization");
    projection.restore_json(&mut native);
    let native: Vec<s223_fdd::AparInstance> =
        serde_json::from_value(native).expect("source-restored native APAR instances");
    let subjects = graph
        .store()
        .iter()
        .filter_map(Result::ok)
        .map(|q| q.subject.to_string().trim_matches(['<', '>']).to_owned())
        .collect::<std::collections::BTreeSet<_>>();
    let mut results = vec![];
    let mut diagnostics = vec![];
    for requested in instances {
        let matches = native
            .iter()
            .filter(|instance| {
                instance.handler_id == requested.handler_id
                    && instance.location_id == requested.location_id
            })
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            let mut targets = [requested.handler_id, requested.location_id]
                .into_iter()
                .filter(|iri| subjects.contains(iri))
                .collect::<Vec<_>>();
            if targets.is_empty() {
                targets = native
                    .iter()
                    .map(|instance| instance.handler_id.clone())
                    .collect();
                targets.sort();
                targets.dedup();
            }
            diagnostics.push(pid_model::Diagnostic{layer:Some("analytics".into()),code:"AparInvalidInstanceSelection".into(),severity:pid_model::Severity::Warning,message:"Choose one unambiguous current model AHU and supply observation location; cached client bindings cannot select or replace model facts".into(),targets});
            continue;
        }
        let instance = matches[0].clone();
        match crate::layer_context::apar_model_values(
            &graph,
            Some(&instance.handler_id),
            parameters.clone(),
        ) {
            Ok(parameters) => {
                let mut output = s223_fdd::evaluate_apar(&[instance], &series, &parameters);
                results.append(&mut output.results);
                diagnostics.append(&mut output.diagnostics);
            }
            Err(mut errors) => diagnostics.append(&mut errors),
        }
    }
    serde_json::json!({"results":results,"diagnostics":diagnostics}).to_string()
}
