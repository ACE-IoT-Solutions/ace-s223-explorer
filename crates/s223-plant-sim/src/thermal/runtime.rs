//! Stateful execution shared by standalone envelopes and conservative HVAC coupling.
use super::*;
pub(crate) struct ThermalSession {
    request: ThermalNetworkRequest,
    system: System,
    algebraic: System,
    algebraic_lu: Lu,
    pub(crate) temperatures: Vec<f64>,
    initial: Vec<f64>,
    edges: Vec<(usize, usize, f64)>,
    input: Vec<f64>,
    link: Vec<f64>,
    reservoir: Vec<f64>,
    edge_heat: Vec<f64>,
    means: Vec<f64>,
    factors: BTreeMap<u64, Lu>,
    pub(crate) time: f64,
    steps: u32,
    output_index: u32,
    samples: Vec<ThermalSample>,
}
impl ThermalSession {
    pub(crate) fn new(r: &ThermalNetworkRequest) -> Result<Self, String> {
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
                    r.nodes[i].capacity_j_per_k == 0.0
                        && r.nodes[i].prescribed_temperature_c.is_none()
                })
                .collect(),
            fixed: (0..n)
                .filter(|&i| {
                    r.nodes[i].capacity_j_per_k > 0.0
                        || r.nodes[i].prescribed_temperature_c.is_some()
                })
                .collect(),
        };
        let algebraic_lu = algebraic.factor(r, 0.0)?;
        let temperatures = algebraic.solve(
            &algebraic_lu,
            r,
            &r.nodes
                .iter()
                .map(|n| n.initial_temperature_c)
                .collect::<Vec<_>>(),
            0.0,
            0.0,
            &[],
        )?;
        let initial = temperatures.clone();
        let map = |values: &[f64]| {
            r.nodes
                .iter()
                .zip(values)
                .map(|(n, &v)| (n.id.clone(), v))
                .collect()
        };
        let samples = vec![ThermalSample {
            time_seconds: 0.0,
            temperatures_c: map(&temperatures),
            interval_mean_temperatures_c: BTreeMap::new(),
        }];
        let input = vec![0.0; n];
        let link = vec![0.0; n];
        let reservoir = vec![0.0; n];
        let edge_heat = vec![0.0; edges.len()];
        let means = vec![0.0; n];
        let factors = BTreeMap::new();
        let time = 0.0;
        let steps = 0u32;
        let output_index = 1u32;

        Ok(Self {
            request: r.clone(),
            system,
            algebraic,
            algebraic_lu,
            temperatures,
            initial,
            samples,
            input,
            link,
            reservoir,
            edge_heat,
            means,
            factors,
            time,
            steps,
            output_index,
            edges,
        })
    }

    fn map(&self, values: &[f64]) -> BTreeMap<String, f64> {
        self.request
            .nodes
            .iter()
            .zip(values)
            .map(|(n, &v)| (n.id.clone(), v))
            .collect()
    }
    pub(crate) fn next_boundary(&self, end: f64) -> f64 {
        self.request
            .nodes
            .iter()
            .flat_map(|n| [&n.prescribed_temperature_c, &n.heat_input_w])
            .flatten()
            .map(|s| s.next_event(self.time))
            .fold(
                (self.time + self.request.timestep_seconds).min(end),
                f64::min,
            )
    }
    pub(crate) fn advance(&mut self, end: f64, extra: &[f64]) -> Result<(), String> {
        if !end.is_finite()
            || end < self.time
            || end > self.request.duration_seconds
            || extra.iter().any(|q| !q.is_finite())
        {
            return Err("Invalid thermal advance time or coupled power".into());
        }
        let r = &self.request;
        let n = r.nodes.len();
        while self.time < end {
            let output_time =
                (self.output_index as f64 * r.output_interval_seconds).min(r.duration_seconds);
            let next = r
                .nodes
                .iter()
                .flat_map(|n| [&n.prescribed_temperature_c, &n.heat_input_w])
                .flatten()
                .map(|s| s.next_event(self.time))
                .fold(
                    (self.time + r.timestep_seconds).min(output_time).min(end),
                    f64::min,
                );
            let dt = next - self.time;
            self.steps += 1;
            if dt <= 0.0 || !dt.is_finite() || self.steps > 2_000_000 {
                return Err(
                    "Thermal event subdivision exceeds the positive-step or 2,000,000-step budget"
                        .into(),
                );
            }
            if !self.factors.contains_key(&dt.to_bits()) {
                // Bounded cache even for irregular floating-point schedule intervals.
                if self.factors.len() >= 32 {
                    self.factors.clear();
                }
                self.factors
                    .insert(dt.to_bits(), self.system.factor(r, dt)?);
            }
            let next_t = self.system.solve(
                &self.factors[&dt.to_bits()],
                r,
                &self.temperatures,
                self.time + dt / 2.0,
                dt,
                extra,
            )?;
            let mut net = vec![0.0; n];
            for (e, &(a, b, g)) in self.edges.iter().enumerate() {
                let q = g * (next_t[a] - next_t[b]) * dt;
                self.edge_heat[e] += q;
                net[a] -= q;
                net[b] += q;
            }
            for i in 0..n {
                let q = r.nodes[i]
                    .heat_input_w
                    .as_ref()
                    .map_or(0.0, |s| s.value(self.time + dt / 2.0))
                    * dt
                    + extra.get(i).copied().unwrap_or(0.0) * dt;
                self.input[i] += q;
                self.link[i] += net[i];
                if r.nodes[i].prescribed_temperature_c.is_some() {
                    self.reservoir[i] -= q + net[i];
                }
                self.means[i] += next_t[i] * dt;
            }
            self.time = next;
            // Right-limit algebraic solution is separate from interval quadrature:
            // a gain jump must not be smeared into the preceding interval.
            self.temperatures =
                self.algebraic
                    .solve(&self.algebraic_lu, r, &next_t, self.time, 0.0, &[])?;
            if self.time == output_time {
                self.samples.push(ThermalSample {
                    time_seconds: self.time,
                    temperatures_c: self.map(&self.temperatures),
                    interval_mean_temperatures_c: self.map(
                        &self
                            .means
                            .iter()
                            .map(|v| v / r.output_interval_seconds)
                            .collect::<Vec<_>>(),
                    ),
                });
                self.means.fill(0.0);
                self.output_index += 1;
            }
        }

        Ok(())
    }
    pub(crate) fn finish(self) -> Result<ThermalNetworkResult, String> {
        let r = &self.request;
        let balances: BTreeMap<_, _> = r
            .nodes
            .iter()
            .enumerate()
            .map(|(i, node)| {
                let storage = node.capacity_j_per_k * (self.temperatures[i] - self.initial[i]);
                (
                    node.id.clone(),
                    ThermalBalance {
                        space_id: node.space_id.clone(),
                        storage_change_j: storage,
                        link_heat_j: self.link[i],
                        input_heat_j: self.input[i],
                        reservoir_heat_j: self.reservoir[i],
                        residual_j: storage - self.link[i] - self.input[i] - self.reservoir[i],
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
        }) || self.edge_heat.iter().any(|v| !v.is_finite())
            || !f64::is_finite(energy_residual_j)
        {
            return Err(
                "Thermal energy accounting overflowed; use finite physically scaled inputs".into(),
            );
        }
        Ok(ThermalNetworkResult {
            parameter_source: r.parameter_source.clone(),
            integration_steps: self.steps,
            samples: self.samples,
            balances,
            link_heat_j: r
                .links
                .iter()
                .zip(self.edge_heat)
                .map(|(l, q)| (l.id.clone(), q))
                .collect(),
            energy_residual_j,
        })
    }
}
