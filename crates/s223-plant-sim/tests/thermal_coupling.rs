//! Joint room-air and envelope storage, feedback, event timing and admission.
use s223_plant_sim::*;
use std::collections::BTreeMap;
fn constant(value: f64) -> ThermalSignal {
    ThermalSignal {
        points: vec![ThermalKnot {
            time_seconds: 0.0,
            value,
        }],
        interpolation: ThermalInterpolation::Step,
        period_seconds: None,
    }
}
fn setup() -> (pid_model::ProjectDocument, SimulationRequest) {
    let project = pid_model::parse(include_str!(
        "../../../verification/fixtures/building-thermal/project.json"
    ))
    .unwrap();
    let mut r: SimulationRequest =
        serde_json::from_str(include_str!("../../../examples/simulation-request.json")).unwrap();
    r.duration_seconds = 7200.0;
    r.timestep_seconds = 60.0;
    r.initial_supply_air_c = 16.0;
    r.return_air_c = 24.0;
    r.coil_conductance_ratio = 0.0;
    let owner = "urn:pid:room-validation:entity:room-a";
    let nodes = vec![
        ThermalNode {
            id: "air".into(),
            space_id: owner.into(),
            capacity_j_per_k: 120720.0,
            initial_temperature_c: 24.0,
            prescribed_temperature_c: None,
            heat_input_w: None,
        },
        ThermalNode {
            id: "mass".into(),
            space_id: owner.into(),
            capacity_j_per_k: 1e6,
            initial_temperature_c: 30.0,
            prescribed_temperature_c: None,
            heat_input_w: Some(constant(100.0)),
        },
    ];
    let mut params = NetworkParameters::default();
    params.boundary_flows_kg_s = BTreeMap::from([("inlet".into(), 0.1), ("outlet".into(), -0.1)]);
    params.boundary_temperatures_c =
        BTreeMap::from([("inlet".into(), 16.0), ("outlet".into(), 24.0)]);
    params.dynamic_zone_ids = vec!["room-a".into(), "room-b".into()];
    params.node_volumes_m3 = BTreeMap::from([("room-a".into(), 100.0), ("room-b".into(), 200.0)]);
    params.thermal_envelope=Some(ThermalCoupling{network:ThermalNetworkRequest{parameter_source:"Analytical illustrative fixture: 100 m3 room, 1 MJ/K internal mass, G=50 W/K; no surveyed building claim".into(),duration_seconds:7200.0,timestep_seconds:15.0,output_interval_seconds:60.0,nodes,links:vec![ThermalLink{id:"exchange".into(),from:"mass".into(),to:"air".into(),conductance_w_per_k:50.0,kind:ThermalExchangeKind::Convection}]},air_node_bindings:BTreeMap::from([("air".into(),"room-a".into())])});
    r.network = Some(params);
    (project, r)
}
#[test]
fn shared_room_storage_and_hvac_feedback_conserve_without_counting_air_twice() {
    let (p, r) = setup();
    let result = simulate(&p, r.clone()).unwrap();
    let envelope = result.thermal_envelope.as_ref().unwrap();
    let last = result.samples.last().unwrap();
    let room = last.node_temperatures_c["air:room-a"];
    assert_eq!(
        room,
        envelope.network.samples.last().unwrap().temperatures_c["air"]
    );
    assert!(
        (envelope.additional_storage_change_j - envelope.network.balances["mass"].storage_change_j)
            .abs()
            < 1e-8
    );
    assert!((envelope.external_thermal_heat_j - 100.0 * 7200.0).abs() < 1e-6);
    assert!(
        envelope.combined_energy_residual_j.abs() < 1e-4,
        "{envelope:?}"
    );
    assert!(result.combined_energy_balance_residual_j.abs() < 1e-4);
    assert!(envelope
        .network
        .balances
        .values()
        .all(|b| b.residual_j.abs() < 1e-4));
    assert!(result
        .node_balances
        .iter()
        .all(|b| b.energy_residual_j.abs() < 1e-4));
    let mut plain = r;
    plain.network.as_mut().unwrap().thermal_envelope = None;
    let plain = simulate(&p, plain).unwrap();
    assert!(room > plain.samples.last().unwrap().node_temperatures_c["air:room-a"] + 1.0);
    // Upstream room exchange must propagate into the next room via the real fluid edges.
    assert!(
        last.node_temperatures_c["air:room-b"]
            > plain.samples.last().unwrap().node_temperatures_c["air:room-b"] + 0.5
    );
}
#[test]
fn gain_events_are_integrated_inside_the_controller_interval() {
    let (p, mut r) = setup();
    let network = &mut r
        .network
        .as_mut()
        .unwrap()
        .thermal_envelope
        .as_mut()
        .unwrap()
        .network;
    network.nodes[1].heat_input_w = Some(ThermalSignal {
        points: vec![
            ThermalKnot {
                time_seconds: 0.0,
                value: 0.0,
            },
            ThermalKnot {
                time_seconds: 17.5,
                value: 100.0,
            },
        ],
        interpolation: ThermalInterpolation::Step,
        period_seconds: None,
    });
    let result = simulate(&p, r).unwrap();
    let envelope = result.thermal_envelope.unwrap();
    assert!((envelope.external_thermal_heat_j - 100.0 * (7200.0 - 17.5)).abs() < 1e-5);
}
#[test]
fn ambiguous_capacity_owner_and_cadence_do_not_silently_change_the_model() {
    for bad in 0..5 {
        let (p, mut r) = setup();
        let e = r
            .network
            .as_mut()
            .unwrap()
            .thermal_envelope
            .as_mut()
            .unwrap();
        match bad {
            0 => e.network.nodes[0].capacity_j_per_k *= 2.0,
            1 => e.network.nodes[0].space_id = "urn:missing".into(),
            2 => e.network.duration_seconds = 60.0,
            3 => e
                .air_node_bindings
                .insert("mass".into(), "room-a".into())
                .map(|_| ())
                .unwrap_or(()),
            _ => e.network.nodes[0].initial_temperature_c = 25.0,
        };
        assert!(simulate(&p, r)
            .unwrap_err()
            .iter()
            .any(|d| d.code == "InvalidThermalCoupling"));
    }
}

