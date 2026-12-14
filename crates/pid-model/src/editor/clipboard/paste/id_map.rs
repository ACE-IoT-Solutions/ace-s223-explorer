use crate::{Diagnostic, ProjectDocument};
use std::collections::{BTreeMap, BTreeSet};

fn fail(code: &str, message: impl Into<String>, ids: Vec<String>) -> Vec<Diagnostic> {
    vec![super::super::super::records::error(code, message, ids)]
}

fn source_ids(document: &ProjectDocument) -> Vec<String> {
    document
        .equipment
        .iter()
        .map(|x| x.id.clone())
        .chain(document.connections.iter().map(|x| x.id.clone()))
        .chain(document.zones.iter().map(|x| x.id.clone()))
        .chain(document.properties.iter().map(|x| x.id.clone()))
        .chain(document.sensors.iter().map(|x| x.id.clone()))
        .chain(document.function_blocks.iter().map(|x| x.id.clone()))
        .chain(
            document
                .function_wires
                .iter()
                .flatten()
                .map(|x| x.id.clone()),
        )
        .chain(document.brick_containers.iter().map(|x| x.id.clone()))
        .chain(document.systems.iter().flatten().map(|x| x.id.clone()))
        .chain(
            document
                .semantic_zones
                .iter()
                .flatten()
                .map(|x| x.id.clone()),
        )
        .chain(
            document
                .legacy_brick_groups
                .iter()
                .flatten()
                .map(|x| x.id.clone()),
        )
        .collect()
}

pub(super) fn allocate_ids(
    fragment: &ProjectDocument,
    target: &ProjectDocument,
) -> Result<BTreeMap<String, String>, Vec<Diagnostic>> {
    let value = serde_json::to_value(target).expect("typed document serializes");
    let mut used = super::super::super::records::all_ids(&value);
    let mut map = BTreeMap::new();
    for old in source_ids(fragment) {
        if map.contains_key(&old) {
            return Err(fail(
                "EditorClipboardDuplicateId",
                "Clipboard records must have globally unique identifiers",
                vec![old],
            ));
        }
        let next = super::super::super::records::allocate(&format!("{old}-copy"), &used);
        used.insert(next.clone());
        map.insert(old, next);
    }
    Ok(map)
}

pub(super) fn property_ids(doc: &ProjectDocument) -> BTreeSet<String> {
    doc.properties.iter().map(|x| x.id.clone()).collect()
}

pub(super) fn resource_key_map(
    doc: &ProjectDocument,
    ids: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let mut map = ids.clone();
    for equipment in &doc.equipment {
        if let Some(new_equipment) = ids.get(&equipment.id) {
            for port in &equipment.ports {
                map.insert(
                    format!("{}:{}", equipment.id, port.id),
                    format!("{}:{}", new_equipment, port.id),
                );
            }
        }
    }
    map
}

pub(super) fn remap_required(
    map: &BTreeMap<String, String>,
    value: &str,
    category: &str,
) -> Result<String, Vec<Diagnostic>> {
    map.get(value).cloned().ok_or_else(|| {
        fail(
            "EditorClipboardBrokenReference",
            format!("Clipboard {category} reference is outside its typed closure"),
            vec![value.into()],
        )
    })
}
