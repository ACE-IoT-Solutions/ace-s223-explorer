//! Actual connection identities for request overlays; geometry remains a native editor view.
use crate::query::{descendants, rows};
use s223_rdf::Graph;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
fn path(
    edges: &BTreeMap<String, Vec<(String, String)>>,
    start: &str,
    target: &str,
    spaces: &BTreeSet<String>,
) -> Option<Vec<String>> {
    let mut seen = BTreeSet::new();
    let mut queue = VecDeque::from([(start.to_owned(), vec![])]);
    while let Some((node, path)) = queue.pop_front() {
        if node == target {
            return Some(path);
        }
        if !seen.insert(node.clone()) || spaces.contains(&node) {
            continue;
        }
        for (next, connection) in edges.get(&node).into_iter().flatten() {
            let mut next_path = path.clone();
            next_path.push(connection.clone());
            queue.push_back((next.clone(), next_path));
        }
    }
    None
}
pub(super) fn connections(
    graph: &Graph,
    owner: &str,
    terminal: &str,
    zone: &str,
    spaces: &BTreeSet<String>,
) -> Result<Vec<String>, String> {
    let pattern="?from s223:hasConnectionPoint ?out. ?out a s223:OutletConnectionPoint; s223:hasMedium s223:Fluid-Air; s223:mapsTo* ?source. ?to s223:hasConnectionPoint ?in. ?in a s223:InletConnectionPoint; s223:hasMedium s223:Fluid-Air; s223:mapsTo* ?destination. ?connection s223:connectsAt ?source,?destination. FILTER(?from!=?to)";
    let mut edges = BTreeMap::<String, Vec<(String, String)>>::new();
    for row in rows(graph, "?from ?to ?connection", pattern)? {
        if row.len() == 3 {
            edges
                .entry(row[0].clone())
                .or_default()
                .push((row[1].clone(), row[2].clone()));
        }
    }
    for values in edges.values_mut() {
        values.sort();
        values.dedup();
    }
    let mut starts = vec![owner.to_owned()];
    starts.extend(descendants(graph, owner, "Fan")?);
    let upstream = starts
        .iter()
        .filter_map(|start| path(&edges, start, terminal, spaces))
        .min_by_key(|path| (path.len(), path.clone()));
    let downstream = path(&edges, terminal, zone, spaces);
    match (upstream, downstream) {
        (Some(mut first), Some(second)) => {
            first.extend(second);
            Ok(first)
        }
        _ => Err(format!(
            "No directed air Connection path from {owner} through {terminal} to {zone}"
        )),
    }
}
