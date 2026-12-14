//! Geometry-free network ordering. Media, directions and topology are inputs;
//! equipment classes, labels and example identifiers are deliberately absent.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub(super) struct Edge {
    pub from: String,
    pub to: String,
    pub from_leaf: String,
    pub to_leaf: String,
    pub medium: String,
    pub feedback: bool,
}

fn visit(
    node: &str,
    adjacency: &BTreeMap<String, BTreeSet<String>>,
    seen: &mut BTreeSet<String>,
    order: &mut Vec<String>,
) {
    // Iterative post-order avoids call-stack growth on long process chains.
    let mut stack = vec![(node.to_owned(), false)];
    while let Some((node, finished)) = stack.pop() {
        if finished {
            order.push(node);
            continue;
        }
        if !seen.insert(node.clone()) {
            continue;
        }
        stack.push((node.clone(), true));
        for next in adjacency.get(&node).into_iter().flatten().rev() {
            if !seen.contains(next) {
                stack.push((next.clone(), false));
            }
        }
    }
}

pub(super) fn components(nodes: &BTreeSet<String>, edges: &[Edge]) -> Vec<Vec<String>> {
    let mut forward: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut reverse: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for e in edges
        .iter()
        .filter(|e| nodes.contains(&e.from) && nodes.contains(&e.to))
    {
        forward
            .entry(e.from.clone())
            .or_default()
            .insert(e.to.clone());
        reverse
            .entry(e.to.clone())
            .or_default()
            .insert(e.from.clone());
    }
    let mut order = Vec::new();
    let mut seen = BTreeSet::new();
    for node in nodes {
        visit(node, &forward, &mut seen, &mut order);
    }
    seen.clear();
    let mut groups = Vec::new();
    for node in order.into_iter().rev() {
        if seen.contains(&node) {
            continue;
        }
        let mut group = Vec::new();
        visit(&node, &reverse, &mut seen, &mut group);
        group.sort();
        groups.push(group);
    }
    groups
}

fn cycle_order(nodes: &[String], edges: &[Edge]) -> Vec<String> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    if nodes.len() < 2 {
        return nodes.to_vec();
    }
    let mut pending: BTreeSet<_> = nodes.iter().cloned().collect();
    let mut incoming: BTreeMap<String, BTreeSet<String>> =
        nodes.iter().map(|n| (n.clone(), BTreeSet::new())).collect();
    let mut outgoing = incoming.clone();
    for e in edges
        .iter()
        .filter(|e| pending.contains(&e.from) && pending.contains(&e.to) && e.from != e.to)
    {
        outgoing.get_mut(&e.from).unwrap().insert(e.to.clone());
        incoming.get_mut(&e.to).unwrap().insert(e.from.clone());
    }
    let score = |n: &str,
                 ins: &BTreeMap<String, BTreeSet<String>>,
                 outs: &BTreeMap<String, BTreeSet<String>>| {
        outs[n].len() as isize - ins[n].len() as isize
    };
    let mut queue: BinaryHeap<_> = nodes
        .iter()
        .map(|n| (score(n, &incoming, &outgoing), Reverse(n.clone())))
        .collect();
    let mut sinks: BTreeSet<_> = nodes
        .iter()
        .filter(|n| outgoing[*n].is_empty())
        .cloned()
        .collect();
    let mut left = Vec::new();
    let mut right = Vec::new();
    while !pending.is_empty() {
        let sink = sinks.pop_first();
        let (node, is_sink) = if let Some(node) = sink {
            (node, true)
        } else {
            loop {
                let (value, Reverse(node)) = queue.pop().unwrap();
                if pending.contains(&node) && value == score(&node, &incoming, &outgoing) {
                    break (node, false);
                }
            }
        };
        if !pending.remove(&node) {
            continue;
        }
        let ins: Vec<_> = incoming[&node].iter().cloned().collect();
        let outs: Vec<_> = outgoing[&node].iter().cloned().collect();
        for peer in ins {
            outgoing.get_mut(&peer).unwrap().remove(&node);
            if pending.contains(&peer) {
                if outgoing[&peer].is_empty() {
                    sinks.insert(peer.clone());
                }
                queue.push((score(&peer, &incoming, &outgoing), Reverse(peer)));
            }
        }
        for peer in outs {
            incoming.get_mut(&peer).unwrap().remove(&node);
            if pending.contains(&peer) {
                queue.push((score(&peer, &incoming, &outgoing), Reverse(peer)));
            }
        }
        if is_sink {
            right.push(node);
        } else {
            left.push(node);
        }
    }
    left.extend(right.into_iter().rev());
    left
}

