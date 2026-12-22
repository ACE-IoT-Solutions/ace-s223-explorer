use super::*;
use crate::PointBinding;

fn fixture(location: &str, line_id: &str) -> Scene {
    let equipment = "https://vendor.example/equipment/ahu?site=A&wing=B";
    let sensor = "https://vendor.example/sensor/temp?site=A&tag=T%26S";
    let property = "https://vendor.example/property/supply?name=temp&unit=degC";
    let cp = "https://vendor.example/cp/supply-air";
    Scene {
        groups: vec![],
        width: 900.0,
        height: 600.0,
        symbols: vec![
            Symbol {
                controller_loops: None,
                instrument_tag: None,
                measurement_code: None,
                id: equipment.into(),
                kind: "AirHandlingUnit".into(),
                label: "AHU".into(),
                x: 100.0,
                y: 100.0,
            },
            Symbol {
                controller_loops: None,
                instrument_tag: None,
                measurement_code: None,
                id: sensor.into(),
                kind: "TemperatureSensor".into(),
                label: "Sensor".into(),
                x: 300.0,
                y: 100.0,
            },
            Symbol {
                controller_loops: None,
                instrument_tag: None,
                measurement_code: None,
                id: "https://vendor.example/equipment/other".into(),
                kind: "Fan".into(),
                label: "Other".into(),
                x: 500.0,
                y: 100.0,
            },
        ],
        lines: vec![Line {
            directed: true,
            line_class: "duct-air".into(),
            id: line_id.into(),
            from: equipment.into(),
            to: "https://vendor.example/equipment/other".into(),
            path: vec![
                Point { x: 148.0, y: 116.0 },
                Point { x: 260.0, y: 116.0 },
                Point { x: 500.0, y: 116.0 },
            ],
            from_connection_point_id: Some(cp.into()),
            to_connection_point_id: Some("https://vendor.example/cp/other".into()),
            medium_iri: Some(format!("{}Fluid-Air", s223_rdf::S223_NS)),
        }],
        bindings: vec![
            PointBinding {
                observation: false,
                static_value: None,
                operating_status: None,
                observable: false,
                enumeration_kind: None,
                quantity_kind: None,
                property_id: property.into(),
                symbol_id: equipment.into(),
                location_id: Some(location.into()),
                label: "Supply temp".into(),
                unit_iri: "http://qudt.org/vocab/unit#DEG_C".into(),
            },
            PointBinding {
                observation: true,
                static_value: None,
                operating_status: None,
                observable: false,
                enumeration_kind: None,
                quantity_kind: None,
                property_id: property.into(),
                symbol_id: sensor.into(),
                location_id: Some(location.into()),
                label: "Supply temp".into(),
                unit_iri: "http://qudt.org/vocab/unit#DEG_C".into(),
            },
        ],
        diagnostics: vec![],
    }
}
#[test]
fn leader_uses_exact_connection_point_and_escapes_source_iris() {
    let loc = "https://vendor.example/cp/supply-air";
    let (svg, diagnostics) = render(&fixture(loc, "https://vendor.example/connection/supply"));
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    assert!(svg.contains("data-observation-location=\"https://vendor.example/cp/supply-air\""));
    assert!(svg.contains(
        "data-property-id=\"https://vendor.example/property/supply?name=temp&amp;unit=degC\""
    ));
    assert!(
        svg.contains("data-sensor-id=\"https://vendor.example/sensor/temp?site=A&amp;tag=T%26S\"")
    );
    assert!(svg.contains("cx=\"148\" cy=\"116\""));
}
#[test]
fn connection_observation_uses_route_midpoint() {
    let id = "https://vendor.example/connection/actual";
    let (svg, diagnostics) = render(&fixture(id, id));
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    assert!(svg.contains("data-observation-location=\"https://vendor.example/connection/actual\""));
    assert!(svg.contains("cx=\"260\" cy=\"116\""));
}
#[test]
fn unknown_location_is_reported_without_a_guessed_leader() {
    let (svg, diagnostics) = render(&fixture(
        "https://vendor.example/cp/unmapped",
        "https://vendor.example/connection/actual",
    ));
    assert!(svg.is_empty());
    assert!(diagnostics
        .iter()
        .any(|d| d.code == "MeasurementLocationUnresolved"));
}

#[test]
fn sensor_owned_metadata_does_not_become_a_physical_observation() {
    let mut scene = fixture(
        "https://vendor.example/cp/supply-air",
        "https://vendor.example/connection/supply",
    );
    let mut metadata = scene.bindings[1].clone();
    metadata.observation = false;
    metadata.property_id = "https://vendor.example/property/sensor-output".into();
    metadata.location_id = None;
    scene.bindings.push(metadata);
    let (leaders, diagnostics) = crate::measurement::leaders(&scene);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    assert_eq!(leaders.len(), 1);
    assert_eq!(leaders[0].location, "https://vendor.example/cp/supply-air");
}
#[test]
fn actual_observation_missing_its_location_remains_a_diagnostic() {
    let mut scene = fixture(
        "https://vendor.example/cp/supply-air",
        "https://vendor.example/connection/supply",
    );
    scene.bindings[1].location_id = None;
    let (leaders, diagnostics) = crate::measurement::leaders(&scene);
    assert!(leaders.is_empty());
    assert!(diagnostics
        .iter()
        .any(|d| d.code == "MeasurementLocationMissing"));
}
