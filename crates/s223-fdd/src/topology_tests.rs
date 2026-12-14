use super::*;
#[test]
fn logical_system_supply_measurement_selects_rule_without_aggregate_equipment() {
    use oxigraph::model::{GraphName, NamedNode, Quad};
    let project = pid_model::parse(include_str!(
        "../../../examples/system-only-air-handler.json"
    ))
    .unwrap();
    let mut graph = pid_model::compile(&project).unwrap();
    assert!(matches!(
        graph.query(&format!(
            "ASK {{ ?equipment a <{}AirHandlingUnit> }}",
            s223_rdf::S223_NS
        )),
        Ok(s223_rdf::QueryResults::Boolean(false))
    ));
    let rules = generate_instructional_graph(&graph).unwrap();
    assert_eq!(rules.rules.len(), 1);
    assert!(rules.diagnostics.is_empty());
    graph
        .store_mut()
        .remove(&Quad::new(
            NamedNode::new(format!("urn:pid:{}:port:fan:air-out", project.project.id)).unwrap(),
            NamedNode::new(format!("{}hasRole", s223_rdf::S223_NS)).unwrap(),
            NamedNode::new(format!("{}Role-Supply", s223_rdf::S223_NS)).unwrap(),
            GraphName::DefaultGraph,
        ))
        .unwrap();
    let unavailable = generate_instructional_graph(&graph).unwrap();
    assert!(unavailable.rules.is_empty());
    assert!(unavailable
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "FddMissingSupplyObservation"));
}
#[cfg(test)]
mod generation_tests {
    use super::*;
    #[test]
    fn graph_topology_binds_rule_and_reports_missing_prerequisites() {
        let project =
            pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
        let graph = pid_model::compile(&project).unwrap();
        let generated = generate_instructional_graph(&graph).unwrap();
        assert_eq!(generated.rules.len(), 1);
        assert_eq!(
            generated.rules[0].property_id,
            "urn:pid:reference-vav:entity:supply-temp"
        );
        assert_eq!(
            generated.rules[0].unit_iri,
            "http://qudt.org/vocab/unit/DEG_C"
        );
        let empty = s223_rdf::Graph::new().unwrap();
        let unavailable = generate_instructional_graph(&empty).unwrap();
        assert!(unavailable.rules.is_empty());
        assert!(unavailable
            .diagnostics
            .iter()
            .any(|d| d.code == "FddMissingCoil"));
    }
}

#[cfg(test)]
mod negative_topology_tests {
    use super::*;
    use oxigraph::model::{GraphName, NamedNode, Quad, Subject, Term};
    #[test]
    fn disconnected_coil_and_graph_unit_mismatch_do_not_generate_rules() {
        let project =
            pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
        let mut graph = pid_model::compile(&project).unwrap();
        for connection in &project.connections {
            let id = format!("urn:pid:{}:entity:{}", project.project.id, connection.id);
            graph
                .store_mut()
                .remove(&Quad::new(
                    Subject::NamedNode(NamedNode::new(&id).unwrap()),
                    NamedNode::new("http://www.w3.org/1999/02/22-rdf-syntax-ns#type").unwrap(),
                    Term::NamedNode(
                        NamedNode::new(format!("{}Connection", s223_rdf::S223_NS)).unwrap(),
                    ),
                    GraphName::DefaultGraph,
                ))
                .unwrap();
            for endpoint in [&connection.from, &connection.to] {
                let cp = format!(
                    "urn:pid:{}:port:{}:{}",
                    project.project.id, endpoint.equipment, endpoint.port
                );
                graph
                    .store_mut()
                    .remove(&Quad::new(
                        Subject::NamedNode(NamedNode::new(&id).unwrap()),
                        NamedNode::new(format!("{}connectsAt", s223_rdf::S223_NS)).unwrap(),
                        Term::NamedNode(NamedNode::new(cp).unwrap()),
                        GraphName::DefaultGraph,
                    ))
                    .unwrap();
            }
        }
        let disconnected = generate_instructional_graph(&graph).unwrap();
        assert!(disconnected.rules.is_empty());
        assert!(disconnected
            .diagnostics
            .iter()
            .any(|d| d.code == "FddDisconnectedCoil"));

        let mut graph = pid_model::compile(&project).unwrap();
        let property = NamedNode::new("urn:pid:reference-vav:entity:supply-temp").unwrap();
        graph
            .store_mut()
            .remove(&Quad::new(
                Subject::NamedNode(property.clone()),
                NamedNode::new("http://qudt.org/schema/qudt/hasUnit").unwrap(),
                Term::NamedNode(NamedNode::new("http://qudt.org/vocab/unit/DEG_C").unwrap()),
                GraphName::DefaultGraph,
            ))
            .unwrap();
        graph
            .add_iri(
                "urn:pid:reference-vav:entity:supply-temp",
                "http://qudt.org/schema/qudt/hasUnit",
                "http://qudt.org/vocab/unit/PA",
            )
            .unwrap();
        let wrong_unit = generate_instructional_graph(&graph).unwrap();
        assert!(wrong_unit.rules.is_empty());
        assert!(wrong_unit
            .diagnostics
            .iter()
            .any(|d| d.code == "FddMissingTemperatureObservation"));
    }
}

#[test]
fn shared_projection_keeps_afdd_source_bindings_equal_to_standalone_generation() {
    let document =
        pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap();
    let graph = pid_model::compile(&document).unwrap();
    let opaque = s223_rdf::Graph::new().unwrap();
    opaque
        .load_trig(&graph.to_trig().unwrap().replace(
            "urn:pid:apar-instrumented-ahu:",
            "https://example.test/opaque-assets/",
        ))
        .unwrap();
    let output = generate_graph(&opaque).unwrap();
    let standalone = guideline36::generate(&opaque).unwrap();
    assert!(!standalone.is_empty());
    assert_eq!(output.guideline36_instances, standalone);
    assert!(output.guideline36_instances.iter().all(|instance| instance
        .handler_id
        .starts_with("https://example.test/opaque-assets/")));
}
