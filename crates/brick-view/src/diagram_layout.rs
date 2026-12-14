//! Deterministic membership and graph-layout helpers for Brick diagrams.
use crate::{BrickArtifact, BrickPointRow, Entity, EntityKind, BRICK_NS, REC_NS};
use pid_model::{Diagnostic, Severity};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub(super) fn diagnostic(code: &str, message: impl Into<String>, target: &str) -> Diagnostic {
    Diagnostic {
        layer: Some("brick".into()),
        code: code.into(),
        severity: Severity::Warning,
        message: message.into(),
        targets: vec![target.into()],
    }
}
pub(super) fn is_composition(predicate: &str) -> bool {
    predicate == format!("{BRICK_NS}hasPart")
        || predicate == format!("{REC_NS}hasPart")
        || predicate == format!("{REC_NS}includes")
}
pub(super) fn class_label(iri: &str) -> String {
    iri.rsplit(['#', '/'])
        .next()
        .unwrap_or(iri)
        .replace('_', " ")
}
pub(super) fn entity_map(artifact: &BrickArtifact) -> BTreeMap<&str, &Entity> {
    artifact
        .entities
        .iter()
        .map(|e| (e.source_id.as_str(), e))
        .collect()
}
pub(super) fn descendants(
    id: &str,
    members: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeSet<String> {
    let mut result = BTreeSet::new();
    let mut queue = VecDeque::from([id.to_owned()]);
    while let Some(parent) = queue.pop_front() {
        for child in members.get(&parent).into_iter().flatten() {
            if result.insert(child.clone()) {
                queue.push_back(child.clone());
            }
        }
    }
    result
}
pub(super) fn cyclic_containers(members: &BTreeMap<String, BTreeSet<String>>) -> BTreeSet<String> {
    fn visit(
        node: &str,
        members: &BTreeMap<String, BTreeSet<String>>,
        active: &mut Vec<String>,
        done: &mut BTreeSet<String>,
        cyclic: &mut BTreeSet<String>,
    ) {
        if let Some(at) = active.iter().position(|item| item == node) {
            cyclic.extend(active[at..].iter().cloned());
            return;
        }
        if !done.insert(node.into()) {
            return;
        }
        active.push(node.into());
        for child in members.get(node).into_iter().flatten() {
            visit(child, members, active, done, cyclic);
        }
        active.pop();
    }
    let mut done = BTreeSet::new();
    let mut cyclic = BTreeSet::new();
    for node in members.keys() {
        visit(node, members, &mut Vec::new(), &mut done, &mut cyclic);
    }
    cyclic
}
pub(super) fn text_width(text: &str) -> f64 {
    let glyphs = text
        .chars()
        .map(|character| match character {
            'W' | 'M' => 18.5,
            'w' | 'm' => 13.0,
            'I' | 'i' | 'l' | '!' | '|' | '.' | ',' | ':' | ';' | '\'' | '`' => 5.5,
            'A'..='Z' => 10.5,
            'a'..='z' => 8.5,
            '0'..='9' => 9.0,
            ' ' => 4.5,
            _ => 18.0,
        })
        .sum::<f64>();
    glyphs + 32.0
}
pub(super) fn node_dims(
    kind: &EntityKind,
    label: &str,
    class_label: &str,
    point_rows: &[BrickPointRow],
) -> (f64, f64) {
    let minimum = if *kind == EntityKind::Space {
        200.0
    } else {
        190.0
    };
    let width = std::iter::once(label)
        .chain(std::iter::once(class_label))
        .chain(point_rows.iter().map(|row| row.label.as_str()))
        .map(text_width)
        .fold(minimum, f64::max);
    (width, 66.0 + point_rows.len() as f64 * 20.0)
}
pub(super) fn placement_ranks(
    ids: &BTreeSet<String>,
    edges: &[(String, String)],
) -> (BTreeMap<String, usize>, BTreeSet<(String, String)>) {
    let mut adjacency = BTreeMap::<String, BTreeSet<String>>::new();
    let mut indegree = ids
        .iter()
        .map(|id| (id.clone(), 0usize))
        .collect::<BTreeMap<_, _>>();
    fn reaches(from: &str, target: &str, adjacency: &BTreeMap<String, BTreeSet<String>>) -> bool {
        let mut seen = BTreeSet::new();
        let mut pending = vec![from.to_owned()];
        while let Some(id) = pending.pop() {
            if id == target {
                return true;
            }
            if seen.insert(id.clone()) {
                pending.extend(adjacency.get(&id).into_iter().flatten().cloned());
            }
        }
        false
    }
    let mut deferred = BTreeSet::new();
    for (a, b) in edges {
        if !ids.contains(a) || !ids.contains(b) || a == b {
            continue;
        }
        if reaches(b, a, &adjacency) {
            deferred.insert((a.clone(), b.clone()));
        } else if adjacency.entry(a.clone()).or_default().insert(b.clone()) {
            *indegree.get_mut(b).expect("visible target") += 1;
        }
    }
    let mut queue = indegree
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(id, _)| id.clone())
        .collect::<BTreeSet<_>>();
    let mut ranks = BTreeMap::<String, usize>::new();
    while let Some(id) = queue.pop_first() {
        let rank = ranks.get(&id).copied().unwrap_or(0);
        for child in adjacency.get(&id).into_iter().flatten() {
            ranks
                .entry(child.clone())
                .and_modify(|r| *r = (*r).max(rank + 1))
                .or_insert(rank + 1);
            let degree = indegree.get_mut(child).expect("visible target");
            *degree -= 1;
            if *degree == 0 {
                queue.insert(child.clone());
            }
        }
    }
    (ranks, deferred)
}
