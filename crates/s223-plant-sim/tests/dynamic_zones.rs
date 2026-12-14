//! Actual compiled model conservation checks for opt-in finite rooms and pressure-dependent airflow.
use s223_plant_sim::{simulate, AirDuctBranch, AirDuctModel, SimulationRequest};
use std::collections::BTreeMap;
fn setup() -> (pid_model::ProjectDocument, SimulationRequest) {
    let mut project =
        pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    project.function_blocks.clear();
    project.function_wires = None;
    let mut command = project
        .properties
        .iter()
        .find(|p| p.id == "cooling-valve-command")
        .unwrap()
        .clone();
    command.id = "terminal-opening".into();
    command.owner = "vav-damper".into();
    command.name = "Terminal opening".into();
    command.value = Some("1".into());
    project.properties.push(command);
    let mut request: SimulationRequest =
        serde_json::from_str(include_str!("../../../examples/simulation-request.json")).unwrap();
    request.duration_seconds = 3600.;
    request.timestep_seconds = 15.;
    request.outdoor_air_c = 24.;
    request.return_air_c = 24.;
    request.initial_supply_air_c = 24.;
    request.coil_conductance_ratio = 0.;
    let p = request.network.get_or_insert_with(Default::default);
    p.air_duct_model = Some(AirDuctModel {
        fan_id: "fan".into(),
        fan_speed_time_constant_seconds: None,
        shutoff_pressure_pa: 200.,
        fan_curve_coefficient: 100.,
        leakage_fraction: 0.01,
        branches: vec![AirDuctBranch {
            damper_id: "vav-damper".into(),
            zone_id: "zone-air-space".into(),
            resistance_pa_per_kg_s2: 100.,
        }],
    });
    p.dynamic_zone_ids = vec!["zone-air-space".into()];
    p.node_volumes_m3 = BTreeMap::from([("zone-air-space".into(), 300.)]);
    p.zone_heat_loads_w = BTreeMap::from([("zone-air-space".into(), 1006.)]);
    (project, request)
}
#[test]
fn room_heat_load_changes_temperature_and_is_exact_external_energy_without_mass() {
    let (project, mut request) = setup();
    request.initial_supply_air_c = 18.;
    let heated = simulate(&project, request.clone()).unwrap();
    assert_eq!(
        heated.samples[0].node_temperatures_c["air:zone-air-space"],
        24.
    );
    assert_eq!(heated.samples[0].node_temperatures_c["air:fan"], 18.);
    let mut no_load = request.clone();
    no_load.network.as_mut().unwrap().zone_heat_loads_w.clear();
    let baseline = simulate(&project, no_load).unwrap();
    let hot = heated.samples.last().unwrap().node_temperatures_c["air:zone-air-space"];
    let cold = baseline.samples.last().unwrap().node_temperatures_c["air:zone-air-space"];
    assert!(
        hot > cold + 0.5,
        "zone T must respond to actual load: {hot} vs {cold}"
    );
    let zone = heated
        .node_balances
        .iter()
        .find(|b| b.node_id == "zone-air-space")
        .unwrap();
    let reference = baseline
        .node_balances
        .iter()
        .find(|b| b.node_id == "zone-air-space")
        .unwrap();
    // Enthalpy of exhausted room air is also an external boundary exchange.
    let delta_advection = zone.net_advection_j - reference.net_advection_j;
    let delta_storage = zone.storage_change_j - reference.storage_change_j;
    let delta_boundary = zone.boundary_energy_j - reference.boundary_energy_j;
    assert!((delta_storage - delta_advection - delta_boundary).abs() < 1e-3);
    assert!(heated.combined_energy_balance_residual_j.abs() < 1e-3);
    assert!(heated
        .node_balances
        .iter()
        .all(|b| b.mass_residual_kg.abs() < 1e-8 && b.energy_residual_j.abs() < 1e-3));
    let mut invalid = request;
    invalid
        .network
        .as_mut()
        .unwrap()
        .boundary_temperatures_c
        .insert("zone-air-space".into(), 24.);
    assert!(simulate(&project, invalid)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "InvalidDynamicZone"));
}
#[test]
fn topology_and_damper_configuration_fail_explicitly() {
    let (project, mut request) = setup();
    request
        .network
        .as_mut()
        .unwrap()
        .air_duct_model
        .as_mut()
        .unwrap()
        .branches[0]
        .damper_id = "fan".into();
    assert!(simulate(&project, request)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "UnsupportedAirDuctModel"));
}

