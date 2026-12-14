use s223_plant_sim::{simulate, SimulationRequest};
fn request() -> SimulationRequest {
    serde_json::from_str(include_str!(
        "../../../examples/sequence-heating-cooling-plant-request.json"
    ))
    .unwrap()
}
#[test]
fn typed_multiblock_heating_and_cooling_drive_their_actual_valves_with_opposite_action() {
    let project = pid_model::parse(include_str!(
        "../../../examples/sequence-heating-cooling.json"
    ))
    .unwrap();
    for heating in [true, false] {
        let mut request = request();
        request.return_air_c = if heating { 8. } else { 26. };
        request.outdoor_air_c = request.return_air_c;
        request.initial_supply_air_c = request.return_air_c;
        request.chilled_water_c = 6.;
        request.initial_water_c = request.chilled_water_c;
        let duration = request.duration_seconds;
        let result = simulate(&project, request).unwrap();
        let final_sample = result.samples.last().unwrap();
        let target = if heating { 12.5 } else { 13.5 };
        for sample in result
            .samples
            .iter()
            .filter(|s| s.time_seconds >= duration - 600.)
        {
            assert!((sample.supply_air_c - target).abs() < 0.05);
        }
        assert!(
            (final_sample.supply_air_c - target).abs() < 0.1,
            "heating={heating}, SAT={}",
            final_sample.supply_air_c
        );
        let (active, inactive) = if heating {
            ("heating-valve-command", "cooling-valve-command")
        } else {
            ("cooling-valve-command", "heating-valve-command")
        };
        assert!(
            final_sample.property_values[active] > 0.01
                && final_sample.property_values[active] < 0.99
        );
        assert!(final_sample.property_values[inactive] < 0.001);
        assert_eq!(
            final_sample.typed_control_values["heating-setpoint"],
            s223_model::ControlValue::Real(12.5)
        );
        assert_eq!(
            final_sample.typed_control_values["cooling-setpoint"],
            s223_model::ControlValue::Real(13.5)
        );
        assert!(result.combined_energy_balance_residual_j.abs() < 1e-4);
        assert_eq!(
            result
                .property_metadata
                .iter()
                .filter(|p| p.property_id == "supply-temp")
                .count(),
            1
        );
    }
}

#[test]
fn unavailable_active_plant_physics_names_the_actual_equipment() {
    for input in [
        include_str!("../../../examples/hot-water-plant.json"),
        include_str!("../../../examples/chilled-water-plant.json"),
    ] {
        let project = pid_model::parse(input).unwrap();
        let diagnostics = simulate(&project, request()).unwrap_err();
        let unsupported = diagnostics
            .iter()
            .filter(|d| d.code == "UnsupportedPhysicalEquipment")
            .collect::<Vec<_>>();
        assert!(!unsupported.is_empty(), "{diagnostics:?}");
        for diagnostic in unsupported {
            assert!(project.equipment.iter().any(
                |e| diagnostic.message.contains(&e.name) && diagnostic.targets.contains(&e.id)
            ));
        }
    }
}