#[test]
fn actual_controller_and_observation_state_survive_all_envelope_substeps() {
    let project =
        pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap();
    let mut r: SimulationRequest = serde_json::from_str(include_str!(
        "../../../examples/apar-instrumented-ahu-request.json"
    ))
    .unwrap();
    r.duration_seconds = 1800.0;
    let initial = r.return_air_c;
    let (_, template) = setup();
    let mut e = template.network.unwrap().thermal_envelope.unwrap();
    e.network.duration_seconds = r.duration_seconds;
    e.network.output_interval_seconds = r.timestep_seconds;
    e.network.timestep_seconds = 3.0;
    e.network.nodes[0].initial_temperature_c = initial;
    for n in &mut e.network.nodes {
        n.space_id = pid_model::resource_iri(&project, "zone-air-space");
    }
    e.air_node_bindings = BTreeMap::from([("air".into(), "zone-air-space".into())]);
    let p = r.network.get_or_insert_with(Default::default);
    p.dynamic_zone_ids = vec!["zone-air-space".into()];
    p.node_volumes_m3.insert("zone-air-space".into(), 100.0);
    // Use the same substeps and isolated mass in the baseline; only the
    // mass-to-air exchange changes, rather than also changing integration cadence.
    let mut detached = e.clone();
    detached.network.links.clear();
    r.network.as_mut().unwrap().thermal_envelope = Some(detached);
    let plain = simulate(&project, r.clone()).unwrap();
    r.network.as_mut().unwrap().thermal_envelope = Some(e);
    let coupled = simulate(&project, r).unwrap();
    assert_eq!(plain.samples.len(), coupled.samples.len());
    assert!(
        coupled
            .thermal_envelope
            .as_ref()
            .unwrap()
            .network
            .integration_steps as usize
            > coupled.samples.len() * 2
    );
    assert!(coupled
        .samples
        .iter()
        .all(|s| !s.typed_control_values.is_empty()));
    assert!(
        coupled
            .samples
            .iter()
            .zip(&plain.samples)
            .any(|(a, b)| a.controller_commands.iter().any(|(key, value)| b
                .controller_commands
                .get(key)
                .is_some_and(|old| (value - old).abs() > 1e-5))),
        "Thermal load must reach the real controller through its measured plant"
    );
    assert!(coupled.combined_energy_balance_residual_j.abs() < 0.001);
}

#[test]
fn external_building_space_iris_survive_projection_and_preserve_source_citations() {
    let (project, mut request) = setup();
    request.duration_seconds = 120.0;
    let graph = pid_model::compile(&project).unwrap();
    let mut names = BTreeMap::new();
    for equipment in &project.equipment {
        names.insert(
            pid_model::resource_iri(&project, &equipment.id),
            format!("https://example.building/spaces/{}", equipment.id),
        );
    }
    let graph = graph.renamed(&names).unwrap();
    let params = request.network.as_mut().unwrap();
    for map in [
        &mut params.boundary_flows_kg_s,
        &mut params.boundary_temperatures_c,
        &mut params.node_volumes_m3,
    ] {
        *map = std::mem::take(map)
            .into_iter()
            .map(|(key, value)| (format!("https://example.building/spaces/{key}"), value))
            .collect();
    }
    params
        .dynamic_zone_ids
        .iter_mut()
        .for_each(|id| *id = format!("https://example.building/spaces/{id}"));
    let envelope = params.thermal_envelope.as_mut().unwrap();
    envelope.network.duration_seconds = 120.0;
    envelope.network.parameter_source =
        "https://example.building/source/thermal-specification-revision-2".into();
    for node in &mut envelope.network.nodes {
        node.space_id = "https://example.building/spaces/room-a".into();
    }
    envelope.air_node_bindings.insert(
        "air".into(),
        "https://example.building/spaces/room-a".into(),
    );
    let result = simulate_graph(&graph, request).unwrap();
    let result = result.thermal_envelope.unwrap();
    assert_eq!(
        result.network.parameter_source,
        "https://example.building/source/thermal-specification-revision-2"
    );
    assert_eq!(
        result.air_node_bindings["air"],
        "https://example.building/spaces/room-a"
    );
    assert!(result
        .network
        .balances
        .values()
        .all(|b| b.space_id == "https://example.building/spaces/room-a"));
}
