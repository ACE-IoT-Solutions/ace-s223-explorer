//! Conservative, topology-bounded mass and energy simulation for supported air loops.
#![deny(missing_docs)]

use pid_model::{Diagnostic, ProjectDocument};
use s223_rdf::Graph;
mod diagnostic;
mod topology;
use diagnostic::error;
use topology::derive_topology;

mod types;
pub use types::{AirBoundaryFlows, Sample, SimulationRequest, SimulationResult};

const AIR_CP_J_KG_K: f64 = 1006.0;
const AIR_DENSITY_KG_M3: f64 = 1.2;
const WATER_CP_J_KG_K: f64 = 4182.0;
const WATER_DENSITY_KG_M3: f64 = 998.0;

/// Run the supported two-stream AHU loop with the generated CDL controller.
///
/// Outdoor and prescribed return air mix adiabatically at the compiled S223 Junction using
/// mass-weighted enthalpy; the explicit DomainSpace return boundary is not a dynamic zone state.
pub fn simulate(
    project: &ProjectDocument,
    request: SimulationRequest,
) -> Result<SimulationResult, Vec<Diagnostic>> {
    let graph = pid_model::compile(project).map_err(|mut d| {
        d.push(error("ProjectCompile", "Project failed validation", vec![]));
        d
    })?;
    simulate_validated(project, &graph, request)
}