pub(super) fn columns(nodes: &BTreeSet<String>, edges: &[Edge]) -> Vec<Vec<String>> {
    let physical: Vec<_> = edges.iter().filter(|e| !e.feedback).cloned().collect();
    let groups = components(nodes, &physical);
    let mut group_of = BTreeMap::new();
    let mut within = BTreeMap::new();
    for (index, group) in groups.iter().enumerate() {
        for (position, id) in cycle_order(group, &physical).into_iter().enumerate() {
            group_of.insert(id.clone(), index);
            within.insert(id, position);
        }
    }
    // Only placement ignores feedback arcs. All original edges remain in RDF and Scene.
    let forward: Vec<_> = physical
        .iter()
        .filter(|e| group_of.get(&e.from) != group_of.get(&e.to) || within[&e.from] < within[&e.to])
        .collect();
    let mut ranks: BTreeMap<_, usize> = nodes.iter().map(|n| (n.clone(), 0)).collect();
    let mut degree: BTreeMap<_, usize> = nodes.iter().map(|n| (n.clone(), 0)).collect();
    let mut next: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for e in &forward {
        *degree.get_mut(&e.to).unwrap() += 1;
        next.entry(e.from.clone()).or_default().push(e.to.clone());
    }
    let mut ready: BTreeSet<_> = degree
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(n, _)| n.clone())
        .collect();
    while let Some(node) = ready.pop_first() {
        let rank = ranks[&node];
        for target in next.get(&node).into_iter().flatten() {
            ranks
                .entry(target.clone())
                .and_modify(|r| *r = (*r).max(rank + 1));
            let d = degree.get_mut(target).unwrap();
            *d -= 1;
            if *d == 0 {
                ready.insert(target.clone());
            }
        }
    }
    let mut layers: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for (node, rank) in ranks {
        layers.entry(rank).or_default().push(node);
    }
    let mut columns: Vec<_> = layers.into_values().collect();
    for pass in 0..6 {
        let indices: Vec<_> = if pass % 2 == 0 {
            (0..columns.len()).collect()
        } else {
            (0..columns.len()).rev().collect()
        };
        for index in indices {
            let positions: BTreeMap<_, _> = columns
                .iter()
                .enumerate()
                .flat_map(|(layer, nodes)| {
                    nodes
                        .iter()
                        .enumerate()
                        .map(move |(row, id)| (id.clone(), (layer, row as f64)))
                })
                .collect();
            let center = |node: &str| {
                let peers: Vec<_> = forward
                    .iter()
                    .filter_map(|e| {
                        let other = if e.from == node {
                            &e.to
                        } else if e.to == node {
                            &e.from
                        } else {
                            return None;
                        };
                        let (layer, row) = positions[other];
                        ((pass % 2 == 0 && layer < index) || (pass % 2 == 1 && layer > index))
                            .then_some(row)
                    })
                    .collect();
                if peers.is_empty() {
                    positions[node].1
                } else {
                    peers.iter().sum::<f64>() / peers.len() as f64
                }
            };
            let centers: BTreeMap<_, _> = columns[index]
                .iter()
                .map(|n| (n.clone(), center(n)))
                .collect();
            columns[index].sort_by(|a, b| centers[a].total_cmp(&centers[b]).then(a.cmp(b)));
        }
    }
    columns
}
