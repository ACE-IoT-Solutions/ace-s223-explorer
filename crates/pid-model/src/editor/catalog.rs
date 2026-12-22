//! Editing choices from authoritative Rust registries and source-checked QUDT data.
use super::types::{EditorCatalog, EditorChoice, QuantityChoice};
use std::sync::OnceLock;

static CATALOG: OnceLock<Result<EditorCatalog, String>> = OnceLock::new();

fn words(value: &str) -> String {
    let mut result = String::new();
    for ch in value.chars() {
        if ch == '-' || ch == '_' {
            result.push(' ');
        } else {
            if ch.is_uppercase() && !result.is_empty() {
                result.push(' ');
            }
            result.push(ch);
        }
    }
    result
}
fn choice(value: &str, label: String, source_id: Option<String>) -> EditorChoice {
    EditorChoice {
        value: value.into(),
        label,
        source_id,
    }
}

/// Lazily initialize source-checked choices without loading or running SHACL.
pub fn catalog() -> Result<EditorCatalog, String> {
    catalog_ref().cloned()
}
pub(super) fn catalog_ref() -> Result<&'static EditorCatalog, String> {
    CATALOG.get_or_init(load).as_ref().map_err(Clone::clone)
}
fn load() -> Result<EditorCatalog, String> {
    let qudt = s223_model::qudt::catalog();
    Ok(EditorCatalog {
        brick_container_classes: crate::brick_groups::brick_container_classes(),
        equipment_categories: super::equipment_categories::categories(),
        translation_kinds: Some(super::movement::supported_kinds().to_vec()),
        equipment: s223_model::equipment_catalog()
            .iter()
            .cloned()
            .map(|mut t| {
                if crate::equipment_composites::supported(&t.id) {
                    t.authoring_available = true;
                    t.availability_reason = None;
                }
                t
            })
            .collect(),
        equipment_recipes: super::equipment_recipes::catalog(),
        styles: super::symbols::symbol_styles().into(),
        symbols: s223_model::equipment_catalog()
            .iter()
            .map(|template| {
                (
                    template.id.clone(),
                    super::symbols::palette_symbol_svg(&template.s223_class),
                )
            })
            .collect(),
        controls: s223_model::control_catalog(),
        control_categories: super::control_categories::categories(&s223_model::control_catalog()),
        brick_presets: crate::brick_authoring::catalog().to_vec(),
        media: s223_model::accepted_media()
            .into_iter()
            .map(|key| {
                choice(
                    key,
                    words(key),
                    s223_model::medium_class(key)
                        .map(|name| format!("{}{name}", s223_model::S223_NS)),
                )
            })
            .collect(),
        directions: ["inlet", "outlet", "bidirectional"]
            .into_iter()
            .map(|key| choice(key, words(key), None))
            .collect(),
        roles: s223_model::accepted_semantic_roles()
            .iter()
            .map(|name| {
                choice(
                    name,
                    words(name.strip_prefix("Role-").unwrap_or(name)),
                    Some(format!("{}{name}", s223_model::S223_NS)),
                )
            })
            .collect(),
        quantities: qudt
            .quantities
            .iter()
            .map(|kind| QuantityChoice {
                value: kind.value.clone(),
                label: kind.label.clone(),
                units: kind.units.clone(),
            })
            .collect(),
        units: qudt
            .units
            .iter()
            .map(|unit| {
                choice(
                    &unit.value,
                    unit.label.clone(),
                    Some(unit.source_id.clone()),
                )
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quantity_choices_and_units_match_actual_registry_contracts() {
        let choices = catalog().unwrap();
        assert_eq!(choices.media.len(), s223_model::accepted_media().len());
        assert!(!choices.media.iter().any(|choice| choice.value == "control"));
        let mut constrained_ports = 0;
        let mut unspecified_ports = 0;
        for control in &choices.controls {
            for port in &control.ports {
                assert!(["real", "integer", "boolean", "string", "enumeration"]
                    .contains(&port.data_type.as_str()));
                if port.quantity_kind.is_empty() {
                    unspecified_ports += 1;
                } else {
                    constrained_ports += 1;
                    let kind = choices
                        .quantities
                        .iter()
                        .find(|kind| kind.value == port.quantity_kind)
                        .expect("declared registry quantity exists in pinned QUDT");
                    if !port.unit.is_empty() {
                        assert!(kind.units.contains(&port.unit));
                    }
                }
                if !port.unit.is_empty() {
                    assert!(choices.units.iter().any(|unit| unit.value == port.unit));
                }
            }
        }
        assert!(
            constrained_ports > 0,
            "compatibility interface retains its declared QUDT facets"
        );
        assert!(
            unspecified_ports > 0,
            "unconstrained registry connectors stay unspecified"
        );
        let celsius = choices
            .units
            .iter()
            .find(|unit| unit.value == "http://qudt.org/vocab/unit/DEG_C")
            .unwrap();
        assert!(celsius.label.contains("°C"));
    }
}