/// Run the supported plant from a graph already validated and inferred by the official engine.
/// The caller owns the semantic policy decision; this function uses the supplied closure for all
/// topology and control graph queries instead of recompiling asserted-only RDF.
pub fn simulate_validated(
    project: &ProjectDocument,
    graph: &Graph,
    request: SimulationRequest,
) -> Result<SimulationResult, Vec<Diagnostic>> {
    if project.function_blocks.len() != 1 {
        return Err(vec![error(
            "UnsupportedControllerTopology",
            "This plant scope requires exactly one bound supply-air controller",
            project
                .function_blocks
                .iter()
                .map(|f| f.id.clone())
                .collect(),
        )]);
    }
    let topology = derive_topology(project, graph)?;
    let air_path = topology.air_path.clone();
    let water_path = topology.water_path.clone();
    let numbers = [
        request.duration_seconds,
        request.timestep_seconds,
        request.outdoor_air_c,
        request.return_air_c,
        request.outdoor_air_fraction,
        request.initial_supply_air_c,
        request.chilled_water_c,
        request.initial_water_c,
        request.air_mass_flow_kg_s,
        request.air_volume_m3,
        request.water_volume_m3,
        request.water_mass_flow_kg_s,
        request.coil_conductance_ratio,
    ];
    if numbers.iter().any(|x| !x.is_finite())
        || request.duration_seconds <= 0.0
        || request.timestep_seconds < 15.0
        || request.timestep_seconds > 300.0
        || request.duration_seconds / request.timestep_seconds > 20_000.0
        || request.air_mass_flow_kg_s <= 0.0
        || request.air_volume_m3 <= 0.0
        || request.water_volume_m3 <= 0.0
        || request.water_mass_flow_kg_s <= 0.0
        || !(0.0..=1.0).contains(&request.outdoor_air_fraction)
        || request.coil_conductance_ratio < 0.0
        || (request.duration_seconds / request.timestep_seconds
            - (request.duration_seconds / request.timestep_seconds).round())
        .abs()
            > 1e-9
        || request.timestep_seconds.fract().abs() > 1e-9
    {
        return Err(vec![error("InvalidSimulationParameters", "Use finite values, 15–300 second steps, positive duration/flows/volume, outdoor fraction and coil nonnegative UA/Cmin conductance ratio", vec![])]);
    }
    let artifacts = s223_cdl::generate(graph, project)?;
    let registry = cdl_blocks::Registry::new(artifacts.document.library.clone());
    let program = cdl_exec::Program::compile(&artifacts.document, &registry)
        .map_err(|e| vec![error("CdlCompile", e.to_string(), vec![])])?;
    let aligned_step = program
        .aligned_step(request.timestep_seconds as u64)
        .map_err(|e| vec![error("UnalignedTimestep", e.to_string(), vec![])])?;
    if (request.duration_seconds / aligned_step as f64
        - (request.duration_seconds / aligned_step as f64).round())
    .abs()
        > 1e-9
    {
        return Err(vec![error(
            "UnalignedDuration",
            "Duration must be a multiple of the CDL-aligned control timestep",
            vec![],
        )]);
    }
    let function = project
        .function_blocks
        .iter()
        .find(|f| f.class_iri == s223_model::SUPPLY_AIR_CONTROL)
        .ok_or_else(|| {
            vec![error(
                "MissingController",
                "Supported supply-air controller is required",
                vec![],
            )]
        })?;
    let actuated_valve_id =
        topology::resolve_actuated_valve(project, graph, &water_path, function)?;
    let port_name = |port: &str| {
        format!(
            "{}_{}",
            s223_model::control_instance_name(&function.id),
            port
        )
    };
    let mut state = program.instantiate();
    let setpoint = function
        .bindings
        .iter()
        .find(|b| b.port == "u_s")
        .and_then(|b| project.properties.iter().find(|p| p.id == b.property))
        .and_then(|p| p.value.as_deref())
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .ok_or_else(|| {
            vec![error(
                "MissingSetpointValue",
                "Setpoint property needs a finite numeric value in degrees Celsius",
                vec![function.id.clone()],
            )]
        })?;
    let steps = (request.duration_seconds / aligned_step as f64).round() as usize;
    if steps == 0 {
        return Err(vec![error(
            "InvalidSimulationDuration",
            "Duration must cover at least one aligned control step",
            vec![],
        )]);
    }
    let dt = aligned_step as f64;
    let outdoor_fraction = request.outdoor_air_fraction;
    let return_fraction = 1.0 - outdoor_fraction;
    let mixed_air_c =
        outdoor_fraction * request.outdoor_air_c + return_fraction * request.return_air_c;
    let mut segment_temps = vec![request.initial_supply_air_c; air_path.len()];
    let water_node_indices = water_path
        .iter()
        .take(water_path.len() - 1)
        .filter(|id| {
            project
                .equipment
                .iter()
                .any(|e| e.id == ***id && e.template != "pump")
        })
        .map(|id| id.clone())
        .collect::<Vec<_>>();
    let coil_water_index = water_node_indices
        .iter()
        .position(|id| {
            project
                .equipment
                .iter()
                .any(|e| e.id == *id && e.template == "water-coil")
        })
        .ok_or_else(|| {
            vec![error(
                "UnsupportedWaterTopology",
                "Water coil is not a circulating finite-volume node",
                water_path.clone(),
            )]
        })?;
    let mut water_temps = vec![request.initial_water_c; water_node_indices.len()];
    let water_node_mass = WATER_DENSITY_KG_M3 * request.water_volume_m3 / water_temps.len() as f64;
    let initial_water_storage_j =
        water_node_mass * WATER_CP_J_KG_K * water_temps.iter().sum::<f64>();
    let mut total_reservoir_energy = 0.0;
    let mut total_water_mass_circulated_kg = 0.0;
    let mut samples = vec![Sample {
        time_seconds: 0.0,
        supply_air_c: *segment_temps.last().unwrap(),
        cooling_command: 0.0,
        cooling_energy_j: 0.0,
        water_supply_c: request.chilled_water_c,
        water_coil_c: water_temps[coil_water_index],
        water_return_c: *water_temps.last().unwrap(),
    }];
    let mut total_energy = 0.0;
    let mut total_supply_enthalpy_j = 0.0;
    let mut boundary_energy_j = 0.0;
    let segment_mass = AIR_DENSITY_KG_M3 * request.air_volume_m3 / air_path.len() as f64;
    let initial_storage_energy_j = segment_storage_energy(
        request.air_volume_m3,
        air_path.len(),
        request.initial_supply_air_c,
    );
    let coil_index = air_path
        .iter()
        .position(|id| {
            project
                .equipment
                .iter()
                .any(|e| e.id == *id && e.template == "water-coil")
        })
        .unwrap();
    let air_capacity_rate = request.air_mass_flow_kg_s * AIR_CP_J_KG_K;
    let water_capacity_rate = request.water_mass_flow_kg_s * WATER_CP_J_KG_K;
    let capacity_rate = air_capacity_rate.min(water_capacity_rate);
    let stable_dt = (0.8 * segment_mass * AIR_CP_J_KG_K
        / (air_capacity_rate + capacity_rate * request.coil_conductance_ratio))
        .min(
            0.8 * water_node_mass * WATER_CP_J_KG_K
                / (water_capacity_rate + capacity_rate * request.coil_conductance_ratio),
        );
    if [
        segment_mass,
        water_node_mass,
        air_capacity_rate,
        water_capacity_rate,
        stable_dt,
    ]
    .iter()
    .any(|v| !v.is_finite() || *v <= 0.0)
        || !initial_storage_energy_j.is_finite()
        || !initial_water_storage_j.is_finite()
    {
        return Err(vec![error("SimulationNumericRange", "Physical inputs overflowed or underflowed the supported finite-volume integration range", vec![])]);
    }
    for step in 0..steps {
        state
            .set_input(&port_name("u_s"), cdl_exec::Scalar::Real(setpoint))
            .map_err(|e| vec![error("CdlInput", e.to_string(), vec![function.id.clone()])])?;
        state
            .set_input(
                &port_name("u_m"),
                cdl_exec::Scalar::Real(*segment_temps.last().unwrap()),
            )
            .map_err(|e| vec![error("CdlInput", e.to_string(), vec![function.id.clone()])])?;
        state
            .step(dt)
            .map_err(|e| vec![error("CdlStep", e.to_string(), vec![function.id.clone()])])?;
        let output = state
            .output(&port_name("y"))
            .map_err(|e| vec![error("CdlOutput", e.to_string(), vec![function.id.clone()])])?;
        let command = match output {
            cdl_exec::Scalar::Real(v) => v.clamp(0.0, 1.0),
            _ => 0.0,
        };
        let substeps = (dt / stable_dt).ceil().max(1.0) as usize;
        if substeps > 10_000 {
            return Err(vec![error(
                "UnstableAirVolume",
                "Declared air volume and mass flow require too many stable integration substeps",
                vec![],
            )]);
        }
        let sub_dt = dt / substeps as f64;
        let water_mass_flow = request.water_mass_flow_kg_s * command;
        let actual_water_capacity_rate = water_mass_flow * WATER_CP_J_KG_K;
        let actual_capacity_rate = air_capacity_rate.min(actual_water_capacity_rate);
        let mut cooling_energy = 0.0;
        let mut reservoir_energy = 0.0;
        for _ in 0..substeps {
            let old = segment_temps.clone();
            let mut next = old.clone();
            let old_water = water_temps.clone();
            let mut next_water = old_water.clone();
            let coil_water_c = old_water[coil_water_index];
            let coil_heat = request.coil_conductance_ratio
                * actual_capacity_rate
                * (old[coil_index] - coil_water_c);
            for i in 0..old.len() {
                let inlet = if i == 0 { mixed_air_c } else { old[i - 1] };
                let advective_power = air_capacity_rate * (inlet - old[i]);
                let cooling_power = if i == coil_index { coil_heat } else { 0.0 };
                let cooling = cooling_power * sub_dt;
                cooling_energy += cooling;
                next[i] += (advective_power * sub_dt - cooling) / (segment_mass * AIR_CP_J_KG_K);
            }
            for i in 0..old_water.len() {
                let inlet = if i == 0 {
                    request.chilled_water_c
                } else {
                    old_water[i - 1]
                };
                let advective_power = actual_water_capacity_rate * (inlet - old_water[i]);
                let node_heat = if i == coil_water_index {
                    coil_heat
                } else {
                    0.0
                };
                next_water[i] +=
                    (advective_power + node_heat) * sub_dt / (water_node_mass * WATER_CP_J_KG_K);
            }
            reservoir_energy += actual_water_capacity_rate
                * (*old_water.last().unwrap() - request.chilled_water_c)
                * sub_dt;
            boundary_energy_j += air_capacity_rate * (mixed_air_c - old[old.len() - 1]) * sub_dt;
            segment_temps = next;
            water_temps = next_water;
        }
        let supply = *segment_temps.last().unwrap();
        if segment_temps
            .iter()
            .chain(water_temps.iter())
            .any(|v| !v.is_finite())
            || [
                cooling_energy,
                reservoir_energy,
                total_energy + cooling_energy,
                total_reservoir_energy + reservoir_energy,
            ]
            .iter()
            .any(|v| !v.is_finite())
        {
            return Err(vec![error(
                "SimulationNumericRange",
                "Integrated temperatures or energy exceeded the finite result range",
                vec![],
            )]);
        }
        total_energy += cooling_energy;
        total_reservoir_energy += reservoir_energy;
        total_water_mass_circulated_kg += water_mass_flow * dt;
        total_supply_enthalpy_j += air_capacity_rate * supply * dt;
        samples.push(Sample {
            time_seconds: (step + 1) as f64 * dt,
            supply_air_c: supply,
            cooling_command: command,
            cooling_energy_j: cooling_energy,
            water_supply_c: request.chilled_water_c,
            water_coil_c: water_temps[coil_water_index],
            water_return_c: *water_temps.last().unwrap(),
        });
    }
    let total_air_mass_kg = request.air_mass_flow_kg_s * request.duration_seconds;
    let outdoor_mass = total_air_mass_kg * outdoor_fraction;
    let return_mass = total_air_mass_kg * return_fraction;
    let exhaust_mass = outdoor_mass;
    let outdoor_h = outdoor_mass * AIR_CP_J_KG_K * request.outdoor_air_c;
    let return_h = return_mass * AIR_CP_J_KG_K * request.return_air_c;
    let mixed_h = total_air_mass_kg * AIR_CP_J_KG_K * mixed_air_c;
    let exhaust_h = exhaust_mass * AIR_CP_J_KG_K * request.return_air_c;
    let boundary_flows = AirBoundaryFlows {
        outdoor_in_mass_kg: outdoor_mass,
        return_in_mass_kg: return_mass,
        supply_to_zone_mass_kg: total_air_mass_kg,
        exhaust_out_mass_kg: exhaust_mass,
        outdoor_in_enthalpy_j: outdoor_h,
        return_in_enthalpy_j: return_h,
        mixed_in_enthalpy_j: mixed_h,
        supply_to_zone_enthalpy_j: total_supply_enthalpy_j,
        return_from_zone_enthalpy_j: return_h,
        exhaust_out_enthalpy_j: exhaust_h,
        mixer_mass_residual_kg: outdoor_mass + return_mass - total_air_mass_kg,
        zone_mass_residual_kg: total_air_mass_kg - return_mass - exhaust_mass,
        mixer_enthalpy_residual_j: mixed_h - outdoor_h - return_h,
        zone_net_enthalpy_j: total_supply_enthalpy_j - return_h - exhaust_h,
    };
    let result = SimulationResult {
        samples,
        total_cooling_energy_j: total_energy,
        total_air_mass_kg,
        total_water_mass_circulated_kg,
        reservoir_energy_removed_j: total_reservoir_energy,
        water_energy_balance_residual_j: water_node_mass
            * WATER_CP_J_KG_K
            * water_temps.iter().sum::<f64>()
            - initial_water_storage_j
            - total_energy
            + total_reservoir_energy,
        combined_energy_balance_residual_j: segment_mass
            * AIR_CP_J_KG_K
            * segment_temps.iter().sum::<f64>()
            - initial_storage_energy_j
            + water_node_mass * WATER_CP_J_KG_K * water_temps.iter().sum::<f64>()
            - initial_water_storage_j
            - boundary_energy_j
            + total_reservoir_energy,
        mixed_air_c,
        boundary_flows,
        air_path,
        water_path,
        mixer_id: topology.mixer_id,
        zone_space_id: topology.zone_space_id,
        exhaust_boundary_id: topology.exhaust_boundary,
        outdoor_damper_id: topology.outdoor_damper_id,
        return_damper_id: topology.return_damper_id,
        supply_fan_id: topology.supply_fan_id,
        actuated_valve_id,
        energy_balance_residual_j: segment_mass * AIR_CP_J_KG_K * segment_temps.iter().sum::<f64>()
            - initial_storage_energy_j
            - boundary_energy_j
            + total_energy,
    };
    if !result_is_finite(&result) {
        return Err(vec![error(
            "SimulationNumericRange",
            "Simulation summary exceeded the finite result range",
            vec![],
        )]);
    }
    Ok(result)
}

