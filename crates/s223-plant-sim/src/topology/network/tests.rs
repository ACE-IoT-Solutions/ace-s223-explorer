#[cfg(test)]
mod network_flow_tests {
    use super::super::*;
    use crate::topology::FlowAssumptions;

    fn node(id: &str, role: Option<&str>) -> NetworkNode {
        NetworkNode {
            id: id.into(),
            medium: FlowMedium::Air,
            template: "junction".into(),
            volume_m3: None,
            boundary_role: role.map(str::to_owned),
            boundary_roles: role.map(str::to_owned).into_iter().collect(),
        }
    }
    fn edge(id: &str, from: &str, to: &str) -> NetworkEdge {
        NetworkEdge {
            id: id.into(),
            from: from.into(),
            to: to.into(),
            medium: FlowMedium::Air,
        }
    }

    #[test]
    fn split_merge_conserves_and_valves_redistribute_branch_flow() {
        let net = Network {
            nodes: vec![
                node("source", Some("water-supply")),
                node("split", None),
                node("coil-a", None),
                node("coil-b", None),
                node("merge", None),
                node("sink", Some("water-return")),
            ],
            edges: vec![
                edge("e0", "source", "split"),
                edge("a", "split", "coil-a"),
                edge("b", "split", "coil-b"),
                edge("a2", "coil-a", "merge"),
                edge("b2", "coil-b", "merge"),
                edge("e5", "merge", "sink"),
            ],
        };
        let mut assumptions = FlowAssumptions::default();
        assumptions.boundary_flows_kg_s.insert("source".into(), 2.0);
        assumptions.boundary_flows_kg_s.insert("sink".into(), -2.0);
        assumptions.split_weights.insert("a".into(), 1.0);
        assumptions.split_weights.insert("b".into(), 3.0);
        let open = solve_flows(&net, &assumptions, &BTreeMap::new()).unwrap();
        assert!((open.edge_flows_kg_s["a"] - 0.5).abs() < 1e-10);
        assert!((open.edge_flows_kg_s["b"] - 1.5).abs() < 1e-10);
        assert!(open.max_mass_residual_kg_s < 1e-10);
        let closed = solve_flows(
            &net,
            &assumptions,
            &BTreeMap::from([("coil-a".into(), 0.0)]),
        )
        .unwrap();
        assert!(closed.edge_flows_kg_s["a"].abs() < 1e-10);
        assert!((closed.edge_flows_kg_s["b"] - 2.0).abs() < 1e-10);
        assert!(closed.max_mass_residual_kg_s < 1e-10);
    }

    #[test]
    fn inconsistent_boundaries_and_unanchored_cycle_are_diagnosed() {
        let chain = Network {
            nodes: vec![node("a", None), node("b", None)],
            edges: vec![edge("ab", "a", "b")],
        };
        let bad = FlowAssumptions {
            boundary_flows_kg_s: BTreeMap::from([("a".into(), 1.0), ("b".into(), -2.0)]),
            ..Default::default()
        };
        assert!(solve_flows(&chain, &bad, &BTreeMap::new()).is_err());
        let cycle = Network {
            nodes: vec![node("a", None), node("b", None)],
            edges: vec![edge("ab", "a", "b"), edge("ba", "b", "a")],
        };
        let no_boundaries = FlowAssumptions::default();
        assert!(solve_flows(&cycle, &no_boundaries, &BTreeMap::new()).is_err());
        let anchored = FlowAssumptions {
            node_throughflows_kg_s: BTreeMap::from([("a".into(), 1.25)]),
            ..Default::default()
        };
        let solved = solve_flows(&cycle, &anchored, &BTreeMap::new()).unwrap();
        assert!((solved.edge_flows_kg_s["ab"] - 1.25).abs() < 1e-10);
        assert!((solved.edge_flows_kg_s["ba"] - 1.25).abs() < 1e-10);
    }

