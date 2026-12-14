use super::*;
fn plant() -> ProjectDocument {
    parse(include_str!("../../../examples/hot-water-plant.json")).unwrap()
}
fn ask(graph: &s223_rdf::Graph, pattern: &str) -> bool {
    matches!(graph.query(&format!("PREFIX s223:<http://data.ashrae.org/standard223#> PREFIX qudt:<http://qudt.org/schema/qudt/> PREFIX bacnet:<http://data.ashrae.org/bacnet/2020#> ASK {{ {pattern} }}")).unwrap(), s223_rdf::QueryResults::Boolean(true))
}
#[test]
fn plant_preserves_enumerations_references_differential_locations_and_physical_spaces() {
    let project = plant();
    assert!(validate(&project).is_empty(), "{:?}", validate(&project));
    let graph = compile(&project).unwrap();
    for pattern in [
        "?source a s223:Boiler . ?coil a s223:HeatingCoil . ?port s223:hasMedium s223:Water-HotWater",
        "?command a s223:EnumeratedActuatableProperty; s223:hasEnumerationKind s223:Binary-OnOff; s223:hasValue s223:OnOff-On . ?occupancy a s223:EnumeratedObservableProperty; s223:hasEnumerationKind s223:Occupancy-Occupied; s223:hasValue s223:Occupied-True",
        "<urn:pid:hot-water-plant:port:source:water-out> s223:hasProperty ?p . ?p s223:ofMedium s223:Water-HotWater; s223:hasExternalReference ?ref . ?ref a s223:BACnetExternalReference; bacnet:device-identifier 'device,1001'; bacnet:object-identifier 'analog-input,1'",
        "?sensor s223:observes ?p; s223:hasObservationLocation <urn:pid:hot-water-plant:port:pump:water-out>; s223:hasReferenceLocation <urn:pid:hot-water-plant:port:pump:water-in> . ?p qudt:isDeltaQuantity true",
        "?zone a s223:Zone; s223:hasDomain s223:Domain-HVAC; s223:hasDomainSpace ?space . ?space a s223:DomainSpace",
        "?building a s223:PhysicalSpace; s223:contains ?room . ?room a s223:PhysicalSpace; s223:encloses ?space",
        "?actuator a s223:Actuator; s223:actuates ?valve; s223:actuatedByProperty ?command . ?command a s223:QuantifiableActuatableProperty",
    ] { assert!(ask(&graph, pattern), "{pattern}"); }
}
#[test]
fn wrong_enumeration_reference_domain_and_sensor_quantity_are_rejected() {
    let mut doc = plant();
    doc.properties
        .iter_mut()
        .find(|p| p.id == "pump-enable-command")
        .unwrap()
        .enumeration_value = Some("Role-Cooling".into());
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "InvalidEnumeration"));
    let mut doc = plant();
    doc.sensors
        .iter_mut()
        .find(|s| s.id == "dp-observation")
        .unwrap()
        .reference_location = None;
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "MissingReferenceLocation"));
    let mut doc = plant();
    doc.semantic_zones.as_mut().unwrap()[0].domain = "Domain-Lighting".into();
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "InvalidSemanticZone"));
    let mut doc = plant();
    doc.properties
        .iter_mut()
        .find(|p| p.id == "pump-differential-pressure")
        .unwrap()
        .quantity_kind = "http://qudt.org/vocab/quantitykind/Temperature".into();
    assert!(validate(&doc)
        .iter()
        .any(|d| d.code == "IncompatibleSensorQuantity"));
}
#[test]
fn observation_resource_key_distinguishes_port_from_equipment() {
    let doc = plant();
    assert!(resource_exists(&doc, "source:water-out"));
    assert!(observation_resource_exists(&doc, "water-1"));
    assert!(!resource_exists(&doc, "source:missing"));
    assert_ne!(
        resource_iri(&doc, "source"),
        resource_iri(&doc, "source:water-out")
    );
}
