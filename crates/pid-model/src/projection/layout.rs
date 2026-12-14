//! Deterministic topology placement for recovered graphs, followed by native routing repair.
use crate::{Point, ProjectDocument};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
pub(super) fn place(doc: &mut ProjectDocument) {
    // This is physical topology placement. Routing the separate control canvas here
    // makes every graph consumer pay for hundreds of unrelated generated wires.
    let controls = std::mem::take(&mut doc.function_blocks);
    let control_wires = doc.function_wires.take();
    let mut outgoing = BTreeMap::<String, BTreeSet<String>>::new();
    let mut incoming = BTreeSet::new();
    for c in &doc.connections {
        for target in [&c.to].into_iter().chain(c.branches.iter().flatten()) {
            outgoing
                .entry(c.from.equipment.clone())
                .or_default()
                .insert(target.equipment.clone());
            incoming.insert(target.equipment.clone());
        }
    }
    let mut ranks = BTreeMap::new();
    let mut queue = VecDeque::new();
    for e in &doc.equipment {
        if !incoming.contains(&e.id) {
            queue.push_back((e.id.clone(), 0));
        }
    }
    for seed in doc
        .equipment
        .iter()
        .map(|e| e.id.clone())
        .collect::<Vec<_>>()
    {
        if queue.is_empty() && !ranks.contains_key(&seed) {
            queue.push_back((seed, 0));
        }
        while let Some((id, rank)) = queue.pop_front() {
            if ranks.contains_key(&id) {
                continue;
            }
            ranks.insert(id.clone(), rank);
            for next in outgoing.get(&id).into_iter().flatten() {
                if !ranks.contains_key(next) {
                    queue.push_back((next.clone(), rank + 1));
                }
            }
        }
    }
    let mut lanes = BTreeMap::new();
    for e in &mut doc.equipment {
        let rank = *ranks.get(&e.id).unwrap_or(&0);
        let lane = lanes.entry(rank).or_insert(0);
        e.layout = Point {
            x: 100.0 + rank as f64 * 420.0,
            y: 120.0 + *lane as f64 * 260.0,
        };
        *lane += 1;
    }
    // A frame surrounds its actual children. Move standalone bodies beyond that
    // enclosure rather than allowing unrelated nodes to become accidental obstacles.
    let nodes = crate::editor::state(doc, None);
    let mut value = serde_json::to_value(&*doc).expect("typed graph projection");
    let mut moved = BTreeSet::new();
    for frame in &nodes.frames {
        for node in nodes.nodes.iter().filter(|n| {
            !n.hidden && !frame.descendants.contains(&n.target.id) && frame.target.id != n.target.id
        }) {
            let a = &frame.bounds;
            let b = &node.bounds;
            if a.x < b.x + b.width
                && a.x + a.width > b.x
                && a.y < b.y + b.height
                && a.y + a.height > b.y
                && moved.insert(node.target.id.clone())
            {
                if let Some(e) = value["equipment"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|e| e["id"] == node.target.id)
                {
                    e["layout"] = serde_json::json!({"x":a.x+a.width+260.0,"y":b.y});
                }
            }
        }
    }
    *doc = serde_json::from_value(value).expect("placed graph projection");
    for _ in 0..24 {
        let state = crate::editor::state(doc, None);
        let Some(line) = state.lines.iter().find(|l| l.points.len() < 2) else {
            break;
        };
        let id = line
            .connection_id
            .clone()
            .unwrap_or_else(|| line.id.clone());
        let change = crate::editor::apply_operation(&crate::editor::EditorRequest {
            document: doc.clone(),
            operation: crate::editor::EditorOperation::RepairRoute { id },
        });
        if !change.applied || change.document == *doc {
            break;
        }
        *doc = change.document;
    }
    doc.function_blocks = controls;
    doc.function_wires = control_wires;
}
