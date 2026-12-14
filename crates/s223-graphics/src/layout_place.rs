//! Scoped geometry packing driven by complete network affinities and internal interfaces.
use super::layout::Block;
use super::layout_graph::{self, Edge};
use pid_model::Point;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone)]
struct Occupied {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}
#[derive(Clone, Copy)]
struct Affinity {
    x: f64,
    y: f64,
    distance: usize,
}
fn intersects(a: &Occupied, b: &Occupied) -> bool {
    a.x < b.x + b.width + 48.
        && a.x + a.width + 48. > b.x
        && a.y < b.y + b.height + 52.
        && a.y + a.height + 52. > b.y
}

fn preferred(
    id: &str,
    main: &BTreeSet<String>,
    edges: &[Edge],
    links: &[(String, String, String)],
    blocks: &BTreeMap<String, Block>,
    origins: &BTreeMap<String, Point>,
) -> Option<Affinity> {
    let mut pending = VecDeque::from([(id.to_owned(), 0usize)]);
    let mut seen = BTreeSet::new();
    let mut anchors = Vec::new();
    while let Some((node, distance)) = pending.pop_front() {
        if !seen.insert(node.clone()) {
            continue;
        }
        let mut peers: Vec<_> = edges
            .iter()
            .filter_map(|e| {
                if e.from == node {
                    Some((&e.to, &e.to_leaf))
                } else if e.to == node {
                    Some((&e.from, &e.from_leaf))
                } else {
                    None
                }
            })
            .collect();
        peers.extend(links.iter().filter_map(|(a, b, leaf)| {
            if a == &node {
                Some((b, leaf))
            } else if b == &node {
                Some((a, a))
            } else {
                None
            }
        }));
        for (other, leaf) in peers {
            if main.contains(other) {
                let internal = blocks[other]
                    .positions
                    .get(leaf)
                    .cloned()
                    .unwrap_or(Point { x: 0., y: 0. });
                // Child blocks remain local until packing is complete. Their actual
                // internal interface coordinates, not just the parent origin, anchor peers.
                anchors.push((
                    origins[other].x + internal.x,
                    origins[other].y + internal.y,
                    distance + 1,
                ));
            } else if !seen.contains(other) {
                pending.push_back((other.clone(), distance + 1));
            }
        }
    }
    if anchors.is_empty() {
        return None;
    }
    let weight = anchors
        .iter()
        .map(|(_, _, d)| 1. / (*d as f64).powi(2))
        .sum::<f64>();
    Some(Affinity {
        x: anchors
            .iter()
            .map(|(x, _, d)| x / (*d as f64).powi(2))
            .sum::<f64>()
            / weight,
        y: anchors
            .iter()
            .map(|(_, y, d)| y / (*d as f64).powi(2))
            .sum::<f64>()
            / weight,
        distance: anchors.iter().map(|(_, _, d)| *d).min().unwrap(),
    })
}

fn pack(
    block: &Block,
    desired: f64,
    base_y: f64,
    right: f64,
    padding: f64,
    occupied: &[Occupied],
    variant: usize,
) -> Point {
    let mut xs = vec![desired.max(padding), padding];
    let mut ys = vec![base_y];
    for rect in occupied {
        xs.extend([
            rect.x + rect.width + 64.,
            (rect.x - block.width - 64.).max(padding),
        ]);
        if rect.y + rect.height + 64. >= base_y {
            ys.push(rect.y + rect.height + 64.);
        }
    }
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    xs.sort_by(|a, b| {
        ((a - desired).abs() + (*a + block.width - right).max(0.) * 2.)
            .total_cmp(&((b - desired).abs() + (*b + block.width - right).max(0.) * 2.))
            .then(a.total_cmp(b))
    });
    xs.truncate(48);
    ys.sort_by(f64::total_cmp);
    ys.dedup();
    if ys.len() > 32 {
        ys = ys[..8]
            .iter()
            .chain(&ys[ys.len() - 24..])
            .copied()
            .collect();
    }
    let mut best = None;
    for y in ys {
        for &x in &xs {
            let candidate = Occupied {
                x,
                y,
                width: block.width,
                height: block.height,
            };
            if occupied.iter().any(|r| intersects(&candidate, r)) {
                continue;
            }
            let vertical = [1.5, 3., 5.][variant % 3];
            let score = (x - desired).abs()
                + (y - base_y) * vertical
                + (x + block.width - right).max(0.) * 2.;
            let key = (score, y, x);
            if best.as_ref().is_none_or(|(previous, _)| key < *previous) {
                best = Some((key, Point { x, y }));
            }
        }
    }
    best.map(|(_, p)| p).unwrap_or(Point {
        x: padding,
        y: occupied
            .iter()
            .map(|r| r.y + r.height + 64.)
            .fold(base_y, f64::max),
    })
}