    #[test]
    fn constant_head_pump_modulates_total_and_parallel_branch_flow() {
        let mut pump = node("pump", None);
        pump.medium = FlowMedium::Water;
        pump.template = "pump".into();
        let mut a = node("valve-a", None);
        a.medium = FlowMedium::Water;
        a.template = "control-valve".into();
        let mut b = node("valve-b", None);
        b.medium = FlowMedium::Water;
        b.template = "control-valve".into();
        let mut other = [
            node("split", None),
            node("coil-a", None),
            node("coil-b", None),
            node("merge", None),
        ];
        for n in &mut other {
            n.medium = FlowMedium::Water;
        }
        let mut nodes = vec![pump, a, b];
        nodes.extend(other);
        let mut edges = vec![
            edge("pump-out", "pump", "split"),
            edge("a1", "split", "valve-a"),
            edge("a2", "valve-a", "coil-a"),
            edge("b1", "split", "valve-b"),
            edge("b2", "valve-b", "coil-b"),
            edge("a-return", "coil-a", "merge"),
            edge("b-return", "coil-b", "merge"),
            edge("return", "merge", "pump"),
        ];
        for e in &mut edges {
            e.medium = FlowMedium::Water;
        }
        let net = Network { nodes, edges };
        let assumptions = FlowAssumptions {
            pump_rated_flows_kg_s: BTreeMap::from([("pump".into(), 2.0)]),
            ..Default::default()
        };
        let open = solve_flows(&net, &assumptions, &BTreeMap::new()).unwrap();
        assert!((open.edge_flows_kg_s["a1"] + open.edge_flows_kg_s["b1"] - 2.0).abs() < 1e-8);
        let modulated = solve_flows(
            &net,
            &assumptions,
            &BTreeMap::from([("valve-a".into(), 0.0)]),
        )
        .unwrap();
        assert!(modulated.edge_flows_kg_s["a1"].abs() < 1e-8);
        assert!(modulated.edge_flows_kg_s["pump-out"] < open.edge_flows_kg_s["pump-out"]);
        assert!((modulated.edge_flows_kg_s["pump-out"] - 1.4).abs() < 1e-8);
        assert!((modulated.edge_flows_kg_s["b1"] - 1.4).abs() < 1e-8);
        let stopped = solve_flows(
            &net,
            &assumptions,
            &BTreeMap::from([("valve-a".into(), 0.0), ("valve-b".into(), 0.0)]),
        )
        .unwrap();
        assert!(stopped.edge_flows_kg_s.values().all(|q| q.abs() < 1e-8));
        assert!(open.max_mass_residual_kg_s < 1e-8 && modulated.max_mass_residual_kg_s < 1e-8);
    }

    #[test]
    fn independent_pump_loops_keep_finite_rated_flows() {
        let mut p1 = node("p1", None);
        p1.medium = FlowMedium::Water;
        p1.template = "pump".into();
        let mut p2 = node("p2", None);
        p2.medium = FlowMedium::Water;
        p2.template = "pump".into();
        let mut a = node("a", None);
        a.medium = FlowMedium::Water;
        let mut b = node("b", None);
        b.medium = FlowMedium::Water;
        let mut edges = vec![
            edge("1a", "p1", "a"),
            edge("1b", "a", "p1"),
            edge("2a", "p2", "b"),
            edge("2b", "b", "p2"),
        ];
        for e in &mut edges {
            e.medium = FlowMedium::Water;
        }
        let net = Network {
            nodes: vec![p1, p2, a, b],
            edges,
        };
        let assumptions = FlowAssumptions {
            pump_rated_flows_kg_s: BTreeMap::from([("p1".into(), 1.0), ("p2".into(), 2.0)]),
            ..Default::default()
        };
        let solved = solve_flows(&net, &assumptions, &BTreeMap::new()).unwrap();
        assert!((solved.edge_flows_kg_s["1a"] - 1.0).abs() < 1e-9);
        assert!((solved.edge_flows_kg_s["2a"] - 2.0).abs() < 1e-9);
    }

    #[test]
    fn signed_explicit_pump_head_preserves_reverse_edge_flow() {
        let mut pump = node("pump", None);
        pump.medium = FlowMedium::Water;
        pump.template = "pump".into();
        let mut coil = node("coil", None);
        coil.medium = FlowMedium::Water;
        let mut edges = vec![
            edge("forward", "pump", "coil"),
            edge("return", "coil", "pump"),
        ];
        for e in &mut edges {
            e.medium = FlowMedium::Water;
        }
        let net = Network {
            nodes: vec![pump, coil],
            edges,
        };
        let assumptions = FlowAssumptions {
            pump_heads: BTreeMap::from([("pump".into(), -1.0)]),
            ..Default::default()
        };
        let solved = solve_flows(&net, &assumptions, &BTreeMap::new()).unwrap();
        assert!(solved.edge_flows_kg_s["forward"] < 0.0);
        assert!(solved.edge_flows_kg_s["return"] < 0.0);
        assert!(solved.max_mass_residual_kg_s < 1e-10);
    }
}

#[cfg(test)]
mod graph_extraction_tests {
    use super::super::*;
    const S223_NS: &str = "http://data.ashrae.org/standard223#";
    fn fixture() -> ProjectDocument {
        pid_model::parse(include_str!("../../../../../examples/single-duct-vav.json")).unwrap()
    }

    #[test]
    fn extracts_verified_air_and_water_edges_from_compiled_graph() {
        let project = fixture();
        let graph = pid_model::compile(&project).unwrap();
        let result = derive_network(&project, &graph).unwrap();
        assert!(result.edges.iter().any(|e| e.medium == FlowMedium::Air));
        assert!(result.edges.iter().any(|e| e.medium == FlowMedium::Water));
        assert!(result
            .nodes
            .iter()
            .any(|n| n.boundary_roles.iter().any(|r| r == "outdoor-air")));
    }

