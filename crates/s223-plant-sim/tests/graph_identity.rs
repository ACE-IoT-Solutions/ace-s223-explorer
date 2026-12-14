use s223_plant_sim::{simulate_graph, NetworkParameters, SimulationRequest};
use std::collections::BTreeMap;
#[test]
fn standalone_external_graph_uses_original_ids_for_requests_paths_and_all_trace_keys() {
    let project = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let graph = pid_model::compile(&project).unwrap();
    let mut names = BTreeMap::new();
    for equipment in &project.equipment {
        names.insert(
            pid_model::resource_iri(&project, &equipment.id),
            format!("https://building.example/equipment/{}", equipment.id),
        );
        for port in &equipment.ports {
            names.insert(
                pid_model::resource_iri(&project, &format!("{}:{}", equipment.id, port.id)),
                format!("https://building.example/cp/{}/{}", equipment.id, port.id),
            );
        }
    }
    for id in project
        .connections
        .iter()
        .map(|c| &c.id)
        .chain(project.properties.iter().map(|p| &p.id))
        .chain(project.function_blocks.iter().map(|f| &f.id))
    {
        names.insert(
            pid_model::resource_iri(&project, id),
            format!("https://building.example/resource/{id}"),
        );
    }
    names.insert(
        format!("urn:pid:{}:system", project.project.id),
        "https://building.example/model-system".into(),
    );
    let external = graph.renamed(&names).unwrap();
    let mut request: SimulationRequest =
        serde_json::from_str(include_str!("../../../examples/simulation-request.json")).unwrap();
    request.duration_seconds = 60.;
    request.network = Some(NetworkParameters {
        boundary_temperatures_c: BTreeMap::from([(
            "water:https://building.example/equipment/chw-pump".into(),
            6.,
        )]),
        ..Default::default()
    });
    let result = simulate_graph(&external, request).unwrap();
    assert!(result
        .air_path
        .iter()
        .all(|id| id.starts_with("https://building.example/equipment/")));
    assert_eq!(
        result.supply_fan_id,
        "https://building.example/equipment/fan"
    );
    assert!(result
        .node_balances
        .iter()
        .all(|n| n.node_id.starts_with("https://building.example/equipment/")));
    let sample = result.samples.last().unwrap();
    assert!(sample
        .edge_mass_flows_kg_s
        .keys()
        .all(|id| id.starts_with("https://building.example/resource/")));
    assert!(sample
        .controller_commands
        .contains_key("https://building.example/resource/cooling-loop"));
    assert!(sample
        .property_values
        .contains_key("https://building.example/resource/supply-temp"));
    assert!(sample
        .typed_control_values
        .contains_key("https://building.example/resource/supply-temp"));
    assert!(sample
        .node_temperatures_c
        .contains_key("air:https://building.example/equipment/fan"));
}
