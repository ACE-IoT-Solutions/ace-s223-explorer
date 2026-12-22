//! General linear sensible thermal networks, independent of equipment classes.
mod linear;
mod signal;
mod types;
use linear::Lu;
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
    validate(r)?;
    let n = r.nodes.len();
    let ids: BTreeMap<_, _> = r
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id.as_str(), i))
        .collect();
    let mut laplacian = vec![vec![0.0; n]; n];
    let edges: Vec<_> = r
        .links
        .iter()
        .map(|l| {
            (
                ids[l.from.as_str()],
                ids[l.to.as_str()],
                l.conductance_w_per_k,
            )
        })
        .collect();
    for &(a, b, g) in &edges {
        laplacian[a][a] += g;
        laplacian[b][b] += g;
        laplacian[a][b] -= g;
        laplacian[b][a] -= g;
    }
    let dynamic: Vec<_> = (0..n)
        .filter(|&i| r.nodes[i].prescribed_temperature_c.is_none())
        .collect();
    let system = System {
        laplacian: laplacian.clone(),
        unknown: dynamic,
        fixed: (0..n)
            .filter(|&i| r.nodes[i].prescribed_temperature_c.is_some())
            .collect(),
    };
    let algebraic = System {
        laplacian,
        unknown: (0..n)
            .filter(|&i| {
                r.nodes[i].capacity_j_per_k == 0.0 && r.nodes[i].prescribed_temperature_c.is_none()
            })
            .collect(),
        fixed: (0..n)
            .filter(|&i| {
                r.nodes[i].capacity_j_per_k > 0.0 || r.nodes[i].prescribed_temperature_c.is_some()
            })
            .collect(),
    };
    let algebraic_lu = algebraic.factor(r, 0.0)?;
    let mut temperatures = algebraic.solve(
        &algebraic_lu,
        r,
        &r.nodes
            .iter()
            .map(|n| n.initial_temperature_c)
            .collect::<Vec<_>>(),
        0.0,
        0.0,
    )?;
    let initial = temperatures.clone();
    let map = |values: &[f64]| {
        r.nodes
            .iter()
            .zip(values)
            .map(|(n, &v)| (n.id.clone(), v))
            .collect()
    };
    let mut samples = vec![ThermalSample {
        time_seconds: 0.0,
        temperatures_c: map(&temperatures),
        interval_mean_temperatures_c: BTreeMap::new(),
    }];
    let mut input = vec![0.0; n];
    let mut link = vec![0.0; n];
    let mut reservoir = vec![0.0; n];
    let mut edge_heat = vec![0.0; edges.len()];
    let mut means = vec![0.0; n];
    let mut factors = BTreeMap::new();
    let mut time = 0.0;
    let mut steps = 0u32;
    let mut output_index = 1u32;
    let signals: Vec<_> = r
        .nodes
        .iter()
        .flat_map(|n| [&n.prescribed_temperature_c, &n.heat_input_w])
        .flatten()
        .collect();
    while time < r.duration_seconds {
        let output_time = (output_index as f64 * r.output_interval_seconds).min(r.duration_seconds);
        let next = signals
            .iter()
            .map(|s| s.next_event(time))
            .fold((time + r.timestep_seconds).min(output_time), f64::min);
        let dt = next - time;
        steps += 1;
        if dt <= 0.0 || !dt.is_finite() || steps > 2_000_000 {
            return Err(
                "Thermal event subdivision exceeds the positive-step or 2,000,000-step budget"
                    .into(),
            );
        }
        if !factors.contains_key(&dt.to_bits()) {
            // Bounded cache even for irregular floating-point schedule intervals.
            if factors.len() >= 32 {
                factors.clear();
            }
            factors.insert(dt.to_bits(), system.factor(r, dt)?);
        }
        let next_t = system.solve(
            &factors[&dt.to_bits()],
            r,
            &temperatures,
            time + dt / 2.0,
            dt,
        )?;
        let mut net = vec![0.0; n];
        for (e, &(a, b, g)) in edges.iter().enumerate() {
            let q = g * (next_t[a] - next_t[b]) * dt;
            edge_heat[e] += q;
            net[a] -= q;
            net[b] += q;
        }
        for i in 0..n {
            let q = r.nodes[i]
                .heat_input_w
                .as_ref()
                .map_or(0.0, |s| s.value(time + dt / 2.0))
                * dt;
            input[i] += q;
            link[i] += net[i];
            if r.nodes[i].prescribed_temperature_c.is_some() {
                reservoir[i] -= q + net[i];
            }
            means[i] += next_t[i] * dt;
        }
        time = next;
        // Right-limit algebraic solution is separate from interval quadrature:
        // a gain jump must not be smeared into the preceding interval.
        temperatures = algebraic.solve(&algebraic_lu, r, &next_t, time, 0.0)?;
        if time == output_time {
            samples.push(ThermalSample {
                time_seconds: time,
                temperatures_c: map(&temperatures),
                interval_mean_temperatures_c: map(&means
                    .iter()
                    .map(|v| v / r.output_interval_seconds)
                    .collect::<Vec<_>>()),
            });
            means.fill(0.0);
            output_index += 1;
        }
    }
    let balances: BTreeMap<_, _> = r
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| {
            let storage = node.capacity_j_per_k * (temperatures[i] - initial[i]);
            (
                node.id.clone(),
                ThermalBalance {
                    space_id: node.space_id.clone(),
                    storage_change_j: storage,
                    link_heat_j: link[i],
                    input_heat_j: input[i],
                    reservoir_heat_j: reservoir[i],
                    residual_j: storage - link[i] - input[i] - reservoir[i],
                },
            )
        })
        .collect();
    let energy_residual_j = balances
        .values()
        .map(|b| b.storage_change_j - b.input_heat_j - b.reservoir_heat_j)
        .sum();
    if balances.values().any(|b| {
        [
            b.storage_change_j,
            b.link_heat_j,
            b.input_heat_j,
            b.reservoir_heat_j,
            b.residual_j,
        ]
        .iter()
        .any(|v| !v.is_finite())
    }) || edge_heat.iter().any(|v| !v.is_finite())
        || !f64::is_finite(energy_residual_j)
    {
        return Err(
            "Thermal energy accounting overflowed; use finite physically scaled inputs".into(),
        );
    }
    Ok(ThermalNetworkResult {
        parameter_source: r.parameter_source.clone(),
        integration_steps: steps,
        samples,
        balances,
        link_heat_j: r
            .links
            .iter()
            .zip(edge_heat)
            .map(|(l, q)| (l.id.clone(), q))
            .collect(),
        energy_residual_j,
    })
}

/// Run a thermal network only when all owner IRIs name actual S223 spaces.
/// The caller retains responsibility for official semantic validation.
pub fn simulate_thermal_graph(
    graph: &s223_rdf::Graph,
    request: &ThermalNetworkRequest,
) -> Result<ThermalNetworkResult, String> {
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
    simulate_thermal(request)
}
