use super::*;
use crate::editor::*;
fn reference() -> ProjectDocument {
    parse(include_str!("../../../examples/single-duct-vav.json")).unwrap()
}
fn target(kind: EditorKind, id: &str) -> EditorTarget {
    EditorTarget {
        kind,
        id: id.into(),
        owner: None,
    }
}
fn apply(doc: &ProjectDocument, operation: EditorOperation) -> EditorChange {
    apply_operation(&EditorRequest {
        document: doc.clone(),
        operation,
    })
}
fn ask(g: &s223_rdf::Graph, body: &str) -> bool {
    matches!(g.query(body), Ok(s223_rdf::QueryResults::Boolean(true)))
}
#[test]
fn connection_medium_uses_the_specific_service_in_either_direction() {
    let mut d = reference();
    let c = d.connections.iter().find(|c| c.id == "c7").unwrap().clone();
    for node in &mut d.equipment {
        if node.id == "coil" {
            for p in &mut node.ports {
                if p.medium == "chilled-water" {
                    p.medium = "hot-water".into();
                }
            }
        } else if node.id == "valve" {
            for p in &mut node.ports {
                p.medium = "water".into();
            }
        }
    }
    assert_eq!(connection_medium(&d, &c), Some("hot-water"));
    let mut reversed = c.clone();
    std::mem::swap(&mut reversed.from, &mut reversed.to);
    assert_eq!(connection_medium(&d, &reversed), Some("hot-water"));
}
#[test]
fn setpoint_aspect_and_substance_and_owned_internal_signals_are_explicit() {
    let mut d = reference();
    d.properties.push(serde_json::from_value(serde_json::json!({"id":"co2","owner":"ahu","name":"CO2 in air","quantityKind":"http://qudt.org/vocab/quantitykind/MoleFraction","unit":"http://qudt.org/vocab/unit/PPM","ofMedium":"air","ofSubstance":"Constituent-CO2","value":null})).unwrap());
    let g = compile(&d).unwrap();
    assert!(ask(&g,"ASK { <urn:pid:reference-vav:entity:supply-temp-setpoint> <http://data.ashrae.org/standard223#hasAspect> <http://data.ashrae.org/standard223#Aspect-Setpoint> }"));
    assert!(ask(&g,"ASK { <urn:pid:reference-vav:entity:co2> <http://data.ashrae.org/standard223#ofSubstance> <http://data.ashrae.org/standard223#Constituent-CO2> }"));
    assert!(!ask(&g,"ASK { ?port a <http://data.ashrae.org/S231#RealInput>, <http://www.w3.org/1999/02/22-rdf-syntax-ns#Statement> }"));
}
#[test]
fn create_bound_property_is_atomic_and_uses_native_connector_identity() {
    let d = reference();
    let e = ControlEndpoint {
        function_id: "cooling-loop".into(),
        port: "u_s".into(),
    };
    let result = apply(
        &d,
        EditorOperation::CreateBoundProperty {
            endpoint: e.clone(),
            name: Some("New supply setpoint".into()),
        },
    );
    assert!(result.applied, "{:?}", result.diagnostics);
    let property = result.created.unwrap();
    assert_eq!(property.kind, EditorKind::Property);
    assert_eq!(result.document.properties.len(), d.properties.len() + 1);
    let block = result
        .document
        .function_blocks
        .iter()
        .find(|f| f.id == e.function_id)
        .unwrap();
    assert!(block
        .bindings
        .iter()
        .any(|b| b.port == e.port && b.property == property.id));
    assert!(result
        .document
        .properties
        .iter()
        .find(|p| p.id == property.id)
        .unwrap()
        .aspects
        .as_ref()
        .unwrap()
        .iter()
        .any(|a| a == "Aspect-Setpoint"));
}
#[test]
fn flexible_equipment_presentation_wraps_properties_and_functions_without_changing_s223_relations()
{
    let d = reference();
    let class = "https://brickschema.org/schema/Brick#Equipment";
    let result = apply(
        &d,
        EditorOperation::WrapBrick {
            class: class.into(),
            members: vec![
                target(EditorKind::Equipment, "fan"),
                target(EditorKind::Property, "supply-temp"),
                target(EditorKind::Control, "cooling-loop"),
            ],
            name: Some("Service overview".into()),
        },
    );
    assert!(result.applied, "{:?}", result.diagnostics);
    assert_eq!(d.equipment, result.document.equipment);
    assert_eq!(d.systems, result.document.systems);
    assert_eq!(d.properties, result.document.properties);
    let group = result.created.unwrap();
    assert_eq!(group.kind, EditorKind::BrickGroup);
    let values = result.document.brick_groups.as_ref().unwrap();
    assert_eq!(values.len(), 1);
    assert_eq!(values[0].members.len(), 3);
    let before = s223_rdf::Graph::new().unwrap();
    before
        .load_turtle(&compile(&d).unwrap().to_turtle().unwrap())
        .unwrap();
    let after = s223_rdf::Graph::new().unwrap();
    after
        .load_turtle(&compile(&result.document).unwrap().to_turtle().unwrap())
        .unwrap();
    let semantic = |graph: &s223_rdf::Graph| {
        graph
            .store()
            .iter()
            .map(Result::unwrap)
            .filter(|q| {
                q.predicate.as_str().starts_with(s223_rdf::S223_NS)
                    || q.predicate.as_str() == "http://www.w3.org/1999/02/22-rdf-syntax-ns#type"
                        && q.object
                            .to_string()
                            .starts_with(&format!("<{}", s223_rdf::S223_NS))
            })
            .map(|q| q.to_string())
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert_eq!(semantic(&before), semantic(&after));
    let deleted = apply(
        &result.document,
        EditorOperation::Delete {
            target: group,
            cascade: false,
        },
    );
    assert!(deleted.applied);
    assert_eq!(deleted.document.equipment, d.equipment);
}
#[test]
fn cascade_delete_preserves_absent_system_boundaries_and_cleans_view_members() {
    let mut d = reference();
    d.systems = Some(vec![System {
        id: "test-system".into(),
        name: "Test".into(),
        members: vec!["ahu".into()],
        boundary_connection_points: vec![],
        assembly_equipment_id: None,
        brick_class_iri: None,
        layout: None,
    }]);
    let mut value = serde_json::to_value(&d).unwrap();
    value["systems"][0]
        .as_object_mut()
        .unwrap()
        .remove("boundaryConnectionPoints");
    d = serde_json::from_value(value).unwrap();
    let r = apply(
        &d,
        EditorOperation::Delete {
            target: target(EditorKind::Property, "supply-temp"),
            cascade: true,
        },
    );
    assert!(r.applied, "{:?}", r.diagnostics);
    assert!(r.document.systems.is_some());
}
