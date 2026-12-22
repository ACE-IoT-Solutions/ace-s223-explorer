//! Dense passive-thermal work buffers. Strings are resolved once at preparation;
//! reporting maps retain original identities and deterministic accumulation order.
use super::*;

pub(super) struct Frame {
    keys: Vec<String>,
    capacities: Vec<f64>,
    held: Vec<Option<f64>>,
    source_temperatures: Vec<f64>,
    edges: Vec<(usize, usize)>,
    coils: Vec<(String, usize, usize, f64)>,
    sources: Vec<(usize, f64, Option<String>)>,
    old: Vec<f64>,
    heat: Vec<f64>,
    rates: Vec<f64>,
    boundary: Vec<f64>,
    ua: Vec<f64>,
    loss: Vec<f64>,
    incoming: Vec<f64>,
    outgoing: Vec<f64>,
    heat_map: BTreeMap<String, f64>,
}
pub(super) struct Ledger<'a> {
    pub total_coil_heat: &'a mut f64,
    pub step_coil_heat: &'a mut f64,
    pub transport: &'a mut result::TransportTotals,
    pub advected: &'a mut BTreeMap<String, f64>,
    pub coupled: &'a mut BTreeMap<String, f64>,
    pub boundary: &'a mut BTreeMap<String, f64>,
    pub mass_in: &'a mut BTreeMap<String, f64>,
    pub mass_out: &'a mut BTreeMap<String, f64>,
}
fn add(values: &mut BTreeMap<String, f64>, key: &str, value: f64) {
    if let Some(current) = values.get_mut(key) {
        *current += value;
    } else {
        values.insert(key.into(), value);
    }
}
impl Frame {
    pub(super) fn prepare(
        project: &ProjectDocument,
        network: &Network,
        volumes: &BTreeMap<String, f64>,
        request: &SimulationRequest,
        params: &NetworkParameters,
    ) -> Result<Self, Vec<Diagnostic>> {
        let keys: Vec<_> = network
            .nodes
            .iter()
            .map(|n| qualified(n.medium, &n.id))
            .collect();
        let index: BTreeMap<_, _> = keys
            .iter()
            .enumerate()
            .map(|(i, k)| (k.as_str(), i))
            .collect();
        let lookup = |key: &str| {
            index.get(key).copied().ok_or_else(|| {
                vec![error(
                    "UnresolvedThermalNode",
                    "Physical endpoint has no prepared thermal state",
                    vec![key.into()],
                )]
            })
        };
        let edges = network
            .edges
            .iter()
            .map(|e| {
                Ok((
                    lookup(&qualified(e.medium, &e.from))?,
                    lookup(&qualified(e.medium, &e.to))?,
                ))
            })
            .collect::<Result<Vec<_>, Vec<Diagnostic>>>()?;
        let mut capacities = Vec::new();
        let mut held = Vec::new();
        let mut source_temperatures = Vec::new();
        for (n, key) in network.nodes.iter().zip(&keys) {
            let volume = volumes.get(key).ok_or_else(|| {
                vec![error(
                    "MissingThermalVolume",
                    "Prepared physical node needs an explicit or supported storage volume",
                    vec![n.id.clone()],
                )]
            })?;
            capacities.push(rho(n.medium) * volume * cp(n.medium));
            held.push(prescribed_temperature(n, request));
            source_temperatures.push(if n.medium == FlowMedium::Water {
                request.chilled_water_c
            } else {
                match n
                    .boundary_roles
                    .iter()
                    .find(|role| matches!(role.as_str(), "outdoor-air" | "return-air"))
                    .map(String::as_str)
                {
                    Some("outdoor-air") => request.outdoor_air_c,
                    _ => request.return_air_c,
                }
            });
        }
        let mut coils = Vec::new();
        for coil in project.equipment.iter().filter(|e| {
            ["water-coil", "cooling-coil", "heating-coil"].contains(&e.template.as_str())
        }) {
            let (Some(a), Some(w)) = (
                index.get(qualified(FlowMedium::Air, &coil.id).as_str()),
                index.get(qualified(FlowMedium::Water, &coil.id).as_str()),
            ) else {
                continue;
            };
            let ratio = params
                .coil_conductance_ratios
                .get(&coil.id)
                .copied()
                .unwrap_or(request.coil_conductance_ratio);
            if !ratio.is_finite() || ratio < 0. {
                return Err(vec![error(
                    "InvalidCoilConductance",
                    "Coil conductance ratios must be finite and nonnegative",
                    vec![coil.id.clone()],
                )]);
            }
            coils.push((coil.id.clone(), *a, *w, ratio));
        }
        let mut sources = Vec::new();
        for (id, watts) in &params.zone_heat_loads_w {
            sources.push((lookup(&qualified(FlowMedium::Air, id))?, *watts, None));
        }
        for (id, watts) in params.fan_sensible_heat_w.iter().flatten() {
            sources.push((
                lookup(&qualified(FlowMedium::Air, id))?,
                *watts,
                Some(id.clone()),
            ));
        }
        let count = keys.len();
        let heat_map = keys.iter().map(|key| (key.clone(), 0.)).collect();
        let rates = vec![0.; edges.len()];
        let ua = vec![0.; coils.len()];
        Ok(Self {
            keys,
            capacities,
            held,
            source_temperatures,
            edges,
            coils,
            sources,
            old: vec![0.; count],
            heat: vec![0.; count],
            rates,
            boundary: vec![0.; count],
            ua,
            loss: vec![0.; count],
            incoming: vec![0.; count],
            outgoing: vec![0.; count],
            heat_map,
        })
    }
    pub(super) fn prepare_step(
        &mut self,
        network: &Network,
        flow: &FlowSolution,
        dt: f64,
        residuals: &mut BTreeMap<String, f64>,
    ) -> f64 {
        for (rate, edge) in self.rates.iter_mut().zip(&network.edges) {
            *rate = flow.edge_flows_kg_s[&edge.id];
        }
        self.loss.fill(0.);
        self.incoming.fill(0.);
        self.outgoing.fill(0.);
        for ((a, b), rate) in self.edges.iter().zip(&self.rates) {
            let (from, to) = if *rate >= 0. { (*a, *b) } else { (*b, *a) };
            self.outgoing[from] += rate.abs();
            self.incoming[to] += rate.abs();
        }
        for (i, node) in network.nodes.iter().enumerate() {
            let q = flow
                .boundary_flows_kg_s
                .get(&self.keys[i])
                .copied()
                .unwrap_or(0.);
            self.boundary[i] = q;
            add(
                residuals,
                &self.keys[i],
                (self.incoming[i] + q - self.outgoing[i]) * dt,
            );
            if self.held[i].is_none() {
                self.loss[i] = (self.outgoing[i] * cp(node.medium)
                    + (-q).max(0.) * cp(node.medium))
                    / self.capacities[i];
            }
        }
        for (j, (id, a, w, ratio)) in self.coils.iter().enumerate() {
            self.ua[j] = ratio
                * (node_throughput(network, flow, FlowMedium::Air, id) * CP_AIR)
                    .min(node_throughput(network, flow, FlowMedium::Water, id) * CP_WATER);
            for i in [*a, *w] {
                if self.capacities[i] > 0. {
                    self.loss[i] += self.ua[j] / self.capacities[i];
                }
            }
        }
        self.loss.iter().copied().fold(0., f64::max)
    }
    pub(super) fn advance(
        &mut self,
        network: &Network,
        flow: &FlowSolution,
        seconds: f64,
        temperatures: &mut BTreeMap<String, f64>,
        ledger: Ledger<'_>,
    ) {
        for (old, key) in self.old.iter_mut().zip(&self.keys) {
            *old = temperatures[key];
        }
        self.heat.fill(0.);
        for (i, watts, fan) in &self.sources {
            if fan
                .as_ref()
                .is_some_and(|id| node_throughput(network, flow, FlowMedium::Air, id) <= 1e-9)
            {
                continue;
            }
            self.heat[*i] += watts;
            add(ledger.boundary, &self.keys[*i], watts * seconds);
        }
        for (j, (a, b)) in self.edges.iter().enumerate() {
            let m = self.rates[j];
            let (from, to) = if m >= 0. { (*a, *b) } else { (*b, *a) };
            let a = &self.keys[from];
            let b = &self.keys[to];
            let power = m.abs() * cp(network.edges[j].medium) * self.old[from];
            add(&mut ledger.transport.mass_out, a, m.abs() * seconds);
            add(&mut ledger.transport.mass_in, b, m.abs() * seconds);
            add(&mut ledger.transport.enthalpy_out, a, power * seconds);
            add(&mut ledger.transport.enthalpy_in, b, power * seconds);
            self.heat[from] -= power;
            self.heat[to] += power;
            add(ledger.advected, a, -power * seconds);
            add(ledger.advected, b, power * seconds);
        }
        for (i, node) in network.nodes.iter().enumerate() {
            let q = self.boundary[i];
            if q == 0. {
                continue;
            }
            let temperature = if q > 0. {
                self.source_temperatures[i]
            } else {
                self.old[i]
            };
            let energy = q * cp(node.medium) * temperature;
            let key = &self.keys[i];
            self.heat[i] += energy;
            add(ledger.boundary, key, energy * seconds);
            if q > 0. {
                add(
                    &mut ledger.transport.boundary_enthalpy_in,
                    key,
                    energy * seconds,
                );
                add(ledger.mass_in, key, q * seconds);
            } else {
                add(
                    &mut ledger.transport.boundary_enthalpy_out,
                    key,
                    -energy * seconds,
                );
                add(ledger.mass_out, key, -q * seconds);
            }
        }
        for (j, (_, a, w, _)) in self.coils.iter().enumerate() {
            let q = self.ua[j] * (self.old[*a] - self.old[*w]);
            self.heat[*a] -= q;
            self.heat[*w] += q;
            add(ledger.coupled, &self.keys[*a], -q * seconds);
            add(ledger.coupled, &self.keys[*w], q * seconds);
            *ledger.total_coil_heat += q * seconds;
            *ledger.step_coil_heat += q * seconds;
        }
        for (i, held) in self.held.iter().enumerate() {
            if held.is_some() {
                add(ledger.boundary, &self.keys[i], -self.heat[i] * seconds);
            }
            let value =
                held.unwrap_or_else(|| self.old[i] + self.heat[i] * seconds / self.capacities[i]);
            // The map is a reporting/control adapter; its prepared keys never change.
            if let Some(target) = temperatures.get_mut(&self.keys[i]) {
                *target = value;
            }
        }
    }
    pub(super) fn heat_for_envelope(&mut self) -> &BTreeMap<String, f64> {
        for (key, value) in self.keys.iter().zip(&self.heat) {
            if let Some(target) = self.heat_map.get_mut(key) {
                *target = *value;
            }
        }
        &self.heat_map
    }
}
