//! Flexible Brick presentation groups, independent of S223 physical/logical relations.
use crate::editor::{EditorChoice, EditorKind, EditorTarget};
use crate::*;
use std::collections::BTreeSet;
const B: &str = "https://brickschema.org/schema/Brick#";
const REC: &str = "https://w3id.org/rec#";
/// Valid pinned presentation classes, including Equipment, System and REC spatial classes.
pub fn brick_container_classes() -> Vec<EditorChoice> {
    let classes: std::collections::BTreeMap<String, Vec<String>> =
        serde_json::from_str(include_str!("../../../ontology/brick/class-index.json"))
            .expect("pinned class index");
    classes
        .into_iter()
        .filter(|(iri, ancestors)| container_class(iri, ancestors))
        .map(|(iri, _)| EditorChoice {
            label: iri
                .rsplit(['#', '/'])
                .next()
                .unwrap_or(&iri)
                .replace('_', " "),
            value: iri.clone(),
            source_id: Some(iri),
        })
        .collect()
}
fn container_class(class: &str, ancestors: &[String]) -> bool {
    [
        format!("{B}Equipment"),
        format!("{B}System"),
        format!("{REC}Space"),
        format!("{REC}Zone"),
    ]
    .iter()
    .any(|root| class == root || ancestors.contains(root))
}
/// Whether this exact declared Brick/REC class can label a presentation group.
pub fn brick_container_class(class: &str) -> bool {
    crate::brick_authoring::class_ancestors(class).is_some_and(|a| container_class(class, a))
}
/// Stable application resource for a presentation group, never an S223 Equipment identity.
pub fn brick_group_iri(doc: &ProjectDocument, id: &str) -> String {
    let internal = format!("urn:pid:{}:brick-group:{id}", doc.project.id);
    doc.rdf_source
        .as_ref()
        .and_then(|source| source.resources.get(&internal))
        .cloned()
        .unwrap_or(internal)
}
fn error(message: &str, ids: Vec<String>) -> Diagnostic {
    diag(
        "InvalidBrickPresentationGroup",
        Severity::Error,
        message.into(),
        ids,
    )
}
/// Resolve a selectable source without reconstructing identifiers in the browser.
pub fn presentation_member(doc: &ProjectDocument, target: &EditorTarget) -> Option<String> {
    let exists = match target.kind {
        EditorKind::Equipment => doc.equipment.iter().any(|e| e.id == target.id),
        EditorKind::Port => target.owner.as_ref().is_some_and(|owner| {
            doc.equipment
                .iter()
                .any(|e| &e.id == owner && e.ports.iter().any(|p| p.id == target.id))
        }),
        EditorKind::Property => doc.properties.iter().any(|e| e.id == target.id),
        EditorKind::Connection => doc.connections.iter().any(|e| e.id == target.id),
        EditorKind::Control => doc.function_blocks.iter().any(|e| e.id == target.id),
        EditorKind::Space => doc.zones.iter().any(|e| e.id == target.id),
        EditorKind::System => doc.systems.iter().flatten().any(|e| e.id == target.id),
        EditorKind::SemanticZone => doc
            .semantic_zones
            .iter()
            .flatten()
            .any(|e| e.id == target.id),
        EditorKind::BrickGroup => doc.brick_groups.iter().flatten().any(|e| e.id == target.id),
        _ => false,
    };
    exists.then(|| {
        if target.kind == EditorKind::Port {
            resource_iri(
                doc,
                &format!("{}:{}", target.owner.as_deref().unwrap(), target.id),
            )
        } else if target.kind == EditorKind::BrickGroup {
            brick_group_iri(doc, &target.id)
        } else {
            resource_iri(doc, &target.id)
        }
    })
}
/// Resolve an original selected source back to its native authoring target.
pub fn source_target(doc: &ProjectDocument, source: &str) -> Option<EditorTarget> {
    for (kind, ids) in [
        (
            EditorKind::Equipment,
            doc.equipment
                .iter()
                .map(|v| v.id.as_str())
                .collect::<Vec<_>>(),
        ),
        (
            EditorKind::Property,
            doc.properties.iter().map(|v| v.id.as_str()).collect(),
        ),
        (
            EditorKind::Control,
            doc.function_blocks.iter().map(|v| v.id.as_str()).collect(),
        ),
        (
            EditorKind::System,
            doc.systems
                .iter()
                .flatten()
                .map(|v| v.id.as_str())
                .collect(),
        ),
        (
            EditorKind::Space,
            doc.zones.iter().map(|v| v.id.as_str()).collect(),
        ),
        (
            EditorKind::SemanticZone,
            doc.semantic_zones
                .iter()
                .flatten()
                .map(|v| v.id.as_str())
                .collect(),
        ),
        (
            EditorKind::BrickGroup,
            doc.brick_groups
                .iter()
                .flatten()
                .map(|v| v.id.as_str())
                .collect(),
        ),
    ] {
        for id in ids {
            let target = EditorTarget {
                kind: kind.clone(),
                id: id.into(),
                owner: None,
            };
            if presentation_member(doc, &target).as_deref() == Some(source) {
                return Some(target);
            }
        }
    }
    for e in &doc.equipment {
        for p in &e.ports {
            let target = EditorTarget {
                kind: EditorKind::Port,
                id: p.id.clone(),
                owner: Some(e.id.clone()),
            };
            if presentation_member(doc, &target).as_deref() == Some(source) {
                return Some(target);
            }
        }
    }
    None
}
/// Native drawable identities represented by the selected semantic resources.
pub(crate) fn drawable_members(doc: &ProjectDocument, sources: &[String]) -> Vec<String> {
    sources
        .iter()
        .filter_map(|source| {
            let target = source_target(doc, source)?;
            match target.kind {
                EditorKind::Port => target.owner,
                EditorKind::Property => doc
                    .properties
                    .iter()
                    .find(|p| p.id == target.id)
                    .map(|p| p.owner.split(':').next().unwrap_or(&p.owner).to_owned()),
                EditorKind::Control => doc
                    .function_blocks
                    .iter()
                    .find(|f| f.id == target.id)
                    .map(|f| f.equipment.clone()),
                _ => Some(target.id),
            }
        })
        .collect()
}
/// Source choices include Functions, Properties, connection points and spatial/logical entities.
pub fn presentation_members(doc: &ProjectDocument) -> Vec<EditorChoice> {
    let mut result = vec![];
    let mut add = |id: &str, name: &str, kind: EditorKind| {
        let target = EditorTarget {
            kind,
            id: id.into(),
            owner: None,
        };
        if let Some(source) = presentation_member(doc, &target) {
            result.push(EditorChoice {
                value: source.clone(),
                label: format!("{name} ({id})"),
                source_id: Some(source),
            });
        }
    };
    for e in &doc.equipment {
        add(&e.id, &e.name, EditorKind::Equipment);
    }
    for e in &doc.connections {
        add(&e.id, &e.id, EditorKind::Connection);
    }
    for e in &doc.properties {
        add(&e.id, &e.name, EditorKind::Property);
    }
    for e in &doc.function_blocks {
        add(&e.id, &e.id, EditorKind::Control);
    }
    for e in &doc.zones {
        add(&e.id, &e.name, EditorKind::Space);
    }
    for e in doc.systems.iter().flatten() {
        add(&e.id, &e.name, EditorKind::System);
    }
    for e in doc.semantic_zones.iter().flatten() {
        add(&e.id, &e.name, EditorKind::SemanticZone);
    }
    for e in doc.brick_groups.iter().flatten() {
        add(&e.id, &e.name, EditorKind::BrickGroup);
    }
    for e in &doc.equipment {
        for p in &e.ports {
            let source = resource_iri(doc, &format!("{}:{}", e.id, p.id));
            result.push(EditorChoice {
                value: source.clone(),
                label: format!("{}: {}", e.name, p.id),
                source_id: Some(source),
            });
        }
    }
    result
}
pub(crate) fn wrap(
    doc: &ProjectDocument,
    class: &str,
    members: &[EditorTarget],
    name: Option<&str>,
) -> Result<(ProjectDocument, EditorTarget), Diagnostic> {
    if !brick_container_class(class) {
        return Err(error(
            "Choose a pinned Brick equipment/system or REC space/zone class.",
            vec![class.into()],
        ));
    }
    if members.is_empty() {
        return Err(error(
            "Select at least one actual S223 source to wrap.",
            vec![],
        ));
    }
    for member in members {
        if !crate::brick_group_compat::compatible(doc, class, member) {
            return Err(error("Choose a Brick class compatible with the selected S223 type or a supported package's components.", vec![class.into(),member.id.clone()]));
        }
    }
    let sources = members
        .iter()
        .map(|t| {
            presentation_member(doc, t).ok_or_else(|| {
                error(
                    "This target has no supported S223 source identity.",
                    vec![t.id.clone()],
                )
            })
        })
        .collect::<Result<BTreeSet<_>, _>>()?;
    let id = crate::equipment_composites::allocate(doc, "brick-group");
    let label = class
        .rsplit(['#', '/'])
        .next()
        .unwrap_or(class)
        .replace('_', " ");
    let mut next = doc.clone();
    let wrapper = brick_group_iri(&next, &id);
    for group in next.brick_groups.iter_mut().flatten() {
        if sources.iter().all(|source| group.members.contains(source)) {
            group.members.retain(|source| !sources.contains(source));
            group.members.push(wrapper.clone());
        }
    }
    next.brick_groups
        .get_or_insert_with(Vec::new)
        .push(BrickGroup {
            id: id.clone(),
            name: name
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(&label)
                .into(),
            class_iri: class.into(),
            members: sources.into_iter().collect(),
        });
    Ok((
        next,
        EditorTarget {
            kind: EditorKind::BrickGroup,
            id,
            owner: None,
        },
    ))
}
pub(crate) fn validate(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let choices = presentation_members(doc)
        .into_iter()
        .map(|c| c.value)
        .collect::<BTreeSet<_>>();
    let occupied = doc
        .equipment
        .iter()
        .map(|e| e.id.as_str())
        .chain(doc.connections.iter().map(|e| e.id.as_str()))
        .chain(doc.properties.iter().map(|e| e.id.as_str()))
        .chain(doc.function_blocks.iter().map(|e| e.id.as_str()))
        .chain(doc.systems.iter().flatten().map(|e| e.id.as_str()))
        .chain(doc.zones.iter().map(|e| e.id.as_str()))
        .chain(doc.semantic_zones.iter().flatten().map(|e| e.id.as_str()))
        .collect::<BTreeSet<_>>();
    let mut ids = BTreeSet::new();
    let mut out = vec![];
    for g in doc.brick_groups.iter().flatten() {
        if g.members.iter().any(|source| {
            source_target(doc, source).is_none_or(|target| {
                !crate::brick_group_compat::compatible(doc, &g.class_iri, &target)
            })
        }) {
            out.push(error(
                "Brick class is incompatible with its selected semantic contents.",
                vec![g.id.clone(), g.class_iri.clone()],
            ));
        }
        if !valid_id(&g.id)
            || occupied.contains(g.id.as_str())
            || !ids.insert(g.id.clone())
            || !brick_container_class(&g.class_iri)
            || g.members.is_empty()
            || g.members
                .iter()
                .any(|s| !choices.contains(s) || s == &brick_group_iri(doc, &g.id))
        {
            out.push(error("Presentation groups need unique ids, a pinned class and existing distinct source members.",vec![g.id.clone()]));
        }
    }
    fn cycle(
        doc: &ProjectDocument,
        id: &str,
        active: &mut BTreeSet<String>,
        done: &mut BTreeSet<String>,
    ) -> bool {
        if done.contains(id) {
            return false;
        }
        if !active.insert(id.into()) {
            return true;
        }
        if let Some(group) = doc.brick_groups.iter().flatten().find(|g| g.id == id) {
            for member in &group.members {
                if let Some(next) = doc
                    .brick_groups
                    .iter()
                    .flatten()
                    .find(|g| brick_group_iri(doc, &g.id) == *member)
                {
                    if cycle(doc, &next.id, active, done) {
                        return true;
                    }
                }
            }
        }
        active.remove(id);
        done.insert(id.into());
        false
    }
    for group in doc.brick_groups.iter().flatten() {
        if cycle(doc, &group.id, &mut BTreeSet::new(), &mut BTreeSet::new()) {
            out.push(error(
                "Presentation grouping cannot contain cycles.",
                vec![group.id.clone()],
            ));
            break;
        }
    }
    out
}
pub(crate) fn emit(doc: &ProjectDocument, graph: &s223_rdf::Graph) -> Result<(), Vec<Diagnostic>> {
    let err = |e: s223_rdf::RdfError| {
        vec![diag(
            "BrickPresentationMetadata",
            Severity::Error,
            e.to_string(),
            vec![],
        )]
    };
    for g in doc.brick_groups.iter().flatten() {
        let iri = brick_group_iri(doc, &g.id);
        graph
            .add_iri(
                &iri,
                "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                &format!("{APP_NS}BrickPresentationGroup"),
            )
            .map_err(err)?;
        graph
            .add_iri(
                &iri,
                "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                &g.class_iri,
            )
            .map_err(err)?;
        graph
            .add_iri(&iri, &format!("{APP_NS}brickClass"), &g.class_iri)
            .map_err(err)?;
        graph
            .add_literal(&iri, "http://www.w3.org/2000/01/rdf-schema#label", &g.name)
            .map_err(err)?;
        for member in &g.members {
            let target = source_target(doc, member);
            let spatial = g.class_iri.starts_with(REC);
            let collection = crate::brick_authoring::class_ancestors(&g.class_iri)
                .is_some_and(|a| a.contains(&format!("{B}System")))
                || g.class_iri == format!("{B}System");
            let predicate = if collection {
                format!("{REC}includes")
            } else if spatial {
                format!("{REC}hasPart")
            } else if target
                .as_ref()
                .is_some_and(|t| t.kind == EditorKind::Property)
            {
                format!("{B}hasPoint")
            } else {
                format!("{B}hasPart")
            };
            // Functions/ports retain their source membership in application metadata;
            // their actual physical owner is resolved by the graph-only exporter.
            if target.is_some_and(|t| {
                matches!(
                    t.kind,
                    EditorKind::Equipment
                        | EditorKind::BrickGroup
                        | EditorKind::Space
                        | EditorKind::SemanticZone
                        | EditorKind::System
                        | EditorKind::Property
                )
            }) {
                graph.add_iri(&iri, &predicate, member).map_err(err)?;
            }
            graph
                .add_iri(&iri, &format!("{APP_NS}hasPresentationMember"), member)
                .map_err(err)?;
        }
    }
    Ok(())
}
