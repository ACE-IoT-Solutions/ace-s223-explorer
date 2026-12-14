//! Actual edit/refresh regressions for attached generation intent.
use crate::*;
use pid_model::editor::*;

fn example() -> pid_model::ProjectDocument {
    pid_model::parse(include_str!("../../../examples/guideline36-two-zone.json")).unwrap()
}
fn delete(
    document: pid_model::ProjectDocument,
    kind: EditorKind,
    id: &str,
) -> pid_model::ProjectDocument {
    let result = apply_operation(&EditorRequest {
        document,
        operation: EditorOperation::Delete {
            target: EditorTarget {
                kind,
                id: id.into(),
                owner: None,
            },
            cascade: true,
        },
    });
    assert!(result.applied, "{:?}", result.diagnostics);
    result.document
}
#[test]
fn required_sensor_delete_refresh_replace_refresh_recovers_without_manual_generation() {
    let document = delete(example(), EditorKind::Sensor, "sat-sensor");
    let result = refresh_generated_controls(&document);
    assert!(result
        .diagnostics
        .iter()
        .any(|d| d.code == "Guideline36MissingPoint"));
    let suspended = result.document.unwrap();
    let source = suspended
        .generated_controls
        .as_ref()
        .unwrap()
        .iter()
        .find(|s| s.owner.ends_with(":ahu"))
        .unwrap();
    assert_eq!(source.suspended, Some(true));
    assert!(
        source.function_ids.is_empty()
            && source.property_ids.is_empty()
            && source.wire_ids.is_empty()
    );
    assert!(!suspended
        .function_blocks
        .iter()
        .any(|f| f.id.starts_with("g36.ahu.")));
    assert!(suspended
        .function_blocks
        .iter()
        .any(|f| f.id == "system-occupancy-schedule"));
    // Named application metadata retains both intent and prerequisites after graph-only reload.
    let graph = pid_model::compile_layers(&suspended).unwrap();
    let projected = pid_model::project_graph(&graph, None).unwrap();
    assert!(projected
        .document
        .generated_controls
        .as_ref()
        .unwrap()
        .iter()
        .any(|s| s.owner.ends_with(":ahu")
            && s.suspended == Some(true)
            && s.suspension_diagnostics
                .as_ref()
                .is_some_and(|d| !d.is_empty())));
    let unchanged = refresh_generated_controls(&suspended);
    assert!(!unchanged.diagnostics.is_empty());
    assert_eq!(unchanged.document.as_ref(), Some(&suspended));
    let replacement = apply_operation(&EditorRequest {
        document: suspended,
        operation: EditorOperation::Create {
            kind: EditorKind::Sensor,
            options: CreateOptions {
                id: Some("replacement-sat-sensor".into()),
                owner: Some("sensor".into()),
                observes: Some("supply-temp".into()),
                location: Some("ahu:supply-air-out".into()),
                ..Default::default()
            },
        },
    });
    assert!(replacement.applied, "{:?}", replacement.diagnostics);
    let resumed = refresh_generated_controls(&replacement.document);
    assert!(resumed.diagnostics.is_empty(), "{:?}", resumed.diagnostics);
    let resumed = resumed.document.unwrap();
    let source = resumed
        .generated_controls
        .as_ref()
        .unwrap()
        .iter()
        .find(|s| s.owner.ends_with(":ahu"))
        .unwrap();
    assert!(source.suspended != Some(true) && source.suspension_diagnostics.is_none());
    assert!(!source.function_ids.is_empty());
    assert!(resumed
        .sensors
        .iter()
        .any(|s| s.id == "replacement-sat-sensor"));
    assert!(inspect_project(&resumed)
        .unwrap()
        .configurations
        .iter()
        .find(|c| c.id.ends_with(":ahu"))
        .unwrap()
        .required_points
        .iter()
        .all(|p| p.missing_reason.is_none()));
}
#[test]
fn deleting_suspended_owner_drops_plan_and_detached_controls_are_not_regenerated() {
    let suspended =
        refresh_generated_controls(&delete(example(), EditorKind::Sensor, "sat-sensor"))
            .document
            .unwrap();
    let mut removed = suspended;
    removed.equipment.retain(|e| e.id != "ahu");
    let refreshed = refresh_generated_controls(&removed).document.unwrap();
    assert!(!refreshed
        .generated_controls
        .iter()
        .flatten()
        .any(|s| s.owner.ends_with(":ahu")));
    let detached = detach_owner_project(&example(), "ahu").document.unwrap();
    let changed = delete(detached, EditorKind::Sensor, "sat-sensor");
    let expected: Vec<_> = changed
        .function_blocks
        .iter()
        .filter(|f| f.id.starts_with("g36.ahu."))
        .cloned()
        .collect();
    let result = refresh_generated_controls(&changed).document.unwrap();
    assert!(result
        .function_blocks
        .iter()
        .filter(|f| f.id.starts_with("g36.ahu."))
        .eq(expected.iter()));
    assert!(result
        .generated_controls
        .iter()
        .flatten()
        .any(|s| s.owner.ends_with(":ahu") && s.detached));
}

