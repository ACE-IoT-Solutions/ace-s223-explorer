//! Class and composition projection from graph facts alone.
use crate::source::{Model, APP, S223};
use crate::{
    diag, BrickArtifact, Container, Entity, EntityKind, ProjectionResult, Relationship, BRICK_NS,
    REC_NS,
};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClassMap {
    s223_class: String,
    class_iri: String,
    kind: EntityKind,
    ancestors: Vec<String>,
}

pub(crate) fn generate(graph: &s223_rdf::Graph) -> ProjectionResult<BrickArtifact> {
    let model = Model::read(graph)?;
    static MAPPINGS: std::sync::OnceLock<Vec<ClassMap>> = std::sync::OnceLock::new();
    let mappings = MAPPINGS.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../ontology/brick/projection-classes.json"
        ))
        .expect("source-checked Brick projection classes")
    });
    let mut entities = BTreeMap::new();
    let mut diagnostics = Vec::new();
    let known: BTreeSet<_> = mappings
        .iter()
        .flat_map(|m| m.ancestors.iter().chain([&m.s223_class]))
        .map(String::as_str)
        .chain(["PhysicalSpace", "DomainSpace", "Zone", "Junction"])
        .collect();
    for source in model.subjects() {
        let types = model.types(source);
        if types.iter().any(|t| t == "System")
            && model.boolean(source, &format!("{APP}projectRoot")) == Some(true)
        {
            continue;
        }
        if types
            .iter()
            .any(|t| t.ends_with("Property") || t.ends_with("Sensor"))
        {
            continue;
        }
        let candidates: Vec<_> = mappings
            .iter()
            .filter(|m| types.contains(&m.s223_class))
            .collect();
        let specific: Vec<_> = candidates
            .iter()
            .copied()
            .filter(|a| {
                !candidates
                    .iter()
                    .any(|b| a.s223_class != b.s223_class && b.ancestors.contains(&a.s223_class))
            })
            .collect();
        let classes: BTreeSet<_> = specific.iter().map(|m| m.class_iri.as_str()).collect();
        if classes.len() > 1 {
            diagnostics.push(diag(
                "AmbiguousBrickMapping",
                "Incompatible graph-supported classes require a mapping decision".into(),
                vec![source.clone()],
            ));
            continue;
        }
        let choice = specific
            .first()
            .map(|m| (m.class_iri.clone(), m.kind.clone()));
        let choice = choice.or_else(|| {
            if types.iter().any(|t| t == "PhysicalSpace") {
                Some((format!("{REC_NS}Space"), EntityKind::Space))
            } else if types.iter().any(|t| t == "DomainSpace" || t == "Zone") {
                if model
                    .first_iri(source, &format!("{S223}hasDomain"))
                    .is_none()
                {
                    diagnostics.push(diag(
                        "UnsupportedBrickMapping",
                        "DomainSpace/Zone requires its declared domain before projection".into(),
                        vec![source.clone()],
                    ));
                    None
                } else {
                    let is_domain_space = types.iter().any(|t| t == "DomainSpace");
                    Some((
                        format!(
                            "{REC_NS}{}",
                            if !is_domain_space
                                && model.has(
                                    source,
                                    &format!("{S223}hasDomain"),
                                    &format!("{S223}Domain-HVAC")
                                )
                            {
                                "HVACZone"
                            } else {
                                "Zone"
                            }
                        ),
                        EntityKind::Space,
                    ))
                }
            } else if types.iter().any(|t| t == "Equipment") {
                diagnostics.push(diag(
                    "UnsupportedSpecializedBrickMapping",
                    "Projected as Equipment; no verified specialized Brick mapping".into(),
                    vec![source.clone()],
                ));
                Some((format!("{BRICK_NS}Equipment"), EntityKind::Equipment))
            } else {
                None
            }
        });
        let Some((mut class_iri, kind)) = choice else {
            continue;
        };
        let unmapped: Vec<_> = types
            .iter()
            .filter(|t| !known.contains(t.as_str()))
            .cloned()
            .collect();
        if !unmapped.is_empty() {
            diagnostics.push(diag(
                "UnsupportedBrickMapping",
                format!(
                    "No verified specialized mapping for additional types: {}",
                    unmapped.join(", ")
                ),
                vec![source.clone()],
            ));
        }
        if types.iter().any(|t| t == "SingleDuctTerminal")
            && model
                .iris(source, &format!("{S223}contains"))
                .iter()
                .any(|child| model.typed(child, "Damper"))
        {
            class_iri = format!("{BRICK_NS}VAV");
        }
        if let Some(authored) = model.first_iri(source, &format!("{APP}authoredBrickClass")) {
            let valid = pid_model::brick_authoring::catalog().iter().any(|p| {
                p.class_iri == authored
                    && types
                        .iter()
                        .any(|t| p.semantic_class_iri == format!("{S223}{t}"))
                    && (authored != format!("{REC_NS}HVACZone")
                        || model.has(
                            source,
                            &format!("{S223}hasDomain"),
                            &format!("{S223}Domain-HVAC"),
                        ))
            });
            if valid {
                class_iri = authored;
            } else {
                diagnostics.push(diag(
                    "InvalidBrickPreset",
                    "Ignored authored class that does not match a pinned semantic recipe".into(),
                    vec![source.clone()],
                ));
            }
        }
        entities.insert(
            source.clone(),
            Entity {
                source_id: source.clone(),
                class_iri,
                label: model.label(source),
                kind,
            },
        );
    }
    let mut relationships = Vec::new();
    for source in model.subjects() {
        let Some(parent) = entities.get(source) else {
            continue;
        };
        for (predicate, membership) in [
            ("contains", false),
            ("hasMember", true),
            ("encloses", true),
            ("hasDomainSpace", true),
        ] {
            for child in model.iris(source, &format!("{S223}{predicate}")) {
                let Some(target) = entities.get(&child) else {
                    continue;
                };
                let iri = if model.typed(source, "Zone")
                    && matches!(predicate, "hasDomainSpace" | "hasMember")
                    && parent.kind == EntityKind::Space
                    && target.kind == EntityKind::Space
                {
                    // Domain grouping is not a second spatial parent. REC Space
                    // constrains isPartOf to one parent, so retain zone membership
                    // with includes while room/building containment uses hasPart.
                    format!("{REC_NS}includes")
                } else if !membership
                    && parent.kind == EntityKind::Equipment
                    && target.kind == EntityKind::Equipment
                {
                    format!("{BRICK_NS}hasPart")
                } else if parent.kind == EntityKind::Space && target.kind == EntityKind::Space {
                    format!("{REC_NS}hasPart")
                } else if membership && parent.kind == EntityKind::Collection {
                    format!("{REC_NS}includes")
                } else {
                    continue;
                };
                if iri == format!("{BRICK_NS}hasPart") {
                    let is_a = |class: &str, root: &str| {
                        class == root
                            || pid_model::brick_authoring::class_ancestors(class)
                                .is_some_and(|a| a.iter().any(|v| v == root))
                    };
                    if is_a(&parent.class_iri, &format!("{BRICK_NS}HVAC_Equipment"))
                        && !is_a(&target.class_iri, &format!("{BRICK_NS}HVAC_Equipment"))
                        && !is_a(&target.class_iri, &format!("{BRICK_NS}Valve"))
                    {
                        diagnostics.push(diag("UnsupportedBrickPhysicalPart","Pinned HVAC equipment parts exclude this class; its S223 containment remains in the source model.".into(),vec![source.clone(),child]));
                        continue;
                    }
                }
                let spatial_part = iri == format!("{REC_NS}hasPart");
                relationships.push(Relationship {
                    source_id: source.clone(),
                    predicate_iri: iri,
                    target_id: child.clone(),
                    source_ids: vec![source.clone(), child.clone()],
                });
                if spatial_part {
                    relationships.push(Relationship {
                        source_id: child.clone(),
                        predicate_iri: format!("{REC_NS}isPartOf"),
                        target_id: source.clone(),
                        source_ids: vec![source.clone(), child],
                    });
                }
            }
        }
    }
    for source in model.subjects() {
        if !entities.contains_key(source) {
            continue;
        }
        for location in model.iris(source, &format!("{S223}hasPhysicalLocation")) {
            if entities
                .get(&location)
                .is_some_and(|e| e.kind == EntityKind::Space)
            {
                relationships.push(Relationship {
                    source_id: source.clone(),
                    predicate_iri: format!("{BRICK_NS}hasLocation"),
                    target_id: location.clone(),
                    source_ids: vec![source.clone(), location],
                });
            }
        }
    }
    let points = crate::points::project(&model, &entities, &mut relationships, &mut diagnostics);
    for point in &points {
        entities.insert(
            point.source_id.clone(),
            Entity {
                source_id: point.source_id.clone(),
                class_iri: point.class_iri.clone(),
                label: point.label.clone(),
                kind: EntityKind::Point,
            },
        );
    }
    crate::presentation::add(&model, &mut entities, &mut relationships, &mut diagnostics);
    let flows = crate::feeds::project(&model, &entities, &mut diagnostics);
    relationships.extend(
        flows
            .leaf
            .iter()
            .chain(&flows.aggregate)
            .map(|flow| Relationship {
                source_id: flow.source_id.clone(),
                predicate_iri: format!("{BRICK_NS}feeds"),
                target_id: flow.target_id.clone(),
                source_ids: flow.source_ids.clone(),
            }),
    );
    crate::presentation::lift_flows(&entities, &mut relationships);
    relationships.extend(crate::substances::project(&model, &entities));
    let mut merged: BTreeMap<(String, String, String), BTreeSet<String>> = BTreeMap::new();
    for relation in relationships {
        merged
            .entry((
                relation.source_id,
                relation.predicate_iri,
                relation.target_id,
            ))
            .or_default()
            .extend(relation.source_ids);
    }
    let relationships: Vec<_> = merged
        .into_iter()
        .map(
            |((source_id, predicate_iri, target_id), ids)| Relationship {
                source_id,
                predicate_iri,
                target_id,
                source_ids: ids.into_iter().collect(),
            },
        )
        .collect();
    let containers = entities
        .values()
        .filter(|e| e.kind != EntityKind::Point)
        .filter_map(|entity| {
            let members: Vec<_> = relationships
                .iter()
                .filter(|r| {
                    r.source_id == entity.source_id
                        && (r.predicate_iri == format!("{BRICK_NS}hasPart")
                            || r.predicate_iri == format!("{REC_NS}hasPart")
                            || r.predicate_iri == format!("{REC_NS}includes")
                            || r.predicate_iri == format!("{APP}hasPresentationMember"))
                })
                .map(|r| r.target_id.clone())
                .collect();
            if members.is_empty()
                && model
                    .first_iri(&entity.source_id, &format!("{APP}authoredBrickClass"))
                    .is_none()
                && !model.has(
                    &entity.source_id,
                    "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                    &format!("{APP}BrickPresentationGroup"),
                )
            {
                return None;
            }
            Some(Container {
                source_members: crate::presentation::source_members(&model, &entity.source_id),
                presentation_only: model.has(
                    &entity.source_id,
                    "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                    &format!("{APP}BrickPresentationGroup"),
                ) || !model
                    .iris(
                        &entity.source_id,
                        "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                    )
                    .iter()
                    .any(|class| class.starts_with(S223)),
                project_root: model.boolean(&entity.source_id, &format!("{APP}projectRoot"))
                    == Some(true),
                source_id: entity.source_id.clone(),
                class_iri: entity.class_iri.clone(),
                label: entity.label.clone(),
                members,
            })
        })
        .collect();
    let mut artifact = BrickArtifact {
        source_ontology: crate::SOURCE_ONTOLOGY.into(),
        source_version: crate::SOURCE_VERSION.into(),
        entities: entities.into_values().collect(),
        containers,
        points,
        relationships,
        leaf_flows: flows.leaf,
        aggregate_flows: flows.aggregate,
        turtle: String::new(),
        diagnostics,
    };
    artifact.turtle = crate::serialization::turtle(&artifact)?;
    Ok(artifact)
}
