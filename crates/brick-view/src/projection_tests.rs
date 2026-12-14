use super::*;
use std::collections::BTreeSet;

fn example(text: &str) -> (ProjectDocument, Graph) {
    let document = pid_model::parse(text).unwrap();
    let graph = pid_model::compile(&document).unwrap();
    (document, graph)
}

#[test]
fn properties_are_located_points_with_units_and_preserved_source_identity() {
    let (_, graph) = example(include_str!("../../../examples/single-duct-vav.json"));
    let artifact = generate_graph(&graph).unwrap();
    let measured = artifact
        .points
        .iter()
        .find(|p| p.source_id.ends_with(":supply-temp"))
        .unwrap();
    assert_eq!(
        measured.class_iri,
        format!("{BRICK_NS}Supply_Air_Temperature_Sensor")
    );
    assert_eq!(
        measured.unit.as_deref(),
        Some("http://qudt.org/vocab/unit/DEG_C")
    );
    assert!(measured
        .source_ids
        .iter()
        .any(|s| s.ends_with(":ahu:supply-air-out")));
    assert!(measured.owner_ids.iter().any(|s| s.ends_with(":ahu")));
    let setpoint = artifact
        .points
        .iter()
        .find(|p| p.source_id.ends_with(":supply-temp-setpoint"))
        .unwrap();
    assert_eq!(setpoint.role, "setpoint");
    assert_eq!(
        setpoint.class_iri,
        format!("{BRICK_NS}Supply_Air_Temperature_Setpoint")
    );
    assert!(artifact
        .points
        .iter()
        .any(|p| p.role == "command" && p.class_iri.ends_with("Valve_Position_Command")));
    let exported = Graph::new().unwrap();
    exported.load_turtle(&artifact.turtle).unwrap();
    assert!(matches!(exported.query(&format!("ASK {{ <{}> <{BRICK_NS}hasPoint> <{}> . <{}> <{BRICK_NS}hasUnit> <http://qudt.org/vocab/unit/DEG_C> }}", measured.owner_ids[0], measured.source_id, measured.source_id)).unwrap(), QueryResults::Boolean(true)));
    for relation in &artifact.relationships {
        if relation.predicate_iri == format!("{BRICK_NS}hasPart") {
            assert!(artifact
                .entities
                .iter()
                .any(|e| e.source_id == relation.target_id && e.kind == EntityKind::Equipment));
        }
    }
    assert!(!artifact
        .relationships
        .iter()
        .any(|r| r.predicate_iri.ends_with("hasPart") && r.target_id.ends_with(":sensor")));
}

#[test]
fn ahu_feeds_vav_feeds_expected_zones_in_both_examples() {
    for source in [
        include_str!("../../../examples/single-duct-vav.json"),
        include_str!("../../../examples/branched-air-water.json"),
    ] {
        let (document, graph) = example(source);
        let artifact = generate_graph(&graph).unwrap();
        let exported = Graph::new().unwrap();
        exported.load_turtle(&artifact.turtle).unwrap();
        let QueryResults::Solutions(rows) = exported.query(&format!("SELECT DISTINCT ?zone WHERE {{ ?ahu a <{BRICK_NS}AHU> ; <{BRICK_NS}feeds>+ ?zone . ?zone a <{REC_NS}Zone> }}")).unwrap() else { panic!("expected rows") };
        let zones: BTreeSet<_> = rows.map(|r| r.unwrap()[0].to_string()).collect();
        let expected: BTreeSet<_> = document
            .equipment
            .iter()
            .filter(|e| e.template == "zone-air-space")
            .map(|e| format!("<urn:pid:{}:entity:{}>", document.project.id, e.id))
            .collect();
        assert_eq!(zones, expected);
        assert!(artifact
            .relationships
            .iter()
            .any(|r| r.source_id.ends_with(":ahu")
                && r.target_id.ends_with(":vav")
                && r.predicate_iri.ends_with("feeds")));
        assert!(artifact
            .relationships
            .iter()
            .any(|r| r.source_id.ends_with(":vav")
                && r.target_id.ends_with(":zone-air-space")
                && r.predicate_iri.ends_with("feeds")));
        for relation in artifact
            .relationships
            .iter()
            .filter(|r| r.predicate_iri.ends_with("feeds"))
        {
            assert!(!artifact
                .relationships
                .iter()
                .any(|r| r.predicate_iri == relation.predicate_iri
                    && r.source_id == relation.target_id
                    && r.target_id == relation.source_id));
        }
    }
}