fn result_is_finite(result: &SimulationResult) -> bool {
    let boundary = &result.boundary_flows;
    let summary = [
        result.total_cooling_energy_j,
        result.total_air_mass_kg,
        result.total_water_mass_circulated_kg,
        result.reservoir_energy_removed_j,
        result.water_energy_balance_residual_j,
        result.combined_energy_balance_residual_j,
        result.mixed_air_c,
        result.energy_balance_residual_j,
        boundary.outdoor_in_mass_kg,
        boundary.return_in_mass_kg,
        boundary.supply_to_zone_mass_kg,
        boundary.exhaust_out_mass_kg,
        boundary.outdoor_in_enthalpy_j,
        boundary.return_in_enthalpy_j,
        boundary.mixed_in_enthalpy_j,
        boundary.supply_to_zone_enthalpy_j,
        boundary.return_from_zone_enthalpy_j,
        boundary.exhaust_out_enthalpy_j,
        boundary.mixer_mass_residual_kg,
        boundary.zone_mass_residual_kg,
        boundary.mixer_enthalpy_residual_j,
        boundary.zone_net_enthalpy_j,
    ];
    summary.iter().all(|v| v.is_finite())
        && result.samples.iter().all(|sample| {
            [
                sample.time_seconds,
                sample.supply_air_c,
                sample.cooling_command,
                sample.cooling_energy_j,
                sample.water_supply_c,
                sample.water_coil_c,
                sample.water_return_c,
            ]
            .iter()
            .all(|v| v.is_finite())
        })
}

fn segment_storage_energy(volume_m3: f64, segments: usize, temperature_c: f64) -> f64 {
    AIR_DENSITY_KG_M3 * volume_m3 / segments as f64
        * AIR_CP_J_KG_K
        * temperature_c
        * segments as f64
}
