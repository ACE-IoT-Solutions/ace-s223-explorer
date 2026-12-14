//! Palette families derived from published control class paths, with no browser URI rules.
use super::types::EditorControlCategory;
use std::collections::BTreeMap;
pub(super) fn categories(
    controls: &[s223_model::ControlImplementation],
) -> Vec<EditorControlCategory> {
    let mut groups = BTreeMap::<String, Vec<String>>::new();
    for control in controls {
        let category = if control.class_iri == s223_model::SUPPLY_AIR_CONTROL {
            "Saved-model compatibility".into()
        } else {
            let path = control.class_iri.split('#').next_back().unwrap_or("");
            let parts = path
                .strip_prefix("Buildings.Controls.OBC.CDL.")
                .unwrap_or(path)
                .split('.')
                .collect::<Vec<_>>();
            if parts.len() > 1 {
                parts[..parts.len() - 1].join(" / ")
            } else {
                "Other published blocks".into()
            }
        };
        groups
            .entry(category)
            .or_default()
            .push(control.class_iri.clone());
    }
    groups
        .into_iter()
        .map(|(label, class_iris)| EditorControlCategory {
            id: label.clone(),
            label,
            class_iris,
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_actual_registry_class_has_one_authoritative_palette_family() {
        let controls = s223_model::control_catalog();
        let groups = categories(&controls);
        let mut listed = groups
            .iter()
            .flat_map(|g| g.class_iris.clone())
            .collect::<Vec<_>>();
        listed.sort();
        let mut actual = controls
            .iter()
            .map(|c| c.class_iri.clone())
            .collect::<Vec<_>>();
        actual.sort();
        assert_eq!(listed, actual);
        assert!(groups.iter().any(|g| g.label == "Reals / Sources"));
        assert!(groups.iter().any(|g| g.label == "Logical"));
    }
}
