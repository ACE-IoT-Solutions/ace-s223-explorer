use super::*;

/// Convert legacy presentation groups atomically; invalid data returns diagnostics.
pub fn materialize_legacy(doc: &ProjectDocument) -> Result<ProjectDocument, Vec<Diagnostic>> {
    let legacy = doc.brick_containers.clone();
    if let Some(item) = doc.equipment.iter().find(|e| {
        e.brick_container
            .as_ref()
            .is_some_and(|id| !legacy.iter().any(|c| &c.id == id))
    }) {
        return Err(error(
            "MissingBrickContainer",
            "Legacy presentation assignment references an absent group",
            vec![item.id.clone()],
        ));
    }
    if legacy.is_empty() {
        return Ok(doc.clone());
    }
    let mut next = doc.clone();
    next.brick_containers.clear();
    for (index, container) in legacy.iter().enumerate() {
        let mut members = container.members.clone();
        members.extend(
            doc.equipment
                .iter()
                .filter(|e| e.brick_container.as_deref() == Some(&container.id))
                .map(|e| e.id.clone()),
        );
        if let Some(missing) = members.iter().find(|id| {
            !doc.equipment.iter().any(|e| &e.id == *id)
                && !doc.systems.iter().flatten().any(|s| &s.id == *id)
        }) {
            return Err(error(
                "InvalidBrickContainerMember",
                "Legacy membership references an absent entity",
                vec![container.id.clone(), missing.clone()],
            ));
        }
        let preset = recipe(&container.brick_class_iri).ok_or_else(|| {
            error(
                "UnsupportedBrickContainerClass",
                "Legacy group class is not a supported pinned authoring recipe",
                vec![container.id.clone(), container.brick_class_iri.clone()],
            )
        })?;
        let existing: Vec<_> = next
            .equipment
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                preset.template.as_deref() == Some(e.template.as_str()) && members.contains(&e.id)
            })
            .map(|(i, _)| i)
            .collect();
        if existing.len() > 1 {
            return Err(error(
                "AmbiguousLegacyBrickContainer",
                "Legacy group has multiple matching physical assets; choose one explicitly",
                vec![container.id.clone()],
            ));
        }
        if existing.len() == 1 {
            // Legacy groups were presentation only and may span pump/VAV/child
            // assemblies. Adopt the actual matching asset; never reinterpret
            // that old broad list as new physical containment.
            let target = &mut next.equipment[existing[0]];
            if target
                .brick_class_iri
                .as_ref()
                .is_some_and(|c| c != &preset.class_iri)
            {
                return Err(error(
                    "BrickContainerMembershipConflict",
                    "Existing asset has a conflicting authored preset",
                    vec![target.id.clone(), container.id.clone()],
                ));
            }
            target.brick_class_iri = Some(preset.class_iri);
        } else {
            next = instantiate_recipe(
                &next,
                &container.brick_class_iri,
                &container.id,
                &container.name,
                Point {
                    x: 80.0 + index as f64 * 240.0,
                    y: 80.0,
                },
                None,
                false,
            )?;
            next = set_members(&next, &container.id, &members)?;
        }
        let mut archived = container.clone();
        archived.members = members
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        next.legacy_brick_groups
            .get_or_insert_with(Vec::new)
            .push(archived);
    }
    for item in &mut next.equipment {
        item.brick_container = None;
    }
    Ok(next)
}
