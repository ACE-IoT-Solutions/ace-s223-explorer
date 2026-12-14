//! Medium-specific flow lifting through port aliases and unmapped Junctions.
use crate::source::{Model, S223};
use crate::{diag, Entity, EntityKind, Flow};
use pid_model::Diagnostic;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Default)]
struct Group {
    ports: BTreeSet<String>,
    owners: BTreeSet<String>,
    junctions: BTreeSet<String>,
    media: BTreeSet<String>,
    inlet: bool,
    outlet: bool,
}
type Edges = BTreeMap<String, Vec<(String, BTreeSet<String>)>>;

fn is_connection(model: &Model, resource: &str) -> bool {
    let mut classes = model.iris(resource, crate::source::RDF_TYPE);
    let mut visited = BTreeSet::new();
    while let Some(class) = classes.pop() {
        if !visited.insert(class.clone()) {
            continue;
        }
        if class.strip_prefix(S223).is_some_and(|local| {
            local == "Connection" || s223_model::class_is_a(local, "Connection")
        }) {
            return true;
        }
        classes.extend(model.iris(&class, "http://www.w3.org/2000/01/rdf-schema#subClassOf"));
    }
    false
}

fn medium_compatible(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    match (a.strip_prefix(S223), b.strip_prefix(S223)) {
        (Some(a), Some(b)) => s223_model::class_is_a(a, b) || s223_model::class_is_a(b, a),
        _ => false,
    }
}

fn media_compatible(a: &BTreeSet<String>, b: &BTreeSet<String>) -> bool {
    !a.is_empty()
        && !b.is_empty()
        && a.iter().all(|x| b.iter().all(|y| medium_compatible(x, y)))
        && a.iter().all(|x| a.iter().all(|y| medium_compatible(x, y)))
        && b.iter().all(|x| b.iter().all(|y| medium_compatible(x, y)))
}

fn physical_parent(model: &Model, parent: &str, child: &str) -> bool {
    let mut pending = vec![parent.to_owned()];
    let mut seen = BTreeSet::new();
    while let Some(node) = pending.pop() {
        if !seen.insert(node.clone()) {
            continue;
        }
        for member in model.iris(&node, &format!("{S223}contains")) {
            if member == child {
                return true;
            }
            pending.push(member);
        }
    }
    false
}

pub(crate) struct Projection {
    pub leaf: Vec<Flow>,
    pub aggregate: Vec<Flow>,
}

fn outermost(model: &Model, owner: &str, seen: &mut BTreeSet<String>) -> BTreeSet<String> {
    if !seen.insert(owner.into()) {
        return BTreeSet::new();
    }
    let parents: Vec<_> = model
        .inverse(&format!("{S223}contains"), owner)
        .into_iter()
        .filter(|p| model.typed(p, "Equipment"))
        .collect();
    if parents.is_empty() {
        return [owner.to_owned()].into_iter().collect();
    }
    parents
        .iter()
        .flat_map(|p| outermost(model, p, seen))
        .collect()
}

fn leaf_owners(model: &Model, group: &Group) -> BTreeSet<String> {
    group
        .owners
        .iter()
        .filter(|owner| {
            !group
                .owners
                .iter()
                .any(|other| physical_parent(model, owner, other))
                && !group
                    .junctions
                    .iter()
                    .any(|junction| physical_parent(model, owner, junction))
        })
        .cloned()
        .collect()
}

type Projected = BTreeMap<(String, String, String), BTreeSet<String>>;

fn flows(projected: Projected) -> Vec<Flow> {
    projected
        .into_iter()
        .map(|((source_id, target_id, medium_iri), source_ids)| Flow {
            source_id,
            target_id,
            medium_iri,
            source_ids: source_ids.into_iter().collect(),
        })
        .collect()
}

