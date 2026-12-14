//! Native candidate construction shared by selection-scoped inspector fields.
use super::types::EditorChoice;
use crate::{Endpoint, ProjectDocument};
use serde_json::json;
use std::collections::{BTreeSet, VecDeque};

fn choice(
    value: impl Into<String>,
    label: impl Into<String>,
    source_id: Option<String>,
) -> EditorChoice {
    EditorChoice {
        value: value.into(),
        label: label.into(),
        source_id,
    }
}
fn display(id: &str, name: &str) -> String {
    if name.is_empty() {
        id.into()
    } else {
        format!("{name} ({id})")
    }
}
pub(super) fn named_choice(doc: &ProjectDocument, id: &str, name: &str) -> EditorChoice {
    choice(id, display(id, name), Some(crate::resource_iri(doc, id)))
}
pub(super) fn template_is(_doc: &ProjectDocument, template: &str, parent: &str) -> bool {
    s223_model::equipment_catalog()
        .iter()
        .find(|item| item.id == template)
        .is_some_and(|item| s223_model::class_is_a(&item.s223_class, parent))
}
pub(super) fn resource_choices(doc: &ProjectDocument) -> Vec<EditorChoice> {
    let mut out = Vec::new();
    for e in &doc.equipment {
        out.push(choice(
            e.id.clone(),
            display(&e.id, &e.name),
            Some(crate::resource_iri(doc, &e.id)),
        ));
        for p in &e.ports {
            let key = format!("{}:{}", e.id, p.id);
            out.push(choice(
                key.clone(),
                format!("{} / {}", e.name, p.id),
                Some(crate::resource_iri(doc, &key)),
            ));
        }
    }
    for c in &doc.connections {
        out.push(choice(
            c.id.clone(),
            c.id.clone(),
            Some(crate::resource_iri(doc, &c.id)),
        ));
    }
    for z in &doc.zones {
        out.push(choice(
            z.id.clone(),
            display(&z.id, &z.name),
            Some(crate::resource_iri(doc, &z.id)),
        ));
    }
    if let Some(rows) = &doc.systems {
        for s in rows {
            out.push(choice(
                s.id.clone(),
                display(&s.id, &s.name),
                Some(crate::resource_iri(doc, &s.id)),
            ));
        }
    }
    if let Some(rows) = &doc.semantic_zones {
        for z in rows {
            out.push(choice(
                z.id.clone(),
                display(&z.id, &z.name),
                Some(crate::resource_iri(doc, &z.id)),
            ));
        }
    }
    out
}
pub(super) fn domain_choices(_doc: &ProjectDocument) -> Vec<EditorChoice> {
    let ns = s223_model::S223_NS;
    s223_model::class_descendants("EnumerationKind-Domain")
        .iter()
        .copied()
        .filter(|local| *local != "EnumerationKind-Domain")
        .map(|local| {
            choice(
                local,
                local
                    .strip_prefix("Domain-")
                    .unwrap_or(local)
                    .replace('-', " "),
                Some(format!("{ns}{local}")),
            )
        })
        .collect()
}
pub(super) fn containment_parents(doc: &ProjectDocument, id: &str) -> Vec<EditorChoice> {
    let blocked = equipment_descendants(doc, id);
    doc.equipment
        .iter()
        .filter(|p| {
            p.id != id
                && !template_is(doc, &p.template, "DomainSpace")
                && !template_is(doc, &p.template, "Junction")
                && !blocked.contains(&p.id)
        })
        .map(|p| {
            choice(
                p.id.clone(),
                display(&p.id, &p.name),
                Some(crate::resource_iri(doc, &p.id)),
            )
        })
        .collect()
}
pub(super) fn system_members(doc: &ProjectDocument, id: &str) -> Vec<EditorChoice> {
    let mut choices = doc
        .equipment
        .iter()
        .filter(|e| !template_is(doc, &e.template, "DomainSpace"))
        .map(|e| {
            choice(
                e.id.clone(),
                display(&e.id, &e.name),
                Some(crate::resource_iri(doc, &e.id)),
            )
        })
        .collect::<Vec<_>>();
    for s in doc
        .systems
        .iter()
        .flatten()
        .filter(|s| s.id != id && !system_reaches(doc, &s.id, id))
    {
        choices.push(choice(
            s.id.clone(),
            display(&s.id, &s.name),
            Some(crate::resource_iri(doc, &s.id)),
        ));
    }
    choices
}
pub(super) fn space_parents(doc: &ProjectDocument, id: &str) -> Vec<EditorChoice> {
    let mut blocked = BTreeSet::from([id.to_owned()]);
    let mut todo = vec![id.to_owned()];
    while let Some(parent) = todo.pop() {
        for zone in &doc.zones {
            if zone.contained_in.as_deref() == Some(parent.as_str())
                && blocked.insert(zone.id.clone())
            {
                todo.push(zone.id.clone());
            }
        }
    }
    doc.zones
        .iter()
        .filter(|z| !blocked.contains(&z.id))
        .map(|z| named_choice(doc, &z.id, &z.name))
        .collect()
}
pub(super) fn endpoint_choice(doc: &ProjectDocument, e: &Endpoint) -> EditorChoice {
    let label = doc
        .equipment
        .iter()
        .find(|n| n.id == e.equipment)
        .map(|n| format!("{} / {}", n.name, e.port))
        .unwrap_or_else(|| format!("{} / {}", e.equipment, e.port));
    choice(
        json!({"equipment":e.equipment,"port":e.port}).to_string(),
        label,
        Some(crate::resource_iri(
            doc,
            &format!("{}:{}", e.equipment, e.port),
        )),
    )
}
pub(super) fn equipment_descendants(doc: &ProjectDocument, id: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    let mut todo = vec![id.to_owned()];
    while let Some(parent) = todo.pop() {
        for e in &doc.equipment {
            if e.contained_in.as_deref() == Some(parent.as_str()) && set.insert(e.id.clone()) {
                todo.push(e.id.clone());
            }
        }
    }
    set
}
pub(super) fn transitive_ports(doc: &ProjectDocument, id: &str) -> Vec<Endpoint> {
    let mut ids = vec![id.to_owned()];
    ids.extend(equipment_descendants(doc, id));
    let mut ports: Vec<_> = doc
        .equipment
        .iter()
        .filter(|e| ids.contains(&e.id))
        .flat_map(|e| {
            e.ports.iter().map(move |p| Endpoint {
                equipment: e.id.clone(),
                port: p.id.clone(),
            })
        })
        .collect();
    let mut systems = VecDeque::from([id.to_owned()]);
    let mut seen = BTreeSet::new();
    while let Some(system_id) = systems.pop_front() {
        if !seen.insert(system_id.clone()) {
            continue;
        }
        if let Some(system) = doc
            .systems
            .as_ref()
            .and_then(|rows| rows.iter().find(|row| row.id == system_id))
        {
            for member in &system.members {
                if doc
                    .systems
                    .as_ref()
                    .is_some_and(|rows| rows.iter().any(|row| row.id == *member))
                {
                    systems.push_back(member.clone())
                } else {
                    ports.extend(
                        equipment_descendants(doc, member)
                            .into_iter()
                            .chain(std::iter::once(member.clone()))
                            .flat_map(|equipment| {
                                doc.equipment
                                    .iter()
                                    .find(|e| e.id == equipment)
                                    .into_iter()
                                    .flat_map(|e| {
                                        e.ports.iter().map(move |p| Endpoint {
                                            equipment: e.id.clone(),
                                            port: p.id.clone(),
                                        })
                                    })
                            }),
                    );
                }
            }
        }
    }
    ports
}
fn system_reaches(doc: &ProjectDocument, from: &str, target: &str) -> bool {
    let mut todo = VecDeque::from([from.to_owned()]);
    let mut seen = BTreeSet::new();
    while let Some(id) = todo.pop_front() {
        if id == target {
            return true;
        }
        if !seen.insert(id.clone()) {
            continue;
        }
        if let Some(s) = doc
            .systems
            .as_ref()
            .and_then(|ss| ss.iter().find(|s| s.id == id))
        {
            todo.extend(
                s.members
                    .iter()
                    .filter(|m| {
                        doc.systems
                            .as_ref()
                            .is_some_and(|ss| ss.iter().any(|s| s.id == **m))
                    })
                    .cloned(),
            );
        }
    }
    false
}
