//! Execute the actual imported G36 terminal/AHU source against the conservative two-room plant.
use s223_plant_sim::{simulate, PhysicalFaults, SimulationRequest, SimulationResult};
use std::{collections::BTreeMap, sync::OnceLock};
fn project() -> &'static pid_model::ProjectDocument {
    static MODEL: OnceLock<pid_model::ProjectDocument> = OnceLock::new();
    MODEL.get_or_init(|| {
        pid_model::parse(include_str!("../../../examples/guideline36-two-zone.json")).unwrap()
    })
}
fn request() -> SimulationRequest {
    serde_json::from_str(include_str!(
        "../../../examples/guideline36-two-zone-plant-request.json"
    ))
    .unwrap()
}
fn ledger(run: &SimulationResult) {
    assert_eq!(run.samples.len(), 961);
    assert!(run.combined_energy_balance_residual_j.abs() < 1e-3);
    assert!(run
        .node_balances
        .iter()
        .all(|n| n.mass_residual_kg.abs() < 1e-8 && n.energy_residual_j.abs() < 1e-3));
    assert!(
        (run.samples.iter().map(|s| s.cooling_energy_j).sum::<f64>() - run.total_cooling_energy_j)
            .abs()
            < 1e-5
    );
    for (i, s) in run.samples.iter().enumerate() {
        assert_eq!(s.time_seconds, 15. * i as f64);
    }
}
fn tail_span(run: &SimulationResult, id: &str) -> f64 {
    let values = run
        .samples
        .iter()
        .rev()
        .take(80)
        .map(|s| s.property_values[id]);
    values.clone().fold(f64::NEG_INFINITY, f64::max) - values.fold(f64::INFINITY, f64::min)
}
fn capture(name: &str, run: &SimulationResult) {
    let directory =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/source-multizone");
    std::fs::create_dir_all(&directory).unwrap();
    let tail = run.samples.iter().rev().take(80);
    let spans = [
        "zone-1-temperature",
        "zone-2-temperature",
        "supply-temp",
        "duct-static-pressure",
    ]
    .into_iter()
    .map(|id| {
        let max = tail
            .clone()
            .map(|s| s.property_values[id])
            .fold(f64::NEG_INFINITY, f64::max);
        let min = tail
            .clone()
            .map(|s| s.property_values[id])
            .fold(f64::INFINITY, f64::min);
        (id, max - min)
    })
    .collect::<BTreeMap<_, _>>();
    let pressure_peak = run
        .samples
        .iter()
        .map(|s| s.property_values["g36.ahu.ahu-controller.ductStaticPressureSetpoint"])
        .fold(f64::NEG_INFINITY, f64::max);
    let request_peak = run
        .samples
        .iter()
        .filter_map(|s| {
            match s
                .typed_control_values
                .get("g36.vav-1.vav-reheat.output.yZonPreResReq")
            {
                Some(s223_model::ControlValue::Integer(v)) => Some(*v),
                _ => None,
            }
        })
        .max();
    let output = serde_json::json!({"pressureSetpointPeakPa":pressure_peak,"zone1PressureRequestPeak":request_peak,"case":name,"functionCount":project().function_blocks.len(),"sampleCount":run.samples.len(),"last":run.samples.last().unwrap(),"tail20MinuteSpans":spans,"combinedEnergyBalanceResidualJ":run.combined_energy_balance_residual_j,"nodeBalances":run.node_balances});
    std::fs::write(
        directory.join(format!("{name}.json")),
        serde_json::to_vec_pretty(&output).unwrap(),
    )
    .unwrap();
}
fn healthy() -> &'static SimulationResult {
    static RUN: OnceLock<SimulationResult> = OnceLock::new();
    RUN.get_or_init(|| {
        let run = simulate(project(), request()).unwrap();
        capture("healthy", &run);
        run
    })
}
#[test]
fn actual_source_two_room_cascade_settles_with_distinct_measured_airflows() {
    let model = project();
    assert!(
        model
            .function_blocks
            .iter()
            .filter(|f| f.id.starts_with("g36."))
            .count()
            > 700
    );
    let run = healthy();
    ledger(run);
    let end = run.samples.last().unwrap();
    for i in [1, 2] {
        let zone = format!("zone-{i}-temperature");
        if i == 1 {
            assert!((end.property_values[&zone] - 24.).abs() < 0.02);
        } else {
            // At lower load the required minimum ventilation can cool below the
            // cooling target while staying within the actual heating/cooling band.
            assert!((20.0..=24.02).contains(&end.property_values[&zone]));
        }
        assert!(tail_span(run, &zone) < 0.02);
        let flow = end.property_values[&format!("vav-{i}-discharge-airflow")];
        let actual = end.edge_mass_flows_kg_s[&format!("vav-{i}-zone")] / 1.2 * 1000.;
        assert!(
            (flow - actual).abs() < 1e-9,
            "Flow sensor must measure actual branch throughput in L/s"
        );
    }
    assert!(
        end.property_values["vav-1-discharge-airflow"]
            > end.property_values["vav-2-discharge-airflow"] + 40.
    );
    assert!(
        (end.property_values["supply-temp"] - end.property_values["supply-temp-setpoint"]).abs()
            < 0.05
    );
    assert!(
        (end.property_values["duct-static-pressure"]
            - end.property_values["g36.ahu.ahu-controller.ductStaticPressureSetpoint"])
            .abs()
            < 0.05
    );
    assert!(tail_span(run, "duct-static-pressure") < 0.05);
}
#[test]
fn actual_source_reheat_uses_model_hot_water_and_regulates_the_heating_zone() {
    let mut r = request();
    r.network
        .as_mut()
        .unwrap()
        .zone_heat_loads_w
        .insert("zone-2".into(), -300.);
    for i in [1, 2] {
        assert!(!r
            .network
            .as_ref()
            .unwrap()
            .boundary_temperatures_c
            .contains_key(&format!("vav-{i}-pump")));
    }
    let run = simulate(project(), r).unwrap();
    capture("heating", &run);
    ledger(&run);
    let end = run.samples.last().unwrap();
    assert!((end.property_values["zone-1-temperature"] - 24.).abs() < 0.02);
    assert!((end.property_values["zone-2-temperature"] - 20.).abs() < 0.02);
    assert!(tail_span(&run, "zone-2-temperature") < 0.02);
    assert!(end.property_values["vav-2-valve-command"] > 0.1);
    assert!(
        end.property_values["vav-2-discharge-temperature"]
            > end.property_values["zone-2-temperature"] + 1.
    );
    assert_eq!(end.node_temperatures_c["water:vav-2-pump"], 45.);
    let reheat = run
        .node_balances
        .iter()
        .find(|n| n.node_id == "vav-2-reheat" && n.medium == "air")
        .unwrap();
    assert!(
        reheat.coupling_heat_j > 1e6,
        "Actual hot-water coil must transfer heat into air"
    );
}
#[test]
fn closing_actual_terminal_reduces_its_flow_and_raises_source_pressure_request() {
    let mut r = request();
    r.faults = Some(PhysicalFaults {
        stuck_damper_positions: BTreeMap::from([("vav-1-damper".into(), 0.05)]),
        ..Default::default()
    });
    let run = simulate(project(), r).unwrap();
    capture("closing", &run);
    ledger(&run);
    let end = run.samples.last().unwrap();
    let normal = healthy().samples.last().unwrap();
    assert_eq!(end.actual_damper_positions["vav-1-damper"], 0.05);
    assert!(end.property_values["vav-1-damper-command"] > 0.99);
    assert!(
        end.property_values["vav-1-discharge-airflow"]
            < normal.property_values["vav-1-discharge-airflow"] * 0.5
    );
    assert!(
        end.property_values["duct-static-pressure"]
            > normal.property_values["duct-static-pressure"] + 400.
    );
    assert!(end.property_values["g36.ahu.ahu-controller.ductStaticPressureSetpoint"] > 400.);
    assert!(
        (end.property_values["duct-static-pressure"]
            - end.property_values["g36.ahu.ahu-controller.ductStaticPressureSetpoint"])
            .abs()
            < 0.1
    );
    assert!(end.property_values["zone-1-temperature"] > 30.);
    assert!((end.property_values["zone-2-temperature"] - 24.).abs() < 0.02);
    let q = end.property_values["vav-1-discharge-airflow"] / 1000. * 1.2;
    assert!(
        (q.powi(2) * 400. / 0.05_f64.powi(2) - end.property_values["duct-static-pressure"]).abs()
            < 1e-8
    );
}

