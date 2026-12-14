use s223_fdd::{AparParameters, PointSeries, Sample, Signal, State};
use std::collections::BTreeMap;
#[test]
fn a_warm_water_boundary_reaches_persistent_apar25_from_the_reference_plant() {
    let project = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let graph = pid_model::compile(&project).unwrap();
    let mut instance = s223_fdd::generate_graph(&graph)
        .unwrap()
        .apar_instances
        .remove(0);
    assert_eq!(
        instance.location_id,
        "urn:pid:reference-vav:port:ahu:supply-air-out"
    );
    // These four operating proofs are declared test inputs, not graph-inferred data.
    // No missing physical command is silently assumed by production generation.
    let proofs = BTreeMap::from([
        (Signal::Heating, 0.),
        (Signal::Damper, 0.),
        (Signal::Occupied, 1.),
        (Signal::Fan, 1.),
    ]);
    for signal in proofs.keys() {
        instance
            .bindings
            .insert(*signal, format!("scenario:{signal:?}"));
    }
    let mut request: s223_plant_sim::SimulationRequest =
        serde_json::from_str(include_str!("../../../examples/simulation-request.json")).unwrap();
    request.duration_seconds = 18000.;
    for (water, expected) in [(6., State::Healthy), (24., State::Fault)] {
        request.chilled_water_c = water;
        request.initial_water_c = water;
        let result = s223_plant_sim::simulate(&project, request.clone()).unwrap();
        assert!(result.combined_energy_balance_residual_j.abs() < 1e-3);
        let selected = result
            .samples
            .iter()
            .filter(|sample| (sample.time_seconds as i64) % 60 == 0)
            .collect::<Vec<_>>();
        let mut series = Vec::new();
        for (signal, local) in [
            (Signal::Supply, "supply-temp"),
            (Signal::Setpoint, "supply-temp-setpoint"),
            (Signal::Cooling, "cooling-valve-command"),
        ] {
            series.push(PointSeries {
                property_id: instance.bindings[&signal].clone(),
                unit_iri: format!(
                    "http://qudt.org/vocab/unit/{}",
                    if signal == Signal::Cooling {
                        "UNITLESS"
                    } else {
                        "DEG_C"
                    }
                ),
                samples: selected
                    .iter()
                    .map(|sample| Sample {
                        timestamp: sample.time_seconds as i64,
                        value: sample.property_values[local],
                    })
                    .collect(),
            });
        }
        for (signal, value) in &proofs {
            series.push(PointSeries {
                property_id: instance.bindings[signal].clone(),
                unit_iri: "http://qudt.org/vocab/unit/UNITLESS".into(),
                samples: selected
                    .iter()
                    .map(|sample| Sample {
                        timestamp: sample.time_seconds as i64,
                        value: *value,
                    })
                    .collect(),
            });
        }
        let parameters = AparParameters {
            minimum_damper_position: Some(0.),
            ..Default::default()
        };
        let evaluation = s223_fdd::evaluate_apar(&[instance.clone()], &series, &parameters);
        let rule = &evaluation.results[24];
        assert_eq!(rule.state, expected, "water={water}, {}", rule.explanation);
        if expected == State::Fault {
            assert!(rule.violation_seconds >= 3600);
        }
        series.retain(|s| s.property_id != instance.bindings[&Signal::Supply]);
        assert_eq!(
            s223_fdd::evaluate_apar(&[instance.clone()], &series, &parameters).results[24].state,
            State::Unknown
        );
    }
}
