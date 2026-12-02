use super::super::graph;
use super::super::Network;
use super::linear::solve_linear;
use pid_model::Diagnostic;
use std::collections::{BTreeMap, BTreeSet};
pub(super) fn solve_pressures(
    network: &Network,
    index: &BTreeMap<String, usize>,
    g: &[f64],
    heads: &BTreeMap<String, f64>,
    boundary: &BTreeMap<String, f64>,
) -> Result<Vec<f64>, Vec<Diagnostic>> {
    let n = network.nodes.len();
    let mut rows = Vec::new();
    // Ground one pressure per active connected component to remove the arbitrary gauge.
    let mut parent = (0..n).collect::<Vec<_>>();
    fn root(p: &mut [usize], x: usize) -> usize {
        if p[x] != x {
            p[x] = root(p, p[x]);
        }
        p[x]
    }
    for (i, e) in network.edges.iter().enumerate() {
        if g[i] > 0.0 {
            let a = root(&mut parent, index[&e.from]);
            let b = root(&mut parent, index[&e.to]);
            parent[a] = b;
        }
    }
    let mut component_injection = BTreeMap::<usize, f64>::new();
    for (i, node) in network.nodes.iter().enumerate() {
        let r = root(&mut parent, i);
        *component_injection.entry(r).or_default() +=
            boundary.get(&node.id).copied().unwrap_or(0.0);
    }
    if component_injection.values().any(|q| q.abs() > 1e-9) {
        return Err(vec![graph::diag(
            "UnbalancedHydraulicBoundary",
            "Each connected water component must have zero net prescribed boundary injection",
            vec![],
        )]);
    }
    let mut grounded = BTreeSet::new();
    for i in 0..n {
        let r = root(&mut parent, i);
        if grounded.insert(r) {
            let mut row = vec![0.0; n];
            row[i] = 1.0;
            rows.push((row, 0.0));
        } else {
            let mut row = vec![0.0; n];
            let mut rhs = boundary.get(&network.nodes[i].id).copied().unwrap_or(0.0);
            for (j, e) in network.edges.iter().enumerate() {
                let a = index[&e.from];
                let b = index[&e.to];
                let gj = g[j];
                if a == i {
                    row[a] += gj;
                    row[b] -= gj;
                    rhs -= gj * heads.get(&e.from).copied().unwrap_or(0.0);
                }
                if b == i {
                    row[a] -= gj;
                    row[b] += gj;
                    rhs += gj * heads.get(&e.from).copied().unwrap_or(0.0);
                }
            }
            rows.push((row, rhs));
        }
    }
    solve_linear(rows, n).map_err(|code| {
        vec![graph::diag(
            code,
            "Hydraulic boundary conditions are inconsistent or underdetermined",
            vec![],
        )]
    })
}
