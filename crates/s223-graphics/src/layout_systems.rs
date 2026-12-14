//! Private logical-System containment boxes used only by the independent layout pass.
use pid_model::{Equipment, Point, ProjectDocument};
use s223_rdf::{Graph, QueryResults};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Clone)]
struct Membership {
    systems: BTreeSet<String>,
    equipment: BTreeSet<String>,
    expanded: BTreeSet<String>,
    roots: BTreeSet<String>,
    active: bool,
}
fn local(iri: &str) -> &str {
    iri.trim_start_matches('<').trim_end_matches('>')
}
fn descendants(doc: &ProjectDocument, root: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::from([root.to_owned()]);
    let mut pending = vec![root.to_owned()];
    while let Some(parent) = pending.pop() {
        for child in doc
            .equipment
            .iter()
            .filter(|e| e.contained_in.as_deref() == Some(&parent))
        {
            if found.insert(child.id.clone()) {
                pending.push(child.id.clone());
            }
        }
    }
    found
}
fn ancestor(parents: &BTreeMap<String, String>, parent: &str, child: &str) -> bool {
    let mut current = parents.get(child);
    let mut seen = BTreeSet::new();
    while let Some(id) = current {
        if id == parent {
            return true;
        }
        if !seen.insert(id.as_str()) {
            return false;
        }
        current = parents.get(id);
    }
    false
}
fn virtual_id(index: usize, used: &BTreeSet<String>) -> String {
    let mut suffix = index;
    loop {
        let id = format!("__layout_only_system_{suffix}");
        if !used.contains(&id) {
            return id;
        }
        suffix += 1;
    }
}

