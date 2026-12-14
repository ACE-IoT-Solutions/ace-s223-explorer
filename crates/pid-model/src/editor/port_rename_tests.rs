use super::*;
use serde_json::json;

#[test]
fn renaming_port_preserves_same_owner_pair_and_exact_observation_references() {
    let mut document =
        crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap();
    let fan = document
        .equipment
        .iter_mut()
        .find(|e| e.id == "fan")
        .unwrap();
    fan.ports
        .iter_mut()
        .find(|p| p.id == "air-in")
        .unwrap()
        .paired_with = Some("air-out".into());
    fan.ports
        .iter_mut()
        .find(|p| p.id == "air-out")
        .unwrap()
        .paired_with = Some("air-in".into());
    document.sensors[0].observation_location = Some("fan:air-out".into());
    document
        .properties
        .iter_mut()
        .find(|p| p.id == "supply-temp")
        .unwrap()
        .owner = "fan:air-out".into();
    let coil = document
        .equipment
        .iter_mut()
        .find(|e| e.id == "coil")
        .unwrap();
    coil.ports
        .iter_mut()
        .find(|p| p.id == "air-in")
        .unwrap()
        .paired_with = Some("air-out".into());
    coil.ports
        .iter_mut()
        .find(|p| p.id == "air-out")
        .unwrap()
        .paired_with = Some("air-in".into());
    let change = apply_operation(&EditorRequest {
        document,
        operation: EditorOperation::Set {
            target: EditorTarget {
                kind: EditorKind::Port,
                id: "air-out".into(),
                owner: Some("fan".into()),
            },
            field: EditorField::Identifier,
            value: json!("discharge"),
        },
    });
    assert!(change.applied, "{:?}", change.diagnostics);
    let fan = change
        .document
        .equipment
        .iter()
        .find(|e| e.id == "fan")
        .unwrap();
    assert_eq!(
        fan.ports
            .iter()
            .find(|p| p.id == "air-in")
            .unwrap()
            .paired_with
            .as_deref(),
        Some("discharge")
    );
    let coil = change
        .document
        .equipment
        .iter()
        .find(|e| e.id == "coil")
        .unwrap();
    assert_eq!(
        coil.ports
            .iter()
            .find(|p| p.id == "air-in")
            .unwrap()
            .paired_with
            .as_deref(),
        Some("air-out")
    );
    assert_eq!(
        change.document.sensors[0].observation_location.as_deref(),
        Some("fan:discharge")
    );
    assert_eq!(
        change
            .document
            .properties
            .iter()
            .find(|p| p.id == "supply-temp")
            .unwrap()
            .owner,
        "fan:discharge"
    );
}
