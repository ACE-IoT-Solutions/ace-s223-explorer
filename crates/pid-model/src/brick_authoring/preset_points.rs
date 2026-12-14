//! Useful declared Points for presets, with no fabricated measured values or control targets.
use crate::*;
pub(super) fn add(doc: &mut ProjectDocument, id: &str) {
    let Some(owner) = doc.equipment.iter().find(|e| e.id == id) else {
        return;
    };
    let template = owner.template.clone();
    let name = owner.name.clone();
    let (quantity, unit, behavior, label) = match template.as_str() {
        "fan" => (
            "DimensionlessRatio",
            "UNITLESS",
            "actuatable",
            "Speed command",
        ),
        "damper" | "control-valve" => (
            "DimensionlessRatio",
            "UNITLESS",
            "actuatable",
            "Position command",
        ),
        "pump" | "air-filter" => ("Pressure", "PA", "observable", "Outlet pressure"),
        _ => ("Temperature", "DEG_C", "observable", "Supply temperature"),
    };
    let property = crate::equipment_composites::allocate(doc, &format!("{id}-point"));
    let endpoint = owner
        .ports
        .iter()
        .find(|p| p.role == "outlet")
        .map(|p| p.id.clone());
    let medium = endpoint
        .as_ref()
        .and_then(|p| owner.ports.iter().find(|v| v.id == *p))
        .map(|p| p.medium.clone());
    let property_owner = if behavior == "observable" {
        endpoint
            .map(|p| format!("{id}:{p}"))
            .unwrap_or_else(|| id.into())
    } else {
        id.into()
    };
    doc.properties.push(Property {
        id: property,
        owner: property_owner,
        name: format!("{name}: {label}"),
        quantity_kind: format!("http://qudt.org/vocab/quantitykind/{quantity}"),
        unit: format!("http://qudt.org/vocab/unit/{unit}"),
        behavior: Some(behavior.into()),
        of_medium: medium,
        of_substance: None,
        enumeration_kind: None,
        enumeration_value: None,
        aspects: None,
        external_references: None,
        value: None,
        setpoint: None,
        deadband: None,
    });
}
