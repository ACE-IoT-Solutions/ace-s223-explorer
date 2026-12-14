//! Fast control execution and independent requested telemetry cadence preserve conservation.
use s223_plant_sim::{simulate, SimulationRequest};
fn fixture() -> (pid_model::ProjectDocument, SimulationRequest) {
    let p = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let mut r: SimulationRequest =
        serde_json::from_str(include_str!("../../../examples/simulation-request.json")).unwrap();
    r.duration_seconds = 900.;
    r.network
        .get_or_insert_with(Default::default)
        .control_timestep_seconds = Some(1.);
    (p, r)
}
#[test]
fn fast_control_keeps_requested_output_times_and_all_interval_energy() {
    let (p, r) = fixture();
    let run = simulate(&p, r).unwrap();
    assert_eq!(run.samples.len(), 61);
    for (i, sample) in run.samples.iter().enumerate() {
        assert_eq!(sample.time_seconds, i as f64 * 15.);
    }
    let sampled = run.samples.iter().map(|s| s.cooling_energy_j).sum::<f64>();
    assert!((sampled - run.total_cooling_energy_j).abs() < 1e-6);
    assert!((run.total_air_mass_kg - 900.).abs() < 1e-8);
    assert!(run.combined_energy_balance_residual_j.abs() < 1e-4);
    assert!(run
        .node_balances
        .iter()
        .all(|b| b.mass_residual_kg.abs() < 1e-8 && b.energy_residual_j.abs() < 1e-4));
}
#[test]
fn unavailable_or_unaligned_fast_execution_is_diagnosed() {
    let (mut p, mut r) = fixture();
    r.duration_seconds = 901.;
    assert!(simulate(&p, r.clone())
        .unwrap_err()
        .iter()
        .any(|d| d.code == "UnalignedOutputInterval"));
    r.duration_seconds = 900.;
    r.network.as_mut().unwrap().control_timestep_seconds = Some(0.);
    assert!(simulate(&p, r.clone())
        .unwrap_err()
        .iter()
        .any(|d| d.code == "InvalidControlSubstep"));
    r.network.as_mut().unwrap().control_timestep_seconds = Some(1.);
    p.function_blocks.clear();
    p.function_wires = None;
    assert!(simulate(&p, r)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "InvalidControlSubstep"));
}
