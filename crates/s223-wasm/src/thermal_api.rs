use serde_json::json;
use wasm_bindgen::prelude::*;

/// Simulate an explicitly parameterized sensible envelope network attached to
/// real S223 spaces. This does not couple the network to air/water or CDL runs.
#[wasm_bindgen]
pub fn simulate_thermal_from_graph(input: &str, request_json: &str) -> String {
    let fail = |message: String| {
        json!({"result":null,"diagnostics":[{"code":"InvalidThermalNetwork","severity":"error","message":message,"targets":[]}]}).to_string()
    };
    let (graph, semantic) = match crate::graph_api::prepare(input) {
        Ok(v) => v,
        Err(d) => return json!({"result":null,"diagnostics":[d]}).to_string(),
    };
    if !crate::semantic_report_usable(&semantic) {
        return fail("Thermal simulation requires a complete applicable S223 graph without violation findings".into());
    }
    let request: s223_plant_sim::ThermalNetworkRequest = match serde_json::from_str(request_json) {
        Ok(v) => v,
        Err(e) => return fail(e.to_string()),
    };
    match s223_plant_sim::simulate_thermal_graph(&graph, &request) {
        Ok(result) => json!({"result":result,"diagnostics":[],"semantic":semantic,"scope":"standalone-linear-sensible-thermal-network"}).to_string(),
        Err(e) => fail(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graph_boundary_requires_valid_space_owner_and_rejects_unknown_fields() {
        let project = pid_model::parse(include_str!(
            "../../../verification/fixtures/building-thermal/project.json"
        ))
        .unwrap();
        let graph = pid_model::compile(&project).unwrap().to_trig().unwrap();
        let mut request = json!({"parameterSource":"explicit isolated storage test","durationSeconds":60,"timestepSeconds":10,"outputIntervalSeconds":60,"nodes":[{"id":"wall","spaceId":"urn:pid:room-validation:entity:room-a","capacityJPerK":1000,"initialTemperatureC":22}],"links":[]});
        let good: serde_json::Value =
            serde_json::from_str(&simulate_thermal_from_graph(&graph, &request.to_string()))
                .unwrap();
        assert!(good["result"].is_object(), "{good}");
        assert_eq!(good["semantic"]["conforms"], true);
        request["nodes"][0]["spaceId"] = json!("urn:missing");
        let bad: serde_json::Value =
            serde_json::from_str(&simulate_thermal_from_graph(&graph, &request.to_string()))
                .unwrap();
        assert!(bad["result"].is_null());
        assert!(bad["diagnostics"][0]["message"]
            .as_str()
            .unwrap()
            .contains("not an S223"));
        request["unimplementedPhysics"] = json!(true);
        let unknown: serde_json::Value =
            serde_json::from_str(&simulate_thermal_from_graph(&graph, &request.to_string()))
                .unwrap();
        assert!(unknown["result"].is_null());
        assert!(unknown["diagnostics"][0]["message"]
            .as_str()
            .unwrap()
            .contains("unknown field"));
        let invalid: serde_json::Value = serde_json::from_str(&simulate_thermal_from_graph(
            "not RDF",
            &request.to_string(),
        ))
        .unwrap();
        assert!(invalid["result"].is_null());
    }

    #[test]
    fn coupled_graph_api_accepts_existing_building_uris_without_rewriting_source_citations() {
        let project = pid_model::parse(include_str!(
            "../../../verification/fixtures/building-thermal/project.json"
        ))
        .unwrap();
        let names = project
            .equipment
            .iter()
            .map(|e| {
                (
                    pid_model::resource_iri(&project, &e.id),
                    format!("https://example.building/spaces/{}", e.id),
                )
            })
            .collect();
        let graph = pid_model::compile(&project)
            .unwrap()
            .renamed(&names)
            .unwrap()
            .to_trig()
            .unwrap();
        let mut request: serde_json::Value = serde_json::from_str(include_str!(
            "../../../examples/thermal-coupled-request.json"
        ))
        .unwrap();
        request["durationSeconds"] = json!(120);
        let params = &mut request["network"];
        for key in ["boundaryFlowsKgS", "boundaryTemperaturesC", "nodeVolumesM3"] {
            let mapped = params[key]
                .as_object()
                .unwrap()
                .iter()
                .map(|(id, value)| {
                    (
                        format!("https://example.building/spaces/{id}"),
                        value.clone(),
                    )
                })
                .collect::<serde_json::Map<_, _>>();
            params[key] = json!(mapped);
        }
        params["dynamicZoneIds"] = json!([
            "https://example.building/spaces/room-a",
            "https://example.building/spaces/room-b"
        ]);
        params["thermalEnvelope"]["network"]["durationSeconds"] = json!(120);
        params["thermalEnvelope"]["network"]["parameterSource"] =
            json!("https://example.building/source/thermal-specification");
        for node in params["thermalEnvelope"]["network"]["nodes"]
            .as_array_mut()
            .unwrap()
        {
            node["spaceId"] = json!("https://example.building/spaces/room-a");
        }
        params["thermalEnvelope"]["airNodeBindings"]["room-air"] =
            json!("https://example.building/spaces/room-a");
        let actual: serde_json::Value =
            serde_json::from_str(&crate::simulate_from_graph(&graph, &request.to_string()))
                .unwrap();
        assert!(actual["result"].is_object(), "{actual}");
        assert_eq!(actual["semantic"]["conforms"], true);
        let envelope = &actual["result"]["thermalEnvelope"];
        assert_eq!(
            envelope["network"]["parameterSource"],
            "https://example.building/source/thermal-specification"
        );
        assert_eq!(
            envelope["network"]["balances"]["internal-mass"]["spaceId"],
            "https://example.building/spaces/room-a"
        );
    }
}
