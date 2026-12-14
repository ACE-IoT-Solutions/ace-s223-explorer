use super::*;

#[test]
fn junction_boundary_aliases_preserve_leaf_paths_and_separate_aggregate_scale() {
    let graph = Graph::new().unwrap();
    graph
        .load_turtle(
            "@prefix s:<http://data.ashrae.org/standard223#>.
        <urn:a> a s:AirHandlingUnit; s:contains <urn:f>,<urn:j1>; s:hasConnectionPoint <urn:ao>.
        <urn:f> a s:Fan; s:hasConnectionPoint <urn:fo>.
        <urn:j1> a s:Junction; s:hasConnectionPoint <urn:j1i>,<urn:j1o>.
        <urn:v> a s:SingleDuctTerminal; s:contains <urn:d>,<urn:j2>; s:hasConnectionPoint <urn:vi>.
        <urn:d> a s:Damper; s:hasConnectionPoint <urn:di>.
        <urn:j2> a s:Junction; s:hasConnectionPoint <urn:j2i>,<urn:j2o>.
        <urn:fo> a s:OutletConnectionPoint; s:hasMedium s:Fluid-Air.
        <urn:j1i> a s:InletConnectionPoint; s:hasMedium s:Fluid-Air.
        <urn:j1o> a s:OutletConnectionPoint; s:hasMedium s:Fluid-Air.
        <urn:ao> a s:OutletConnectionPoint; s:hasMedium s:Fluid-Air; s:mapsTo <urn:j1o>.
        <urn:vi> a s:InletConnectionPoint; s:hasMedium s:Fluid-Air; s:mapsTo <urn:j2i>.
        <urn:j2i> a s:InletConnectionPoint; s:hasMedium s:Fluid-Air.
        <urn:j2o> a s:OutletConnectionPoint; s:hasMedium s:Fluid-Air.
        <urn:di> a s:InletConnectionPoint; s:hasMedium s:Fluid-Air.
        <urn:c1> a s:Connection; s:connectsAt <urn:fo>,<urn:j1i>.
        <urn:c2> a s:Connection; s:connectsAt <urn:ao>,<urn:vi>.
        <urn:c3> a s:Connection; s:connectsAt <urn:j2o>,<urn:di>.",
        )
        .unwrap();
    let artifact = generate_graph(&graph).unwrap();
    assert_eq!(artifact.leaf_flows.len(), 1);
    let leaf = &artifact.leaf_flows[0];
    assert_eq!((&*leaf.source_id, &*leaf.target_id), ("urn:f", "urn:d"));
    assert_eq!(
        leaf.medium_iri,
        "http://data.ashrae.org/standard223#Fluid-Air"
    );
    for resource in ["urn:c1", "urn:c2", "urn:c3", "urn:j1", "urn:j2"] {
        assert!(leaf.source_ids.iter().any(|id| id == resource));
    }
    assert_eq!(artifact.aggregate_flows.len(), 1);
    let aggregate = &artifact.aggregate_flows[0];
    assert_eq!(
        (&*aggregate.source_id, &*aggregate.target_id),
        ("urn:a", "urn:v")
    );
    let exported = Graph::new().unwrap();
    exported.load_turtle(&artifact.turtle).unwrap();
    assert!(matches!(exported.query(&format!("ASK {{ <urn:a> <{BRICK_NS}feeds> <urn:v>; <{BRICK_NS}hasSubstance> <{BRICK_NS}Air>. <urn:f> <{BRICK_NS}feeds> <urn:d> . }}")).unwrap(), s223_rdf::QueryResults::Boolean(true)));
}

#[test]
fn compatible_service_path_preserves_its_specific_medium_and_substance() {
    let graph = Graph::new().unwrap();
    graph
        .load_turtle(
            "@prefix s:<http://data.ashrae.org/standard223#>.
        <urn:p> a s:Pump; s:hasConnectionPoint <urn:o>.
        <urn:v> a s:Valve; s:hasConnectionPoint <urn:i>.
        <urn:o> a s:OutletConnectionPoint; s:hasMedium s:Fluid-Water.
        <urn:i> a s:InletConnectionPoint; s:hasMedium s:Water-ChilledWater.
        <urn:c> a s:Connection; s:connectsAt <urn:o>,<urn:i>.",
        )
        .unwrap();
    let artifact = generate_graph(&graph).unwrap();
    assert_eq!(
        artifact.leaf_flows[0].medium_iri,
        "http://data.ashrae.org/standard223#Water-ChilledWater"
    );
    assert_eq!(artifact.aggregate_flows, artifact.leaf_flows);
    assert!(artifact.relationships.iter().any(|r| r.source_id == "urn:v"
        && r.predicate_iri == format!("{BRICK_NS}hasSubstance")
        && r.target_id == format!("{BRICK_NS}Chilled_Water")));
}
