use s223_plant_sim::*;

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
fn node(id: &str, capacity: f64, temperature: f64) -> ThermalNode {
    ThermalNode {
        id: id.into(),
        space_id: "urn:room".into(),
        capacity_j_per_k: capacity,
        initial_temperature_c: temperature,
        prescribed_temperature_c: None,
        heat_input_w: None,
    }
}
fn link(from: &str, to: &str, g: f64) -> ThermalLink {
    ThermalLink {
        id: format!("{from}-{to}"),
        from: from.into(),
        to: to.into(),
        conductance_w_per_k: g,
        kind: ThermalExchangeKind::Conduction,
    }
}
fn request(nodes: Vec<ThermalNode>, links: Vec<ThermalLink>) -> ThermalNetworkRequest {
    ThermalNetworkRequest {
        parameter_source: "analytical test".into(),
        duration_seconds: 100.0,
        timestep_seconds: 1.0,
        output_interval_seconds: 10.0,
        nodes,
        links,
    }
}
fn conserve(result: &ThermalNetworkResult, tolerance: f64) {
    assert!(
        result.energy_residual_j.abs() < tolerance,
        "{:?}",
        result.energy_residual_j
    );
    for b in result.balances.values() {
        assert!(b.residual_j.abs() < tolerance, "{b:?}");
    }
}

#[test]
fn two_real_capacities_follow_exact_rc_solution_and_conserve_without_reservoir() {
    let mut r = request(
        vec![node("a", 1000.0, 30.0), node("b", 2000.0, 10.0)],
        vec![link("a", "b", 10.0)],
    );
    r.timestep_seconds = 0.1;
    let result = simulate_thermal(&r).unwrap();
    let decay = (-10.0_f64 * (1.0 / 1000.0 + 1.0 / 2000.0) * 100.0).exp();
    let expected_a = (1000.0 * 30.0 + 2000.0 * 10.0) / 3000.0 + 2000.0 / 3000.0 * 20.0 * decay;
    assert!((result.samples.last().unwrap().temperatures_c["a"] - expected_a).abs() < 0.006);
    conserve(&result, 1e-6);
}

#[test]
fn massless_radiant_surface_routes_power_into_mass_and_resolves_initial_balance() {
    let mut surface = node("surface", 0.0, 0.0);
    surface.heat_input_w = Some(constant(100.0));
    let mut r = request(
        vec![surface, node("wall", 1000.0, 20.0)],
        vec![link("surface", "wall", 20.0)],
    );
    r.links[0].kind = ThermalExchangeKind::LinearizedRadiation;
    let result = simulate_thermal(&r).unwrap();
    assert_eq!(result.samples[0].temperatures_c["surface"], 25.0);
    assert!((result.samples.last().unwrap().temperatures_c["wall"] - 30.0).abs() < 1e-10);
    assert!((result.balances["wall"].storage_change_j - 10_000.0).abs() < 1e-7);
    assert_eq!(result.balances["surface"].storage_change_j, 0.0);
    conserve(&result, 1e-6);
}

#[test]
fn off_grid_periodic_events_preserve_exact_input_energy_and_right_limits() {
    let mut source = node("surface", 0.0, 20.0);
    source.heat_input_w = Some(ThermalSignal {
        points: vec![
            ThermalKnot {
                time_seconds: 0.0,
                value: 0.0,
            },
            ThermalKnot {
                time_seconds: 2.5,
                value: 100.0,
            },
            ThermalKnot {
                time_seconds: 7.5,
                value: 0.0,
            },
        ],
        interpolation: ThermalInterpolation::Step,
        period_seconds: Some(10.0),
    });
    let mut r = request(
        vec![source, node("mass", 1000.0, 20.0)],
        vec![link("surface", "mass", 10.0)],
    );
    r.timestep_seconds = 3.0;
    r.output_interval_seconds = 2.5;
    let result = simulate_thermal(&r).unwrap();
    assert_eq!(result.balances["surface"].input_heat_j, 5000.0);
    assert!((result.samples[1].temperatures_c["surface"] - 30.0).abs() < 1e-10);
    assert!((result.samples[1].interval_mean_temperatures_c["surface"] - 20.0).abs() < 1e-10);
    conserve(&result, 1e-6);
}

