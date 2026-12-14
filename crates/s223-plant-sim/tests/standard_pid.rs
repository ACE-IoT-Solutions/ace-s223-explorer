use pid_model::ProjectDocument;
use s223_model::ControlValue;
use s223_plant_sim::{simulate, SimulationRequest};
use std::collections::BTreeMap;
const ALIAS: &str = "urn:ace:s223-cdl:SupplyAirTemperatureControl";
const PID: &str = "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.PID";
fn fixture(name: &str) -> ProjectDocument {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    pid_model::parse(&std::fs::read_to_string(folder.join(format!("{name}.json"))).unwrap())
        .unwrap()
}
fn pair(name: &str) -> (ProjectDocument, ProjectDocument) {
    let published = fixture(name);
    let mut legacy = published.clone();
    for function in &mut legacy.function_blocks {
        function.class_iri = ALIAS.into();
        function.parameters = None;
    }
    let mut standard = if let Ok(folder) = std::env::var("S223_STANDARD_STAGE") {
        let folder = std::path::PathBuf::from(folder);
        let folder = if folder.is_absolute() {
            folder
        } else {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../")
                .join(folder)
        };
        pid_model::parse(&std::fs::read_to_string(folder.join(format!("{name}.json"))).unwrap())
            .unwrap()
    } else {
        published
    };
    assert!(
        standard.function_blocks.iter().all(|f| f.class_iri == PID),
        "Primary {name} must author actual standard PID classes"
    );
    // Compatibility compares the old alias with the same explicit legacy assignments,
    // not with current independently tuned teaching presets.
    for f in &mut standard.function_blocks {
        f.parameters = Some(s223_model::legacy_supply_control_parameters());
    }
    (legacy, standard)
}
#[test]
fn legacy_alias_and_explicit_legacy_assignments_have_identical_typed_outputs() {
    for name in [
        "single-duct-vav",
        "branched-air-water",
        "system-only-air-handler",
        "economizer-dual-path",
    ] {
        let (legacy, standard) = pair(name);
        let old_graph = pid_model::compile(&legacy).unwrap();
        let graph = pid_model::compile(&standard).unwrap();
        let old = s223_cdl::generate(&old_graph, &legacy).unwrap();
        let artifact = s223_cdl::generate(&graph, &standard).unwrap();
        let parameters = old
            .document
            .library
            .classes
            .get(ALIAS)
            .unwrap()
            .body
            .as_ref()
            .unwrap()
            .instances[0]
            .assignments
            .iter()
            .map(|a| (a.name.clone(), ControlValue::from_cdl(&a.value)))
            .collect::<BTreeMap<_, _>>();
        assert!(
            !artifact.document.library.classes.contains_key(ALIAS),
            "Unused private wrapper must not remain in a standard primary export"
        );
        for function in &standard.function_blocks {
            assert_eq!(
                function.parameters.as_ref(),
                Some(&parameters),
                "{name}: {}",
                function.id
            );
        }
        s223_cdl::prepare_controls(&graph, &standard).unwrap(); // published reader + strict whole Document identity
        let mut inputs = BTreeMap::new();
        for function in &legacy.function_blocks {
            let setpoint = function.bindings.iter().find(|b| b.port == "u_s").unwrap();
            let measured = function.bindings.iter().find(|b| b.port == "u_m").unwrap();
            let value = legacy
                .properties
                .iter()
                .find(|p| p.id == setpoint.property)
                .unwrap()
                .value
                .as_deref()
                .unwrap()
                .parse::<f64>()
                .unwrap();
            inputs.insert(
                setpoint.property.clone(),
                vec![ControlValue::Real(value); 24],
            );
            inputs.insert(
                measured.property.clone(),
                (0..24)
                    .map(|i| ControlValue::Real(value + [0.05, 0.2, 0.5, -0.2, 0., 0.1][i / 4]))
                    .collect(),
            );
        }
        let request = s223_cdl::ControlRunRequest {
            timestep_seconds: 1,
            steps: 24,
            inputs,
        };
        assert_eq!(
            s223_cdl::run_controls_graph(&old_graph, &request).unwrap(),
            s223_cdl::run_controls_graph(&graph, &request).unwrap(),
            "{name}: direct PID must preserve actual output trajectories"
        );
    }
}
#[test]
fn standard_reference_and_branched_plant_preserve_regulation_and_conservation() {
    for (name, request_json) in [
        (
            "single-duct-vav",
            include_str!("../../../examples/simulation-request.json"),
        ),
        (
            "branched-air-water",
            include_str!("../../../examples/branched-simulation-request.json"),
        ),
    ] {
        let (legacy, standard) = pair(name);
        let mut request: SimulationRequest = serde_json::from_str(request_json).unwrap();
        if name == "single-duct-vav" {
            request.duration_seconds = 7200.;
        }
        let old = simulate(&legacy, request.clone()).unwrap();
        let result = simulate(&standard, request).unwrap();
        assert_eq!(old.samples.len(), result.samples.len());
        for (a, b) in old.samples.iter().zip(&result.samples) {
            assert!((a.supply_air_c - b.supply_air_c).abs() < 1e-10);
            assert!((a.cooling_command - b.cooling_command).abs() < 1e-10);
            for (id, value) in &a.property_values {
                assert!(
                    (value - b.property_values[id]).abs() < 1e-10,
                    "{name}: {id}"
                );
            }
        }
        assert!(result.combined_energy_balance_residual_j.abs() < 1e-3);
    }
}
