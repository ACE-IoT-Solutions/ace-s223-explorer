//! Actual legal authored control hosts, never inferred in browser code.
use super::EditorChoice;
use crate::ProjectDocument;
pub(super) fn choices(doc: &ProjectDocument) -> Vec<EditorChoice> {
    let catalog = s223_model::equipment_catalog();
    let mut equipment: Vec<_> = doc
        .equipment
        .iter()
        .filter(|e| {
            catalog
                .iter()
                .any(|t| t.id == e.template && s223_model::class_is_a(&t.s223_class, "Equipment"))
        })
        .collect();
    equipment.sort_by_key(|e| (e.template != "controller", e.name.clone(), e.id.clone()));
    equipment
        .into_iter()
        .map(|e| super::inspector_candidates::named_choice(doc, &e.id, &e.name))
        .chain(
            doc.systems
                .iter()
                .flatten()
                .map(|s| super::inspector_candidates::named_choice(doc, &s.id, &s.name)),
        )
        .collect()
}
