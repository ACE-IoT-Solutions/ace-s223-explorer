use super::*;
use crate::{SemanticZone, System, Zone};
use serde_json::json;

fn reference() -> ProjectDocument {
    crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap()
}
fn target(kind: EditorKind, id: &str) -> EditorTarget {
    EditorTarget {
        kind,
        id: id.into(),
        owner: None,
    }
}
fn field<'a>(fields: &'a [EditorFieldView], name: &str) -> &'a EditorFieldView {
    fields
        .iter()
        .find(|f| serde_json::to_value(&f.field).unwrap() == json!(name))
        .unwrap()
}
fn choice_json(choice: &EditorChoice) -> serde_json::Value {
    serde_json::from_str(&choice.value).unwrap()
}

#[test]
fn actual_domainspace_and_semantic_domain_candidates_come_from_catalog() {
    let mut doc = reference();
    assert!(candidates::template_is(
        &doc,
        "zone-air-space",
        "DomainSpace"
    ));
    doc.semantic_zones = Some(vec![SemanticZone {
        brick_class_iri: None,
        layout: None,
        id: "zone-group".into(),
        name: "Zone group".into(),
        domain: "Domain-HVAC".into(),
        domain_spaces: vec![],
    }]);
    let zone_fields = fields(&doc, &target(EditorKind::SemanticZone, "zone-group")).unwrap();
    let zone = field(&zone_fields, "domainSpaces");
    assert!(zone.choices.iter().any(|c| c.value == "zone-air-space"));
    let domain = field(&zone_fields, "domain");
    assert!(domain.choices.iter().any(|c| c.value == "Domain-HVAC"));
}

#[test]
fn resource_picker_has_exact_port_key_and_system_boundaries_exclude_connected_and_nested_ports() {
    let mut doc = reference();
    let property_fields = fields(&doc, &target(EditorKind::Property, "supply-temp")).unwrap();
    let owner = field(&property_fields, "owner");
    assert!(owner
        .choices
        .iter()
        .any(|c| c.value == "ahu:supply-air-out"));
    let equipment_fields = fields(&doc, &target(EditorKind::Equipment, "ahu")).unwrap();
    let contained = field(&equipment_fields, "containedIn");
    assert!(!contained
        .choices
        .iter()
        .any(|c| c.value == "ahu:supply-air-out"));
    assert!(crate::endpoint_connected(&doc, "ahu", "supply-air-out"));
    doc.systems = Some(vec![System {
        brick_class_iri: None,
        layout: None,
        id: "test-system".into(),
        name: "Test".into(),
        members: vec!["ahu".into()],
        boundary_connection_points: vec![],
        assembly_equipment_id: None,
    }]);
    let system_fields = fields(&doc, &target(EditorKind::System, "test-system")).unwrap();
    let boundaries = field(&system_fields, "boundaries");
    assert!(!boundaries.choices.iter().any(|c| {
        let ep = choice_json(c);
        ep["equipment"] == "ahu" && ep["port"] == "supply-air-out"
    }));
    assert!(!boundaries
        .choices
        .iter()
        .any(|c| choice_json(c)["equipment"] == "fan"));
}

#[test]
fn transitive_system_membership_candidates_are_cycle_safe_and_assemblies_unique() {
    let mut doc = reference();
    doc.systems = Some(vec![
        System {
            brick_class_iri: None,
            layout: None,
            id: "inner".into(),
            name: "Inner".into(),
            members: vec!["ahu".into()],
            boundary_connection_points: vec![],
            assembly_equipment_id: None,
        },
        System {
            brick_class_iri: None,
            layout: None,
            id: "outer".into(),
            name: "Outer".into(),
            members: vec!["inner".into()],
            boundary_connection_points: vec![],
            assembly_equipment_id: None,
        },
        System {
            brick_class_iri: None,
            layout: None,
            id: "owner".into(),
            name: "Owner".into(),
            members: vec!["ahu".into()],
            boundary_connection_points: vec![],
            assembly_equipment_id: Some("ahu".into()),
        },
    ]);
    let inner_fields = fields(&doc, &target(EditorKind::System, "inner")).unwrap();
    let members = field(&inner_fields, "members");
    assert!(!members.choices.iter().any(|c| c.value == "outer"));
    let inner_fields = fields(&doc, &target(EditorKind::System, "inner")).unwrap();
    let assembly = field(&inner_fields, "assembly");
    assert!(!assembly.choices.iter().any(|c| c.value == "ahu"));
    doc.zones.push(Zone {
        contained_in: Some("zone-child".into()),
        air_space: None,
        id: "zone-parent".into(),
        name: "Parent".into(),
    });
    doc.zones.push(Zone {
        contained_in: Some("zone-parent".into()),
        air_space: None,
        id: "zone-child".into(),
        name: "Child".into(),
    });
    let space_fields = fields(&doc, &target(EditorKind::Space, "zone-parent")).unwrap();
    let parents = field(&space_fields, "containedIn");
    assert!(!parents.choices.iter().any(|c| c.value == "zone-child"));
}

#[test]
fn declared_control_binding_facets_filter_without_inventing_standard_pid_facets() {
    let mut doc = reference();
    doc.function_blocks[0].class_iri = "urn:ace:s223-cdl:SupplyAirTemperatureControl".into();
    doc.function_blocks[0].parameters = None;
    let views = fields(&doc, &target(EditorKind::Control, "cooling-loop")).unwrap();
    let input = views
        .iter()
        .find(|f| serde_json::to_value(&f.field).unwrap() == json!("binding") && f.label == "u_s")
        .unwrap();
    assert!(input
        .choices
        .iter()
        .any(|c| choice_json(c)["property"] == "supply-temp-setpoint"));
    assert!(!input
        .choices
        .iter()
        .any(|c| choice_json(c)["property"] == "cooling-valve-command"));
    let output = views
        .iter()
        .find(|f| serde_json::to_value(&f.field).unwrap() == json!("binding") && f.label == "y")
        .unwrap();
    assert!(output
        .choices
        .iter()
        .any(|c| choice_json(c)["property"] == "cooling-valve-command"));
    let property_fields = fields(&doc, &target(EditorKind::Property, "supply-temp")).unwrap();
    let units = field(&property_fields, "unit");
    assert!(units
        .choices
        .iter()
        .any(|c| c.value == "http://qudt.org/vocab/unit/DEG_C"));
}
