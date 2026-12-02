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
    let rules = generate(&graph, &project).unwrap();
    assert_eq!(rules.rules.len(), 1);
    assert!(rules.diagnostics.is_empty());
    let system = format!("urn:pid:{}:entity:ahu", project.project.id);
    graph
        .store_mut()
        .remove(&Quad::new(
            NamedNode::new(system).unwrap(),
            NamedNode::new(format!("{}hasBoundaryConnectionPoint", s223_rdf::S223_NS)).unwrap(),
            NamedNode::new(format!("urn:pid:{}:port:fan:air-out", project.project.id)).unwrap(),
            GraphName::DefaultGraph,
        ))
        .unwrap();
    let unavailable = generate(&graph, &project).unwrap();
    assert!(unavailable.rules.is_empty());
    assert!(unavailable
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "FddMissingAirHandlingUnit"));
}
#[cfg(test)]
mod generation_tests {
    use super::*;
    #[test]
    fn graph_topology_binds_rule_and_reports_missing_prerequisites() {
        let project = pid_model::parse(include_str!(
            "../../../examples/physical-air-handler-legacy.json"
        ))
        .unwrap();
        let graph = pid_model::compile(&project).unwrap();
        let generated = generate(&graph, &project).unwrap();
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
        let unavailable = generate(&empty, &project).unwrap();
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
        let project = pid_model::parse(include_str!(
            "../../../examples/physical-air-handler-legacy.json"
        ))
        .unwrap();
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
        let disconnected = generate(&graph, &project).unwrap();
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
                "http://qudt.org/vocab/unit/DEG_F",
            )
            .unwrap();
        let wrong_unit = generate(&graph, &project).unwrap();
        assert!(wrong_unit.rules.is_empty());
        assert!(wrong_unit
            .diagnostics
            .iter()
            .any(|d| d.code == "FddMissingTemperatureObservation"));
    }
}