/// Return a clone with presentation-only System boxes inserted as logical parents.
/// The input and emitted semantic document are never modified.
pub(super) fn scopes(graph: &Graph, document: &ProjectDocument) -> ProjectDocument {
    let mut clone = document.clone();
    let Some(systems) = document
        .systems
        .as_ref()
        .filter(|systems| !systems.is_empty())
    else {
        return clone;
    };
    let ns = s223_rdf::S223_NS;
    let query = format!("SELECT ?system ?member WHERE {{ ?system a <{ns}System>; <{ns}hasMember> ?member . FILTER NOT EXISTS {{ ?system <{app}projectRoot> true }} }}", app=pid_model::APP_NS);
    let QueryResults::Solutions(rows) = (match graph.query(&query) {
        Ok(result) => result,
        Err(_) => return clone,
    }) else {
        return clone;
    };

    let base = format!("urn:pid:{}:entity:", document.project.id);
    let system_ids: BTreeMap<_, _> = systems
        .iter()
        .map(|s| (format!("{base}{}", s.id), s.id.as_str()))
        .collect();
    let equipment_ids: BTreeMap<_, _> = document
        .equipment
        .iter()
        .map(|e| (format!("{base}{}", e.id), e.id.as_str()))
        .collect();
    let mut membership: BTreeMap<String, Membership> = systems
        .iter()
        .map(|s| (s.id.clone(), Membership::default()))
        .collect();
    for row in rows.flatten() {
        let system_term = row[0].to_string();
        let member_term = row[1].to_string();
        let system = local(&system_term);
        let member = local(&member_term);
        let Some(system_id) = system_ids.get(system).copied() else {
            continue;
        };
        if let Some(child) = system_ids.get(member) {
            membership
                .get_mut(system_id)
                .unwrap()
                .systems
                .insert((*child).into());
        } else if let Some(equipment) = equipment_ids.get(member) {
            membership
                .get_mut(system_id)
                .unwrap()
                .equipment
                .insert((*equipment).into());
        }
    }

    // Expand membership through nested Systems and physical containment without
    // reparenting equipment that already has a physical parent.
    for item in membership.values_mut() {
        for equipment in &item.equipment {
            item.expanded.extend(descendants(document, equipment));
            if document
                .equipment
                .iter()
                .any(|e| &e.id == equipment && e.contained_in.is_none())
            {
                item.roots.insert(equipment.clone());
            }
        }
    }
    for _ in 0..=membership.len() {
        let prior = membership.clone();
        let mut changed = false;
        for item in membership.values_mut() {
            for child in &item.systems {
                if let Some(source) = prior.get(child) {
                    for equipment in &source.expanded {
                        changed |= item.expanded.insert(equipment.clone());
                    }
                    for equipment in &source.roots {
                        changed |= item.roots.insert(equipment.clone());
                    }
                    let active = !source.roots.is_empty() || source.active;
                    if active && !item.active {
                        item.active = true;
                        changed = true;
                    }
                }
            }
            if !item.roots.is_empty() && !item.active {
                item.active = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    membership.retain(|_, item| item.active && !item.expanded.is_empty());
    if membership.is_empty() {
        return clone;
    }

    // Explicit parentSystem membership takes precedence. Otherwise infer only a
    // strict subset/superset relation, choosing the closest superset.
    let mut parents = BTreeMap::new();
    for child in membership.keys() {
        let explicit: Vec<_> = membership
            .iter()
            .filter(|(parent, item)| parent.as_str() != child && item.systems.contains(child))
            .map(|(parent, _)| parent.clone())
            .collect();
        let candidates = if !explicit.is_empty() {
            explicit
        } else {
            membership
                .iter()
                .filter(|(parent, item)| {
                    parent.as_str() != child
                        && membership[child].expanded.len() < item.expanded.len()
                        && membership[child].expanded.is_subset(&item.expanded)
                })
                .map(|(parent, _)| parent.clone())
                .collect()
        };
        let candidates: Vec<_> = candidates.into_iter().collect();
        let mut sorted = candidates;
        sorted.sort_by(|a, b| {
            membership[a]
                .expanded
                .len()
                .cmp(&membership[b].expanded.len())
                .then(a.cmp(b))
        });
        if let Some(parent) = sorted
            .into_iter()
            .find(|candidate| !ancestor(&parents, child, candidate))
        {
            parents.insert(child.clone(), parent);
        }
    }
    let roots: BTreeSet<_> = membership
        .values()
        .flat_map(|m| m.roots.iter().cloned())
        .collect();
    let mut assigned = BTreeMap::<String, String>::new();
    for root in roots {
        let candidates: Vec<_> = membership
            .iter()
            .filter(|(_, m)| m.expanded.contains(&root))
            .map(|(id, _)| id.clone())
            .collect();
        if candidates.is_empty() {
            continue;
        }
        let leaves: Vec<_> = candidates
            .iter()
            .filter(|candidate| {
                !candidates
                    .iter()
                    .any(|other| candidate != &other && ancestor(&parents, candidate, other))
            })
            .cloned()
            .collect();
        if let Some(chosen) = leaves.into_iter().min_by(|a, b| {
            membership[a]
                .expanded
                .len()
                .cmp(&membership[b].expanded.len())
                .then(a.cmp(b))
        }) {
            assigned.insert(root, chosen);
        }
    }
    let mut children = BTreeMap::<String, BTreeSet<String>>::new();
    for (child, parent) in &parents {
        if membership.contains_key(child) && membership.contains_key(parent) {
            children
                .entry(parent.clone())
                .or_default()
                .insert(child.clone());
        }
    }
    let active_boxes: BTreeSet<_> = membership
        .keys()
        .filter(|id| {
            assigned.values().any(|s| s == *id) || children.get(*id).is_some_and(|c| !c.is_empty())
        })
        .cloned()
        .collect();
    let mut used: BTreeSet<_> = clone.equipment.iter().map(|e| e.id.clone()).collect();
    let mut ids = BTreeMap::new();
    for (index, id) in active_boxes.iter().enumerate() {
        let key = virtual_id(index, &used);
        used.insert(key.clone());
        ids.insert(id.clone(), key);
    }
    for (system, virtual_id) in &ids {
        let source = systems
            .iter()
            .find(|s| &s.id == system)
            .expect("membership came from declared System");
        let parent = parents.get(system).and_then(|p| ids.get(p)).cloned();
        clone.equipment.push(Equipment {
            id: virtual_id.clone(),
            template: "__layout_only__".into(),
            name: source.name.clone(),
            contained_in: parent,
            physical_location: None,
            domain: None,
            roles: None,
            actuates: None,
            layout: Point { x: 0.0, y: 0.0 },
            brick_container: None,
            ports: vec![],
            brick_class_iri: None,
        });
    }
    for (equipment, system) in assigned {
        if let Some(actual) = clone
            .equipment
            .iter_mut()
            .find(|e| e.id == equipment && e.contained_in.is_none())
        {
            if let Some(parent) = ids.get(&system) {
                actual.contained_in = Some(parent.clone());
            }
        }
    }
    clone
}

#[cfg(test)]
#[path = "layout_systems_tests.rs"]
mod tests;
