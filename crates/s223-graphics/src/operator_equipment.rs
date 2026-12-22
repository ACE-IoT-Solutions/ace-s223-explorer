//! Equipment-local operator rows and evidence-based fan state.
use super::{escape_svg, OperatorReading, Scene};
use std::collections::{BTreeMap, BTreeSet};
pub(super) fn rows<'a>(
    scene: &Scene,
    readings: &'a [OperatorReading],
    members: &BTreeSet<String>,
) -> Vec<&'a OperatorReading> {
    let mut unique = BTreeMap::<&str, &OperatorReading>::new();
    for reading in readings
        .iter()
        .filter(|r| members.contains(&r.symbol_id) && r.quality != "model-value")
    {
        let is_sensor = scene
            .symbols
            .iter()
            .any(|s| s.id == reading.symbol_id && s223_model::class_is_a(&s.kind, "Sensor"));
        if is_sensor || !unique.contains_key(reading.property_id.as_str()) {
            unique.insert(&reading.property_id, reading);
        }
    }
    unique.into_values().collect()
}
pub(super) fn mark(
    scene: &Scene,
    readings: &[OperatorReading],
    id: &str,
    x: f64,
    y: f64,
) -> String {
    let Some(symbol) = scene.symbols.iter().find(|s| s.id == id) else {
        return String::new();
    };
    let status_ids: BTreeSet<_> = scene
        .bindings
        .iter()
        .filter(|b| {
            b.symbol_id == id
                && b.observable
                && b.operating_status == Some(true)
                && b.enumeration_kind
                    .as_deref()
                    .is_some_and(s223_model::is_boolean_enumeration_kind)
        })
        .map(|b| b.property_id.as_str())
        .collect();
    let proof = if status_ids.len() == 1 {
        readings
            .iter()
            .find(|r| r.symbol_id == id && status_ids.contains(r.property_id.as_str()))
    } else {
        None
    };
    let state = if symbol.kind == "Fan" {
        match proof {
            Some(r) if r.quality == "good" && r.value == Some(1.) => "running",
            Some(r) if r.quality == "good" && r.value == Some(0.) => "stopped",
            _ => "unknown",
        }
    } else {
        "neutral"
    };
    format!("<g class=\"operator-equipment state-{state}\" data-equipment-id=\"{}\" transform=\"translate({x} {y})\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\"><title>{} · {state}</title><g class=\"equipment-mark\">{}</g></g>", escape_svg(id), escape_svg(&symbol.label), s223_model::glyphs::equipment_mark(&symbol.kind,symbol.measurement_code.as_deref()))
}
pub(super) fn unitless(scene: &Scene, reading: &OperatorReading) -> bool {
    scene.bindings.iter().any(|b| {
        b.property_id == reading.property_id && b.unit_iri == "http://qudt.org/vocab/unit/UNITLESS"
    })
}