    #[test]
    fn graph_only_extra_endpoint_or_connection_is_rejected() {
        let project = fixture();
        let graph = pid_model::compile(&project).unwrap();
        let c = &project.connections[0];
        let connection = format!("{}{}", crate::topology::graph::base(&project), c.id);
        let bogus = "urn:test:extra-endpoint";
        graph
            .add_iri(&connection, &format!("{S223_NS}connectsAt"), bogus)
            .unwrap();
        assert!(derive_network(&project, &graph)
            .unwrap_err()
            .iter()
            .any(|d| d.code == "GraphConnectionMismatch"));

        let graph = pid_model::compile(&project).unwrap();
        let extra = format!(
            "{}graph-only-connection",
            crate::topology::graph::base(&project)
        );
        graph
            .add_iri(
                &extra,
                "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                &format!("{S223_NS}Connection"),
            )
            .unwrap();
        assert!(derive_network(&project, &graph)
            .unwrap_err()
            .iter()
            .any(|d| d.code == "GraphConnectionMismatch"));

        let graph = pid_model::compile(&project).unwrap();
        graph
            .add_iri(
                "urn:pid:reference-vav:entity:fan",
                "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                &format!("{S223_NS}Pump"),
            )
            .unwrap();
        assert!(derive_network(&project, &graph)
            .unwrap_err()
            .iter()
            .any(|d| d.code == "GraphComponentMismatch"));
    }
}

#[cfg(test)]
mod observation_resolution_tests {
    use super::super::*;
    use s223_rdf::Graph;
    fn fixture() -> ProjectDocument {
        pid_model::parse(include_str!("../../../../../examples/single-duct-vav.json")).unwrap()
    }
    fn inputs(project: &ProjectDocument, graph: &Graph, property: &str) -> (FlowMedium, String) {
        let network = derive_network(project, graph).unwrap();
        let function = &project.function_blocks[0];
        resolve_measurement_node(project, graph, &network, function, property).unwrap()
    }

    #[test]
    fn ahu_supply_measurement_resolves_the_declared_fan_outlet_leaf() {
        let project = fixture();
        let graph = pid_model::compile(&project).unwrap();
        assert_eq!(
            inputs(&project, &graph, "supply-temp"),
            (FlowMedium::Air, "fan".into())
        );
        assert_ne!("fan", "vav-terminal");
    }

    #[test]
    fn direct_junction_and_connectionpoint_observations_resolve_unambiguously() {
        let mut project = fixture();
        project
            .properties
            .iter_mut()
            .find(|p| p.id == "supply-temp")
            .unwrap()
            .owner = "mixing-box".into();
        let graph = pid_model::compile(&project).unwrap();
        assert_eq!(
            inputs(&project, &graph, "supply-temp"),
            (FlowMedium::Air, "mixing-box".into())
        );

        project
            .properties
            .iter_mut()
            .find(|p| p.id == "supply-temp")
            .unwrap()
            .owner = "coil".into();
        let mut graph = pid_model::compile(&project).unwrap();
        let sensor = format!("{}sensor", crate::topology::graph::base(&project));
        let predicate = format!("{}hasObservationLocation", s223_rdf::S223_NS);
        let remove = graph
            .store()
            .iter()
            .filter_map(Result::ok)
            .filter(|q| {
                q.subject.to_string() == format!("<{sensor}>") && q.predicate.as_str() == predicate
            })
            .collect::<Vec<_>>();
        assert_eq!(remove.len(), 1);
        for q in &remove {
            graph.store_mut().remove(q).unwrap();
        }
        let cp = crate::topology::graph::port_iri(&project, "coil", "water-in");
        graph.add_iri(&sensor, &predicate, &cp).unwrap();
        assert_eq!(
            inputs(&project, &graph, "supply-temp"),
            (FlowMedium::Water, "coil".into())
        );
    }

    #[test]
    fn dual_medium_component_owner_without_connectionpoint_is_rejected() {
        let mut project = fixture();
        project
            .properties
            .iter_mut()
            .find(|p| p.id == "supply-temp")
            .unwrap()
            .owner = "coil".into();
        let graph = pid_model::compile(&project).unwrap();
        let network = derive_network(&project, &graph).unwrap();
        let error = resolve_measurement_node(
            &project,
            &graph,
            &network,
            &project.function_blocks[0],
            "supply-temp",
        )
        .unwrap_err();
        assert!(error
            .iter()
            .any(|d| d.code == "AmbiguousObservationLocation"));
    }
}
