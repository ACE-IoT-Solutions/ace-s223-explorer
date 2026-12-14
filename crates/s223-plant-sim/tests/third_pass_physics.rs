//! Third-pass regressions use the shipped real controller graphs and explicit plant inputs.
use s223_plant_sim::{simulate, simulation_inputs, PhysicalFaults, SimulationRequest};
use std::collections::BTreeMap;
fn project(name: &str) -> pid_model::ProjectDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../examples/{name}.json"));
    pid_model::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}
fn request(name: &str) -> SimulationRequest {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../examples/{name}.json"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}
#[test]
fn actual_pressure_sensor_closes_the_fan_loop_and_responds_to_a_changed_setpoint() {
    let mut doc = project("sequence-fan-pressure");
    let input = request("sequence-fan-pressure-plant-request");
    let normal = simulate(&doc, input.clone()).unwrap();
    let last = normal.samples.last().unwrap();
    assert!((last.property_values["duct-static-pressure"] - 250.).abs() < 0.05);
    assert!((last.property_values["fan-speed-command"] - (0.5_f64).sqrt()).abs() < 0.001);
    assert!((last.edge_mass_flows_kg_s["c4"] - (0.5_f64).sqrt()).abs() < 0.001);
    assert!(normal
        .samples
        .iter()
        .any(|s| s.property_values["fan-speed-command"] < 0.5));
    doc.properties
        .iter_mut()
        .find(|p| p.id == "duct-static-pressure-setpoint")
        .unwrap()
        .value = Some("125".into());
    let changed = simulate(&doc, input).unwrap();
    let last = changed.samples.last().unwrap();
    assert!((last.property_values["duct-static-pressure"] - 125.).abs() < 0.05);
    assert!((last.edge_mass_flows_kg_s["c4"] - 0.5).abs() < 0.001);
    assert!(changed.combined_energy_balance_residual_j.abs() < 1e-3);
    assert!(!normal
        .diagnostics
        .iter()
        .any(|d| d.code == "UnboundValvePositionAssumption"));
}
#[test]
fn physical_commands_do_not_disappear_without_a_declared_model() {
    let doc = project("sequence-fan-pressure");
    let mut input = request("sequence-fan-pressure-plant-request");
    input
        .network
        .as_mut()
        .unwrap()
        .fan_rated_pressures_pa
        .clear();
    assert!(simulate(&doc, input)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "MissingFanPressureModel"));
    let mut enable_only = project("sequence-fan-pressure");
    enable_only.function_blocks.retain(|f| f.id == "fan-enable");
    enable_only.function_wires = Some(vec![]);
    // A Boolean enable-only circuit does not infer a differential-pressure law.
    assert!(simulate(&enable_only, request("simulation-request"))
        .unwrap_err()
        .iter()
        .any(|d| d.code == "UnsupportedPhysicalObservation"));
    enable_only
        .sensors
        .retain(|s| s.observes != "duct-static-pressure");
    let enabled = simulate(&enable_only, request("simulation-request")).unwrap();
    assert!(enabled
        .diagnostics
        .iter()
        .any(|d| d.code == "UnboundValvePositionAssumption"));
    assert!((enabled.samples.last().unwrap().edge_mass_flows_kg_s["c4"] - 1.).abs() < 1e-9);
    enable_only.function_blocks[0]
        .parameters
        .as_mut()
        .unwrap()
        .insert("k".into(), s223_model::ControlValue::Boolean(false));
    let stopped = simulate(&enable_only, request("simulation-request")).unwrap();
    assert!(stopped.samples.last().unwrap().edge_mass_flows_kg_s["c4"].abs() < 1e-9);
    let doc = project("sequence-economizer");
    let mut input = request("sequence-economizer-plant-request");
    input.network.as_mut().unwrap().mixing_damper = None;
    assert!(simulate(&doc, input)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "MissingDamperFlowModel"));
}
#[test]
fn economizer_controller_changes_conservative_outdoor_and_relief_flows() {
    let mut doc = project("sequence-economizer");
    let input = request("sequence-economizer-plant-request");
    let result = simulate(&doc, input.clone()).unwrap();
    let last = result.samples.last().unwrap();
    assert!((last.property_values["mixed-temperature"] - 13.).abs() < 0.05);
    assert!(
        (last.edge_mass_flows_kg_s["c1"] - last.edge_mass_flows_kg_s["return-relief"]).abs() < 1e-9
    );
    assert!((last.actual_damper_positions["outdoor-air-damper"] - 11. / 14.).abs() < 0.001);
    assert!(
        (last.actual_damper_positions["return-air-damper"]
            + last.actual_damper_positions["outdoor-air-damper"]
            - 1.)
            .abs()
            < 1e-9
    );
    assert!(result.combined_energy_balance_residual_j.abs() < 1e-3);
    doc.function_blocks
        .iter_mut()
        .find(|f| f.id == "negate-outdoor")
        .unwrap()
        .parameters
        .as_mut()
        .unwrap()
        .insert("k".into(), s223_model::ControlValue::Real(-0.5));
    assert!(simulate(&doc, input)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "InconsistentCompanionDamperCommand"));
}
#[test]
fn branch_and_reset_presets_settle_under_their_unchanged_real_pids() {
    for (name, preset, first, second) in [
        (
            "branched-air-water",
            "branched-air-water-plant-request",
            13.,
            14.,
        ),
        (
            "sequence-supply-reset",
            "sequence-supply-reset-plant-request",
            14.,
            14.,
        ),
    ] {
        let doc = project(name);
        let input = request(preset);
        let duration = input.duration_seconds;
        let result = simulate(&doc, input).unwrap();
        for sample in result
            .samples
            .iter()
            .filter(|s| s.time_seconds >= duration - 600.)
        {
            assert!(
                (sample.property_values["supply-temp"] - first).abs() < 0.05,
                "{name}"
            );
            assert!(
                (sample.property_values["branch-2-temp"] - second).abs() < 0.05,
                "{name}"
            );
        }
        assert!(result.combined_energy_balance_residual_j.abs() < 1e-3);
    }
}
#[test]
fn root_fault_input_keeps_command_and_actual_position_separate_and_rejects_duplicates() {
    let doc = project("apar-instrumented-ahu");
    let mut input = request("apar-instrumented-ahu-request");
    input.faults = Some(PhysicalFaults {
        stuck_valve_positions: BTreeMap::from([("valve".into(), 1.)]),
        ..Default::default()
    });
    let result = simulate(&doc, input.clone()).unwrap();
    let last = result.samples.last().unwrap();
    assert_eq!(last.actual_valve_positions["valve"], 1.);
    assert!(last.property_values["cooling-valve-command"] < 0.001);
    assert!(last.property_values["heating-valve-command"] < 0.001);
    assert!((last.supply_air_c - 13.2152774383).abs() < 0.05); // Documented mode5 detection limit, not an invented heating action.
    input.network.as_mut().unwrap().faults = Some(PhysicalFaults::default());
    assert!(simulate(&doc, input)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "DuplicateFaultConfiguration"));
}
#[test]
fn actual_flow_and_request_boundary_override_authored_operating_claims() {
    let mut doc = project("sequence-fan-pressure");
    let mut value = serde_json::to_value(&doc).unwrap();
    value["properties"].as_array_mut().unwrap().push(serde_json::json!({"id":"fan-proof","owner":"fan","name":"Authored running claim","enumerationKind":"Binary-OnOff","enumerationValue":"OnOff-On","aspects":["Aspect-OperatingStatus"]}));
    doc = serde_json::from_value(value).unwrap();
    doc.function_blocks
        .iter_mut()
        .find(|f| f.id == "fan-enable")
        .unwrap()
        .parameters
        .as_mut()
        .unwrap()
        .insert("k".into(), s223_model::ControlValue::Boolean(false));
    let result = simulate(&doc, request("sequence-fan-pressure-plant-request")).unwrap();
    for sample in &result.samples {
        assert_eq!(
            sample.typed_control_values["fan-proof"],
            s223_model::ControlValue::Boolean(false)
        );
        assert!(sample.edge_mass_flows_kg_s["c4"].abs() < 1e-9);
    }
    let mut input = request("apar-instrumented-ahu-request");
    input.occupied = Some(false);
    let result = simulate(&project("apar-instrumented-ahu"), input).unwrap();
    assert!(result
        .samples
        .iter()
        .all(|s| s.typed_control_values["occupied-proof"]
            == s223_model::ControlValue::Boolean(false)));
}
#[test]
fn capability_catalog_reports_named_unsupported_primitives_and_real_fault_targets() {
    let unavailable = simulation_inputs(&project("chilled-water-plant")).unwrap();
    assert!(!unavailable.supported);
    assert!(unavailable
        .diagnostics
        .iter()
        .any(|d| d.code == "UnsupportedPhysicalEquipment" && d.message.contains("chiller")));
    let supported = simulation_inputs(&project("apar-instrumented-ahu")).unwrap();
    assert!(supported.supported);
    assert!(supported
        .faults
        .iter()
        .any(|f| f.id == "valve" && f.field == "stuckValvePositions"));
    assert!(supported
        .faults
        .iter()
        .any(|f| f.id == "mixed-temperature" && f.field == "temperatureSensorBiasC"));
}
#[test]
fn retained_physical_example_exports_standard_pid_and_si_interfaces() {
    let doc = project("physical-air-handler-legacy");
    let graph = pid_model::compile(&doc).unwrap();
    let result = s223_cdl::generate(&graph, &doc).unwrap();
    assert!(!result
        .cxf_json
        .contains("urn:ace:s223-cdl:SupplyAirTemperatureControl"));
    assert!(result
        .cxf_json
        .contains("Buildings.Controls.OBC.CDL.Reals.PID"));
    assert!(!result.modelica.contains("unit=\"degC\""));
}

#[test]
fn logical_collection_does_not_add_internal_supply_drivers_to_a_physical_ahu() {
    let doc = project("branched-air-water");
    let input = request("branched-air-water-plant-request");
    let direct = simulate(&doc, input.clone()).unwrap();
    let graph = pid_model::compile(&doc).unwrap();
    let projection = pid_model::project_graph(&graph, None).unwrap();
    let mut direct = direct;
    direct.restore_source_ids(&projection);
    let projected = s223_plant_sim::simulate_graph(&graph, input).unwrap();
    assert!(
        (direct.samples.last().unwrap().supply_air_c
            - projected.samples.last().unwrap().supply_air_c)
            .abs()
            < 1e-9
    );
    assert_eq!(
        direct.samples.last().unwrap().edge_mass_flows_kg_s,
        projected.samples.last().unwrap().edge_mass_flows_kg_s
    );
}
