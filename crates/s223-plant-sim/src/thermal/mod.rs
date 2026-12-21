//! General linear sensible thermal networks, independent of equipment classes.
mod linear;
mod runtime;
mod signal;
mod types;
use linear::Lu;
pub(crate) use runtime::ThermalSession;
use std::collections::{BTreeMap, BTreeSet};
pub use types::*;

fn validate(r: &ThermalNetworkRequest) -> Result<(), String> {
    if r.parameter_source.trim().is_empty()
        || r.nodes.is_empty()
        || r.nodes.len() > 128
        || r.links.len() > 8192
        || !r.duration_seconds.is_finite()
        || r.duration_seconds <= 0.0
        || !r.timestep_seconds.is_finite()
        || r.timestep_seconds <= 0.0
        || !r.output_interval_seconds.is_finite()
        || r.output_interval_seconds <= 0.0
        || r.duration_seconds / r.timestep_seconds > 2_000_000.0
        || r.duration_seconds / r.output_interval_seconds > 20_000.0
        || (r.duration_seconds / r.output_interval_seconds
            - (r.duration_seconds / r.output_interval_seconds).round())
        .abs()
            > 1e-9
    {
        return Err("Thermal network requires explicit provenance, 1–128 nodes, finite positive duration/cadences, at most 2,000,000 steps and 20,000 complete output intervals".into());
    }
    let mut ids = BTreeSet::new();
    for node in &r.nodes {
        if node.id.trim().is_empty()
            || node.space_id.trim().is_empty()
            || !ids.insert(node.id.as_str())
            || !node.capacity_j_per_k.is_finite()
            || node.capacity_j_per_k < 0.0
            || !node.initial_temperature_c.is_finite()
            || node.initial_temperature_c < -273.15
            || node.prescribed_temperature_c.is_some()
                && (node.capacity_j_per_k != 0.0 || node.heat_input_w.is_some())
            || [&node.prescribed_temperature_c, &node.heat_input_w]
                .into_iter()
                .flatten()
                .any(|s| !s.valid())
            || node
                .prescribed_temperature_c
                .as_ref()
                .is_some_and(|s| s.points.iter().any(|p| p.value < -273.15))
        {
            return Err(format!("Invalid capacity, temperature, schedule, ownership or duplicate ID at thermal node {}", node.id));
        }
    }
    let mut links = BTreeSet::new();
    for link in &r.links {
        if link.id.trim().is_empty()
            || !links.insert(&link.id)
            || !ids.contains(link.from.as_str())
            || !ids.contains(link.to.as_str())
            || link.from == link.to
            || !link.conductance_w_per_k.is_finite()
            || link.conductance_w_per_k <= 0.0
        {
            return Err(format!("Invalid thermal link {}: require unique ID, distinct known endpoints and positive finite conductance", link.id));
        }
    }
    // Topological anchoring check avoids numerically accepting a near-singular
    // all-algebraic connected component because of floating-point roundoff.
    let mut anchored: BTreeSet<&str> = r
        .nodes
        .iter()
        .filter(|n| n.capacity_j_per_k > 0.0 || n.prescribed_temperature_c.is_some())
        .map(|n| n.id.as_str())
        .collect();
    loop {
        let before = anchored.len();
        for l in &r.links {
            if anchored.contains(l.from.as_str()) || anchored.contains(l.to.as_str()) {
                anchored.insert(&l.from);
                anchored.insert(&l.to);
            }
        }
        if before == anchored.len() {
            break;
        }
    }
    if anchored.len() != r.nodes.len() {
        return Err("Unanchored massless thermal component".into());
    }
    Ok(())
}

struct System {
    laplacian: Vec<Vec<f64>>,
    unknown: Vec<usize>,
    fixed: Vec<usize>,
}
impl System {
    fn factor(&self, r: &ThermalNetworkRequest, dt: f64) -> Result<Lu, String> {
        Lu::new(
            self.unknown
                .iter()
                .map(|&i| {
                    self.unknown
                        .iter()
                        .map(|&j| {
                            self.laplacian[i][j]
                                + if i == j && dt > 0.0 {
                                    r.nodes[i].capacity_j_per_k / dt
                                } else {
                                    0.0
                                }
                        })
                        .collect()
                })
                .collect(),
        )
    }
    fn solve(
        &self,
        lu: &Lu,
        r: &ThermalNetworkRequest,
        old: &[f64],
        time: f64,
        dt: f64,
        extra: &[f64],
    ) -> Result<Vec<f64>, String> {
        let mut t = old.to_vec();
        for &i in &self.fixed {
            if let Some(s) = &r.nodes[i].prescribed_temperature_c {
                t[i] = s.value(time);
            }
        }
        let b = self
            .unknown
            .iter()
            .map(|&i| {
                let node = &r.nodes[i];
                node.heat_input_w.as_ref().map_or(0.0, |s| s.value(time))
                    + extra.get(i).copied().unwrap_or(0.0)
                    + if dt > 0.0 {
                        node.capacity_j_per_k / dt * old[i]
                    } else {
                        0.0
                    }
                    - self
                        .fixed
                        .iter()
                        .map(|&j| self.laplacian[i][j] * t[j])
                        .sum::<f64>()
            })
            .collect();
        for (&i, value) in self.unknown.iter().zip(lu.solve(b)) {
            t[i] = value;
        }
        if t.iter().any(|v| !v.is_finite() || *v < -273.15) {
            return Err("Thermal solution is nonfinite or below absolute zero".into());
        }
        Ok(t)
    }
}

/// Integrate explicit storage, conduction, surface convection and linearized
/// radiation with event-aligned backward Euler. No air/water/CDL coupling is
/// inferred. This numerical entry point does not validate RDF space ownership;
/// applications should use [`simulate_thermal_graph`] for that prerequisite.
pub fn simulate_thermal(r: &ThermalNetworkRequest) -> Result<ThermalNetworkResult, String> {
    let mut session = runtime::ThermalSession::new(r)?;
    session.advance(r.duration_seconds, &[])?;
    session.finish()
}

/// Run a thermal network only when all owner IRIs name actual S223 spaces.
/// The caller retains responsibility for official semantic validation.
pub fn simulate_thermal_graph(
    graph: &s223_rdf::Graph,
    request: &ThermalNetworkRequest,
) -> Result<ThermalNetworkResult, String> {
    validate_spaces(graph, request)?;
    simulate_thermal(request)
}

pub(crate) fn validate_spaces(
    graph: &s223_rdf::Graph,
    request: &ThermalNetworkRequest,
) -> Result<(), String> {
    let s223_rdf::QueryResults::Solutions(spaces) = graph.query("PREFIX s223: <http://data.ashrae.org/standard223#> SELECT DISTINCT ?space WHERE { { ?space a s223:DomainSpace } UNION { ?space a s223:PhysicalSpace } }").map_err(|e| e.to_string())? else { return Err("Space query returned an unexpected result".into()); };
    let mut owners = BTreeSet::new();
    for row in spaces {
        let row = row.map_err(|e| e.to_string())?;
        if let Some(s223_rdf::RdfTerm::NamedNode(space)) = row.get("space") {
            owners.insert(space.as_str().to_owned());
        }
    }
    for node in &request.nodes {
        if !owners.contains(node.space_id.as_str()) {
            return Err(format!(
                "Thermal owner {} is not an S223 DomainSpace or PhysicalSpace",
                node.space_id
            ));
        }
    }
    Ok(())
}
