use super::*;

fn artifact(triples: &str) -> BrickArtifact {
    let graph = Graph::new().unwrap();
    graph
        .load_turtle(&format!(
            "@prefix s:<http://data.ashrae.org/standard223#>.
        @prefix q:<http://qudt.org/schema/qudt/>.
        @prefix b:<{BRICK_NS}>. {triples}"
        ))
        .unwrap();
    generate_graph(&graph).unwrap()
}

#[test]
fn chilled_water_temperature_uses_exact_observation_point_direction() {
    for (direction, expected) in [
        (
            "InletConnectionPoint",
            "Entering_Chilled_Water_Temperature_Sensor",
        ),
        (
            "OutletConnectionPoint",
            "Leaving_Chilled_Water_Temperature_Sensor",
        ),
    ] {
        let a = artifact(&format!(
            "<urn:coil> a s:CoolingCoil; s:hasConnectionPoint <urn:cp>.
            <urn:cp> a s:{direction}; s:hasMedium s:Water-ChilledWater; s:hasProperty <urn:p>.
            <urn:p> a s:QuantifiableObservableProperty;
                q:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>."
        ));
        assert_eq!(a.points[0].class_iri, format!("{BRICK_NS}{expected}"));
        assert!(a.points[0].source_ids.iter().any(|s| s == "urn:cp"));
    }
    let a = artifact(
        "<urn:coil> a s:CoolingCoil; s:hasProperty <urn:p>.
        <urn:p> a s:QuantifiableObservableProperty; s:ofMedium s:Water-ChilledWater;
        q:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>.",
    );
    assert_eq!(
        a.points[0].class_iri,
        format!("{BRICK_NS}Chilled_Water_Temperature_Sensor")
    );
}

#[test]
fn mixed_air_requires_an_observed_outlet_of_an_actual_air_mixing_junction() {
    let triples = "<urn:ahu> a s:AirHandlingUnit; s:contains <urn:j>.
        <urn:j> a s:Junction; s:hasConnectionPoint <urn:in1>,<urn:in2>,<urn:out>.
        <urn:in1> a s:InletConnectionPoint; s:hasMedium s:Fluid-Air.
        <urn:in2> a s:InletConnectionPoint; s:hasMedium s:Fluid-Air.
        <urn:out> a s:OutletConnectionPoint; s:hasMedium s:Fluid-Air; s:hasProperty <urn:p>.
        <urn:p> a s:QuantifiableObservableProperty;
        q:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>.";
    let a = artifact(triples);
    assert_eq!(
        a.points[0].class_iri,
        format!("{BRICK_NS}Mixed_Air_Temperature_Sensor")
    );
    assert_eq!(a.points[0].owner_ids, vec!["urn:ahu"]);
    let single_inlet =
        artifact(&triples.replace("<urn:in1>,<urn:in2>,<urn:out>", "<urn:in1>,<urn:out>"));
    assert_eq!(
        single_inlet.points[0].class_iri,
        format!("{BRICK_NS}Air_Temperature_Sensor")
    );
}

#[test]
fn explicit_enable_type_is_preserved_without_guessing_from_a_boolean_label() {
    let triples = "<urn:f> a s:Fan; s:actuatedByProperty <urn:p>.
        <urn:p> a s:EnumeratedActuatableProperty, b:Enable_Command;
        s:hasEnumerationKind s:Binary-Logical.";
    let a = artifact(triples);
    assert_eq!(a.points[0].class_iri, format!("{BRICK_NS}Enable_Command"));
    let ambiguous = artifact(&triples.replace(", b:Enable_Command", ""));
    assert_eq!(ambiguous.points[0].class_iri, format!("{BRICK_NS}Command"));
    let unknown = artifact(&triples.replace("b:Enable_Command", "b:InventedEnable"));
    assert!(unknown
        .diagnostics
        .iter()
        .any(|d| d.code == "InvalidBrickPointClass"));
    let contradictory = artifact(&triples.replace(
        "EnumeratedActuatableProperty",
        "EnumeratedObservableProperty",
    ));
    assert!(contradictory
        .diagnostics
        .iter()
        .any(|d| d.code == "InvalidBrickPointClass"));
    assert_ne!(
        contradictory.points[0].class_iri,
        format!("{BRICK_NS}Enable_Command")
    );
}

#[test]
fn valve_position_requires_position_semantics_and_actual_valve_ownership() {
    let a = artifact(
        "<urn:v> a s:Valve; s:actuatedByProperty <urn:p>.
        <urn:p> a s:QuantifiableActuatableProperty;
        q:hasQuantityKind <http://qudt.org/vocab/quantitykind/DimensionlessRatio>.",
    );
    assert_eq!(
        a.points[0].class_iri,
        format!("{BRICK_NS}Valve_Position_Command")
    );
    let a = artifact(
        "<urn:v> a s:Valve; s:actuatedByProperty <urn:p>.
        <urn:p> a s:QuantifiableActuatableProperty;
        q:hasQuantityKind <http://qudt.org/vocab/quantitykind/Pressure>.",
    );
    assert_eq!(a.points[0].class_iri, format!("{BRICK_NS}Valve_Command"));
}