#[test]
fn deleting_physical_sat_sensor_keeps_exact_required_connectionpoint_and_native_create_resumes() {
    let document = delete(example(), EditorKind::Equipment, "sensor");
    let suspended = refresh_generated_controls(&document).document.unwrap();
    let inspection = inspect_project(&suspended).unwrap();
    let ahu = inspection
        .configurations
        .iter()
        .find(|c| c.id.ends_with(":ahu"))
        .unwrap();
    let missing = ahu
        .required_points
        .iter()
        .find(|p| p.port == "TAirSupSet")
        .unwrap();
    let expected = pid_model::resource_iri(&suspended, "ahu:supply-air-out");
    assert_eq!(missing.location_iri, expected);
    assert!(
        !missing.can_add_observation,
        "A source output/setpoint is not repaired by adding a Sensor"
    );
    assert!(missing.missing_reason.is_some());
    for terminal in inspection
        .configurations
        .iter()
        .filter(|c| c.kind == "vav-reheat")
    {
        if let Some(point) = terminal.required_points.iter().find(|p| p.port == "TSup") {
            assert_eq!(point.location_iri, expected);
            assert!(point.can_add_observation);
        }
    }
    let graph = pid_model::compile_layers(&suspended).unwrap();
    let projection = pid_model::project_graph(&graph, None).unwrap();
    let location = projection.model_id(&missing.location_iri);
    let replacement = apply_operation(&EditorRequest {
        document: suspended,
        operation: EditorOperation::Create {
            kind: EditorKind::Sensor,
            options: CreateOptions {
                template: Some("temperature-sensor".into()),
                observes: Some("supply-temp".into()),
                location: Some(location),
                ..Default::default()
            },
        },
    });
    assert!(replacement.applied, "{:?}", replacement.diagnostics);
    let resumed = refresh_generated_controls(&replacement.document);
    assert!(resumed.diagnostics.is_empty(), "{:?}", resumed.diagnostics);
    assert!(resumed
        .document
        .unwrap()
        .generated_controls
        .iter()
        .flatten()
        .any(|s| s.owner.ends_with(":ahu")
            && s.suspended != Some(true)
            && !s.function_ids.is_empty()));
}

#[test]
fn observation_repair_eligibility_excludes_computed_requests_setpoints_and_commands() {
    let document = delete(example(), EditorKind::Equipment, "sensor");
    let suspended = refresh_generated_controls(&document).document.unwrap();
    let inspection = inspect_project(&suspended).unwrap();
    let points: Vec<_> = inspection
        .configurations
        .iter()
        .flat_map(|c| &c.required_points)
        .collect();
    assert!(points
        .iter()
        .any(|p| p.port == "TSup" && p.missing_reason.is_some() && p.can_add_observation));
    for port in [
        "uZonTemResReq",
        "uZonPreResReq",
        "TAirSupSet",
        "TCooSet",
        "THeaSet",
        "yDam",
        "yVal",
        "ySupFan",
        "y1SupFan",
        "uOpeMod",
        "u1SupFan",
    ] {
        let matching: Vec<_> = points.iter().filter(|p| p.port == port).collect();
        assert!(!matching.is_empty(), "fixture must exercise {port}");
        assert!(
            matching.iter().all(|p| !p.can_add_observation),
            "{port} is not a Sensor observation"
        );
    }
    let legacy = serde_json::json!({"sequenceId":"test","direction":"input","port":"unknown","label":"Unknown","locationIri":"urn:test:location","propertyIri":null,"missingReason":"Unresolved"});
    let unknown: RequiredPoint = serde_json::from_value(legacy).unwrap();
    assert!(!unknown.can_add_observation);
}

#[test]
fn fan_operating_proof_property_requirement_is_not_a_sensor_constructor_action() {
    let mut document = example();
    // The requirement selects a Fan-owned operating-status Property without querying a Sensor.
    document
        .properties
        .iter_mut()
        .find(|p| p.id == "fan-running")
        .unwrap()
        .aspects = None;
    let inspection = inspect_project(&document).unwrap();
    let proofs: Vec<_> = inspection
        .configurations
        .iter()
        .flat_map(|c| &c.required_points)
        .filter(|p| matches!(p.port.as_str(), "u1Fan" | "u1SupFan"))
        .collect();
    assert!(!proofs.is_empty());
    assert!(proofs
        .iter()
        .all(|p| p.missing_reason.is_some() && !p.can_add_observation));
    assert!(!crate::requirements::observation_requirement("u1Fan"));
    assert!(!crate::requirements::observation_requirement("u1SupFan"));
    // Window input currently uses explicit parameterFor context, not a native Sensor query.
    assert!(!crate::requirements::observation_requirement("u1Win"));
    for quantitative in [
        "TZon",
        "TDis",
        "VDis_flow",
        "TSup",
        "TOut",
        "dpDuc",
        "ppmCO2",
        "u1Occ",
    ] {
        assert!(crate::requirements::observation_requirement(quantitative));
    }
}
