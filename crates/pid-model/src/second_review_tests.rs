use super::*;
fn reference() -> ProjectDocument {
    parse(include_str!("../../../examples/single-duct-vav.json")).unwrap()
}
fn asks(graph: &s223_rdf::Graph, pattern: &str) -> bool {
    matches!(
        graph.query(&format!(
            "PREFIX s223:<{}> ASK {{{pattern}}}",
            s223_rdf::S223_NS
        )),
        Ok(s223_rdf::QueryResults::Boolean(true))
    )
}
#[test]
fn standard_media_roles_and_commensurate_deadbands_are_accepted_without_air_assumptions() {
    let mut doc = reference();
    let valve = doc.equipment.iter_mut().find(|e| e.id == "valve").unwrap();
    for port in &mut valve.ports {
        port.medium = "water".into();
        port.semantic_role = Some("Role-Supply".into());
        assert_eq!(port.air_role(), None);
    }
    let mut delta = doc
        .properties
        .iter()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap()
        .clone();
    delta.id = "temperature-difference".into();
    delta.quantity_kind = "http://qudt.org/vocab/quantitykind/TemperatureDifference".into();
    delta.unit = "http://qudt.org/vocab/unit/K".into();
    doc.properties.push(delta);
    let measured = doc
        .properties
        .iter_mut()
        .find(|p| p.id == "supply-temp")
        .unwrap();
    measured.deadband = Some("temperature-difference".into());
    measured.aspects = Some(vec!["Binary-Position".into()]);
    doc.properties
        .iter_mut()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap()
        .quantity_kind = "http://qudt.org/vocab/quantitykind/ThermodynamicTemperature".into();
    assert!(
        validate(&doc).iter().all(|d| d.severity != Severity::Error),
        "{:?}",
        validate(&doc)
    );
    let graph = compile(&doc).unwrap();
    assert!(asks(
        &graph,
        "<urn:pid:reference-vav:port:valve:water-out> s223:hasRole s223:Role-Supply"
    ));
    assert!(s223_model::media_compatible("water", "chilled-water"));
    assert!(!s223_model::media_compatible("hot-water", "chilled-water"));
    doc.properties
        .iter_mut()
        .find(|p| p.id == "temperature-difference")
        .unwrap()
        .unit = "http://qudt.org/vocab/unit/PA".into();
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "InvalidPropertyRelation"));
}
#[test]
fn optional_zone_interfaces_require_an_explicit_authored_choice() {
    let mut doc = reference();
    doc.equipment
        .iter_mut()
        .find(|e| e.id == "zone-air-space")
        .unwrap()
        .ports
        .iter_mut()
        .find(|p| p.id == "exhaust-out")
        .unwrap()
        .is_optional = None;
    let graph = compile(&doc).unwrap();
    assert!(!asks(&graph,"?owner s223:hasOptionalConnectionPoint <urn:pid:reference-vav:port:zone-air-space:exhaust-out>"));
    doc.equipment
        .iter_mut()
        .find(|e| e.id == "zone-air-space")
        .unwrap()
        .ports
        .iter_mut()
        .find(|p| p.id == "exhaust-out")
        .unwrap()
        .is_optional = Some(true);
    let graph = compile(&doc).unwrap();
    assert!(asks(&graph,"?owner s223:hasOptionalConnectionPoint <urn:pid:reference-vav:port:zone-air-space:exhaust-out>"));
    let projected = project_graph(&graph, None).unwrap();
    assert_eq!(
        projected
            .document
            .equipment
            .iter()
            .find(|e| e.id == "zone-air-space")
            .unwrap()
            .ports
            .iter()
            .find(|p| p.id == "exhaust-out")
            .unwrap()
            .is_optional,
        Some(true)
    );
}
#[test]
fn actual_heat_exchanger_pairs_and_equipment_roles_are_emitted_and_projected() {
    let mut doc = reference();
    for id in ["air-heat-exchanger", "radiator"] {
        let template = s223_model::equipment_catalog()
            .into_iter()
            .find(|t| t.id == id)
            .unwrap();
        let ports = template
            .ports
            .iter()
            .map(|p| serde_json::json!({"id":p.id,"medium":p.medium,"role":p.role,"pairedWith":template.paired_ports.iter().find_map(|pair|if pair[0]==p.id {Some(pair[1].clone())} else if pair[1]==p.id {Some(pair[0].clone())}else{None})}))
            .collect::<Vec<_>>();
        doc.equipment.push(serde_json::from_value(serde_json::json!({"id":id,"name":id,"template":id,"layout":{"x":0,"y":0},"brickContainer":null,"ports":ports,"roles":template.equipment_roles})).unwrap());
    }
    let graph = compile(&doc).unwrap();
    assert!(asks(
        &graph,
        "<urn:pid:reference-vav:entity:radiator> s223:hasRole s223:Role-Heating"
    ));
    assert!(asks(&graph,"<urn:pid:reference-vav:port:air-heat-exchanger:air-1-in> s223:pairedConnectionPoint <urn:pid:reference-vav:port:air-heat-exchanger:air-1-out>"));
    for equipment in &mut doc.equipment {
        if equipment.id == "radiator" {
            equipment.roles = None;
        }
        if equipment.id == "air-heat-exchanger" {
            for port in &mut equipment.ports {
                port.paired_with = None;
            }
        }
    }
    let cleared = compile(&doc).unwrap();
    assert!(!asks(
        &cleared,
        "<urn:pid:reference-vav:entity:radiator> s223:hasRole s223:Role-Heating"
    ));
    assert!(!asks(&cleared,"<urn:pid:reference-vav:port:air-heat-exchanger:air-1-in> s223:pairedConnectionPoint ?other"));
    let p = project_graph(&graph, None).unwrap();
    let exchanger = p
        .document
        .equipment
        .iter()
        .find(|e| e.id == "air-heat-exchanger")
        .unwrap();
    assert_eq!(
        exchanger
            .ports
            .iter()
            .find(|p| p.id == "air-1-in")
            .unwrap()
            .paired_with
            .as_deref(),
        Some("air-1-out")
    );
}
