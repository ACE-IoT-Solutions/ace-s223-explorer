use crate::{simulate, MixingDamperModel, PhysicalFaults, SimulationRequest};
use std::collections::BTreeMap;
#[test]
fn commanded_and_stuck_damper_positions_change_actual_conservative_air_mixing() {
    let mut project = pid_model::parse(include_str!(
        "../../../../../examples/apar-instrumented-ahu.json"
    ))
    .unwrap();
    // Isolate the physical damper adapter with an explicit zero command source;
    // closed-loop APAR acceptance uses the unchanged showcase controllers.
    let driver = project
        .function_blocks
        .iter_mut()
        .find(|f| f.id == "outdoor-select")
        .unwrap();
    driver.class_iri =
        "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.Sources.Constant".into();
    driver.parameters = Some(BTreeMap::from([(
        "k".into(),
        s223_model::ControlValue::Real(0.),
    )]));
    project
        .function_wires
        .as_mut()
        .unwrap()
        .retain(|w| w.to.function_id != "outdoor-select");
    let mut request: SimulationRequest = serde_json::from_str(include_str!(
        "../../../../../examples/apar-instrumented-ahu-request.json"
    ))
    .unwrap();
    request.duration_seconds = 7200.;
    request.coil_conductance_ratio = 0.;
    request.network.as_mut().unwrap().mixing_damper = Some(MixingDamperModel {
        damper_id: "outdoor-air-damper".into(),
        command_property: "outdoor-damper-command".into(),
        minimum_outdoor_fraction: 0.2,
    });
    let normal = simulate(&project, request.clone()).unwrap();
    request.network.as_mut().unwrap().faults = Some(PhysicalFaults {
        stuck_damper_positions: BTreeMap::from([("outdoor-air-damper".into(), 1.)]),
        ..Default::default()
    });
    let stuck = simulate(&project, request.clone()).unwrap();
    for (result, position, expected) in [(&normal, 0., 25.2), (&stuck, 1., 30.)] {
        let sample = result.samples.last().unwrap();
        assert_eq!(sample.property_values["outdoor-damper-command"], 0.);
        assert_eq!(
            sample.actual_damper_positions["outdoor-air-damper"],
            position
        );
        assert!((sample.property_values["mixed-temperature"] - expected).abs() < 1e-5);
        assert!(result.combined_energy_balance_residual_j.abs() < 1e-3);
        assert!(result.boundary_flows.mixer_mass_residual_kg.abs() < 1e-6);
    }
    request
        .network
        .as_mut()
        .unwrap()
        .boundary_flows_kg_s
        .insert("outdoor-air-damper".into(), 0.2);
    assert!(simulate(&project, request.clone())
        .unwrap_err()
        .iter()
        .any(|d| d.code == "InvalidMixingDamperModel"));
    request
        .network
        .as_mut()
        .unwrap()
        .boundary_flows_kg_s
        .clear();
    request.network.as_mut().unwrap().mixing_damper = None;
    assert!(simulate(&project, request)
        .unwrap_err()
        .iter()
        .any(|d| d.code == "MissingDamperFlowModel"));
}