#[test]
fn linear_prescribed_boundary_and_gain_are_integrated_without_adding_boundary_capacity() {
    let mut outside = node("outside", 0.0, 20.0);
    outside.prescribed_temperature_c = Some(ThermalSignal {
        points: vec![
            ThermalKnot {
                time_seconds: 0.0,
                value: 20.0,
            },
            ThermalKnot {
                time_seconds: 100.0,
                value: 30.0,
            },
        ],
        interpolation: ThermalInterpolation::Linear,
        period_seconds: None,
    });
    let result = simulate_thermal(&request(
        vec![outside, node("surface", 0.0, 20.0)],
        vec![link("outside", "surface", 10.0)],
    ))
    .unwrap();
    assert!((result.samples.last().unwrap().temperatures_c["surface"] - 30.0).abs() < 1e-12);
    assert!(
        (result.samples.last().unwrap().interval_mean_temperatures_c["surface"] - 29.5).abs()
            < 1e-12
    );
    conserve(&result, 1e-9);
}

#[test]
fn interzone_graph_is_invariant_to_node_order_and_includes_all_storage() {
    let mut r = request(
        vec![
            node("room1", 120_720.0, 24.0),
            node("wall", 1e6, 20.0),
            node("room2", 241_440.0, 18.0),
        ],
        vec![link("room1", "wall", 40.0), link("wall", "room2", 70.0)],
    );
    let a = simulate_thermal(&r).unwrap();
    r.nodes.reverse();
    r.links.reverse();
    let b = simulate_thermal(&r).unwrap();
    for (sa, sb) in a.samples.iter().zip(&b.samples) {
        for (id, ta) in &sa.temperatures_c {
            assert!((ta - sb.temperatures_c[id]).abs() < 1e-10);
        }
    }
    conserve(&a, 1e-5);
    conserve(&b, 1e-5);
}

#[test]
fn invalid_topologies_parameters_and_schedules_fail_instead_of_guessing() {
    let original = request(
        vec![node("mass", 1000.0, 20.0), node("surface", 0.0, 20.0)],
        vec![link("mass", "surface", 10.0)],
    );
    for invalid in 0..7 {
        let mut r = original.clone();
        match invalid {
            0 => r.nodes[0].capacity_j_per_k = 0.0,
            1 => r.links[0].conductance_w_per_k = -1.0,
            2 => {
                r.nodes[0].heat_input_w = Some(ThermalSignal {
                    points: vec![ThermalKnot {
                        time_seconds: 1.0,
                        value: 1.0,
                    }],
                    interpolation: ThermalInterpolation::Step,
                    period_seconds: None,
                })
            }
            3 => r.nodes[0].prescribed_temperature_c = Some(constant(20.0)),
            4 => r.nodes[0].capacity_j_per_k = f64::NAN,
            5 => r.nodes[1].id = "mass".into(),
            _ => r.nodes[1].initial_temperature_c = -300.0,
        }
        assert!(
            simulate_thermal(&r).is_err(),
            "accepted invalid case {invalid}"
        );
    }
}

#[test]
fn ownership_requires_actual_space_resource_and_preserves_source_iri() {
    let graph = s223_rdf::Graph::new().unwrap();
    graph
        .load_turtle("<urn:room> a <http://data.ashrae.org/standard223#PhysicalSpace> .")
        .unwrap();
    let mut r = request(vec![node("mass", 1000.0, 20.0)], vec![]);
    let result = simulate_thermal_graph(&graph, &r).unwrap();
    assert_eq!(result.balances["mass"].space_id, "urn:room");
    r.nodes[0].space_id = "urn:not-a-space".into();
    assert!(simulate_thermal_graph(&graph, &r)
        .unwrap_err()
        .contains("not an S223"));
}

#[test]
fn fractional_periods_do_not_create_zero_length_steps_at_roundoff_boundaries() {
    let mut mass = node("mass", 1000.0, 20.0);
    mass.heat_input_w = Some(ThermalSignal {
        points: vec![
            ThermalKnot {
                time_seconds: 0.0,
                value: 100.0,
            },
            ThermalKnot {
                time_seconds: 0.05,
                value: 0.0,
            },
        ],
        interpolation: ThermalInterpolation::Step,
        period_seconds: Some(0.1),
    });
    let mut r = request(vec![mass], vec![]);
    r.duration_seconds = 10.0;
    r.timestep_seconds = 0.03;
    r.output_interval_seconds = 0.5;
    let result = simulate_thermal(&r).unwrap();
    assert!((result.balances["mass"].input_heat_j - 500.0).abs() < 1e-8);
    conserve(&result, 1e-7);
}
