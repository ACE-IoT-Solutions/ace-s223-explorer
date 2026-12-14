use super::*;
fn artifact(body: &str) -> BrickArtifact {
    let g = Graph::new().unwrap();
    g.load_turtle(&format!("@prefix s:<http://data.ashrae.org/standard223#>. @prefix q:<http://qudt.org/schema/qudt/>. {body}")).unwrap();
    generate_graph(&g).unwrap()
}
#[test]
fn plain_enumerated_status_and_aspect_setpoints_have_specific_point_classes() {
    let a=artifact("<urn:fan> a s:Fan; s:hasProperty <urn:status>.
      <urn:ahu> a s:AirHandlingUnit; s:hasProperty <urn:occupied>,<urn:target>.
      <urn:status> a s:EnumerableProperty; s:hasEnumerationKind s:Binary-OnOff; s:hasAspect s:Aspect-OperatingStatus.
      <urn:occupied> a s:EnumerableProperty; s:hasEnumerationKind s:Occupancy-Occupied.
      <urn:target> a s:QuantifiableProperty; s:hasAspect s:Aspect-Setpoint; q:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>.");
    for (id, class) in [
        ("urn:status", "Fan_Status"),
        ("urn:occupied", "Occupancy_Status"),
        ("urn:target", "Temperature_Setpoint"),
    ] {
        let p = a.points.iter().find(|p| p.source_id == id).unwrap();
        assert_eq!(p.class_iri, format!("{BRICK_NS}{class}"));
        assert_eq!(p.owner_ids.len(), 1);
    }
}
#[test]
fn alias_context_does_not_add_a_second_point_owner() {
    let a=artifact("<urn:ahu> a s:AirHandlingUnit; s:contains <urn:fan>;s:hasConnectionPoint <urn:out>.
      <urn:fan> a s:Fan;s:hasConnectionPoint <urn:fan-out>.
      <urn:fan-out> a s:OutletConnectionPoint;s:mapsTo <urn:out>;s:hasMedium s:Fluid-Air.
      <urn:out> a s:OutletConnectionPoint;s:hasMedium s:Fluid-Air;s:hasProperty <urn:p>.
      <urn:p> a s:QuantifiableObservableProperty;q:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>.");
    assert_eq!(a.points[0].owner_ids, vec!["urn:ahu"]);
    assert_eq!(
        a.relationships
            .iter()
            .filter(|r| r.predicate_iri == format!("{BRICK_NS}hasPoint") && r.target_id == "urn:p")
            .count(),
        1
    );
}
#[test]
fn owned_internal_signals_stay_out_of_brick_telemetry() {
    let a=artifact("<urn:ahu> a s:AirHandlingUnit;s:hasProperty <urn:signal>.
      <urn:signal> a s:Property.
      <urn:out> <http://data.ashrae.org/S231#isConnectedTo> <urn:in>;<http://www.w3.org/1999/02/22-rdf-syntax-ns#value> <urn:signal>.");
    assert!(a.points.is_empty());
}
#[test]
fn physical_location_is_projected_to_the_original_space() {
    let a = artifact(
        "<urn:fan> a s:Fan;s:hasPhysicalLocation <urn:room>. <urn:room> a s:PhysicalSpace.",
    );
    assert!(a.relationships.iter().any(|r| r.source_id == "urn:fan"
        && r.predicate_iri == format!("{BRICK_NS}hasLocation")
        && r.target_id == "urn:room"));
}
#[test]
fn flexible_view_group_membership_never_fabricates_s223_or_physical_parts() {
    let doc = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let change = pid_model::editor::apply_operation(&pid_model::editor::EditorRequest {
        document: doc,
        operation: pid_model::editor::EditorOperation::WrapBrick {
            class: format!("{BRICK_NS}Equipment"),
            members: vec![
                pid_model::editor::EditorTarget {
                    kind: pid_model::editor::EditorKind::Equipment,
                    id: "fan".into(),
                    owner: None,
                },
                pid_model::editor::EditorTarget {
                    kind: pid_model::editor::EditorKind::Control,
                    id: "cooling-loop".into(),
                    owner: None,
                },
            ],
            name: None,
        },
    });
    assert!(change.applied);
    let iri =
        pid_model::brick_groups::brick_group_iri(&change.document, &change.created.unwrap().id);
    let a = generate_graph(&pid_model::compile(&change.document).unwrap()).unwrap();
    let group = a.containers.iter().find(|c| c.source_id == iri).unwrap();
    assert!(group.presentation_only);
    assert_eq!(group.source_members.len(), 2);
    assert!(!group.members.is_empty());
    assert!(a
        .relationships
        .iter()
        .filter(|r| r.source_id == iri)
        .any(|r| r.predicate_iri == format!("{BRICK_NS}hasPart")));
    let g = Graph::new().unwrap();
    g.load_turtle(&a.turtle).unwrap();
    assert!(matches!(
        g.query(&format!("ASK {{ <{iri}> a <{BRICK_NS}Equipment> }}")),
        Ok(QueryResults::Boolean(true))
    ));
}