fn two_zones() -> (pid_model::ProjectDocument, SimulationRequest) {
    use serde_json::{json, Value};
    let (project, mut request) = setup();
    let mut value = serde_json::to_value(project).unwrap();
    fn replace(v: &mut Value) {
        match v {
            Value::String(s) => {
                *s = match s.as_str() {
                    "vav" => "vav2",
                    "vav-damper" => "vav2-damper",
                    "zone-air-space" => "zone2-air-space",
                    _ => s,
                }
                .to_owned();
            }
            Value::Array(a) => {
                for v in a {
                    replace(v)
                }
            }
            Value::Object(o) => {
                for (key, v) in o.iter_mut() {
                    if key != "template" {
                        replace(v)
                    }
                }
            }
            _ => {}
        }
    }
    let equipment = value["equipment"].as_array_mut().unwrap();
    for id in ["vav", "vav-damper", "zone-air-space"] {
        let mut clone = equipment.iter().find(|e| e["id"] == id).unwrap().clone();
        replace(&mut clone);
        equipment.push(clone);
    }
    equipment.push(json!({"id":"supply-split","template":"junction","name":"Supply branches","layout":{"x":0,"y":0},"ports":[{"id":"in","medium":"air","role":"inlet"},{"id":"a","medium":"air","role":"outlet"},{"id":"b","medium":"air","role":"outlet"}]}));
    equipment.push(json!({"id":"return-merge","template":"junction","name":"Return branches","layout":{"x":0,"y":0},"ports":[{"id":"out","medium":"air","role":"outlet"},{"id":"a","medium":"air","role":"inlet"},{"id":"b","medium":"air","role":"inlet"}]}));
    let connections = value["connections"].as_array_mut().unwrap();
    connections.iter_mut().find(|c| c["id"] == "c5").unwrap()["to"] =
        json!({"equipment":"supply-split","port":"in"});
    connections.iter_mut().find(|c| c["id"] == "c11").unwrap()["to"] =
        json!({"equipment":"return-merge","port":"a"});
    for (id, from, fp, to, tp) in [
        ("p1", "supply-split", "a", "vav", "air-in"),
        ("p2", "supply-split", "b", "vav2", "air-in"),
        ("p3", "vav2", "air-out", "zone2-air-space", "supply-in"),
        ("p4", "zone2-air-space", "return-out", "return-merge", "b"),
        ("p5", "return-merge", "out", "ahu", "return-air-in"),
    ] {
        connections.push(json!({"route":[],"id":id,"from":{"equipment":from,"port":fp},"to":{"equipment":to,"port":tp}}));
    }
    value["zones"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"zone-2","name":"Second room","airSpace":"zone2-air-space"}));
    let props = value["properties"].as_array_mut().unwrap();
    let mut command = props
        .iter()
        .find(|p| p["id"] == "terminal-opening")
        .unwrap()
        .clone();
    command["id"] = json!("terminal2-opening");
    command["owner"] = json!("vav2-damper");
    props.push(command);
    let p = request.network.as_mut().unwrap();
    p.air_duct_model
        .as_mut()
        .unwrap()
        .branches
        .push(AirDuctBranch {
            damper_id: "vav2-damper".into(),
            zone_id: "zone2-air-space".into(),
            resistance_pa_per_kg_s2: 100.,
        });
    p.dynamic_zone_ids.push("zone2-air-space".into());
    p.node_volumes_m3.insert("zone2-air-space".into(), 200.);
    p.zone_heat_loads_w.insert("zone2-air-space".into(), 503.);
    (pid_model::parse(&value.to_string()).unwrap(), request)
}
#[test]
fn two_actual_parallel_rooms_keep_independent_thermal_storage_and_global_conservation() {
    let (project, request) = two_zones();
    let run = simulate(&project, request.clone()).unwrap();
    let last = run.samples.last().unwrap();
    assert!(
        last.node_temperatures_c["air:zone-air-space"]
            > last.node_temperatures_c["air:zone2-air-space"]
    );
    assert!((last.edge_mass_flows_kg_s["p1"] - last.edge_mass_flows_kg_s["p2"]).abs() < 1e-10);
    assert!(run.combined_energy_balance_residual_j.abs() < 1e-3);
    assert!(run
        .node_balances
        .iter()
        .all(|b| b.mass_residual_kg.abs() < 1e-8 && b.energy_residual_j.abs() < 1e-3));
    let mut throttled = project;
    throttled
        .properties
        .iter_mut()
        .find(|p| p.id == "terminal-opening")
        .unwrap()
        .value = Some("0.2".into());
    let reduced = simulate(&throttled, request).unwrap();
    let end = reduced.samples.last().unwrap();
    assert!(end.edge_mass_flows_kg_s["p1"] < last.edge_mass_flows_kg_s["p1"]);
    assert!(end.edge_mass_flows_kg_s["p2"] > last.edge_mass_flows_kg_s["p2"]);
    assert!(
        end.node_temperatures_c["air:zone-air-space"]
            > last.node_temperatures_c["air:zone-air-space"]
    );
    assert!(reduced.combined_energy_balance_residual_j.abs() < 1e-3);
}