#[test]
fn graph_only_generation_ignores_project_hints_and_embedded_project_json() {
    let (mut document, graph) = example(include_str!("../../../examples/single-duct-vav.json"));
    let expected = generate_graph(&graph).unwrap();
    document.project.id = "unrelated-project".into();
    document.equipment.clear();
    document.properties.clear();
    document.sensors.clear();
    assert_eq!(generate(&graph, &document).unwrap(), expected);
    for quad in graph.store().iter() {
        let quad = quad.unwrap();
        if quad.predicate.as_str() == format!("{}sourceProject", pid_model::APP_NS) {
            graph.store().remove(&quad).unwrap();
        }
    }
    assert_eq!(generate_graph(&graph).unwrap(), expected);
}

#[test]
fn imported_non_pid_iris_remain_the_actual_brick_resource_ids() {
    let graph = Graph::new().unwrap();
    graph.load_turtle("@prefix s:<http://data.ashrae.org/standard223#>. @prefix q:<http://qudt.org/schema/qudt/>. <https://example.test/F1> a s:Fan; s:hasProperty <https://example.test/T1>. <https://example.test/T1> a s:QuantifiableObservableProperty; q:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>; q:hasUnit <http://qudt.org/vocab/unit/DEG_C>.").unwrap();
    let artifact = generate_graph(&graph).unwrap();
    assert!(artifact
        .entities
        .iter()
        .any(|e| e.source_id == "https://example.test/F1"));
    assert_eq!(artifact.points[0].source_id, "https://example.test/T1");
    assert!(!artifact.turtle.contains("urn:pid:"));
}

#[test]
fn binary_fan_command_uses_start_stop_instead_of_continuous_speed() {
    let graph = Graph::new().unwrap();
    graph.load_turtle("@prefix s:<http://data.ashrae.org/standard223#>. @prefix q:<http://qudt.org/schema/qudt/>. <urn:test:fan> a s:Fan; s:hasProperty <urn:test:start>, <urn:test:speed>. <urn:test:start> a s:EnumeratedActuatableProperty; s:hasEnumerationKind s:Binary-OnOff. <urn:test:speed> a s:QuantifiableActuatableProperty; q:hasQuantityKind <http://qudt.org/vocab/quantitykind/DimensionlessRatio>.").unwrap();
    let artifact = generate_graph(&graph).unwrap();
    assert_eq!(
        artifact
            .points
            .iter()
            .find(|p| p.source_id == "urn:test:start")
            .unwrap()
            .class_iri,
        format!("{BRICK_NS}Start_Stop_Command")
    );
    assert_eq!(
        artifact
            .points
            .iter()
            .find(|p| p.source_id == "urn:test:speed")
            .unwrap()
            .class_iri,
        format!("{BRICK_NS}Fan_Speed_Command")
    );
}

#[test]
fn compatible_water_service_subclasses_preserve_directed_feeds() {
    let graph = Graph::new().unwrap();
    graph.load_turtle("@prefix s:<http://data.ashrae.org/standard223#>. <urn:test:a> a s:Pump; s:hasConnectionPoint <urn:test:out>. <urn:test:b> a s:Pump; s:hasConnectionPoint <urn:test:in>. <urn:test:out> a s:OutletConnectionPoint; s:hasMedium s:Fluid-Water. <urn:test:in> a s:InletConnectionPoint; s:hasMedium s:Water-ChilledWater. <urn:test:pipe> a s:Connection; s:hasMedium s:Water-ChilledWater; s:connectsAt <urn:test:out>, <urn:test:in>.").unwrap();
    let artifact = generate_graph(&graph).unwrap();
    assert!(artifact
        .relationships
        .iter()
        .any(|r| r.source_id == "urn:test:a"
            && r.target_id == "urn:test:b"
            && r.predicate_iri == format!("{BRICK_NS}feeds")));
}

