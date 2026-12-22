//! Palette sections derived from pinned class ancestry and actual port media.
use serde::{Deserialize, Serialize};
use ts_rs::TS;
/// One native equipment palette category; dual-service equipment can occur in two sections.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorEquipmentCategory {
    /// Stable category key.
    pub id: String,
    /// User-facing domain label.
    pub label: String,
    /// Actual catalog template identifiers assigned to the category.
    pub template_ids: Vec<String>,
}
pub(super) fn categories() -> Vec<EditorEquipmentCategory> {
    let mut groups = [
        ("sensors", "Sensors"),
        ("air", "Air"),
        ("water", "Water"),
        ("electrical", "Electrical"),
        ("spaces", "Spaces"),
        ("other", "Other equipment"),
    ]
    .map(|(id, label)| EditorEquipmentCategory {
        id: id.into(),
        label: label.into(),
        template_ids: vec![],
    });
    for t in s223_model::equipment_catalog() {
        let mut assigned = false;
        for g in &mut groups {
            let yes = match g.id.as_str() {
                "sensors" => t.sensor,
                "spaces" => s223_model::class_is_a(&t.s223_class, "DomainSpace"),
                "air" => {
                    !t.sensor
                        && t.ports
                            .iter()
                            .any(|p| s223_model::medium_family(&p.medium) == "air")
                }
                "water" => {
                    !t.sensor
                        && t.ports
                            .iter()
                            .any(|p| s223_model::medium_family(&p.medium) == "water")
                }
                "electrical" => {
                    !t.sensor
                        && t.ports
                            .iter()
                            .any(|p| s223_model::medium_family(&p.medium) == "electricity")
                }
                _ => false,
            };
            if yes {
                g.template_ids.push(t.id.clone());
                assigned = true;
            }
        }
        if !assigned {
            groups.last_mut().unwrap().template_ids.push(t.id.clone());
        }
    }
    groups.into_iter().collect()
}