#[test]
fn higher_zone_load_generates_pressure_requests_and_resets_duct_pressure() {
    let mut request = request();
    request
        .network
        .as_mut()
        .unwrap()
        .zone_heat_loads_w
        .insert("zone-1".into(), 6000.);
    let run = simulate(project(), request).unwrap();
    capture("high-load", &run);
    ledger(&run);
    let end = run.samples.last().unwrap();
    let pressure_peak = |run: &SimulationResult| {
        run.samples
            .iter()
            .map(|s| s.property_values["g36.ahu.ahu-controller.ductStaticPressureSetpoint"])
            .fold(f64::NEG_INFINITY, f64::max)
    };
    assert!(pressure_peak(&run) > pressure_peak(healthy()) + 15.);
    assert!(run.samples.iter().any(|s|matches!(s.typed_control_values.get("g36.vav-1.vav-reheat.output.yZonPreResReq"),Some(s223_model::ControlValue::Integer(value)) if *value>=2)));
    assert!(
        end.property_values["g36.ahu.ahu-controller.ductStaticPressureSetpoint"]
            > healthy().samples.last().unwrap().property_values
                ["g36.ahu.ahu-controller.ductStaticPressureSetpoint"]
                * 2.
    );
    assert!(end.property_values["zone-1-temperature"] < 25.);
    assert!(
        end.property_values["vav-1-discharge-airflow"]
            > healthy().samples.last().unwrap().property_values["vav-1-discharge-airflow"] * 2.
    );
}