#[test]
fn imported_hvac_zone_preset_requires_the_actual_hvac_domain() {
    for (domain, expected_class, invalid) in [
        ("Domain-HVAC", "HVACZone", false),
        ("Domain-Lighting", "Zone", true),
    ] {
        let graph = Graph::new().unwrap();
        graph.load_turtle(&format!(
            "@prefix s:<http://data.ashrae.org/standard223#>. <urn:test:zone> a s:Zone; s:hasDomain s:{domain}; <{}authoredBrickClass> <{REC_NS}HVACZone>.",
            pid_model::APP_NS
        )).unwrap();
        let artifact = generate_graph(&graph).unwrap();
        assert_eq!(
            artifact.entities[0].class_iri,
            format!("{REC_NS}{expected_class}")
        );
        assert_eq!(
            artifact
                .diagnostics
                .iter()
                .any(|d| d.code == "InvalidBrickPreset"),
            invalid
        );
        assert_eq!(artifact.entities[0].source_id, "urn:test:zone");
    }
}

#[test]
fn points_use_physical_junction_and_actuated_equipment_owners_not_systems() {
    let graph = Graph::new().unwrap();
    graph.load_turtle(
        "@prefix s:<http://data.ashrae.org/standard223#>.
         @prefix q:<http://qudt.org/schema/qudt/>.
         <urn:test:system> a s:System; s:hasProperty <urn:test:system-point>.
         <urn:test:system-point> a s:QuantifiableObservableProperty.
         <urn:test:ahu> a s:AirHandlingUnit; s:contains <urn:test:junction>.
         <urn:test:junction> a s:Junction; s:hasConnectionPoint <urn:test:mixed>.
         <urn:test:mixed> a s:OutletConnectionPoint; s:hasProperty <urn:test:mixed-temperature>.
         <urn:test:mixed-temperature> a s:QuantifiableObservableProperty; q:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>.
         <urn:test:actuator> a s:Actuator; s:actuates <urn:test:valve>; s:actuatedByProperty <urn:test:command>.
         <urn:test:valve> a s:TwoWayValve.
         <urn:test:command> a s:QuantifiableActuatableProperty."
    ).unwrap();
    let artifact = generate_graph(&graph).unwrap();
    let owners = |id: &str| {
        &artifact
            .points
            .iter()
            .find(|p| p.source_id == id)
            .unwrap()
            .owner_ids
    };
    assert!(owners("urn:test:system-point").is_empty());
    assert_eq!(owners("urn:test:mixed-temperature"), &vec!["urn:test:ahu"]);
    assert_eq!(owners("urn:test:command"), &vec!["urn:test:valve"]);
    assert_eq!(
        artifact
            .points
            .iter()
            .find(|p| p.source_id == "urn:test:command")
            .unwrap()
            .class_iri,
        format!("{BRICK_NS}Valve_Command")
    );
    assert!(!artifact
        .relationships
        .iter()
        .any(|r| r.source_id == "urn:test:system" && r.predicate_iri.ends_with("hasPoint")));
}

#[test]
fn broader_equipment_mappings_and_vav_use_semantics_without_template_markers() {
    for (source, target) in [
        ("Valve", "Valve"),
        ("TerminalUnit", "Terminal_Unit"),
        ("Radiator", "Radiator"),
        ("Battery", "Battery"),
        ("Motor", "Motor"),
        ("ChilledBeam", "Chilled_Beam"),
        ("ElectricityMeter", "Electrical_Meter"),
        ("AirHeatExchanger", "Heat_Exchanger"),
        ("HydronicHeatExchanger", "Heat_Exchanger"),
    ] {
        let graph = Graph::new().unwrap();
        graph
            .load_turtle(&format!(
                "<urn:test:asset> a <http://data.ashrae.org/standard223#{source}>."
            ))
            .unwrap();
        let artifact = generate_graph(&graph).unwrap();
        assert_eq!(
            artifact.entities[0].class_iri,
            format!("{BRICK_NS}{target}")
        );
    }
    let graph = Graph::new().unwrap();
    graph.load_turtle("@prefix s:<http://data.ashrae.org/standard223#>. <urn:test:vav> a s:SingleDuctTerminal; s:contains <urn:test:damper>. <urn:test:damper> a s:Damper.").unwrap();
    let artifact = generate_graph(&graph).unwrap();
    assert_eq!(
        artifact
            .entities
            .iter()
            .find(|e| e.source_id == "urn:test:vav")
            .unwrap()
            .class_iri,
        format!("{BRICK_NS}VAV")
    );
    let fixed = Graph::new().unwrap();
    fixed
        .load_turtle("<urn:test:cav> a <http://data.ashrae.org/standard223#SingleDuctTerminal>.")
        .unwrap();
    assert_eq!(
        generate_graph(&fixed).unwrap().entities[0].class_iri,
        format!("{BRICK_NS}Terminal_Unit")
    );
}

