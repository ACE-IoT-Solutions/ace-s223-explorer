//! Explicit contextual actuator construction with a newly authored command Property.
use super::records::error;
use crate::{Diagnostic, Point, ProjectDocument, Severity};
use serde_json::json;

pub(super) fn target_exists(doc: &ProjectDocument, id: &str) -> bool {
    doc.equipment.iter().find(|e| e.id == id).is_some_and(|e| {
        s223_model::equipment_catalog().iter().any(|t| {
            t.id == e.template
                && s223_model::class_is_a(&t.s223_class, "Equipment")
                && !s223_model::class_is_a(&t.s223_class, "Actuator")
        })
    })
}
pub(super) fn create(
    doc: &ProjectDocument,
    target: &str,
    signal: &str,
    point: Option<Point>,
) -> Result<(ProjectDocument, String), Diagnostic> {
    if !target_exists(doc, target) {
        return Err(error(
            "InvalidActuatorTarget",
            "Choose existing physical Equipment to actuate",
            vec![target.into()],
        ));
    }
    if !matches!(signal, "modulating" | "binary") {
        return Err(error(
            "InvalidActuatorSignal",
            "Choose an explicit modulating ratio or binary on/off command",
            vec![target.into()],
        ));
    }
    let point =
        point.unwrap_or_else(|| super::placement::point(&serde_json::to_value(doc).unwrap()));
    if !point.x.is_finite() || !point.y.is_finite() {
        return Err(error(
            "EditorInvalidPosition",
            "Choose finite actuator coordinates",
            vec![target.into()],
        ));
    }
    let mut next = doc.clone();
    let id = crate::equipment_composites::allocate(&next, &format!("{target}-actuator"));
    next.equipment.push(serde_json::from_value(json!({"id":id,"template":"actuator","name":format!("{target} actuator"),"layout":point,"ports":[],"actuates":target})).expect("typed actuator"));
    let command = crate::equipment_composites::allocate(&next, &format!("{id}-command"));
    let mut property = json!({"id":command,"owner":id,"name":if signal=="modulating"{"Modulating ratio command"}else{"Binary on/off command"},"quantityKind":"","unit":"","value":null,"behavior":"actuatable"});
    if signal == "modulating" {
        property["quantityKind"] = json!("http://qudt.org/vocab/quantitykind/DimensionlessRatio");
        property["unit"] = json!("http://qudt.org/vocab/unit/UNITLESS");
    } else {
        property["enumerationKind"] = json!("Binary-OnOff");
    }
    next.properties
        .push(serde_json::from_value(property).expect("typed actuator command"));
    let diagnostics = crate::validate(&next);
    if let Some(error) = diagnostics
        .into_iter()
        .find(|d| d.severity == Severity::Error)
    {
        return Err(error);
    }
    Ok((next, id))
}
