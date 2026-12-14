use super::*;
use crate::topology::{NetworkEdge, NetworkNode};
fn fixture() -> (Network, Model) {
    let edges = [
        ("i", "intake", "fan"),
        ("s1", "fan", "d1"),
        ("z1", "d1", "zone1"),
        ("s2", "fan", "d2"),
        ("z2", "d2", "zone2"),
        ("r1", "zone1", "fan"),
        ("r2", "zone2", "fan"),
    ]
    .into_iter()
    .map(|(id, from, to)| NetworkEdge {
        id: id.into(),
        from: from.into(),
        to: to.into(),
        medium: FlowMedium::Air,
    })
    .collect();
    let nodes = ["intake", "fan", "d1", "d2", "zone1", "zone2"]
        .into_iter()
        .map(|id| NetworkNode {
            id: id.into(),
            medium: FlowMedium::Air,
            template: if id == "fan" {
                "fan"
            } else if id.starts_with("zone") {
                "zone-air-space"
            } else {
                "damper"
            }
            .into(),
            service: String::new(),
            prescribed_water_c: None,
            prescribed_water_property: None,
            volume_m3: None,
            boundary_role: None,
            boundary_roles: vec![],
        })
        .collect();
    let branches = (1..=2)
        .map(|i| Branch {
            damper: format!("d{i}"),
            zone: format!("zone{i}"),
            resistance: 100.,
            command: Some(format!("y{i}")),
            static_position: None,
            supply: vec![format!("s{i}"), format!("z{i}")],
            returning: vec![format!("r{i}")],
        })
        .collect();
    (
        Network { nodes, edges },
        Model {
            mixing: None,
            fan: "fan".into(),
            head: 500.,
            curve: 50.,
            leak: 0.01,
            intake: "intake".into(),
            outdoor: vec!["i".into()],
            branches,
            pressure: 0.,
            speed: 0.,
            speed_time_constant: None,
            observations: vec![(
                "flow1".into(),
                "http://qudt.org/vocab/unit/M3-PER-SEC".into(),
                "zone1".into(),
            )],
            flows: BTreeMap::new(),
            stuck: BTreeMap::new(),
        },
    )
}
#[test]
fn closing_terminal_changes_fan_pressure_actual_branch_flow_and_keeps_mass() {
    let (network, mut model) = fixture();
    let mut open = FlowAssumptions::default();
    let commands = BTreeMap::from([
        ("y1".into(), ControlValue::Real(1.)),
        ("y2".into(), ControlValue::Real(1.)),
    ]);
    model
        .apply(
            &network,
            &commands,
            &BTreeMap::new(),
            1.,
            1.,
            0.2,
            &mut open,
        )
        .unwrap();
    let p_open = model.pressure();
    assert!((p_open - 500. / 3.).abs() < 1e-10);
    let full = solve_all_flows(&network, &open, &BTreeMap::new()).unwrap();
    let q_open = full.edge_flows_kg_s["s1"];
    assert!((q_open - (p_open / 100.).sqrt()).abs() < 1e-10);
    let mut closed = FlowAssumptions::default();
    let mut commands = commands;
    commands.insert("y1".into(), ControlValue::Real(0.2));
    model
        .apply(
            &network,
            &commands,
            &BTreeMap::new(),
            1.,
            1.,
            0.2,
            &mut closed,
        )
        .unwrap();
    let p_closed = model.pressure();
    let flow = solve_all_flows(&network, &closed, &BTreeMap::new()).unwrap();
    assert!(p_closed > p_open);
    assert!(flow.edge_flows_kg_s["s1"] < q_open);
    assert!(flow.edge_flows_kg_s["s2"] > q_open);
    assert!((p_closed + 50. * flow.node_flows_kg_s["air:fan"].powi(2) - 500.).abs() < 1e-9);
    assert!(flow.max_mass_residual_kg_s < 1e-12);
    let ControlValue::Real(observed) = model.observations().unwrap()["flow1"] else {
        panic!("scalar flow")
    };
    assert!((observed - flow.edge_flows_kg_s["s1"] / 1.2).abs() < 1e-12);
    assert!((flow.boundary_flows_kg_s.values().sum::<f64>()).abs() < 1e-12);
}
#[test]
fn fan_off_and_leakage_are_finite_and_do_not_invent_mass() {
    let (network, mut model) = fixture();
    let commands = BTreeMap::from([
        ("y1".into(), ControlValue::Real(0.)),
        ("y2".into(), ControlValue::Real(0.)),
    ]);
    let mut a = FlowAssumptions::default();
    model
        .apply(&network, &commands, &BTreeMap::new(), 0., 1., 0.2, &mut a)
        .unwrap();
    let off = solve_all_flows(&network, &a, &BTreeMap::new()).unwrap();
    assert_eq!(model.pressure(), 0.);
    assert!(off.edge_flows_kg_s.values().all(|q| *q == 0.));
    let mut a = FlowAssumptions::default();
    model
        .apply(&network, &commands, &BTreeMap::new(), 1., 1., 0.2, &mut a)
        .unwrap();
    let leak = solve_all_flows(&network, &a, &BTreeMap::new()).unwrap();
    assert!(leak.edge_flows_kg_s["s1"] > 0.);
    assert!(leak.max_mass_residual_kg_s < 1e-12);
}

#[test]
fn explicit_rotor_time_constant_matches_analytical_step_and_coast_down() {
    let (network, mut model) = fixture();
    model.speed_time_constant = Some(5.);
    let commands = BTreeMap::from([
        ("y1".into(), ControlValue::Real(1.)),
        ("y2".into(), ControlValue::Real(1.)),
    ]);
    let mut a = FlowAssumptions::default();
    model
        .apply(&network, &commands, &BTreeMap::new(), 1., 2., 0.2, &mut a)
        .unwrap();
    let expected = 1. - (-2.0_f64 / 5.).exp();
    assert!((model.speed() - expected).abs() < 1e-12);
    assert!((model.pressure() - 500. * expected.powi(2) / 3.).abs() < 1e-12);
    let solved = solve_all_flows(&network, &a, &BTreeMap::new()).unwrap();
    assert!(solved.max_mass_residual_kg_s < 1e-12);
    let mut a = FlowAssumptions::default();
    model
        .apply(&network, &commands, &BTreeMap::new(), 0., 3., 0.2, &mut a)
        .unwrap();
    assert!((model.speed() - expected * (-3.0_f64 / 5.).exp()).abs() < 1e-12);
    assert!(model.speed() > 0. && model.speed() < expected);
}
