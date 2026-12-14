//! Physical member choices and atomic parent-side editing use the same native rules as child editing.
use super::{inspector_candidates, records::*, types::*};
use crate::{Diagnostic, ProjectDocument};
use serde_json::{json, Value};
pub(super) fn choices(doc: &ProjectDocument, parent: &str) -> Vec<EditorChoice> {
    doc.equipment
        .iter()
        .filter(|child| {
            child.id != parent
                && (child.contained_in.as_deref() == Some(parent)
                    || inspector_candidates::containment_parents(doc, &child.id)
                        .iter()
                        .any(|candidate| candidate.value == parent))
        })
        .map(|child| inspector_candidates::named_choice(doc, &child.id, &child.name))
        .collect()
}
pub(super) fn set(
    document: &mut Value,
    parent: &EditorTarget,
    value: &Value,
    catalog: &EditorCatalog,
) -> Result<(), Diagnostic> {
    let members: Vec<String> = serde_json::from_value(value.clone()).map_err(|_| {
        error(
            "EditorInvalidMembers",
            "Choose a list of member identifiers.",
            vec![parent.id.clone()],
        )
    })?;
    let typed: ProjectDocument =
        serde_json::from_value(document.clone()).expect("current typed document");
    let accepted = choices(&typed, &parent.id);
    for id in &members {
        if !accepted.iter().any(|choice| choice.value == *id) {
            return Err(error(
                "EditorInvalidMember",
                "Choose an available physical component without a conflicting parent or cycle.",
                vec![parent.id.clone(), id.clone()],
            ));
        }
    }
    for child in &typed.equipment {
        let next = if members.contains(&child.id) {
            Some(parent.id.as_str())
        } else if child.contained_in.as_deref() == Some(&parent.id) {
            None
        } else {
            continue;
        };
        super::fields::set(
            document,
            &target(EditorKind::Equipment, &child.id),
            &EditorField::ContainedIn,
            &json!(next),
            catalog,
        )?;
    }
    Ok(())
}
