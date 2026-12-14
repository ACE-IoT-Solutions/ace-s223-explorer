//! Unique directed air paths for the explicitly restricted parallel pressure model.
use super::air_duct::invalid;
use super::*;
use std::collections::BTreeSet;
pub(super) fn path(
    network: &Network,
    from: &str,
    to: &str,
    blocked: &BTreeSet<String>,
) -> Result<Vec<String>, Vec<Diagnostic>> {
    fn walk(
        n: &Network,
        at: &str,
        to: &str,
        blocked: &BTreeSet<String>,
        seen: &mut BTreeSet<String>,
        edges: &mut Vec<String>,
        found: &mut Vec<Vec<String>>,
    ) {
        if found.len() > 1 {
            return;
        }
        if at == to {
            found.push(edges.clone());
            return;
        }
        if blocked.contains(at) || !seen.insert(at.into()) {
            return;
        }
        for edge in n
            .edges
            .iter()
            .filter(|e| e.medium == FlowMedium::Air && e.from == at)
        {
            edges.push(edge.id.clone());
            walk(n, &edge.to, to, blocked, seen, edges, found);
            edges.pop();
        }
        seen.remove(at);
    }
    let mut found = vec![];
    walk(
        network,
        from,
        to,
        blocked,
        &mut BTreeSet::new(),
        &mut vec![],
        &mut found,
    );
    if found.len() != 1 {
        return Err(invalid("Parallel duct model requires one unambiguous directed path for every supply, return and intake",vec![from.into(),to.into()]));
    }
    Ok(found.remove(0))
}
