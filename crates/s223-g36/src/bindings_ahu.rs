//! Source connector bindings selected from actual coil and damper topology.
use crate::query::ids;
use s223_rdf::Graph;
pub(super) fn coil_command(graph: &Graph, owner: &str, class: &str) -> Result<Vec<String>, String> {
    ids(graph,&format!("<{owner}> (s223:contains|s223:hasMember)+ ?coil,?valve. ?coil a s223:{class}; s223:hasConnectionPoint ?coilIn. ?coilIn a s223:InletConnectionPoint; s223:hasMedium ?medium. FILTER(?medium!=s223:Fluid-Air) ?valve a s223:Valve; s223:hasConnectionPoint ?valveOut; s223:hasProperty ?item. ?valveOut a s223:OutletConnectionPoint; s223:mapsTo* ?v. ?coilIn s223:mapsTo* ?c. ?connection s223:connectsAt ?v,?c. ?item a s223:QuantifiableActuatableProperty"))
}
pub(super) fn damper_command(
    graph: &Graph,
    owner: &str,
    role: &str,
) -> Result<Vec<String>, String> {
    ids(graph,&format!("<{owner}> (s223:contains|s223:hasMember)+ ?damper. ?damper a s223:Damper; s223:hasConnectionPoint ?cp; s223:hasProperty ?item. ?cp s223:mapsTo* ?boundary. ?boundary s223:hasRole s223:{role}. ?item a s223:QuantifiableActuatableProperty"))
}
pub(super) fn mixed_temperature(graph: &Graph, owner: &str) -> Result<Vec<String>, String> {
    ids(graph,&format!("<{owner}> (s223:contains|s223:hasMember)+ ?junction. ?junction a s223:Junction; s223:hasConnectionPoint ?in1,?in2,?out. ?in1 a s223:InletConnectionPoint. ?in2 a s223:InletConnectionPoint. FILTER(?in1!=?in2) ?out a s223:OutletConnectionPoint. ?sensor s223:observes ?item; s223:hasObservationLocation ?location. ?location s223:mapsTo* ?out. ?item qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>"))
}
/// A hot-water plant proof is read from the actual connected Pump, not a fake terminal input.
pub(super) fn hot_plant_status(graph: &Graph, owner: &str) -> Result<Vec<String>, String> {
    use crate::query::rows;
    use std::collections::{BTreeMap, BTreeSet, VecDeque};
    let mut points = BTreeMap::<String, String>::new();
    let mut by_owner = BTreeMap::<String, BTreeSet<String>>::new();
    for row in rows(
        graph,
        "?equipment ?cp ?medium",
        "?equipment s223:hasConnectionPoint ?cp. ?cp s223:hasMedium ?medium",
    )? {
        if row.len() != 3 {
            continue;
        }
        let local = row[2].strip_prefix(s223_rdf::S223_NS).unwrap_or(&row[2]);
        if s223_model::class_is_a(local, "Water-HotWater") {
            points.insert(row[1].clone(), row[0].clone());
            by_owner
                .entry(row[0].clone())
                .or_default()
                .insert(row[1].clone());
        }
    }
    let mut edges = BTreeMap::<String, BTreeSet<String>>::new();
    for set in by_owner.values() {
        for a in set {
            edges
                .entry(a.clone())
                .or_default()
                .extend(set.iter().filter(|b| *b != a).cloned());
        }
    }
    for row in rows(
        graph,
        "?a ?b",
        "{?connection s223:connectsAt ?a,?b. FILTER(?a!=?b)} UNION {?a s223:mapsTo ?b}",
    )? {
        if row.len() == 2 && points.contains_key(&row[0]) && points.contains_key(&row[1]) {
            edges
                .entry(row[0].clone())
                .or_default()
                .insert(row[1].clone());
            edges
                .entry(row[1].clone())
                .or_default()
                .insert(row[0].clone());
        }
    }
    let mut pending = VecDeque::from_iter(by_owner.get(owner).into_iter().flatten().cloned());
    let mut seen = BTreeSet::new();
    while let Some(cp) = pending.pop_front() {
        if seen.insert(cp.clone()) {
            pending.extend(edges.get(&cp).into_iter().flatten().cloned());
        }
    }
    let mut result = BTreeSet::new();
    for pump in ids(graph, "?item a s223:Pump")? {
        if by_owner
            .get(&pump)
            .is_some_and(|ports| ports.iter().any(|p| seen.contains(p)))
        {
            result.extend(ids(graph,&format!("<{pump}> s223:hasProperty ?item. ?item s223:hasAspect s223:Aspect-OperatingStatus"))?);
        }
    }
    Ok(result.into_iter().collect())
}