#[test]
fn spatial_parts_remain_distinct_from_the_hvac_zone_that_groups_them() {
    let graph = Graph::new().unwrap();
    graph
        .load_turtle(
            "@prefix s:<http://data.ashrae.org/standard223#>.
        <urn:test:building> a s:PhysicalSpace; s:encloses <urn:test:room>.
        <urn:test:room> a s:PhysicalSpace; s:hasDomainSpace <urn:test:air>.
        <urn:test:air> a s:DomainSpace; s:hasDomain s:Domain-HVAC.
        <urn:test:zone> a s:Zone; s:hasDomain s:Domain-HVAC; s:hasMember <urn:test:air>.",
        )
        .unwrap();
    let artifact = generate_graph(&graph).unwrap();
    let class = |id: &str| {
        &artifact
            .entities
            .iter()
            .find(|e| e.source_id == id)
            .unwrap()
            .class_iri
    };
    assert_eq!(class("urn:test:zone"), &format!("{REC_NS}HVACZone"));
    assert_eq!(class("urn:test:air"), &format!("{REC_NS}Zone"));
    let exported = Graph::new().unwrap();
    exported.load_turtle(&artifact.turtle).unwrap();
    let QueryResults::Solutions(rows) = exported
        .query(&format!(
            "SELECT ?resource WHERE {{ ?resource a <{REC_NS}HVACZone> }}"
        ))
        .unwrap()
    else {
        panic!("expected rows")
    };
    let hvac_zones: BTreeSet<_> = rows.map(|row| row.unwrap()[0].to_string()).collect();
    assert_eq!(hvac_zones, BTreeSet::from(["<urn:test:zone>".to_string()]));
    assert!(artifact.entities.iter().any(|entity| {
        entity.source_id == "urn:test:zone" && entity.class_iri == format!("{REC_NS}HVACZone")
    }));
    for (parent, child) in [("building", "room"), ("room", "air")] {
        assert!(artifact
            .relationships
            .iter()
            .any(|r| r.source_id == format!("urn:test:{parent}")
                && r.target_id == format!("urn:test:{child}")
                && r.predicate_iri == format!("{REC_NS}hasPart")));
        assert!(artifact
            .relationships
            .iter()
            .any(|r| r.source_id == format!("urn:test:{child}")
                && r.target_id == format!("urn:test:{parent}")
                && r.predicate_iri == format!("{REC_NS}isPartOf")));
    }
    assert!(artifact
        .relationships
        .iter()
        .any(|r| r.source_id == "urn:test:zone"
            && r.target_id == "urn:test:air"
            && r.predicate_iri == format!("{REC_NS}includes")));
    assert_eq!(
        artifact
            .relationships
            .iter()
            .filter(
                |r| r.source_id == "urn:test:air" && r.predicate_iri == format!("{REC_NS}isPartOf")
            )
            .count(),
        1
    );
}

#[test]
fn actual_plant_domain_grouping_keeps_a_single_physical_parent() {
    for source in [
        include_str!("../../../examples/chilled-water-plant.json"),
        include_str!("../../../examples/hot-water-plant.json"),
    ] {
        let project = pid_model::parse(source).unwrap();
        let artifact = generate_graph(&pid_model::compile(&project).unwrap()).unwrap();
        let id = |local: &str| format!("urn:pid:{}:entity:{local}", project.project.id);
        assert_eq!(
            artifact
                .entities
                .iter()
                .find(|e| e.source_id == id("space"))
                .unwrap()
                .class_iri,
            format!("{REC_NS}Zone")
        );
        assert_eq!(
            artifact
                .entities
                .iter()
                .find(|entity| entity.source_id == id("hvac-zone"))
                .unwrap()
                .class_iri,
            format!("{REC_NS}HVACZone")
        );
        let parents: Vec<_> = artifact
            .relationships
            .iter()
            .filter(|r| {
                r.source_id == id("space") && r.predicate_iri == format!("{REC_NS}isPartOf")
            })
            .map(|r| r.target_id.clone())
            .collect();
        assert_eq!(parents, vec![id("room")]);
        assert!(artifact
            .relationships
            .iter()
            .any(|r| r.source_id == id("hvac-zone")
                && r.target_id == id("space")
                && r.predicate_iri == format!("{REC_NS}includes")));
        let directory = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/brick-spatial-source");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(
            directory.join(format!("{}.ttl", project.project.id)),
            &artifact.turtle,
        )
        .unwrap();
    }
}
