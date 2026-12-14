//! Preserve generation intent through incomplete model edits without retaining stale programs.
use crate::{
    generation::{fingerprint, owner_key, remove},
    *,
};
use pid_model::ProjectDocument;
use std::collections::{BTreeMap, BTreeSet};

/// Recompute attached source controls after semantic edits, including suspended owners.
pub fn refresh_generated_controls(document: &ProjectDocument) -> G36GenerationResult {
    let mut next = document.clone();
    let expected = fingerprint(document);
    let mut sequences = BTreeSet::new();
    let mut records: Vec<_> = document
        .generated_controls
        .iter()
        .flatten()
        .filter(|s| {
            !s.detached
                && (owner_key(document, &s.owner).is_none()
                    || s.model_fingerprint != expected
                    || s.source_hash != include_str!("../../../data/g36/source-pin.sha256").trim())
        })
        .cloned()
        .collect();
    // Invalidate the affected generated dependency set together. Keeping a stale
    // AHU aggregate while rebuilding a terminal makes unrelated terminal validation
    // fail on the removed terminal's former request Properties.
    for source in &records {
        remove(&mut next, source);
        if let Some(current) = next
            .generated_controls
            .iter_mut()
            .flatten()
            .find(|r| r.owner == source.owner)
        {
            current.function_ids.clear();
            current.property_ids.clear();
            current.wire_ids.clear();
            current.input_properties.clear();
            current.output_properties.clear();
            current.suspended = Some(true);
        }
    }
    records.sort_by_key(|source| {
        (
            !source.sequence_ids.iter().any(|s| s == "vav-reheat"),
            source.owner.clone(),
        )
    });
    for mut source in records {
        if owner_key(&next, &source.owner).is_none() {
            remove(&mut next, &source);
            if let Some(records) = &mut next.generated_controls {
                records.retain(|s| s.owner != source.owner);
            }
            continue;
        }
        let result = generate_owner_project(&next, &source.owner, &BTreeMap::new());
        if let Some(document) = result.document {
            next = document;
            sequences.extend(result.sequence_ids);
        } else {
            source.function_ids.clear();
            source.property_ids.clear();
            source.wire_ids.clear();
            source.input_properties.clear();
            source.output_properties.clear();
            source.suspended = Some(true);
            source.suspension_diagnostics = Some(result.diagnostics);
            source.model_fingerprint = fingerprint(&next);
            source.source_hash = include_str!("../../../data/g36/source-pin.sha256")
                .trim()
                .into();
            let records = next.generated_controls.get_or_insert_with(Vec::new);
            records.retain(|s| s.owner != source.owner);
            records.push(source);
        }
    }
    let current = fingerprint(&next);
    for source in next
        .generated_controls
        .iter_mut()
        .flatten()
        .filter(|s| !s.detached)
    {
        source.model_fingerprint = current.clone();
    }
    let diagnostics = next
        .generated_controls
        .iter()
        .flatten()
        .filter(|s| s.suspended == Some(true) && !s.detached)
        .flat_map(|s| s.suspension_diagnostics.iter().flatten().cloned())
        .collect();
    G36GenerationResult {
        inspection: None,
        document: Some(next),
        diagnostics,
        sequence_ids: sequences.into_iter().collect(),
    }
}
