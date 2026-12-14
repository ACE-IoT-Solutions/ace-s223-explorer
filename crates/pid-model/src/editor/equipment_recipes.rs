//! Native authoring contexts for assemblies whose class shape requires children.
use super::EditorChoice;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
/// One implemented atomic composition recipe, with explicit service choices.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorEquipmentRecipe {
    /// Actual equipment catalog template id.
    pub template: String,
    /// User-selectable service values; empty when the recipe needs no choice.
    pub modes: Vec<EditorChoice>,
}
pub(super) fn catalog() -> Vec<EditorEquipmentRecipe> {
    ["vav-terminal", "fan-powered-terminal", "fan-coil-unit"]
        .into_iter()
        .map(|template| EditorEquipmentRecipe {
            template: template.into(),
            modes: if template == "fan-coil-unit" {
                [
                    ("cooling", "Cooling fan coil unit"),
                    ("heating", "Heating fan coil unit"),
                ]
                .into_iter()
                .map(|(value, label)| EditorChoice {
                    value: value.into(),
                    label: label.into(),
                    source_id: Some(format!(
                        "{}Role-{}",
                        s223_model::S223_NS,
                        if value == "cooling" {
                            "Cooling"
                        } else {
                            "Heating"
                        }
                    )),
                })
                .collect()
            } else {
                vec![]
            },
        })
        .collect()
}
