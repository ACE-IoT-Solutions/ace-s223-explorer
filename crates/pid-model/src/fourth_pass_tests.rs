use super::*;
use editor::*;
fn ask(graph: &s223_rdf::Graph, body: &str) -> bool {
    matches!(graph.query(body), Ok(s223_rdf::QueryResults::Boolean(true)))
}
fn reference() -> ProjectDocument {
    parse(include_str!("../../../examples/single-duct-vav.json")).unwrap()
}
fn imported(input: &str) -> ProjectDocument {
    let result = import_turtle(input);
    result
        .project
        .unwrap_or_else(|| panic!("{:?}", result.diagnostics))
}
fn operation(doc: &ProjectDocument, op: EditorOperation) -> EditorChange {
    apply_operation(&EditorRequest {
        document: doc.clone(),
        operation: op,
    })
}
fn target(kind: EditorKind, id: &str) -> EditorTarget {
    EditorTarget {
        kind,
        id: id.into(),
        owner: None,
    }
}
fn usable(graph: &s223_rdf::Graph) {
    let report = s223_shacl::Engine::official()
        .unwrap()
        .validate_infer(graph)
        .unwrap();
    assert!(report.complete && report.applicable);
    assert!(
        !report
            .issues
            .iter()
            .any(|i| i.severity.ends_with("Violation")),
        "{:?}",
        report.issues
    );
}
#[test]
fn imported_connection_deletion_removes_actual_cnx_labels_and_keeps_model_valid() {
    let mut doc = imported(include_str!(
        "../../../verification/corpus/open223-g36-A-1.ttl"
    ));
    let connection = doc
        .connections
        .iter()
        .find(|c| c.id == "connection-3")
        .unwrap()
        .clone();
    let original = resource_iri(&doc, &connection.id);
    let result = operation(
        &doc,
        EditorOperation::Delete {
            target: target(EditorKind::Connection, &connection.id),
            cascade: false,
        },
    );
    assert!(result.applied, "{:?}", result.diagnostics);
    doc = result.document;
    let graph = compile(&doc).unwrap();
    assert!(!ask(
        &graph,
        &format!("ASK {{ {{ <{original}> ?p ?o }} UNION {{ ?s ?p <{original}> }} }}")
    ));
    usable(&graph);
}
#[test]
fn imported_addition_has_a_typed_system_and_cascade_never_claims_uncompilable_success() {
    let doc = imported(include_str!(
        "../../../verification/corpus/open223-g36-A-1.ttl"
    ));
    let result = operation(
        &doc,
        EditorOperation::Create {
            kind: EditorKind::Equipment,
            options: CreateOptions {
                template: Some("fan".into()),
                ..Default::default()
            },
        },
    );
    assert!(result.applied, "{:?}", result.diagnostics);
    let id = result.created.unwrap().id;
    let graph = compile(&result.document).unwrap();
    let subject = resource_iri(&result.document, &id);
    assert!(ask(
        &graph,
        &format!(
            "ASK {{ ?s a <{}System>; <{}hasMember> <{subject}> }}",
            s223_rdf::S223_NS,
            s223_rdf::S223_NS
        )
    ));
    let old = doc.equipment.iter().find(|e| !e.ports.is_empty()).unwrap();
    let result = operation(
        &doc,
        EditorOperation::Delete {
            target: target(EditorKind::Equipment, &old.id),
            cascade: true,
        },
    );
    assert!(result.applied, "{:?}", result.diagnostics);
    compile(&result.document).unwrap();
}
#[test]
fn unsupported_equipment_functions_and_unowned_properties_are_retained_but_do_not_lock_supported_content(
) {
    let source = compile(&reference()).unwrap().to_turtle().unwrap();
    let input=format!("{source}\n<urn:foreign:compressor> a <{}Compressor>. <urn:foreign:fn> a <{}Function>. <urn:foreign:property> a <{}Property>. <urn:foreign:empty-duct> a <http://data.ashrae.org/standard223#Duct>; <http://data.ashrae.org/standard223#hasMedium> <http://data.ashrae.org/standard223#Fluid-Air>.",s223_rdf::S223_NS,s223_rdf::S223_NS,s223_rdf::S223_NS);
    let result = import_turtle(&input);
    assert!(result.project.is_some(), "{:?}", result.diagnostics);
    for iri in [
        "urn:foreign:compressor",
        "urn:foreign:fn",
        "urn:foreign:property",
        "urn:foreign:empty-duct",
    ] {
        assert!(
            result
                .diagnostics
                .iter()
                .any(|d| d.targets.iter().any(|t| t == iri)),
            "{iri}: {:?}",
            result.diagnostics
        );
    }
    let graph = compile(&result.project.unwrap()).unwrap();
    assert!(ask(
        &graph,
        "ASK { <urn:foreign:compressor> a <http://data.ashrae.org/standard223#Compressor> }"
    ));
    let result = import_turtle(include_str!(
        "../../../web/public/models/ahu-reference-a13.ttl"
    ));
    assert!(result.project.is_some(), "{:?}", result.diagnostics);
}
#[test]
fn nary_connections_and_blank_connection_points_survive_without_the_retained_source() {
    let input = r#"@prefix s:<http://data.ashrae.org/standard223#>. @prefix ex:<urn:nary:>.
 ex:system a s:System;s:hasMember ex:a,ex:b,ex:c.
 ex:a a s:Fan;s:cnx _:aIn,_:aOut;s:hasOptionalConnectionPoint _:aIn.
 ex:b a s:Fan;s:cnx _:bIn,_:bOut;s:hasOptionalConnectionPoint _:bOut.
 ex:c a s:Fan;s:cnx _:cIn,_:cOut;s:hasOptionalConnectionPoint _:cOut.
 _:aIn a s:InletConnectionPoint;s:hasMedium s:Fluid-Air.
 _:aOut a s:OutletConnectionPoint;s:hasMedium s:Fluid-Air;s:connectsThrough ex:duct.
 _:bIn a s:InletConnectionPoint;s:hasMedium s:Fluid-Air;s:connectsThrough ex:duct.
 _:bOut a s:OutletConnectionPoint;s:hasMedium s:Fluid-Air.
 _:cIn a s:InletConnectionPoint;s:hasMedium s:Fluid-Air;s:connectsThrough ex:duct.
 _:cOut a s:OutletConnectionPoint;s:hasMedium s:Fluid-Air.
 ex:duct a s:Duct;s:hasMedium s:Fluid-Air.
 "#;
    let mut doc = imported(input);
    assert_eq!(doc.connections.len(), 1);
    assert_eq!(doc.connections[0].branches.as_ref().unwrap().len(), 1);
    let resources = doc.rdf_source.take().unwrap().resources;
    let graph = compile(&doc).unwrap().renamed(&resources).unwrap();
    assert!(ask(&graph,"ASK { <urn:nary:duct> <http://data.ashrae.org/standard223#connectsAt> ?a,?b,?c . FILTER(?a!=?b&&?a!=?c&&?b!=?c) }"));
    let state = state(&doc, None);
    assert_eq!(state.lines.len(), 2);
    assert!(state.lines.iter().all(|l| l.points.len() >= 2));
}
#[test]
fn supported_plain_turtle_roundtrip_recompiles_without_rdf_source_or_source_json() {
    let source = reference();
    let original = compile(&source).unwrap();
    let mut doc = imported(&original.to_turtle().unwrap());
    assert!(doc.rdf_source.take().is_some());
    let reconstructed = compile(&doc).unwrap();
    let actual = s223_rdf::Graph::new().unwrap();
    actual
        .load_turtle(&reconstructed.to_turtle().unwrap())
        .unwrap();
    let expected = s223_rdf::Graph::new().unwrap();
    expected
        .load_turtle(&original.to_turtle().unwrap())
        .unwrap();
    assert!(
        actual.isomorphic(&expected),
        "Original and genuinely reconstructed default RDF differ"
    );
}
#[test]
fn water_service_is_consistent_around_generic_valve_and_pump_loop() {
    let mut doc = reference();
    for e in &mut doc.equipment {
        for p in &mut e.ports {
            if s223_model::medium_family(&p.medium) == "water" {
                p.medium = if e.id == "coil" { "hot-water" } else { "water" }.into();
            }
        }
    }
    let graph = compile(&doc).unwrap();
    assert!(!ask(&graph,"ASK { ?pipe a <http://data.ashrae.org/standard223#Pipe>; <http://data.ashrae.org/standard223#hasMedium> <http://data.ashrae.org/standard223#Fluid-Water> }"));
    assert!(ask(&graph,"ASK { <urn:pid:reference-vav:entity:c7> <http://data.ashrae.org/standard223#hasMedium> <http://data.ashrae.org/standard223#Water-HotWater> }"));
    usable(&graph);
}
#[test]
fn explicit_substance_medium_and_deadband_delta_conform_and_missing_medium_is_diagnosed() {
    let mut doc = reference();
    let mut p = doc.properties[0].clone();
    p.id = "co2".into();
    p.name = "Air carbon dioxide concentration".into();
    p.owner = "zone-air-space".into();
    p.quantity_kind = "http://qudt.org/vocab/quantitykind/Concentration".into();
    p.unit = "http://qudt.org/vocab/unit/MOL-PER-M3".into();
    p.of_substance = Some("Constituent-CO2".into());
    p.of_medium = Some("air".into());
    p.setpoint = None;
    doc.properties.push(p);
    let mut delta = doc.properties[1].clone();
    delta.id = "deadband".into();
    delta.name = "Temperature deadband".into();
    delta.setpoint = None;
    doc.properties.push(delta);
    doc.properties[0].deadband = Some("deadband".into());
    let graph = compile(&doc).unwrap();
    assert!(ask(&graph,"ASK { <urn:pid:reference-vav:entity:co2> <http://data.ashrae.org/standard223#ofSubstance> <http://data.ashrae.org/standard223#Constituent-CO2>; <http://data.ashrae.org/standard223#ofMedium> <http://data.ashrae.org/standard223#Fluid-Air>. <urn:pid:reference-vav:entity:deadband> <http://qudt.org/schema/qudt/isDeltaQuantity> true }"));
    usable(&graph);
    doc.properties
        .iter_mut()
        .find(|p| p.id == "co2")
        .unwrap()
        .of_medium = None;
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "MissingPropertyMedium"));
}
#[test]
fn controller_host_choices_exclude_domainspace_and_direct_domain_factory_authors_a_zone() {
    let doc = reference();
    let choices = state(&doc, None).control_hosts;
    assert!(!choices
        .iter()
        .any(|c| c.value == "zone-air-space" || c.value == "mixing-box"));
    assert!(choices.iter().any(|c| c.value == "ahu-controller"));
    let result = operation(
        &doc,
        EditorOperation::Create {
            kind: EditorKind::Equipment,
            options: CreateOptions {
                template: Some("zone-air-space".into()),
                ..Default::default()
            },
        },
    );
    assert!(result.applied, "{:?}", result.diagnostics);
    let id = result.created.unwrap().id;
    assert!(result
        .document
        .semantic_zones
        .as_ref()
        .unwrap()
        .iter()
        .any(|z| z.domain_spaces.contains(&id)));
    usable(&compile(&result.document).unwrap());
}
#[test]
fn imported_linear_flow_has_topological_order_and_published_routes_are_clear() {
    let mut doc = reference();
    let original = doc
        .equipment
        .iter()
        .find(|e| e.template == "fan")
        .unwrap()
        .clone();
    doc.equipment.clear();
    doc.connections.clear();
    doc.properties.clear();
    doc.sensors.clear();
    doc.function_blocks.clear();
    doc.function_wires = None;
    doc.zones.clear();
    doc.systems = None;
    doc.semantic_zones = None;
    for i in 0..6 {
        let mut e = original.clone();
        e.id = format!("fan-{i}");
        e.contained_in = None;
        for p in &mut e.ports {
            p.maps_to = None;
            p.is_boundary =
                (i == 0 && p.role == "inlet" || i == 5 && p.role == "outlet").then_some(true);
        }
        doc.equipment.push(e);
    }
    for i in 0..5 {
        doc.connections.push(Connection {
            id: format!("c-{i}"),
            from: Endpoint {
                equipment: format!("fan-{i}"),
                port: "air-out".into(),
            },
            to: Endpoint {
                equipment: format!("fan-{}", i + 1),
                port: "air-in".into(),
            },
            branches: None,
            route: vec![],
        });
    }
    let imported = imported(&compile(&doc).unwrap().to_turtle().unwrap());
    for c in &imported.connections {
        let x = |id: &str| {
            imported
                .equipment
                .iter()
                .find(|e| e.id == id)
                .unwrap()
                .layout
                .x
        };
        assert!(x(&c.from.equipment) < x(&c.to.equipment));
    }
    for source in [
        include_str!("../../../verification/corpus/open223-g36-A-1.ttl"),
        include_str!("../../../verification/corpus/open223-g36-A-2.ttl"),
        include_str!("../../../verification/corpus/open223-g36-A-11.ttl"),
    ] {
        let doc = super::import_turtle(source).project.unwrap();
        let view = state(&doc, None);
        assert!(
            view.lines.iter().all(|l| l.points.len() >= 2),
            "{:?}",
            view.diagnostics
        );
    }
}
#[test]
fn signals_have_real_metadata_and_reifications_are_only_named_without_losing_plain_rdf_controls() {
    let doc = parse(include_str!("../../../examples/sequence-fan-pressure.json")).unwrap();
    let graph = compile(&doc).unwrap();
    usable(&graph);
    assert!(!ask(
        &graph,
        "ASK { ?statement a <http://www.w3.org/1999/02/22-rdf-syntax-ns#Statement> }"
    ));
    assert!(ask(&graph,"ASK { GRAPH <urn:ace:s223-portal:application> { ?statement a <http://www.w3.org/1999/02/22-rdf-syntax-ns#Statement> }}"));
    assert!(ask(&graph,"ASK { ?function a <http://data.ashrae.org/standard223#Function>; <http://data.ashrae.org/standard223#hasProperty> ?signal. ?signal <http://www.w3.org/2000/01/rdf-schema#label> ?label; <http://qudt.org/schema/qudt/hasQuantityKind> ?kind; <http://qudt.org/schema/qudt/hasUnit> ?unit }"));
    let imported = imported(&graph.to_turtle().unwrap());
    assert_eq!(imported.function_blocks.len(), doc.function_blocks.len());
    assert_eq!(
        imported.function_wires.as_ref().unwrap().len(),
        doc.function_wires.as_ref().unwrap().len()
    );
}

#[test]
fn generic_equipment_executes_remains_legal_while_examples_prefer_controllers() {
    let mut doc = reference();
    doc.function_blocks[0].equipment = "ahu".into();
    let graph = compile(&doc).unwrap();
    assert!(ask(&graph,"ASK { <urn:pid:reference-vav:entity:ahu> <http://data.ashrae.org/standard223#executes> <urn:pid:reference-vav:entity:cooling-loop> }"));
    usable(&graph);
}