pub(super) fn place(
    mut blocks: BTreeMap<String, Block>,
    edges: &[Edge],
    links: &[(String, String, String)],
    nested: bool,
    variant: usize,
) -> Block {
    let px = if nested { 52. } else { 70. };
    let py = if nested { 76. } else { 80. };
    let mut candidates: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for e in edges {
        candidates
            .entry(e.medium.clone())
            .or_default()
            .extend([e.from.clone(), e.to.clone()]);
    }
    let dominant = candidates
        .into_iter()
        .max_by(|a, b| {
            let coverage = |(medium, nodes): &(String, BTreeSet<String>)| {
                nodes
                    .iter()
                    .map(|id| blocks[id].media.get(medium).copied().unwrap_or(1))
                    .sum::<usize>()
            };
            coverage(a).cmp(&coverage(b)).then_with(|| b.0.cmp(&a.0))
        })
        .map(|c| c.0);
    let primary: Vec<_> = edges
        .iter()
        .filter(|e| Some(&e.medium) == dominant.as_ref())
        .cloned()
        .collect();
    let mut main: BTreeSet<_> = primary
        .iter()
        .flat_map(|e| [e.from.clone(), e.to.clone()])
        .collect();
    // No physical connections: preserve every isolated class using the same packing rules.
    if main.is_empty() {
        if let Some(id) = blocks.keys().next() {
            main.insert(id.clone());
        }
    }
    let columns = layout_graph::columns(&main, &primary);
    let mut origins: BTreeMap<String, Point> = BTreeMap::new();
    let mut occupied = Vec::new();
    let mut x = px;
    let mut bottom = py;
    for column in columns {
        let width = column.iter().map(|id| blocks[id].width).fold(0., f64::max);
        let mut y = py;
        for id in column {
            let b = &blocks[&id];
            let targets: Vec<_> = primary
                .iter()
                .filter(|e| e.to == id && !e.feedback)
                .filter_map(|e| {
                    let previous = origins.get(&e.from)?;
                    if previous.x >= x {
                        return None;
                    }
                    let from = blocks[&e.from]
                        .positions
                        .get(&e.from_leaf)
                        .map_or(0., |p| p.y);
                    let to = b.positions.get(&e.to_leaf).map_or(0., |p| p.y);
                    Some(previous.y + from - to)
                })
                .collect();
            let desired = if targets.is_empty() {
                py
            } else {
                targets.iter().sum::<f64>() / targets.len() as f64
            };
            let ay = y.max(desired);
            origins.insert(id, Point { x, y: ay });
            occupied.push(Occupied {
                x: x - 16.,
                y: ay - 24.,
                width: b.width + 16.,
                height: b.height + 24.,
            });
            y = ay + b.height + 72.;
            bottom = bottom.max(ay + b.height);
        }
        x += width + 100.;
    }
    let area = blocks
        .values()
        .map(|b| (b.width + 64.) * (b.height + 64.))
        .sum::<f64>();
    let main_right = x.max(px + (area * 1.6).sqrt());
    let mut auxiliary: Vec<_> = blocks
        .keys()
        .filter(|id| !main.contains(*id))
        .map(|id| {
            (
                id.clone(),
                preferred(id, &main, edges, links, &blocks, &origins),
            )
        })
        .collect();
    auxiliary.sort_by(|a, b| {
        let degree = |id: &str| edges.iter().filter(|e| e.from == id || e.to == id).count();
        a.1.is_none()
            .cmp(&b.1.is_none())
            .then(a.1.map(|v| v.distance).cmp(&b.1.map(|v| v.distance)))
            .then_with(|| degree(&b.0).cmp(&degree(&a.0)))
            .then_with(|| a.1.map_or(0., |v| v.y).total_cmp(&b.1.map_or(0., |v| v.y)))
            .then(a.0.cmp(&b.0))
    });
    // Unanchored secondary connected components get their own graph layout;
    // disconnected networks are never mistaken for measurement decorations.
    let mut remaining: BTreeSet<_> = auxiliary
        .iter()
        .filter(|(_, p)| p.is_none())
        .map(|(id, _)| id.clone())
        .collect();
    let mut grouped = BTreeSet::new();
    while let Some(start) = remaining.first().cloned() {
        let mut component = BTreeSet::new();
        let mut pending = vec![start];
        while let Some(id) = pending.pop() {
            if !remaining.remove(&id) {
                continue;
            }
            component.insert(id.clone());
            for e in edges {
                if e.from == id && remaining.contains(&e.to) {
                    pending.push(e.to.clone());
                }
                if e.to == id && remaining.contains(&e.from) {
                    pending.push(e.from.clone());
                }
            }
        }
        if component.len() < 2 {
            continue;
        }
        let subset = component
            .iter()
            .map(|id| (id.clone(), blocks[id].clone()))
            .collect();
        let subedges: Vec<_> = edges
            .iter()
            .filter(|e| component.contains(&e.from) && component.contains(&e.to))
            .cloned()
            .collect();
        let mut sub = place(subset, &subedges, &[], false, variant);
        let at = pack(&sub, px, bottom + 64., main_right, px, &occupied, variant);
        occupied.push(Occupied {
            x: at.x,
            y: at.y,
            width: sub.width,
            height: sub.height,
        });
        sub.translate(at.x, at.y);
        for id in &component {
            origins.insert(id.clone(), sub.positions[id].clone());
            grouped.insert(id.clone());
        }
    }
    for (id, preference) in auxiliary
        .into_iter()
        .filter(|(id, _)| !grouped.contains(id))
    {
        let block = &blocks[&id];
        let desired = preference.map_or(px, |p| p.x);
        let base = preference.map_or(bottom + 64., |p| p.y.max(py));
        let at = pack(block, desired, base, main_right, px, &occupied, variant);
        occupied.push(Occupied {
            x: at.x,
            y: at.y,
            width: block.width,
            height: block.height,
        });
        origins.insert(id, at);
    }
    let mut positions = BTreeMap::new();
    let mut width: f64 = 160.;
    let mut height: f64 = py;
    for (id, at) in origins {
        let block = blocks.get_mut(&id).unwrap();
        width = width.max(at.x + block.width + 64.);
        height = height.max(at.y + block.height + 56.);
        block.translate(at.x, at.y);
        positions.extend(block.positions.clone());
    }
    let mut media = BTreeMap::new();
    for block in blocks.values() {
        for (medium, count) in &block.media {
            *media.entry(medium.clone()).or_insert(0) += count;
        }
    }
    Block {
        media,
        width,
        height,
        positions,
    }
}