pub(crate) fn project(
    model: &Model,
    entities: &BTreeMap<String, Entity>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Projection {
    let mut aliases: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for source in model.subjects() {
        if model
            .types(source)
            .iter()
            .any(|t| t.ends_with("ConnectionPoint"))
        {
            aliases.entry(source.clone()).or_default();
        }
        for cp in model.iris(source, &format!("{S223}hasConnectionPoint")) {
            aliases.entry(cp).or_default();
        }
        for target in model.iris(source, &format!("{S223}mapsTo")) {
            aliases
                .entry(source.clone())
                .or_default()
                .insert(target.clone());
            aliases.entry(target).or_default().insert(source.clone());
        }
    }
    let mut group_of = BTreeMap::new();
    let mut groups: BTreeMap<String, Group> = BTreeMap::new();
    for cp in aliases.keys() {
        if group_of.contains_key(cp) {
            continue;
        }
        let mut ports = BTreeSet::new();
        let mut pending = vec![cp.clone()];
        while let Some(port) = pending.pop() {
            if !ports.insert(port.clone()) {
                continue;
            }
            pending.extend(aliases.get(&port).into_iter().flatten().cloned());
        }
        let key = ports.first().expect("nonempty alias component").clone();
        let mut group = Group::default();
        for port in &ports {
            group_of.insert(port.clone(), key.clone());
            group.inlet |= model.typed(port, "InletConnectionPoint");
            group.outlet |= model.typed(port, "OutletConnectionPoint");
            group
                .media
                .extend(model.iris(port, &format!("{S223}hasMedium")));
            let mut owners = model.inverse(&format!("{S223}hasConnectionPoint"), port);
            owners.extend(model.inverse(&format!("{S223}cnx"), port));
            for owner in owners {
                if model.typed(&owner, "Junction") {
                    group.junctions.insert(owner.clone());
                }
                if entities
                    .get(&owner)
                    .is_some_and(|e| e.kind != EntityKind::Point)
                {
                    group.owners.insert(owner.clone());
                }
            }
        }
        group.ports = ports;
        groups.insert(key, group);
    }
    let mut edges: Edges = BTreeMap::new();
    for connection in model.subjects() {
        if !is_connection(model, connection) {
            continue;
        }
        let mut ends = model.iris(connection, &format!("{S223}connectsAt"));
        ends.extend(model.inverse(&format!("{S223}connectsThrough"), connection));
        ends.extend(
            model
                .iris(connection, &format!("{S223}cnx"))
                .into_iter()
                .filter(|id| model.typed(id, "ConnectionPoint")),
        );
        ends.extend(
            model
                .inverse(&format!("{S223}cnx"), connection)
                .into_iter()
                .filter(|id| model.typed(id, "ConnectionPoint")),
        );
        ends.sort();
        ends.dedup();
        if ends.is_empty() {
            continue;
        }
        if ends.len() != 2 {
            diagnostics.push(diag(
                "UnsupportedBrickConnection",
                "Flow projection requires two connection endpoints".into(),
                vec![connection.clone()],
            ));
            continue;
        }
        let (Some(a), Some(b)) = (group_of.get(&ends[0]), group_of.get(&ends[1])) else {
            continue;
        };
        if a == b {
            continue;
        }
        let ga = &groups[a];
        let gb = &groups[b];
        if !media_compatible(&ga.media, &gb.media) {
            diagnostics.push(diag("UnsupportedBrickMediumPath", "Declared medium aliases are missing, incompatible or require mixture reasoning beyond this projection".into(), vec![connection.clone()]));
            continue;
        }
        let direction = if ga.outlet && !ga.inlet && gb.inlet && !gb.outlet {
            Some((a, b))
        } else if gb.outlet && !gb.inlet && ga.inlet && !ga.outlet {
            Some((b, a))
        } else {
            None
        };
        let Some((from, to)) = direction else {
            diagnostics.push(diag(
                "UnorientedBrickConnection",
                "Bidirectional or ambiguous ports do not establish a feeds direction".into(),
                vec![connection.clone()],
            ));
            continue;
        };
        let evidence = ga
            .ports
            .iter()
            .chain(&gb.ports)
            .cloned()
            .chain([connection.clone()])
            .collect();
        edges
            .entry(from.clone())
            .or_default()
            .push((to.clone(), evidence));
    }
    // Only Junctions are traversed internally. Equipment-to-equipment adjacency
    // remains adjacency; this does not turn feeds into a transitive closure.
    for (from, a) in &groups {
        if !a.inlet || a.outlet {
            continue;
        }
        for (to, b) in &groups {
            if !b.outlet
                || b.inlet
                || !media_compatible(&a.media, &b.media)
                || a.junctions.is_disjoint(&b.junctions)
            {
                continue;
            }
            edges.entry(from.clone()).or_default().push((
                to.clone(),
                a.junctions.intersection(&b.junctions).cloned().collect(),
            ));
        }
    }
    let mut leaf: Projected = BTreeMap::new();
    let mut aggregate: Projected = BTreeMap::new();
    for (start, group) in &groups {
        if group.owners.is_empty() {
            continue;
        }
        let mut queue = VecDeque::from([(start.clone(), BTreeSet::new())]);
        let mut visited = BTreeSet::new();
        while let Some((current, evidence)) = queue.pop_front() {
            if !visited.insert(current.clone()) {
                continue;
            }
            for (target, via) in edges.get(&current).into_iter().flatten() {
                let mut path = evidence.clone();
                path.extend(via.iter().cloned());
                let next = &groups[target];
                // A Junction may share an alias group with an assembly boundary.
                // That mapped assembly is a projection endpoint, not a reason to
                // stop tracing the physical path through the Junction.
                if !next.junctions.is_empty() {
                    queue.push_back((target.clone(), path.clone()));
                }
                if next.owners.is_empty() {
                    continue;
                }
                let media: BTreeSet<_> = group.media.union(&next.media).cloned().collect();
                let Some(medium) = media.iter().find(|candidate| {
                    media.iter().all(|other| {
                        candidate == &other
                            || match (candidate.strip_prefix(S223), other.strip_prefix(S223)) {
                                (Some(a), Some(b)) => s223_model::class_is_a(a, b),
                                _ => false,
                            }
                    })
                }) else {
                    continue;
                };
                let from_leaf = leaf_owners(model, group);
                let to_leaf = leaf_owners(model, next);
                let from_aggregate: BTreeSet<_> = group
                    .owners
                    .iter()
                    .flat_map(|o| outermost(model, o, &mut BTreeSet::new()))
                    .collect();
                let to_aggregate: BTreeSet<_> = next
                    .owners
                    .iter()
                    .flat_map(|o| outermost(model, o, &mut BTreeSet::new()))
                    .collect();
                for (from, to, projected) in [
                    (&from_leaf, &to_leaf, &mut leaf),
                    (&from_aggregate, &to_aggregate, &mut aggregate),
                ] {
                    for source in from {
                        for destination in to {
                            if source == destination
                                || physical_parent(model, source, destination)
                                || physical_parent(model, destination, source)
                            {
                                continue;
                            }
                            projected
                                .entry((source.clone(), destination.clone(), medium.clone()))
                                .or_default()
                                .extend(path.iter().cloned());
                        }
                    }
                }
            }
        }
    }
    // Brick declares feeds asymmetric. A physical circulation loop can create
    // opposite aggregate aliases even while leaf adjacency is a longer cycle.
    // Retain the leaf topology and explicitly report those incompatible aliases.
    let opposite: BTreeSet<_> = aggregate
        .keys()
        .filter(|(a, b, medium)| aggregate.contains_key(&(b.clone(), a.clone(), medium.clone())))
        .cloned()
        .collect();
    for (a, b, medium) in &opposite {
        aggregate.remove(&(a.clone(), b.clone(), medium.clone()));
        if a < b {
            diagnostics.push(diag("AmbiguousAggregateBrickFlow", "Opposite aggregate flow aliases cannot both be asserted as asymmetric Brick feeds; leaf flows remain".into(), vec![a.clone(), b.clone()]));
        }
    }
    Projection {
        leaf: flows(leaf),
        aggregate: flows(aggregate),
    }
}
