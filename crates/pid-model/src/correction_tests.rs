use super::*;
fn reference() -> ProjectDocument {
    parse(include_str!("../../../examples/single-duct-vav.json")).unwrap()
}
fn ask(graph: &s223_rdf::Graph, pattern: &str) -> bool {
    matches!(graph.query(&format!("PREFIX s223: <http://data.ashrae.org/standard223#> PREFIX app: <{APP_NS}> ASK {{ {pattern} }}")).unwrap(), s223_rdf::QueryResults::Boolean(true))
}
#[test]
fn standards_default_graph_and_application_dataset_have_separate_boundaries() {
    let doc = reference();
    let graph = compile(&doc).unwrap();
    assert!(!ask(
        &graph,
        "?s ?p ?o . FILTER(STRSTARTS(STR(?p), 'urn:ace:s223-portal:'))"
    ));
    assert!(!ask(&graph, "?s s223:cnx ?o"));
    assert!(ask(
        &graph,
        "GRAPH app:application { ?s app:sourceProject ?source }"
    ));
    assert!(ask(&graph, "?port s223:hasRole s223:Role-Supply"));
    assert!(ask(&graph, "<urn:pid:reference-vav:entity:supply-temp> s223:hasSetpoint <urn:pid:reference-vav:entity:supply-temp-setpoint>"));
    assert!(ask(
        &graph,
        "<urn:pid:reference-vav:entity:ahu-controller> a s223:Controller; s223:executes ?function . ?function a s223:Function"
    ));
    assert!(!ask(
        &graph,
        "?system s223:hasBoundaryConnectionPoint ?cp . ?connection s223:connectsAt ?cp"
    ));
    assert!(ask(&graph, "?coil a s223:CoolingCoil"));
    assert!(ask(&graph, "?port s223:hasMedium s223:Water-ChilledWater"));
    let dataset = graph.to_trig().unwrap();
    let imported = import_turtle(&dataset);
    assert!(
        imported.diagnostics.is_empty(),
        "{:?}",
        imported.diagnostics
    );
    assert_eq!(
        stable_json(&doc).unwrap(),
        stable_json(&imported.project.unwrap()).unwrap()
    );
    assert!(import_turtle(&graph.to_turtle().unwrap())
        .project
        .unwrap()
        .rdf_source
        .is_some());
}
#[test]
fn connected_and_interior_ports_are_not_dangling_system_boundaries() {
    let mut doc = reference();
    let edge = doc.connections[0].from.clone();
    doc.equipment
        .iter_mut()
        .find(|e| e.id == edge.equipment)
        .unwrap()
        .ports
        .iter_mut()
        .find(|p| p.id == edge.port)
        .unwrap()
        .is_boundary = Some(true);
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "InvalidSystemBoundaryConnectionPoint"));
}
#[test]
fn property_relations_require_real_compatible_targets_and_emit_deadbands() {
    let mut doc = reference();
    let measured = doc
        .properties
        .iter_mut()
        .find(|p| p.id == "supply-temp")
        .unwrap();
    measured.setpoint = Some("missing".into());
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "InvalidPropertyRelation"));
    measured_fix(&mut doc);
    let mut deadband = doc
        .properties
        .iter()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap()
        .clone();
    deadband.id = "supply-deadband".into();
    deadband.name = "Supply temperature deadband".into();
    deadband.value = Some("0.5".into());
    doc.properties.push(deadband);
    doc.properties
        .iter_mut()
        .find(|p| p.id == "supply-temp-setpoint")
        .unwrap()
        .deadband = Some("supply-deadband".into());
    assert!(ask(
        &compile(&doc).unwrap(),
        "?setpoint s223:hasDeadband <urn:pid:reference-vav:entity:supply-deadband>"
    ));
}
fn measured_fix(doc: &mut ProjectDocument) {
    doc.properties
        .iter_mut()
        .find(|p| p.id == "supply-temp")
        .unwrap()
        .setpoint = Some("supply-temp-setpoint".into());
}
#[test]
fn old_air_boundary_labels_migrate_to_standard_roles_without_connected_qualifiers() {
    let mut value = serde_json::to_value(reference()).unwrap();
    let node = value["equipment"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|e| e["id"] == "ahu")
        .unwrap();
    let port = node["ports"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|p| p["id"] == "supply-air-out")
        .unwrap();
    port.as_object_mut().unwrap().remove("semanticRole");
    port["boundaryRole"] = serde_json::json!("supply-air");
    let migrated = parse(&migrate(&value.to_string()).unwrap()).unwrap();
    let port = migrated
        .equipment
        .iter()
        .find(|e| e.id == "ahu")
        .unwrap()
        .ports
        .iter()
        .find(|p| p.id == "supply-air-out")
        .unwrap();
    assert_eq!(port.semantic_role.as_deref(), Some("Role-Supply"));
    assert!(port.boundary_role.is_none());
    assert_ne!(port.is_boundary, Some(true));
}

#[test]
fn every_checked_in_project_fixture_migrates_without_losing_fields() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut checked = 0;
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let input = std::fs::read_to_string(&path).unwrap();
        let value: serde_json::Value = serde_json::from_str(&input).unwrap();
        if !value["schema"]
            .as_str()
            .is_some_and(|s| s.starts_with("pid-project-"))
        {
            continue;
        }
        let migrated = migrate(&input).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let project = parse(&migrated).unwrap();
        assert!(
            !validate(&project)
                .iter()
                .any(|d| d.severity == Severity::Error),
            "{}: {:?}",
            path.display(),
            validate(&project)
        );
        assert_eq!(migrated, migrate(&migrated).unwrap());
        checked += 1;
    }
    assert!(checked >= 5);
}