#[test]
fn standalone_rdf_resolves_full_source_iri_duct_and_room_assumptions() {
    let (project, mut request) = two_zones();
    request.duration_seconds = 60.;
    let direct = simulate(&project, request.clone()).unwrap();
    let iri = |id: &str| pid_model::resource_iri(&project, id);
    let p = request.network.as_mut().unwrap();
    let duct = p.air_duct_model.as_mut().unwrap();
    duct.fan_id = iri(&duct.fan_id);
    for b in &mut duct.branches {
        b.damper_id = iri(&b.damper_id);
        b.zone_id = iri(&b.zone_id);
    }
    p.dynamic_zone_ids = p.dynamic_zone_ids.iter().map(|id| iri(id)).collect();
    p.zone_heat_loads_w = p
        .zone_heat_loads_w
        .iter()
        .map(|(id, v)| (iri(id), *v))
        .collect();
    p.node_volumes_m3 = p
        .node_volumes_m3
        .iter()
        .map(|(id, v)| (iri(id), *v))
        .collect();
    let graph = pid_model::compile(&project).unwrap();
    let standalone = s223_rdf::Graph::new().unwrap();
    standalone.load_turtle(&graph.to_turtle().unwrap()).unwrap();
    let restored = s223_plant_sim::simulate_graph(&standalone, request).unwrap();
    for (a, b) in restored.samples.iter().zip(direct.samples.iter()) {
        assert_eq!(
            a.node_temperatures_c[&format!("air:{}", iri("zone-air-space"))],
            b.node_temperatures_c["air:zone-air-space"]
        );
        assert_eq!(
            a.edge_mass_flows_kg_s[&iri("p1")],
            b.edge_mass_flows_kg_s["p1"]
        );
        assert_eq!(
            a.actual_damper_positions[&iri("vav-damper")],
            b.actual_damper_positions["vav-damper"]
        );
    }
    assert!(restored.combined_energy_balance_residual_j.abs() < 1e-3);
}
