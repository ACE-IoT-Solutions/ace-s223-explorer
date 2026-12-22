//! Standard Brick composition for explicit view packages; S223 containment is unchanged.
use crate::{
    diag,
    source::{Model, APP, RDF_TYPE, S223},
    Diagnostic, Entity, EntityKind, Relationship, BRICK_NS, REC_NS,
};
use std::collections::{BTreeMap, BTreeSet};
fn relation(source: &str, predicate: &str, target: &str, evidence: Vec<String>) -> Relationship {
    Relationship {
        source_id: source.into(),
        predicate_iri: predicate.into(),
        target_id: target.into(),
        source_ids: evidence,
    }
}
fn target_entities(
    model: &Model,
    source: &str,
    entities: &BTreeMap<String, Entity>,
    seen: &mut BTreeSet<String>,
) -> BTreeSet<String> {
    if !seen.insert(source.into()) {
        return BTreeSet::new();
    }
    if let Some(entity) = entities.get(source) {
        if entity.kind == EntityKind::Point {
            let owners = model.inverse(&format!("{S223}hasProperty"), source);
            let targets: BTreeSet<_> = owners
                .iter()
                .flat_map(|id| target_entities(model, id, entities, seen))
                .collect();
            if !targets.is_empty() {
                return targets;
            }
        }
        return [source.into()].into_iter().collect();
    }
    let mut references = model.inverse(&format!("{S223}hasConnectionPoint"), source);
    references.extend(model.inverse(&format!("{S223}executes"), source));
    references.extend(model.iris(source, &format!("{S223}hasProperty")));
    references.extend(model.iris(source, &format!("{S223}observes")));
    references.extend(model.iris(source, &format!("{S223}connectsAt")));
    references
        .iter()
        .flat_map(|id| target_entities(model, id, entities, seen))
        .collect()
}
pub(crate) fn source_members(model: &Model, source: &str) -> Vec<String> {
    let private = model.iris(source, &format!("{APP}hasPresentationMember"));
    if !private.is_empty() {
        return private;
    }
    [
        format!("{BRICK_NS}hasPart"),
        format!("{BRICK_NS}hasPoint"),
        format!("{REC_NS}includes"),
        format!("{REC_NS}hasPart"),
    ]
    .iter()
    .flat_map(|predicate| model.iris(source, predicate))
    .collect()
}
pub(crate) fn add(
    model: &Model,
    entities: &mut BTreeMap<String, Entity>,
    relationships: &mut Vec<Relationship>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let groups: Vec<_> = model
        .subjects()
        .filter_map(|source| {
            let marked = model.has(source, RDF_TYPE, &format!("{APP}BrickPresentationGroup"));
            let class = model
                .first_iri(source, &format!("{APP}brickClass"))
                .or_else(|| {
                    model
                        .iris(source, RDF_TYPE)
                        .into_iter()
                        .find(|class| pid_model::brick_groups::brick_container_class(class))
                });
            let class = class?;
            if !marked && entities.contains_key(source) {
                return None;
            }
            Some((source.clone(), class))
        })
        .collect();
    for (source, class) in &groups {
        if !pid_model::brick_groups::brick_container_class(class) {
            continue;
        }
        let ancestors = pid_model::brick_authoring::class_ancestors(class).unwrap();
        let is_a = |root: &str| class == root || ancestors.iter().any(|a| a == root);
        let kind = if is_a(&format!("{BRICK_NS}Equipment")) {
            EntityKind::Equipment
        } else if is_a(&format!("{REC_NS}Space")) || is_a(&format!("{REC_NS}Zone")) {
            EntityKind::Space
        } else {
            EntityKind::Collection
        };
        entities.insert(
            source.clone(),
            Entity {
                source_id: source.clone(),
                class_iri: class.clone(),
                label: model
                    .literal(source, &format!("{APP}viewLabel"))
                    .unwrap_or_else(|| model.label(source)),
                kind,
            },
        );
    }
    let mut added = Vec::new();
    for (source, _) in &groups {
        let Some(parent) = entities.get(source) else {
            continue;
        };
        let selected = source_members(model, source);
        let mut targets: BTreeSet<_> = selected
            .iter()
            .flat_map(|id| target_entities(model, id, entities, &mut BTreeSet::new()))
            .filter(|id| id != source)
            .collect();
        // Selecting an assembly plus one of its components does not give the
        // component two direct Brick owners.
        targets = targets
            .iter()
            .filter(|id| {
                !targets.iter().any(|other| {
                    other != *id
                        && relationships.iter().any(|r| {
                            r.source_id == *other
                                && r.target_id == **id
                                && r.predicate_iri == format!("{BRICK_NS}hasPart")
                        })
                })
            })
            .cloned()
            .collect();
        if targets.is_empty() {
            diagnostics.push(diag("EmptyBrickContainer","Container has no representable Brick member; select compatible equipment or Points.".into(),vec![source.clone()]));
            continue;
        }
        for target in targets {
            let entity = &entities[&target];
            let predicate = if entity.kind == EntityKind::Point {
                if relationships.iter().any(|r| {
                    r.target_id == target && r.predicate_iri == format!("{BRICK_NS}hasPoint")
                }) {
                    continue;
                }
                format!("{BRICK_NS}hasPoint")
            } else if parent.kind == EntityKind::Equipment && entity.kind == EntityKind::Equipment {
                format!("{BRICK_NS}hasPart")
            } else if parent.kind == EntityKind::Space && entity.kind == EntityKind::Space {
                format!("{REC_NS}hasPart")
            } else if parent.kind == EntityKind::Collection {
                format!("{REC_NS}includes")
            } else {
                continue;
            };
            added.push(relation(
                source,
                &predicate,
                &target,
                selected.iter().cloned().chain([source.clone()]).collect(),
            ));
        }
    }
    // A compatible package around direct members refines the Brick decomposition
    // under the existing container. No S223 physical relation is rewritten.
    let part = format!("{BRICK_NS}hasPart");
    for (group, _) in &groups {
        if !entities
            .get(group)
            .is_some_and(|e| e.kind == EntityKind::Equipment)
        {
            continue;
        }
        let members: BTreeSet<_> = added
            .iter()
            .filter(|r| r.source_id == *group && r.predicate_iri == part)
            .map(|r| r.target_id.clone())
            .collect();
        if members.is_empty() {
            continue;
        }
        let parents: BTreeSet<_> = relationships
            .iter()
            .filter(|r| r.predicate_iri == part && members.contains(&r.target_id))
            .map(|r| r.source_id.clone())
            .filter(|p| !members.contains(p))
            .collect();
        if parents.len() == 1 {
            let parent = parents.first().unwrap();
            if members.iter().all(|member| {
                relationships.iter().any(|r| {
                    r.source_id == *parent && r.target_id == *member && r.predicate_iri == part
                })
            }) {
                relationships.retain(|r| {
                    !(r.source_id == *parent
                        && members.contains(&r.target_id)
                        && r.predicate_iri == part)
                });
                added.push(relation(
                    parent,
                    &part,
                    group,
                    vec![parent.clone(), group.clone()],
                ));
            }
        }
    }
    relationships.extend(added);
}
/// Lift an external flow through authored wrappers while preserving every leaf flow.
pub(crate) fn lift_flows(
    entities: &BTreeMap<String, Entity>,
    relationships: &mut Vec<Relationship>,
) {
    let feeds = format!("{BRICK_NS}feeds");
    let part = format!("{BRICK_NS}hasPart");
    let parents: BTreeMap<_, _> = relationships
        .iter()
        .filter(|r| r.predicate_iri == part)
        .map(|r| (r.target_id.clone(), r.source_id.clone()))
        .collect();
    let ancestors = |id: &str| {
        let mut chain = vec![id.to_owned()];
        let mut seen = BTreeSet::from([id.to_owned()]);
        while let Some(parent) = parents.get(chain.last().unwrap()) {
            if !seen.insert(parent.clone()) {
                break;
            }
            chain.push(parent.clone());
        }
        chain
    };
    let mut lifted = BTreeMap::new();
    for edge in relationships.iter().filter(|r| r.predicate_iri == feeds) {
        let sources = ancestors(&edge.source_id);
        let targets = ancestors(&edge.target_id);
        for a in &sources {
            for b in &targets {
                if a != b
                    && !ancestors(a).contains(b)
                    && !ancestors(b).contains(a)
                    && entities.contains_key(a)
                    && entities.contains_key(b)
                {
                    lifted.insert((a.clone(), b.clone()), edge.source_ids.clone());
                }
            }
        }
    }
    for ((a, b), ids) in &lifted {
        if !lifted.contains_key(&(b.clone(), a.clone())) {
            relationships.push(relation(a, &feeds, b, ids.clone()));
        }
    }
}
